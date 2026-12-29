//! Closed `0.x` desktop hello-world example (`ADR-0016`, `t-pn14-hello-world-receipt`).

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use pn_kit::{
    ActionItem, ButtonBar, KeyModifiers, KitError, PnWindow, PointerButton, TextField,
    WidgetAction, WidgetEvent, WidgetId,
};

struct CliArgs {
    headless_smoke: bool,
    auto_close_ms: Option<u64>,
    receipt_path: PathBuf,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut headless_smoke = false;
    let mut auto_close_ms = None;
    let mut receipt_path = PathBuf::from("./pn-first-hour.json");
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--headless-smoke" => headless_smoke = true,
            "--auto-close-ms" => {
                let raw = iter
                    .next()
                    .ok_or_else(|| "missing value after --auto-close-ms".to_owned())?;
                let ms = raw
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --auto-close-ms value: {raw}"))?;
                auto_close_ms = Some(ms);
            }
            "--receipt" => {
                let raw = iter
                    .next()
                    .ok_or_else(|| "missing value after --receipt".to_owned())?;
                receipt_path = PathBuf::from(raw);
            }
            other => return Err(format!("unknown flag: {other}")),
        }
    }
    Ok(CliArgs {
        headless_smoke,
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
