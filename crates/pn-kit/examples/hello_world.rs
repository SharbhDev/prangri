//! Closed `0.x` desktop hello-world example (`ADR-0016`, `t-pn14-hello-world-receipt`).

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use pn_kit::{
    ActionItem, ButtonBar, KeyModifiers, KitError, PnWindow, PointerButton, TextField,
    WidgetAction, WidgetEvent, WidgetId,
};

const MAX_AUTO_CLOSE_MS: u64 = 600_000;
const MAX_CLI_TOKEN_BYTES: usize = 64;

struct CliArgs {
    headless_smoke: bool,
    show_help: bool,
    auto_close_ms: Option<u64>,
    receipt_path: PathBuf,
}

fn is_disallowed_receipt_char(ch: char) -> bool {
    ch.is_control()
        || matches!(
            ch,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{061C}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{FE00}'..='\u{FE0F}'
                | '\u{FEFF}'
                | '\u{E0000}'..='\u{E007F}'
        )
}

fn validate_receipt_arg(raw: &str) -> Result<PathBuf, String> {
    if raw.is_empty() || raw.starts_with('-') || raw.chars().any(is_disallowed_receipt_char) {
        return Err("invalid --receipt path".to_owned());
    }
    Ok(PathBuf::from(raw))
}

fn sanitize_flag_name(raw: &str) -> String {
    raw.chars()
        .take(MAX_CLI_TOKEN_BYTES)
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .collect()
}

fn print_help() {
    println!("Usage: hello_world [OPTIONS]");
    println!("Options:");
    println!("  --help, -h             Show this help text and exit.");
    println!("  --headless-smoke       Run headless smoke check and write a receipt.");
    println!("  --auto-close-ms <ms>   Close live window after 0..=600000 ms.");
    println!("  --receipt <path>       Write first-hour receipt JSON to <path>.");
}

fn parse_args() -> Result<CliArgs, String> {
    let mut headless_smoke = false;
    let mut show_help = false;
    let mut auto_close_ms = None;
    let mut receipt_path = PathBuf::from("./pn-first-hour.json");
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--headless-smoke" => headless_smoke = true,
            "--help" | "-h" => show_help = true,
            "--auto-close-ms" => {
                let raw = iter
                    .next()
                    .ok_or_else(|| "missing value after --auto-close-ms".to_owned())?;
                let ms = raw.parse::<u64>().map_err(|_| {
                    "invalid --auto-close-ms value (expected 0..=600000)".to_owned()
                })?;
                if ms > MAX_AUTO_CLOSE_MS {
                    return Err("invalid --auto-close-ms value (expected 0..=600000)".to_owned());
                }
                auto_close_ms = Some(ms);
            }
            "--receipt" => {
                let raw = iter
                    .next()
                    .ok_or_else(|| "missing value after --receipt".to_owned())?;
                receipt_path = validate_receipt_arg(&raw)?;
            }
            other => return Err(format!("unknown flag: {}", sanitize_flag_name(other))),
        }
    }
    Ok(CliArgs {
        headless_smoke,
        show_help,
        auto_close_ms,
        receipt_path,
    })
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

fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(err) => {
            eprintln!("ERROR: {err}");
            std::process::exit(1);
        }
    };
    if args.show_help {
        print_help();
        return;
    }
    let result = if args.headless_smoke {
        run_headless_smoke(&args.receipt_path)
    } else {
        run_live(args.auto_close_ms, &args.receipt_path)
    };
    if let Err(err) = result {
        eprintln!("ERROR: {err}");
        std::process::exit(1);
    }
}
