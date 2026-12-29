//! Live Linux KMS/DRM host for the `srx-sbc` scene (`pn-ffi --features sbc-kms`).

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::env;
use std::process::ExitCode;

use pn_ffi::sbc_kms::{KmsDisplay, drm_device_path, probe_drm};
use pn_sbc::{
    Cell, DisplaySurface, HeadlessDisplay, PaneId, PixelColor, PlaneCaps, RiskTier,
    SLOT_FG_PRIMARY, SbcFormat, SbcScene, SbcThemeId, WorkspaceKind, argb_to_rgb,
    build_theme_palette, pack_rgb565, sbc_blitter_within_1080p_cap,
};

enum ParsedCli {
    Help,
    Run(CliArgs),
}

#[derive(Debug, PartialEq, Eq)]
struct CliArgs {
    width: u32,
    height: u32,
    frames: u32,
    probe_only: bool,
}

const MAX_CLI_TOKEN_RAW_BYTES: usize = 4_096;
const MAX_CLI_TOKEN_CHARS: usize = 64;

fn truncate_utf8(raw: &str, max_bytes: usize) -> &str {
    if raw.len() <= max_bytes {
        return raw;
    }
    let mut end = max_bytes;
    while end > 0 && !raw.is_char_boundary(end) {
        end -= 1;
    }
    &raw[..end]
}

const fn is_invisible_or_bidi(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E007F}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

fn sanitize_cli_token(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_CLI_TOKEN_RAW_BYTES);
    let mut out = String::new();
    let mut count = 0usize;
    for ch in bounded.chars() {
        if ch.is_control() || is_invisible_or_bidi(ch) {
            continue;
        }
        if count >= MAX_CLI_TOKEN_CHARS {
            out.push_str("...");
            break;
        }
        out.push(ch);
        count += 1;
    }
    out
}

fn json_escape(raw: &str) -> String {
    use core::fmt::Write;
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c if is_invisible_or_bidi(c) => {}
            c => out.push(c),
        }
    }
    out
}

fn parse_args_from<I, S>(iter: I) -> Result<ParsedCli, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let raw_args: Vec<String> = iter.into_iter().map(|s| s.as_ref().to_owned()).collect();
    let mut args = CliArgs {
        width: 1280,
        height: 720,
        frames: 1,
        probe_only: false,
    };
    let mut seen_probe = false;
    let mut seen_frames = false;
    let mut seen_width = false;
    let mut seen_height = false;
    let mut idx = 0usize;
    while let Some(arg) = raw_args.get(idx) {
        idx += 1;
        match arg.as_str() {
            "--help" | "-h" => {
                if raw_args.len() > 1 {
                    return Err("unexpected argument with --help (expected only --help)".to_owned());
                }
                return Ok(ParsedCli::Help);
            }
            "--probe" => {
                if seen_probe {
                    return Err("duplicate flag --probe".to_owned());
                }
                seen_probe = true;
                args.probe_only = true;
            }
            "--frames" => {
                if seen_frames {
                    return Err("duplicate flag --frames".to_owned());
                }
                seen_frames = true;
                let value = raw_args
                    .get(idx)
                    .ok_or_else(|| "missing integer value for --frames".to_owned())?;
                idx += 1;
                let text = value.as_str();
                args.frames = text
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --frames '{}': {e}", sanitize_cli_token(text)))?;
            }
            "--width" => {
                if seen_width {
                    return Err("duplicate flag --width".to_owned());
                }
                seen_width = true;
                let value = raw_args
                    .get(idx)
                    .ok_or_else(|| "missing integer value for --width".to_owned())?;
                idx += 1;
                let text = value.as_str();
                args.width = text
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --width '{}': {e}", sanitize_cli_token(text)))?;
            }
            "--height" => {
                if seen_height {
                    return Err("duplicate flag --height".to_owned());
                }
                seen_height = true;
                let value = raw_args
                    .get(idx)
                    .ok_or_else(|| "missing integer value for --height".to_owned())?;
                idx += 1;
                let text = value.as_str();
                args.height = text
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --height '{}': {e}", sanitize_cli_token(text)))?;
            }
            other => {
                return Err(format!(
                    "unknown argument '{}' (expected --probe --frames N --width W --height H)",
                    sanitize_cli_token(other)
                ));
            }
        }
    }
    Ok(ParsedCli::Run(args))
}

