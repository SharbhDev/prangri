//! Packaged `pn-gui` desktop preview binary (`ADR-0016`, `t-pn14-hello-world-receipt`).

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use pn_core::sanitize::{is_unsafe_ui_char, strip_unsafe_ui_chars};
use pn_core::telemetry::scrub_k_inv_12;
use pn_core::theme::PRANGRI_DARK;
use pn_core::{
    DisplayOp, OverlayDispatcher, PointerButton, Rect, RenderBand, SrxDisplayList, WidgetEvent,
    WidgetId,
};
use pn_desktop::{
    DesktopHost, FirstHourArtifact, FirstHourErrorClass, FirstHourInput, FirstHourReceipt,
    GALLERY_DEFAULT_HEIGHT, GALLERY_DEFAULT_WIDTH, GalleryPreset, HitMap, LiveWindow, ThemeGallery,
};
use pn_sbc::SbcThemeId;
use pn_widgets::{
    ActionItem, ActionListOrientation, ButtonBar, PaintContext, RenderContext, SurfaceProfile,
    WidgetAction,
};

const MAX_AUTO_CLOSE_MS: u64 = 600_000;
const MAX_CLI_ARGS: usize = 64;
const MAX_CLI_ARG_BYTES: usize = 4_096;
const MAX_RAW_CLI_SCAN_BYTES: usize = 4_096;
const MAX_CLI_TOKEN_BYTES: usize = 96;
const MAX_CLI_OUTPUT_BYTES: usize = 256;

struct CliArgs {
    headless_smoke: bool,
    gallery: bool,
    theme: Option<GalleryPreset>,
    show_version: bool,
    show_help: bool,
    auto_close_ms: Option<u64>,
    receipt_path: PathBuf,
}

fn truncate_utf8(raw: &str, max_bytes: usize) -> &str {
    if raw.len() <= max_bytes {
        return raw;
    }
    let mut end = max_bytes;
    while !raw.is_char_boundary(end) {
        end -= 1;
    }
    &raw[..end]
}

fn skip_csi_sequence(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    while let Some(&c) = chars.peek() {
        if ('0'..='?').contains(&c) {
            let _ = chars.next();
        } else {
            break;
        }
    }
    while let Some(&c) = chars.peek() {
        if ('!'..='/').contains(&c) {
            let _ = chars.next();
        } else {
            break;
        }
    }
    if let Some(&c) = chars.peek()
        && ('@'..='~').contains(&c)
    {
        let _ = chars.next();
    }
}

fn skip_st_sequence(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, allow_bel: bool) {
    while let Some(next) = chars.next() {
        if (allow_bel && next == '\x07') || next == '\u{009C}' {
            break;
        }
        if next == '\x1b' && chars.peek().copied() == Some('\\') {
            let _ = chars.next();
            break;
        }
    }
}

fn strip_terminal_escapes(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    skip_csi_sequence(&mut chars);
                }
                Some(']') => {
                    let _ = chars.next();
                    skip_st_sequence(&mut chars, true);
                }
                Some('P' | 'X' | '^' | '_') => {
                    let _ = chars.next();
                    skip_st_sequence(&mut chars, false);
                }
                Some('(' | ')' | '*' | '+' | '#' | '%') => {
                    while let Some(&next) = chars.peek() {
                        if ('!'..='/').contains(&next) {
                            let _ = chars.next();
                        } else {
                            break;
                        }
                    }
                    if let Some(&next) = chars.peek()
                        && ('0'..='~').contains(&next)
                    {
                        let _ = chars.next();
                    }
                }
                Some('0'..='~') => {
                    let _ = chars.next();
                }
                _ => {}
            },
            '\u{009B}' => skip_csi_sequence(&mut chars),
            '\u{009D}' => skip_st_sequence(&mut chars, true),
            '\u{0090}' | '\u{0098}' | '\u{009E}' | '\u{009F}' => {
                skip_st_sequence(&mut chars, false);
            }
            _ => out.push(c),
        }
    }
    out
}

