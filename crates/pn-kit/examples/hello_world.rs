//! Closed `0.x` desktop hello-world example (`ADR-0016`, `t-pn14-hello-world-receipt`).

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use pn_core::{is_unsafe_ui_char, sanitize_bounded_ui_text};
use pn_kit::{
    ActionItem, ButtonBar, KeyModifiers, KitError, PnWindow, PointerButton, TextField,
    WidgetAction, WidgetEvent, WidgetId,
};

const MAX_AUTO_CLOSE_MS: u64 = 600_000;
const MAX_CLI_ARGS: usize = 32;
const MAX_CLI_ARG_BYTES: usize = 4_096;
const MAX_CLI_TOKEN_BYTES: usize = 96;
const MAX_CLI_OUTPUT_BYTES: usize = 256;

struct CliArgs {
    headless_smoke: bool,
    scripted_input: bool,
    show_help: bool,
    auto_close_ms: Option<u64>,
    receipt_path: PathBuf,
}

fn sanitize_cli_token(raw: &str) -> String {
    sanitize_bounded_ui_text(raw, MAX_CLI_TOKEN_BYTES)
}

fn sanitize_cli_output(raw: &str) -> String {
    sanitize_bounded_ui_text(raw, MAX_CLI_OUTPUT_BYTES)
}

fn parse_strict_u64(raw: &str) -> Option<u64> {
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    raw.parse::<u64>().ok()
}

fn is_windows_reserved_device_name(seg: &str) -> bool {
    let stem = seg.split('.').next().unwrap_or(seg).trim_end_matches(' ');
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "CONIN$"
            | "CONOUT$"
            | "COM0"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT0"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn validate_receipt_arg(raw: &str) -> Result<PathBuf, String> {
    if raw.trim().is_empty()
        || raw != raw.trim()
        || raw.starts_with('-')
        || raw.len() > MAX_CLI_ARG_BYTES
        || raw.chars().any(|c| c.is_control() || is_unsafe_ui_char(c))
    {
        return Err("invalid --receipt path".to_owned());
    }
    for comp in Path::new(raw).components() {
        if let Component::Normal(os) = comp
            && let Some(seg) = os.to_str()
            && (seg.contains(':')
                || seg.ends_with('.')
                || seg.ends_with(' ')
                || seg.starts_with(' ')
                || seg
                    .chars()
                    .any(|c| matches!(c, '<' | '>' | '|' | '?' | '*' | '"'))
                || is_windows_reserved_device_name(seg))
        {
            return Err("invalid --receipt path".to_owned());
        }
    }
    Ok(PathBuf::from(raw))
}

fn collect_bounded_args<I>(iter: I) -> Result<Vec<String>, String>
where
    I: IntoIterator<Item = OsString>,
{
    let mut args = Vec::new();
    for raw in iter {
        if args.len() >= MAX_CLI_ARGS {
            return Err(format!("too many CLI arguments (max {MAX_CLI_ARGS})"));
        }
        if raw.as_encoded_bytes().len() > MAX_CLI_ARG_BYTES {
            return Err(format!("CLI argument exceeds {MAX_CLI_ARG_BYTES} byte cap"));
        }
        let arg = raw
            .into_string()
            .map_err(|_| "CLI argument is not valid UTF-8".to_owned())?;
        args.push(arg);
    }
    Ok(args)
}

fn print_help() {
    println!("Usage: hello_world [OPTIONS]");
    println!("Options:");
    println!("  --help, -h             Show this help text and exit.");
    println!("  --headless-smoke       Run headless smoke check and write a receipt.");
    println!(
        "  --scripted-input       Post real OS click and ASCII keys (scripted-input feature)."
    );
    println!("  --auto-close-ms <ms>   Close live window after 0..=600000 ms.");
    println!("  --receipt <path>       Write first-hour receipt JSON to <path>.");
}