fn parse_args() -> Result<ParsedCli, String> {
    parse_args_from(env::args().skip(1))
}

fn print_help() {
    println!(
        "srx-sbc-kms: live Linux KMS/DRM host for the Prangri SBC scene\n\
         \n\
         USAGE:\n\
         \tsrx-sbc-kms [--probe] [--frames N] [--width W] [--height H]"
    );
}

fn scene_colors(
    format: SbcFormat,
    palette: &pn_sbc::C8Palette,
) -> Result<(PixelColor, PixelColor), String> {
    match format {
        SbcFormat::C8 => Ok((PixelColor::Indexed(SLOT_FG_PRIMARY), PixelColor::Indexed(0))),
        SbcFormat::Rgb565 => {
            let (fr, fg, fb) = argb_to_rgb(palette.get(SLOT_FG_PRIMARY).unwrap_or(0x00FF_FFFF));
            let (br, bg, bb) = argb_to_rgb(palette.get(0).unwrap_or(0));
            Ok((
                PixelColor::Rgb565(pack_rgb565(fr, fg, fb)),
                PixelColor::Rgb565(pack_rgb565(br, bg, bb)),
            ))
        }
        SbcFormat::Unknown => Err("unsupported scanout format".to_owned()),
    }
}

fn run_host(args: CliArgs) -> Result<(), String> {
    let path = drm_device_path();
    let probe = probe_drm(Some(path.as_path())).map_err(|e| format!("KMS probe failed: {e}"))?;
    if args.probe_only {
        println!(
            "{{\"device\":\"{}\",\"has_c8\":{},\"has_gamma_lut\":{},\"format\":\"{:?}\",\"connector_width\":{},\"connector_height\":{}}}",
            json_escape(&probe.device),
            probe.caps.has_c8 != 0,
            probe.caps.has_gamma_lut != 0,
            probe.selected_format,
            probe.connector_width,
            probe.connector_height
        );
        return Ok(());
    }
    if args.frames == 0 || args.frames > 100_000 {
        return Err(format!("frames must be in 1..=100000, got {}", args.frames));
    }
    if args.width == 0 || args.height == 0 {
        return Err("width and height must be non-zero".to_owned());
    }
    if !sbc_blitter_within_1080p_cap(args.width, args.height) {
        return Err(format!(
            "requested mode {}x{} exceeds the 1080p cap",
            args.width, args.height
        ));
    }

    let mut kms = KmsDisplay::open(args.width, args.height, Some(path.as_path()))
        .map_err(|e| format!("KMS open failed: {e}"))?;
    let width = kms.width();
    let height = kms.height();
    if !sbc_blitter_within_1080p_cap(width, height) {
        return Err(format!("KMS mode {width}x{height} exceeds the 1080p cap"));
    }
    let caps = PlaneCaps::new(kms.format() == SbcFormat::C8, kms.caps().has_gamma_lut != 0);
    let palette = build_theme_palette(SbcThemeId::PrangriDark);
    let (fg, bg) = scene_colors(kms.format(), &palette)?;
    let mut display = HeadlessDisplay::new(width, height, caps)
        .map_err(|e| format!("HeadlessDisplay::new failed: {e}"))?;
    if display.format() != kms.format() {
        return Err(format!(
            "software format {:?} does not match KMS format {:?}",
            display.format(),
            kms.format()
        ));
    }
    let mut scene = SbcScene::new(
        width,
        height,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
        fg,
        bg,
    )
    .map_err(|e| format!("SbcScene::new failed: {e}"))?;

    for frame in 0..args.frames {
        if let Some(editor) = scene.pane_mut(PaneId::Editor) {
            let cols = editor.cols().max(1);
            let col = frame % cols;
            let ch = if frame % 2 == 0 { 'A' } else { 'B' };
            let _ = editor
                .set_cell(col, 0, Cell::new(ch, fg, bg))
                .map_err(|e| format!("editor set_cell failed: {e}"))?;
        }
        let _ = display
            .render_and_present(&mut scene, &palette)
            .map_err(|e| format!("render frame {frame} failed: {e}"))?;
        let spec = display.spec();
        kms.present(
            display.framebuffer().front_bytes(),
            spec.stride_bytes,
            Some(&palette),
        )
        .map_err(|e| format!("KMS present failed: {e}"))?;
    }

    println!(
        "{{\"binary\":\"srx-sbc-kms\",\"device\":\"{}\",\"width\":{},\"height\":{},\"format\":\"{:?}\",\"frames\":{},\"busy_write_rejects\":{},\"idle_timers\":0}}",
        json_escape(&probe.device),
        width,
        height,
        kms.format(),
        display.presented_frames(),
        display.swap_state().busy_write_rejects
    );
    Ok(())
}