fn sanitize_cli_text(raw: &str, max_bytes: usize) -> String {
    let bounded = truncate_utf8(raw, MAX_RAW_CLI_SCAN_BYTES);
    let pass1 = scrub_k_inv_12(bounded);
    let no_esc = strip_terminal_escapes(&pass1);
    let cleaned = strip_unsafe_ui_chars(&no_esc);
    let pass2 = scrub_k_inv_12(&cleaned);
    truncate_utf8(&pass2, max_bytes).to_owned()
}

fn sanitize_cli_output(raw: &str) -> String {
    sanitize_cli_text(raw, MAX_CLI_OUTPUT_BYTES)
}

fn sanitize_cli_token(raw: &str) -> String {
    sanitize_cli_text(raw, MAX_CLI_TOKEN_BYTES)
}

fn is_windows_reserved_component(component: &str) -> bool {
    if component.ends_with(['.', ' ']) || component.contains(':') {
        return true;
    }
    let stem = component
        .split('.')
        .next()
        .unwrap_or(component)
        .trim_end_matches(' ');
    if stem.eq_ignore_ascii_case("CON")
        || stem.eq_ignore_ascii_case("PRN")
        || stem.eq_ignore_ascii_case("AUX")
        || stem.eq_ignore_ascii_case("NUL")
        || stem.eq_ignore_ascii_case("CONIN$")
        || stem.eq_ignore_ascii_case("CONOUT$")
    {
        return true;
    }
    let bytes = stem.as_bytes();
    bytes.len() == 4
        && (bytes[..3].eq_ignore_ascii_case(b"COM") || bytes[..3].eq_ignore_ascii_case(b"LPT"))
        && matches!(bytes[3], b'1'..=b'9')
}

fn validate_receipt_arg(raw: &str) -> Result<PathBuf, String> {
    if raw.is_empty()
        || raw.trim().is_empty()
        || raw.len() > MAX_CLI_ARG_BYTES
        || raw.starts_with('-')
        || raw.chars().any(is_unsafe_ui_char)
    {
        return Err("invalid --receipt path".to_owned());
    }
    let path = PathBuf::from(raw);
    if path.file_name().is_none() {
        return Err("invalid --receipt path".to_owned());
    }
    for comp in path.components() {
        if let Component::Normal(part) = comp {
            let Some(name) = part.to_str() else {
                return Err("invalid --receipt path".to_owned());
            };
            if is_windows_reserved_component(name) {
                return Err("invalid --receipt path".to_owned());
            }
        }
    }
    Ok(path)
}

fn collect_cli_args(iter: impl IntoIterator<Item = OsString>) -> Result<Vec<String>, String> {
    let mut args = Vec::new();
    for raw in iter {
        if args.len() >= MAX_CLI_ARGS {
            return Err(format!("too many CLI arguments (max {MAX_CLI_ARGS})"));
        }
        if raw.len() > MAX_CLI_ARG_BYTES {
            return Err(format!(
                "CLI argument exceeds maximum length of {MAX_CLI_ARG_BYTES} bytes"
            ));
        }
        let text = raw
            .into_string()
            .map_err(|_| "CLI arguments must be valid UTF-8".to_owned())?;
        args.push(text);
    }
    Ok(args)
}

fn print_help() {
    println!("Usage: pn-gui [OPTIONS]");
    println!("Options:");
    println!("  --help, -h             Show this help text and exit.");
    println!("  --version              Print version information and exit.");
    println!("  --headless-smoke       Run headless smoke check and write a receipt.");
    println!("  --gallery              Open the multi-widget theme gallery.");
    println!("  --theme <preset>       Initial gallery preset (dark, light, cvd-dark, cvd-light).");
    println!("  --auto-close-ms <ms>   Close live window after 0..=600000 ms.");
    println!("  --receipt <path>       Write first-hour receipt JSON to <path>.");
}