fn parse_args_from(args: &[String]) -> Result<CliArgs, String> {
    let mut headless_smoke = false;
    let mut scripted_input = false;
    let mut show_help = false;
    let mut auto_close_ms = None;
    let mut receipt_opt = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--headless-smoke" => {
                if headless_smoke {
                    return Err("duplicate flag --headless-smoke".to_owned());
                }
                headless_smoke = true;
            }
            "--scripted-input" => {
                if scripted_input {
                    return Err("duplicate flag --scripted-input".to_owned());
                }
                scripted_input = true;
            }
            flag @ ("--help" | "-h") => {
                if args.len() > 1 {
                    return Err(format!("unexpected extra arguments with {flag}"));
                }
                show_help = true;
            }
            "--auto-close-ms" => {
                if auto_close_ms.is_some() {
                    return Err("duplicate flag --auto-close-ms".to_owned());
                }
                i += 1;
                let raw = args
                    .get(i)
                    .ok_or_else(|| "missing value after --auto-close-ms".to_owned())?;
                let ms = parse_strict_u64(raw)
                    .filter(|v| *v <= MAX_AUTO_CLOSE_MS)
                    .ok_or_else(|| {
                        "invalid --auto-close-ms value (expected 0..=600000)".to_owned()
                    })?;
                auto_close_ms = Some(ms);
            }
            "--receipt" => {
                if receipt_opt.is_some() {
                    return Err("duplicate flag --receipt".to_owned());
                }
                i += 1;
                let raw = args
                    .get(i)
                    .ok_or_else(|| "missing value after --receipt".to_owned())?;
                receipt_opt = Some(validate_receipt_arg(raw)?);
            }
            other => return Err(format!("unknown flag: {}", sanitize_cli_token(other))),
        }
        i += 1;
    }
    Ok(CliArgs {
        headless_smoke,
        scripted_input,
        show_help,
        auto_close_ms,
        receipt_path: receipt_opt.unwrap_or_else(|| PathBuf::from("./pn-first-hour.json")),
    })
}

fn parse_args() -> Result<CliArgs, String> {
    let args = collect_bounded_args(std::env::args_os().skip(1))?;
    parse_args_from(&args)
}

fn run_headless_smoke(receipt_path: &std::path::Path) -> Result<(), String> {
    let mut win = PnWindow::open("Prangri Hello", 640, 360).map_err(|e| e.to_string())?;
    let mut bar = ButtonBar::new(WidgetId(1), "Hello", vec![ActionItem::new(1, "Hello")]);
    let mut field = TextField::new(WidgetId(2), "Note", "Type ASCII...", 64);

    let digest = win
        .present_hello(&bar, Some(&field))
        .map_err(|e| e.to_string())?;
    win.route_pointer_click(48, 40, PointerButton::Primary, 10);
    let mut activated = false;
    while let Some(ev) = win.poll() {
        if matches!(bar.handle_event(&ev), WidgetAction::Activated { .. }) {
            activated = true;
        }
    }
    if !activated {
        return Err("headless smoke ButtonBar did not activate on PointerDown".to_owned());
    }
    let _ = field.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(2)),
    });
    if !win.push_ascii_key('H', KeyModifiers::none(), 20)
        || !win.push_ascii_key('i', KeyModifiers::none(), 21)
    {
        return Err("headless smoke failed pushing ASCII keys".to_owned());
    }
    while let Some(ev) = win.poll() {
        let _ = field.handle_event(&ev);
    }
    if field.text() != "Hi" {
        return Err(format!("unexpected TextField content: {:?}", field.text()));
    }
    win.write_receipt(receipt_path).map_err(|e| e.to_string())?;
    println!(
        "hello_world headless smoke passed (digest=0x{digest:016x}, receipt={}, status=fail).",
        receipt_path.display()
    );
    Ok(())
}

