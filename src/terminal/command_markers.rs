#[derive(Debug, PartialEq, Eq)]
pub enum CommandMarker {
    Start,
    Finish(Option<i32>),
    Reset,
}

#[derive(Default)]
pub struct CommandMarkers {
    frame: Frame,
    body: Vec<u8>,
}

#[derive(Clone, Copy, Default)]
enum Frame {
    #[default]
    Ground,
    Escape,
    Osc,
    OscEscape,
    OscDiscard,
    OscDiscardEscape,
    String,
    StringEscape,
}

impl CommandMarkers {
    pub fn advance(&mut self, bytes: &[u8], mut emit: impl FnMut(CommandMarker)) {
        let mut pos = 0;
        while pos < bytes.len() {
            if matches!(self.frame, Frame::Ground) {
                match bytes[pos..].iter().position(|&b| b == 0x1b || b == 0x18) {
                    Some(offset) => pos += offset,
                    None => break,
                }
            }
            let b = bytes[pos];
            pos += 1;
            if b == 0x18 {
                self.frame = Frame::Ground;
                self.body.clear();
                emit(CommandMarker::Reset);
                continue;
            }
            // SUB cancels an in-progress control sequence, but does not signal a gap.
            if b == 0x1a {
                self.frame = Frame::Ground;
                self.body.clear();
                continue;
            }
            match self.frame {
                Frame::Ground => self.frame = Frame::Escape,
                Frame::Escape | Frame::StringEscape | Frame::OscEscape | Frame::OscDiscardEscape => {
                    if b == b'\\' {
                        if matches!(self.frame, Frame::OscEscape) {
                            self.finish(&mut emit);
                        }
                        self.frame = Frame::Ground;
                    } else {
                        self.body.clear();
                        self.frame = match b {
                            b']' => Frame::Osc,
                            b'P' | b'X' | b'^' | b'_' => Frame::String,
                            0x1b => Frame::Escape,
                            _ => Frame::Ground,
                        };
                    }
                }
                Frame::Osc => match b {
                    0x07 => {
                        self.finish(&mut emit);
                        self.frame = Frame::Ground;
                    }
                    0x1b => self.frame = Frame::OscEscape,
                    _ if self.body.len() < 128 => self.body.push(b),
                    _ => {
                        self.body.clear();
                        self.frame = Frame::OscDiscard;
                    }
                },
                Frame::OscDiscard => match b {
                    0x07 => self.frame = Frame::Ground,
                    0x1b => self.frame = Frame::OscDiscardEscape,
                    _ => {}
                },
                Frame::String => {
                    if b == 0x1b {
                        self.frame = Frame::StringEscape;
                    }
                }
            }
        }
    }

    fn finish(&mut self, emit: &mut impl FnMut(CommandMarker)) {
        if self.body == b"133;C" || self.body.starts_with(b"133;C;") {
            emit(CommandMarker::Start);
        } else if self.body == b"133;D" || self.body.starts_with(b"133;D;") {
            let status = self.body.strip_prefix(b"133;D;").and_then(|rest| {
                let n = rest.split(|&b| b == b';').next().unwrap_or_default();
                if n.is_empty() || !n.iter().all(u8::is_ascii_digit) {
                    return None;
                }
                std::str::from_utf8(n).ok()?.parse().ok()
            });
            emit(CommandMarker::Finish(status));
        }
        self.body.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(parser: &mut CommandMarkers, bytes: &[u8]) -> Vec<CommandMarker> {
        let mut markers = Vec::new();
        parser.advance(bytes, |marker| markers.push(marker));
        markers
    }

    #[test]
    fn markers_survive_every_split() {
        let input = b"text\x1b]133;C\x07more\x1b]133;D;42\x1b\\";
        for split in 0..=input.len() {
            let mut parser = CommandMarkers::default();
            let mut markers = feed(&mut parser, &input[..split]);
            markers.extend(feed(&mut parser, &input[split..]));
            assert_eq!(
                markers,
                vec![CommandMarker::Start, CommandMarker::Finish(Some(42))],
                "split {split}"
            );
        }
    }

    #[test]
    fn unknown_and_malformed_status() {
        let mut parser = CommandMarkers::default();
        assert_eq!(
            feed(
                &mut parser,
                b"\x1b]133;D\x07\x1b]133;D;x\x07\x1b]133;D;999999999999999\x07\x1b]133;D;1;extra\x07"
            ),
            vec![
                CommandMarker::Finish(None),
                CommandMarker::Finish(None),
                CommandMarker::Finish(None),
                CommandMarker::Finish(Some(1))
            ]
        );
    }

    #[test]
    fn ignores_text_and_other_controls() {
        let mut parser = CommandMarkers::default();
        assert!(feed(&mut parser, b"133;C\x07\x1b]2;133;C\x07\x1bP133;C\x1b\\\x1b]133;CX\x07").is_empty());
        assert_eq!(
            feed(&mut parser, b"\x1bPignored\x1b]133;C\x07\x1b]2;ignored\x1b]133;D;1\x07"),
            vec![CommandMarker::Start, CommandMarker::Finish(Some(1))]
        );
    }

    #[test]
    fn resets_and_cancels_any_partial_frame() {
        for prefix in [
            b"".as_slice(),
            b"\x1b",
            b"\x1b]133;",
            b"\x1b]133;C\x1b",
            b"\x1bPdata",
            b"\x1bPdata\x1b",
        ] {
            let mut parser = CommandMarkers::default();
            assert!(feed(&mut parser, prefix).is_empty());
            assert_eq!(
                feed(&mut parser, b"\x18C\x07\x1b]133;D;0\x07"),
                vec![CommandMarker::Reset, CommandMarker::Finish(Some(0))]
            );
        }
        let mut parser = CommandMarkers::default();
        assert_eq!(
            feed(&mut parser, b"\x1b]133;C\x1a\x07\x1b]133;C\x07"),
            vec![CommandMarker::Start]
        );
    }

    #[test]
    fn oversized_frames_are_discarded_and_recover() {
        let mut parser = CommandMarkers::default();
        let mut input = b"\x1b]133;C;".to_vec();
        input.extend([b'x'; 256]);
        input.extend_from_slice(b"\x07\x1b]133;C\x1b\\");
        assert_eq!(feed(&mut parser, &input), vec![CommandMarker::Start]);
        let mut input = b"\x1b]2;".to_vec();
        input.extend([b'x'; 256]);
        input.extend_from_slice(b"\x1b]133;D;1\x07");
        assert_eq!(feed(&mut parser, &input), vec![CommandMarker::Finish(Some(1))]);
    }
}
