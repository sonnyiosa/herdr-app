use gpui::{App, DevicePixels, SvgSize, size};
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{io::Cursor, path::PathBuf};

/// Produces a stable PNG for notification centers, which cannot display SVGs.
pub fn prepare(program: &Value, cx: &App) -> Option<PathBuf> {
    let path = PathBuf::from(program.get("icon")?.as_str()?);
    let path = if path.is_absolute() { path } else { crate::mods::app_dir().join(path) };
    let bytes = std::fs::read(&path).ok()?;
    if bytes.len() > 4 * 1024 * 1024 { return None; }
    let tint = program.get("tint").and_then(Value::as_bool).unwrap_or(false);
    let color = rgb(program.get("color").and_then(Value::as_str)).unwrap_or([255, 255, 255]);
    let tile = rgb(program.get("tile").and_then(Value::as_str)).unwrap_or([28, 29, 33]);
    let mut hash = Sha256::new();
    hash.update(&bytes);
    hash.update([tint as u8]);
    hash.update(color);
    hash.update(tile);
    let name = format!("{:x}.png", hash.finalize());
    let target = crate::mods::app_dir().join("notification-icons").join(name);
    if target.is_file() { return Some(target); }

    let icon = if path.extension().is_some_and(|s| s.eq_ignore_ascii_case("svg")) {
        let renderer = cx.svg_renderer();
        let parsed = renderer.parse_svg(&bytes).ok()?;
        let rendered = renderer.render_parsed(&parsed, SvgSize::Size(size(DevicePixels(96), DevicePixels(96)))).ok()?;
        let dimensions = rendered.size(0);
        let mut pixels = rendered.as_bytes(0)?.to_vec();
        for pixel in pixels.chunks_exact_mut(4) { pixel.swap(0, 2); }
        RgbaImage::from_raw(dimensions.width.0 as u32, dimensions.height.0 as u32, pixels)?
    } else {
        image::load_from_memory(&bytes).ok()?.thumbnail(96, 96).to_rgba8()
    };
    let mut canvas = RgbaImage::from_pixel(128, 128, Rgba([tile[0], tile[1], tile[2], 255]));
    let mut icon = icon;
    if tint {
        for pixel in icon.pixels_mut() { pixel.0[..3].copy_from_slice(&color); }
    }
    let x = (128u32.saturating_sub(icon.width()) / 2) as i64;
    let y = (128u32.saturating_sub(icon.height()) / 2) as i64;
    image::imageops::overlay(&mut canvas, &icon, x, y);
    let mut png = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(canvas).write_to(&mut png, ImageFormat::Png).ok()?;
    std::fs::create_dir_all(target.parent()?).ok()?;
    crate::persist::write_atomic(&target, png.into_inner()).ok()?;
    Some(target)
}

fn rgb(value: Option<&str>) -> Option<[u8; 3]> {
    let hex = value?.strip_prefix('#')?;
    if hex.len() != 6 || !hex.is_ascii() { return None; }
    Some([
        u8::from_str_radix(&hex[0..2], 16).ok()?,
        u8::from_str_radix(&hex[2..4], 16).ok()?,
        u8::from_str_radix(&hex[4..6], 16).ok()?,
    ])
}