fn run_live(auto_close_ms: Option<u64>, receipt_path: &std::path::Path) -> Result<(), String> {
    let mut win = match PnWindow::open_live("Prangri Hello", 640, 360) {
        Ok(w) => w,
        Err(err) => {
            if let Ok(fallback) = PnWindow::open("Prangri Hello", 640, 360) {
                let _ = fallback.write_receipt(receipt_path);
            }
            return Err(format!("failed opening live window: {err}"));
        }
    };
    let mut bar = ButtonBar::new(WidgetId(1), "Hello", vec![ActionItem::new(1, "Hello")]);
    let mut field = TextField::new(WidgetId(2), "Note", "Type ASCII...", 64);

    let first_digest = win
        .present_hello(&bar, Some(&field))
        .map_err(|e| e.to_string())?;
    let start = Instant::now();
    while !win.close_requested() {
        if let Some(limit_ms) = auto_close_ms
            && u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX) >= limit_ms
        {
            break;
        }
        let mut needs_redraw = false;
        while let Some(ev) = win.poll() {
            let bar_act = bar.handle_event(&ev);
            let field_act = field.handle_event(&ev);
            if matches!(
                bar_act,
                WidgetAction::Redraw | WidgetAction::Activated { .. }
            ) || matches!(
                field_act,
                WidgetAction::Redraw | WidgetAction::Activated { .. }
            ) {
                needs_redraw = true;
            }
        }
        if needs_redraw && let Err(KitError::WindowFailed) = win.present_hello(&bar, Some(&field)) {
            break;
        }
        thread::sleep(Duration::from_millis(8));
    }
    win.write_receipt(receipt_path).map_err(|e| e.to_string())?;
    println!(
        "hello_world live window exited cleanly (digest=0x{first_digest:016x}, receipt={}, status=ok).",
        receipt_path.display()
    );
    Ok(())
}

/// Widget state observed while the scripted OS input runs.
#[cfg(feature = "scripted-input")]
#[derive(Default)]
struct ScriptState {
    bar_focused_by_click: bool,
    field_focused_by_click: bool,
    bar_activated: bool,
}

#[cfg(feature = "scripted-input")]
fn rect_center(rect: pn_kit::Rect) -> (i32, i32) {
    let half_w = i32::try_from(rect.width / 2).unwrap_or(0);
    let half_h = i32::try_from(rect.height / 2).unwrap_or(0);
    (rect.x.saturating_add(half_w), rect.y.saturating_add(half_h))
}

/// Pumps OS events into the widgets until `done` holds or `timeout` passes.
#[cfg(feature = "scripted-input")]
fn pump_until(
    win: &mut PnWindow,
    bar: &mut ButtonBar,
    field: &mut TextField,
    state: &mut ScriptState,
    timeout: Duration,
    done: impl Fn(&ScriptState, &TextField) -> bool,
) -> Result<bool, String> {
    let start = Instant::now();
    loop {
        let mut needs_redraw = false;
        while let Some(ev) = win.poll() {
            match ev {
                WidgetEvent::FocusChanged {
                    focused: Some(WidgetId(1)),
                } => state.bar_focused_by_click = true,
                WidgetEvent::FocusChanged {
                    focused: Some(WidgetId(2)),
                } => state.field_focused_by_click = true,
                _ => {}
            }
            let bar_act = bar.handle_event(&ev);
            if matches!(bar_act, WidgetAction::Activated { .. }) {
                state.bar_activated = true;
            }
            let field_act = field.handle_event(&ev);
            needs_redraw |=
                !matches!(bar_act, WidgetAction::None) || !matches!(field_act, WidgetAction::None);
        }
        if needs_redraw {
            win.present_hello(bar, Some(field))
                .map_err(|e| e.to_string())?;
        }
        if done(state, field) {
            return Ok(true);
        }
        if win.close_requested() || start.elapsed() >= timeout {
            return Ok(false);
        }
        thread::sleep(Duration::from_millis(8));
    }
}

#[cfg(feature = "scripted-input")]
fn fail_scripted(win: &mut PnWindow, receipt_path: &std::path::Path, code: &str) -> String {
    win.record_input_failure(code);
    let _ = win.write_receipt(receipt_path);
    format!("scripted input failed ({code})")
}