fn parse_args_from(args: &[String]) -> Result<CliArgs, String> {
    if args.len() > MAX_CLI_ARGS {
        return Err(format!("too many CLI arguments (max {MAX_CLI_ARGS})"));
    }
    if args.iter().any(|arg| arg.len() > MAX_CLI_ARG_BYTES) {
        return Err(format!(
            "CLI argument exceeds maximum length of {MAX_CLI_ARG_BYTES} bytes"
        ));
    }
    let mut headless_smoke = false;
    let mut gallery = false;
    let mut theme = None;
    let mut show_version = false;
    let mut show_help = false;
    let mut auto_close_ms = None;
    let mut receipt_path = None;
    let mut i = 0usize;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--headless-smoke" => {
                if headless_smoke {
                    return Err("duplicate flag: --headless-smoke".to_owned());
                }
                headless_smoke = true;
            }
            "--gallery" => {
                if gallery {
                    return Err("duplicate flag: --gallery".to_owned());
                }
                gallery = true;
            }
            "--theme" => {
                if theme.is_some() {
                    return Err("duplicate flag: --theme".to_owned());
                }
                i += 1;
                let Some(raw) = args.get(i) else {
                    return Err("missing value after --theme".to_owned());
                };
                let Some(preset) = GalleryPreset::parse_slug(raw) else {
                    return Err(format!(
                        "invalid --theme value '{}' (expected dark, light, cvd-dark, cvd-light)",
                        sanitize_cli_token(raw)
                    ));
                };
                theme = Some(preset);
            }
            "--version" => {
                if show_version {
                    return Err("duplicate flag: --version".to_owned());
                }
                if args.len() > 1 {
                    return Err("unexpected arguments alongside --version".to_owned());
                }
                show_version = true;
            }
            "--help" | "-h" => {
                if show_help {
                    return Err(format!("duplicate flag: {arg}"));
                }
                if args.len() > 1 {
                    return Err(format!("unexpected arguments alongside {arg}"));
                }
                show_help = true;
            }
            "--auto-close-ms" => {
                if auto_close_ms.is_some() {
                    return Err("duplicate flag: --auto-close-ms".to_owned());
                }
                i += 1;
                let Some(raw) = args.get(i) else {
                    return Err("missing value after --auto-close-ms".to_owned());
                };
                if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(format!(
                        "invalid --auto-close-ms value '{}'",
                        sanitize_cli_token(raw)
                    ));
                }
                let ms = raw.parse::<u64>().map_err(|_| {
                    format!(
                        "invalid --auto-close-ms value '{}'",
                        sanitize_cli_token(raw)
                    )
                })?;
                if ms > MAX_AUTO_CLOSE_MS {
                    return Err("invalid --auto-close-ms value (expected 0..=600000)".to_owned());
                }
                auto_close_ms = Some(ms);
            }
            "--receipt" => {
                if receipt_path.is_some() {
                    return Err("duplicate flag: --receipt".to_owned());
                }
                i += 1;
                let Some(raw) = args.get(i) else {
                    return Err("missing value after --receipt".to_owned());
                };
                receipt_path = Some(validate_receipt_arg(raw)?);
            }
            other => return Err(format!("unknown flag: {}", sanitize_cli_token(other))),
        }
        i += 1;
    }
    if theme.is_some() && !gallery {
        return Err("--theme requires --gallery".to_owned());
    }
    Ok(CliArgs {
        headless_smoke,
        gallery,
        theme,
        show_version,
        show_help,
        auto_close_ms,
        receipt_path: receipt_path.unwrap_or_else(|| PathBuf::from("./pn-first-hour.json")),
    })
}

fn parse_args() -> Result<CliArgs, String> {
    let args = collect_cli_args(std::env::args_os().skip(1))?;
    parse_args_from(&args)
}

fn build_hello_frame(
    width: u32,
    height: u32,
    bar: &ButtonBar,
) -> Result<(SrxDisplayList, HitMap), String> {
    let bar_rect = Rect::new(24, 24, width.saturating_sub(48).max(1), 44);
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 0);
    let mut ctx = PaintContext::new(
        &mut list,
        &mut glyph_buf,
        &mut shaped_runs,
        &mut hit_map,
        None,
        &render,
    );
    ctx.push_chrome_op(DisplayOp::FillRect {
        rect: Rect::new(0, 0, width, height),
        color_argb: PRANGRI_DARK.bg_canvas,
        radius_px: 0,
        border_width_px: 0,
        border_argb: 0,
    })
    .map_err(|e| format!("display list push failed: {e}"))?;
    bar.paint(&mut ctx, bar_rect)
        .map_err(|e| format!("button bar paint failed: {e}"))?;
    ctx.finalize()
        .map_err(|e| format!("display list finalize failed: {e}"))?;
    hit_map.clear();
    let _ = hit_map.push(bar.widget_id(), RenderBand::Chrome, bar_rect);
    Ok((list, hit_map))
}

