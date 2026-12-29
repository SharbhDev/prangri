//! Packaged `pn-gui` desktop preview binary (`ADR-0016`, `t-pn14-hello-world-receipt`).

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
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
    DesktopHost, FirstHourArtifact, FirstHourErrorClass, FirstHourInput, FirstHourReceipt, HitMap,
    LiveWindow,
};
use pn_sbc::SbcThemeId;
use pn_widgets::{
    ActionItem, ActionListOrientation, ButtonBar, PaintContext, RenderContext, SurfaceProfile,
    WidgetAction,
};

const MAX_AUTO_CLOSE_MS: u64 = 600_000;
const MAX_CLI_TOKEN_BYTES: usize = 96;
const MAX_CLI_OUTPUT_BYTES: usize = 256;

struct CliArgs {
    headless_smoke: bool,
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

fn sanitize_cli_output(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(truncate_utf8(raw, MAX_CLI_OUTPUT_BYTES));
    strip_unsafe_ui_chars(&scrubbed)
}

fn sanitize_cli_token(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(truncate_utf8(raw, MAX_CLI_TOKEN_BYTES));
    strip_unsafe_ui_chars(&scrubbed)
}

fn validate_receipt_arg(raw: &str) -> Result<PathBuf, String> {
    if raw.is_empty() || raw.starts_with('-') || raw.chars().any(is_unsafe_ui_char) {
        return Err("invalid --receipt path".to_owned());
    }
    Ok(PathBuf::from(raw))
}

fn print_help() {
    println!("Usage: pn-gui [OPTIONS]");
    println!("Options:");
    println!("  --help, -h             Show this help text and exit.");
    println!("  --version              Print version information and exit.");
    println!("  --headless-smoke       Run headless smoke check and write a receipt.");
    println!("  --auto-close-ms <ms>   Close live window after 0..=600000 ms.");
    println!("  --receipt <path>       Write first-hour receipt JSON to <path>.");
}

fn parse_args() -> Result<CliArgs, String> {
    let mut headless_smoke = false;
    let mut show_version = false;
    let mut show_help = false;
    let mut auto_close_ms = None;
    let mut receipt_path = PathBuf::from("./pn-first-hour.json");
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--headless-smoke" => headless_smoke = true,
            "--version" => show_version = true,
            "--help" | "-h" => show_help = true,
            "--auto-close-ms" => {
                let raw = iter
                    .next()
                    .ok_or_else(|| "missing value after --auto-close-ms".to_owned())?;
                let ms = raw.parse::<u64>().map_err(|_| {
                    format!(
                        "invalid --auto-close-ms value '{}'",
                        sanitize_cli_token(&raw)
                    )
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
            other => return Err(format!("unknown flag: {}", sanitize_cli_token(other))),
        }
    }
    Ok(CliArgs {
        headless_smoke,
        show_version,
        show_help,
        auto_close_ms,
        receipt_path,
    })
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
    let result = if args.headless_smoke {
        run_headless_smoke(&args.receipt_path)
    } else {
        run_live(args.auto_close_ms, &args.receipt_path)
    };
    if let Err(err) = result {
        eprintln!("ERROR: {}", sanitize_cli_output(&err));
        std::process::exit(1);
    }
}