/// Posts real OS pointer and ASCII input into the live window and asserts widget state (`#301`).
#[cfg(feature = "scripted-input")]
fn run_scripted(receipt_path: &std::path::Path) -> Result<(), String> {
    use pn_kit::window::{FirstHourInputEvent, FirstHourInputSource, OsInputInjector};

    let mut win = match PnWindow::open_live("Prangri Hello", 640, 360) {
        Ok(w) => w,
        Err(err) => {
            if let Ok(fallback) = PnWindow::open("Prangri Hello", 640, 360) {
                let _ = fallback.write_receipt(receipt_path);
            }
            return Err(format!("failed opening live window: {err}"));
        }
    };
    let mut bar = ButtonBar::new(WidgetId(1), "Hello", vec![ActionItem::new(1, "Hello")]);
    let mut field = TextField::new(WidgetId(2), "Note", "Type ASCII...", 64);
    let mut state = ScriptState::default();
    let first_digest = win
        .present_hello(&bar, Some(&field))
        .map_err(|e| e.to_string())?;
    let _ = pump_until(
        &mut win,
        &mut bar,
        &mut field,
        &mut state,
        Duration::from_millis(800),
        |_, _| false,
    )?;
    let mut injector = match OsInputInjector::new() {
        Ok(inj) => inj,
        Err(err) => {
            eprintln!("scripted input backend error: {err}");
            return Err(fail_scripted(&mut win, receipt_path, "PN-FH-INPUT-BACKEND"));
        }
    };
    let (bar_rect, field_rect) = win.hello_layout();

    let (bx, by) = rect_center(bar_rect);
    let mut clicked = false;
    for _ in 0..3u32 {
        win.inject_os_click(&mut injector, bx, by)
            .map_err(|e| e.to_string())?;
        if pump_until(
            &mut win,
            &mut bar,
            &mut field,
            &mut state,
            Duration::from_secs(2),
            |s, _| s.bar_focused_by_click && s.bar_activated,
        )? {
            clicked = true;
            break;
        }
    }
    if !clicked {
        return Err(fail_scripted(
            &mut win,
            receipt_path,
            "PN-FH-POINTER-TIMEOUT",
        ));
    }

    let (fx, fy) = rect_center(field_rect);
    let mut focused = false;
    for _ in 0..3u32 {
        win.inject_os_click(&mut injector, fx, fy)
            .map_err(|e| e.to_string())?;
        if pump_until(
            &mut win,
            &mut bar,
            &mut field,
            &mut state,
            Duration::from_secs(2),
            |s, f| s.field_focused_by_click && f.is_focused(),
        )? {
            focused = true;
            break;
        }
    }
    if !focused {
        return Err(fail_scripted(&mut win, receipt_path, "PN-FH-FOCUS-TIMEOUT"));
    }

    win.inject_os_ascii(&mut injector, "hi")
        .map_err(|e| e.to_string())?;
    if !pump_until(
        &mut win,
        &mut bar,
        &mut field,
        &mut state,
        Duration::from_secs(4),
        |_, f| f.text() == "hi",
    )? {
        eprintln!("scripted input TextField content: {:?}", field.text());
        return Err(fail_scripted(&mut win, receipt_path, "PN-FH-ASCII-TIMEOUT"));
    }

    let final_digest = win
        .present_hello(&bar, Some(&field))
        .map_err(|e| e.to_string())?;
    if final_digest == 0 || final_digest == first_digest {
        return Err(fail_scripted(
            &mut win,
            receipt_path,
            "PN-FH-FRAME-UNCHANGED",
        ));
    }
    let events = win.input_events();
    let os_pointer = events.iter().any(|ev| {
        matches!(
            ev,
            FirstHourInputEvent::Pointer {
                source: FirstHourInputSource::Os,
                ..
            }
        )
    });
    let os_keys = events
        .iter()
        .filter(|ev| {
            matches!(
                ev,
                FirstHourInputEvent::Key {
                    source: FirstHourInputSource::Os,
                    ..
                }
            )
        })
        .count();
    if !os_pointer || os_keys < 2 {
        return Err(fail_scripted(&mut win, receipt_path, "PN-FH-INPUT-NOT-OS"));
    }
    win.write_receipt(receipt_path).map_err(|e| e.to_string())?;
    println!(
        "hello_world scripted OS input passed (first=0x{first_digest:016x}, final=0x{final_digest:016x}, text={:?}, receipt={}, status=ok).",
        field.text(),
        receipt_path.display()
    );
    Ok(())
}