fn run_headless_smoke(receipt_path: &Path) -> Result<(), String> {
    let (w, h) = (640u32, 360u32);
    let mut host =
        DesktopHost::new(w, h, PRANGRI_DARK.bg_canvas, "pn-gui").map_err(|e| e.to_string())?;
    let mut bar = ButtonBar::new(
        WidgetId(1),
        "Hello",
        vec![ActionItem::new(1, "Hello")],
        ActionListOrientation::Horizontal,
    );
    let (list, hit_map) = build_hello_frame(w, h, &bar)?;
    let mut target = vec![0u32; (w as usize) * (h as usize)];
    let damage = [Rect::new(0, 0, w, h)];
    let _ = host
        .submit_and_blit(&list, &damage, &mut target)
        .map_err(|e| e.to_string())?;
    let digest = host.frame_fnv1a64();

    let overlays = OverlayDispatcher::new();
    let dispatch =
        host.route_pointer_click(48, 40, PointerButton::Primary, 10, &hit_map, &overlays);
    if let Some(focus_ev) = dispatch.focus_event {
        let _ = bar.handle_event(&focus_ev);
    }
    if !matches!(
        bar.handle_event(&dispatch.pointer_down),
        WidgetAction::Activated { .. }
    ) {
        return Err("pn-gui headless smoke ButtonBar did not activate on PointerDown".to_owned());
    }
    let receipt = FirstHourReceipt::headless_smoke(
        env!("CARGO_PKG_VERSION"),
        FirstHourArtifact::PnGui,
        Some(digest),
    );
    receipt
        .write_to_path(receipt_path)
        .map_err(|e| e.to_string())?;
    println!(
        "pn-gui headless smoke passed (digest=0x{digest:016x}, receipt={}, status=fail).",
        sanitize_cli_output(&receipt_path.display().to_string())
    );
    Ok(())
}

fn run_live(auto_close_ms: Option<u64>, receipt_path: &Path) -> Result<(), String> {
    let mut live = match LiveWindow::open("Prangri Hello", 640, 360) {
        Ok(win) => win,
        Err(err) => {
            let receipt = FirstHourReceipt::fail(
                env!("CARGO_PKG_VERSION"),
                FirstHourArtifact::PnGui,
                FirstHourInput::None,
                None,
                FirstHourErrorClass::MissingDisplay,
                "PN-GUI-DISPLAY",
            );
            let _ = receipt.write_to_path(receipt_path);
            return Err(format!("failed opening live window: {err}"));
        }
    };
    let mut bar = ButtonBar::new(
        WidgetId(1),
        "Hello",
        vec![ActionItem::new(1, "Hello")],
        ActionListOrientation::Horizontal,
    );
    let (w, h) = live.dimensions();
    let (list, hit_map) = build_hello_frame(w, h, &bar)?;
    let first_digest = live
        .present(
            &list,
            &[Rect::new(0, 0, w, h)],
            hit_map,
            OverlayDispatcher::new(),
        )
        .map_err(|e| e.to_string())?;
    let mut last_input = FirstHourInput::None;
    let start = Instant::now();
    while !live.close_requested() {
        if let Some(limit_ms) = auto_close_ms
            && u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX) >= limit_ms
        {
            break;
        }
        let mut needs_redraw = false;
        while let Some(ev) = live.poll() {
            match ev {
                WidgetEvent::PointerDown { .. } => last_input = FirstHourInput::Pointer,
                WidgetEvent::Key { .. } => last_input = FirstHourInput::Ascii,
                _ => {}
            }
            if matches!(
                bar.handle_event(&ev),
                WidgetAction::Redraw | WidgetAction::Activated { .. }
            ) {
                needs_redraw = true;
            }
        }
        if needs_redraw {
            let (cw, ch) = live.dimensions();
            let (next_list, next_hits) = build_hello_frame(cw, ch, &bar)?;
            let _ = live.present(
                &next_list,
                &[Rect::new(0, 0, cw, ch)],
                next_hits,
                OverlayDispatcher::new(),
            );
        }
        thread::sleep(Duration::from_millis(8));
    }
    let receipt = FirstHourReceipt::live_ok(
        env!("CARGO_PKG_VERSION"),
        FirstHourArtifact::PnGui,
        last_input,
        first_digest,
    );
    receipt
        .write_to_path(receipt_path)
        .map_err(|e| e.to_string())?;
    println!(
        "pn-gui live window exited cleanly (digest=0x{first_digest:016x}, receipt={}, status=ok).",
        sanitize_cli_output(&receipt_path.display().to_string())
    );
    Ok(())
}