fn main() -> ExitCode {
    match parse_args() {
        Ok(ParsedCli::Help) => {
            print_help();
            ExitCode::SUCCESS
        }
        Ok(ParsedCli::Run(args)) => match run_host(args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("srx-sbc-kms error: {err}");
                ExitCode::FAILURE
            }
        },
        Err(err) => {
            eprintln!("srx-sbc-kms error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_escape_escapes_quotes_backslashes_and_controls() {
        assert_eq!(
            json_escape(
                "/dev/dri/\"card0\"\\\n\r\t\0\x7f\u{0085}\u{009B}\u{202E}\u{200B}\u{0600}\u{1BCA0}\u{E0041}"
            ),
            "/dev/dri/\\\"card0\\\"\\\\\\n\\r\\t\\u0000\\u007f\\u0085\\u009b"
        );
        assert_eq!(json_escape("/dev/dri/card0"), "/dev/dri/card0");
    }

    #[test]
    fn parse_args_from_handles_valid_and_rejects_duplicates_and_bad_flags() {
        assert!(matches!(parse_args_from(["--help"]), Ok(ParsedCli::Help)));
        assert!(matches!(parse_args_from(["-h"]), Ok(ParsedCli::Help)));
        assert!(parse_args_from(["--help", "--bogus"]).is_err());
        assert!(parse_args_from(["--probe", "--probe"]).is_err());
        let parsed = parse_args_from(["--width", "640", "--height", "480", "--frames", "5"]);
        assert!(matches!(
            parsed,
            Ok(ParsedCli::Run(CliArgs {
                width: 640,
                height: 480,
                frames: 5,
                probe_only: false,
            }))
        ));
        assert!(parse_args_from(["--frames", "1", "--frames", "2"]).is_err());
        assert!(parse_args_from(["--width", "640", "--width", "800"]).is_err());
        assert!(parse_args_from(["--height", "480", "--height", "600"]).is_err());
        assert!(parse_args_from(["--frames"]).is_err());
        assert!(parse_args_from(["--bogus"]).is_err());

        let hostile = format!(
            "bad\x1b[31m\x7f\u{009B}\u{202E}\u{200B}\u{0600}\u{1BCA0}\u{E0041}{}",
            "x".repeat(8_192)
        );
        for argv in [
            vec!["--frames".to_owned(), hostile.clone()],
            vec!["--width".to_owned(), hostile.clone()],
            vec!["--height".to_owned(), hostile.clone()],
            vec![hostile],
        ] {
            let Err(msg) = parse_args_from(argv) else {
                panic!("expected parse_args_from to reject hostile token");
            };
            assert!(
                msg.len() < 180,
                "error too long ({} bytes): {msg}",
                msg.len()
            );
            assert!(
                !msg.chars()
                    .any(|ch| ch.is_control() || is_invisible_or_bidi(ch)),
                "unsafe char leaked into error: {msg:?}"
            );
        }
    }
}