#[cfg(not(feature = "scripted-input"))]
fn run_scripted(_receipt_path: &std::path::Path) -> Result<(), String> {
    Err("--scripted-input requires --features scripted-input".to_owned())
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
    if args.headless_smoke && args.scripted_input {
        eprintln!("ERROR: --headless-smoke and --scripted-input are mutually exclusive");
        std::process::exit(1);
    }
    let result = if args.headless_smoke {
        run_headless_smoke(&args.receipt_path)
    } else if args.scripted_input {
        run_scripted(&args.receipt_path)
    } else {
        run_live(args.auto_close_ms, &args.receipt_path)
    };
    if let Err(err) = result {
        eprintln!("ERROR: {}", sanitize_cli_output(&err));
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn collect_bounded_args_enforces_count_length_and_utf8() {
        let ok = collect_bounded_args([OsString::from("--headless-smoke")]);
        assert_eq!(ok, Ok(vec!["--headless-smoke".to_owned()]));
        let yielded = std::cell::Cell::new(0usize);
        let too_many = (0..40)
            .inspect(|_| yielded.set(yielded.get() + 1))
            .map(|_| OsString::from("--help"));
        assert!(collect_bounded_args(too_many).is_err());
        assert_eq!(yielded.get(), MAX_CLI_ARGS + 1);
        assert!(collect_bounded_args([OsString::from("a".repeat(MAX_CLI_ARG_BYTES + 1))]).is_err());
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt as _;
            assert!(collect_bounded_args([OsString::from_vec(vec![0xFF, b'a'])]).is_err());
        }
    }

    #[test]
    fn parse_args_rejects_duplicates_help_tail_signed_ms_and_unsafe_receipts() {
        assert!(parse_args_from(&mk(&["--headless-smoke", "--receipt", "/tmp/r.json"])).is_ok());
        for bad in [
            &["--help", "--headless-smoke"][..],
            &["--headless-smoke", "--headless-smoke"][..],
            &["--scripted-input", "--scripted-input"][..],
            &["--auto-close-ms", "10", "--auto-close-ms", "20"][..],
            &["--auto-close-ms", "+100"][..],
            &["--auto-close-ms", "600001"][..],
            &["--receipt", "a.json", "--receipt", "b.json"][..],
            &["--receipt", "CONIN$"][..],
            &["--receipt", "NUL.json"][..],
            &["--receipt", "sub/ads:stream.json"][..],
            &["--receipt", "bad*.json"][..],
            &["--receipt", "a\u{202E}.json"][..],
        ] {
            assert!(parse_args_from(&mk(bad)).is_err(), "accepted {bad:?}");
        }
    }

    #[test]
    fn error_sanitization_blocks_ansi_and_k_inv_12_bypasses() {
        for (sample, canary) in [
            ("ghp_\x1b[31msecret_csi_canary", "secret_csi_canary"),
            ("sk\x1b[-ant-secret789", "secret789"),
            ("SRX-SECRET\x1b[:colon_canary", "colon_canary"),
            ("Bea\u{200B}rer tok_inv_canary", "tok_inv_canary"),
            ("\x1b]0;SRX-SECRET:osc_canary\x07", "osc_canary"),
            ("ghp_abc\x1b[31;1mdef_semi_canary", "def_semi_canary"),
            (
                "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_secret_body\n-----END PRIVATE KEY-----",
                "MIIE_secret_body",
            ),
        ] {
            let err = parse_args_from(&mk(&[sample])).err().unwrap_or_default();
            let clean = sanitize_cli_output(&err);
            assert!(
                !clean.contains(canary)
                    && !clean.contains('\x1b')
                    && !clean.contains("1m")
                    && !clean.contains("PRIVATE KEY")
                    && !clean.chars().any(is_unsafe_ui_char)
                    && clean.contains("[REDACTED:secret]"),
                "bad sanitization for {sample:?}: {clean:?}"
            );
        }
    }
}