fn run_gallery_headless_smoke(preset: GalleryPreset, receipt_path: &Path) -> Result<(), String> {
    let (digest, digests) = ThemeGallery::smoke_all_presets(preset)?;
    let receipt = FirstHourReceipt::headless_smoke(
        env!("CARGO_PKG_VERSION"),
        FirstHourArtifact::PnGui,
        Some(digest),
    );
    receipt
        .write_to_path(receipt_path)
        .map_err(|e| e.to_string())?;
    println!(
        "pn-gui gallery headless smoke passed (theme={}, presets={}, digest=0x{digest:016x}, receipt={}, status=fail).",
        preset.slug(),
        digests.len(),
        sanitize_cli_output(&receipt_path.display().to_string())
    );
    Ok(())
}

fn run_gallery_live(
    preset: GalleryPreset,
    auto_close_ms: Option<u64>,
    receipt_path: &Path,
) -> Result<(), String> {
    let mut live = match LiveWindow::open(
        "Prangri Theme Gallery",
        GALLERY_DEFAULT_WIDTH,
        GALLERY_DEFAULT_HEIGHT,
    ) {
        Ok(win) => win,
        Err(err) => {
            let receipt = FirstHourReceipt::fail(
                env!("CARGO_PKG_VERSION"),
                FirstHourArtifact::PnGui,
                FirstHourInput::None,
                None,
                FirstHourErrorClass::MissingDisplay,
                "PN-GUI-DISPLAY",
            );
            let _ = receipt.write_to_path(receipt_path);
            return Err(format!("failed opening live window: {err}"));
        }
    };
    let mut gallery = ThemeGallery::new(preset);
    let (w, h) = live.dimensions();
    let frame = gallery.paint_for_window(w, h)?;
    let first_digest = live
        .present(
            &frame.list,
            &[Rect::new(0, 0, w, h)],
            frame.hit_map,
            frame.overlays,
        )
        .map_err(|e| e.to_string())?;
    let mut last_input = FirstHourInput::None;
    let start = Instant::now();
    while !live.close_requested() {
        if let Some(limit_ms) = auto_close_ms
            && u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX) >= limit_ms
        {
            break;
        }
        let mut needs_redraw = false;
        while let Some(ev) = live.poll() {
            match ev {
                WidgetEvent::PointerDown { .. } => last_input = FirstHourInput::Pointer,
                WidgetEvent::Key { .. } => last_input = FirstHourInput::Ascii,
                _ => {}
            }
            if gallery.handle_event(&ev) {
                needs_redraw = true;
            }
        }
        if needs_redraw {
            let (cw, ch) = live.dimensions();
            let next = gallery.paint_for_window(cw, ch)?;
            let _ = live.present(
                &next.list,
                &[Rect::new(0, 0, cw, ch)],
                next.hit_map,
                next.overlays,
            );
        }
        thread::sleep(Duration::from_millis(8));
    }
    let receipt = FirstHourReceipt::live_ok(
        env!("CARGO_PKG_VERSION"),
        FirstHourArtifact::PnGui,
        last_input,
        first_digest,
    );
    receipt
        .write_to_path(receipt_path)
        .map_err(|e| e.to_string())?;
    println!(
        "pn-gui gallery live window exited cleanly (theme={}, digest=0x{first_digest:016x}, receipt={}, status=ok).",
        gallery.preset().slug(),
        sanitize_cli_output(&receipt_path.display().to_string())
    );
    Ok(())
}

fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(err) => {
            eprintln!("ERROR: {}", sanitize_cli_output(&err));
            std::process::exit(1);
        }
    };
    if args.show_help {
        print_help();
        return;
    }
    if args.show_version {
        println!("pn-gui {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let result = match (args.gallery, args.headless_smoke) {
        (true, true) => run_gallery_headless_smoke(
            args.theme.unwrap_or(GalleryPreset::Dark),
            &args.receipt_path,
        ),
        (true, false) => run_gallery_live(
            args.theme.unwrap_or(GalleryPreset::Dark),
            args.auto_close_ms,
            &args.receipt_path,
        ),
        (false, true) => run_headless_smoke(&args.receipt_path),
        (false, false) => run_live(args.auto_close_ms, &args.receipt_path),
    };
    if let Err(err) = result {
        eprintln!("ERROR: {}", sanitize_cli_output(&err));
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_cli_args_enforces_count_bytes_and_utf8() {
        let too_many = (0..=MAX_CLI_ARGS).map(|i| OsString::from(format!("a{i}")));
        assert!(collect_cli_args(too_many).is_err());

        let oversized = vec![OsString::from("x".repeat(MAX_CLI_ARG_BYTES + 1))];
        assert!(collect_cli_args(oversized).is_err());

        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt as _;
            let invalid = vec![OsString::from_vec(vec![0xFF, 0xFE])];
            assert!(collect_cli_args(invalid).is_err());
        }
    }

    #[test]
    fn parse_args_from_rejects_duplicates_signed_ms_and_reserved_paths() {
        let to_vec = |xs: &[&str]| xs.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        for bad in [
            to_vec(&["--headless-smoke", "--headless-smoke"]),
            to_vec(&["--receipt", "a.json", "--receipt", "b.json"]),
            to_vec(&["--auto-close-ms", "1", "--auto-close-ms", "2"]),
            to_vec(&["--help", "--headless-smoke"]),
            to_vec(&["-h", "--version"]),
            to_vec(&["--version", "--extra"]),
            to_vec(&["--auto-close-ms", "+10"]),
            to_vec(&["--auto-close-ms", "-1"]),
            to_vec(&["--auto-close-ms", "600001"]),
            to_vec(&["--receipt", "   "]),
            to_vec(&["--receipt", "."]),
            to_vec(&["--receipt", ".."]),
            to_vec(&["--receipt", "CON"]),
            to_vec(&["--receipt", "dir/NUL.json"]),
            to_vec(&["--receipt", "COM1"]),
            to_vec(&["--receipt", "LPT9.txt"]),
            to_vec(&["--receipt", "CONIN$"]),
            to_vec(&["--receipt", "CONOUT$"]),
            to_vec(&["--receipt", "out.json."]),
            to_vec(&["--receipt", "out.json "]),
            to_vec(&["--receipt", "out.json:ads"]),
            to_vec(&["--gallery", "--gallery"]),
            to_vec(&["--gallery", "--theme", "dark", "--theme", "light"]),
            to_vec(&["--gallery", "--theme", "bogus"]),
            to_vec(&["--theme", "dark"]),
            to_vec(&["--help", "--gallery"]),
        ] {
            assert!(parse_args_from(&bad).is_err(), "expected reject: {bad:?}");
        }
        assert!(parse_args_from(&to_vec(&["--auto-close-ms", "0"])).is_ok());
        assert!(parse_args_from(&to_vec(&["--receipt", "dir/ok.json"])).is_ok());
        assert!(parse_args_from(&to_vec(&["--gallery", "--theme", "cvd-light"])).is_ok());
    }

    #[test]
    fn sanitize_cli_text_strips_ecma48_and_catches_split_secrets() {
        let dirty = "err \x1b]0;title\x07\u{009B}2J sk-\x1b[31msecret\u{200B}123456";
        let out = sanitize_cli_output(dirty);
        assert!(!out.contains('\x1b'));
        assert!(!out.contains('\u{009B}'));
        assert!(!out.contains("[31m"));
        assert!(!out.contains("secret123456"));
        assert!(out.contains("[REDACTED:secret]"), "out={out:?}");
        let tok = sanitize_cli_token("Bearer\x1b[31m tok_secret123");
        assert!(!tok.contains("tok_secret123"));
        assert!(tok.contains("[REDACTED:secret]"), "tok={tok:?}");
    }
}
