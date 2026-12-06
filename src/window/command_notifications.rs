use super::*;
use crate::terminal::EndedCommand;

#[derive(PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub(super) struct CommandWatch {
    pane: String,
    pub(super) terminal: String,
    stream: String,
    run: String,
    #[serde(skip)]
    command: Option<String>,
}

const TAG_PREFIX: &str = "command-finished:";

impl AppWindow {
    fn command_view<'a>(&'a self, pane: &str, terminal: &str, cx: &'a App) -> Option<&'a TerminalView> {
        self.terms
            .get(pane)
            .filter(|term| term.address == terminal)
            .map(|term| term.view.read(cx))
    }

    fn eligible_command<'a>(
        &'a self,
        pane: &str,
        terminal: &str,
        cx: &'a App,
    ) -> Result<(&'a str, &'a str), &'static str> {
        if !self.person.desktop_notifications {
            return Err("Desktop notifications are off");
        }
        let view = self
            .command_view(pane, terminal, cx)
            .ok_or("Waiting for terminal output")?;
        Ok((view.command_stream(), view.active_command()?))
    }

    pub(super) fn command_notification_state(&self, pane: &str, terminal: &str, cx: &App) -> Value {
        let queued = self.command_watches.get(pane).map(|watch| &watch.run);
        match self.eligible_command(pane, terminal, cx) {
            Ok((_, run)) => json!({ "active": run, "queued": queued, "unavailable": null }),
            Err(reason) => json!({ "active": null, "queued": queued, "unavailable": reason }),
        }
    }

    pub(super) fn change_command_watch(&mut self, name: &str, args: &Value, cx: &App) -> Result<(), &'static str> {
        let pane = Self::arg(args, "pane").ok_or("Pass a pane ID")?;
        let run = match args.get("run") {
            None | Some(Value::Null) => None,
            Some(value) => Some(value.as_str().ok_or("Pass a command run token")?),
        };
        if name == "pane.cancel_finish_notification" {
            if self
                .command_watches
                .get(pane)
                .is_some_and(|watch| run.is_none_or(|run| run == watch.run))
            {
                self.command_watches.remove(pane);
            }
            return Ok(());
        }
        let terminal = self.model.address_of(pane).ok_or("No terminal pane with that ID")?;
        let (stream, active) = self.eligible_command(pane, &terminal, cx)?;
        if run.is_some_and(|run| run != active) {
            return Err("The command already finished");
        }
        let command = self.live.get(&terminal).and_then(foreground_command_name);
        self.command_watches.insert(
            pane.to_owned(),
            CommandWatch {
                pane: pane.to_owned(),
                terminal,
                stream: stream.to_owned(),
                run: active.to_owned(),
                command,
            },
        );
        Ok(())
    }

    pub(super) fn command_runs_changed(
        &mut self,
        pane: &str,
        terminal: &str,
        ended: &[EndedCommand],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(watch) = self.command_watches.get(pane)
            && watch.terminal == terminal
            && let Some(command) = ended.iter().find(|command| command.run == watch.run)
        {
            let watch = self.command_watches.remove(pane).unwrap();
            if self.person.desktop_notifications {
                if let Some(exit_code) = command.exit_code {
                    self.notify_command_finished(&watch, exit_code, cx);
                } else {
                    self.error_notice(
                        "Finish notification canceled",
                        "Herdr lost track of the running command.",
                        window,
                        cx,
                    );
                }
            }
        }
        self.publish(cx);
    }

    fn notify_command_finished(&self, watch: &CommandWatch, exit_code: i32, cx: &mut Context<Self>) {
        let Some(tab) = self.model.tab_of(&watch.pane) else {
            return;
        };
        let Some(space) = self.model.space_of(&watch.pane) else {
            return;
        };
        let command = watch
            .command
            .clone()
            .or_else(|| {
                tab.root
                    .find(&watch.pane)
                    .and_then(|pane| pane.title.as_deref())
                    .and_then(alert_text)
            })
            .or_else(|| {
                let title = &self.command_view(&watch.pane, &watch.terminal, cx)?.title;
                (title != &watch.terminal).then(|| alert_text(title)).flatten()
            })
            .or_else(|| alert_text(&tab.name))
            .unwrap_or_else(|| "Terminal command".into());
        let workspace = self.model.space_name(space, &home());
        let title = format!("{workspace} | {command}");
        let body = if exit_code == 0 {
            "Command succeeded".into()
        } else {
            format!("Command failed (exit {exit_code})")
        };
        let Ok(target) = serde_json::to_string(watch) else {
            return;
        };
        cx.show_system_notification(SystemNotification {
            tag: format!("{TAG_PREFIX}{target}").into(),
            title: title.into(),
            body: body.into(),
            image_path: None,
            actions: Vec::new(),
        });
    }

    pub(super) fn open_command_notification(&mut self, tag: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(watch) = tag
            .strip_prefix(TAG_PREFIX)
            .and_then(|target| serde_json::from_str::<CommandWatch>(target).ok())
        else {
            return;
        };
        if self.model.address_of(&watch.pane).as_deref() != Some(watch.terminal.as_str())
            || self
                .command_view(&watch.pane, &watch.terminal, cx)
                .is_none_or(|view| view.command_stream() != watch.stream)
        {
            return;
        }
        cx.activate(true);
        window.activate_window();
        self.run_as("pane.focus", json!({ "pane": watch.pane }), true, window, cx);
    }
}

fn foreground_command_name(record: &Value) -> Option<String> {
    let foreground = &record["foreground"];
    let pid = foreground["pid"].as_u64()?;
    if pid == 0 || pid == record["pid"].as_u64()? {
        return None;
    }
    alert_text(foreground["name"].as_str()?)
}
