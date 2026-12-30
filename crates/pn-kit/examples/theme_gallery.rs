//! Interactive multi-widget theme gallery example built on `pn-kit` (`--features window`).

#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use pn_kit::internal::{
    GALLERY_DEFAULT_HEIGHT, GALLERY_DEFAULT_WIDTH, GalleryPreset, ThemeGallery,
};
use pn_kit::{KitError, PnWindow, WidgetEvent, WidgetKey};

const MAX_AUTO_CLOSE_MS: u64 = 600_000;
const MAX_CLI_TOKEN_BYTES: usize = 64;

struct CliArgs {
    headless_smoke: bool,
    show_help: bool,
    preset: GalleryPreset,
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
    println!("Usage: theme_gallery [OPTIONS]");
    println!("Options:");
    println!("  --help, -h             Show this help text and exit.");
    println!("  --headless-smoke       Verify all four presets headlessly and write a receipt.");
    println!("  --theme <preset>       Initial preset (dark, light, cvd-dark, cvd-light).");
    println!("  --auto-close-ms <ms>   Close live window after 0..=600000 ms.");
    println!("  --receipt <path>       Write first-hour receipt JSON to <path>.");
}

fn parse_args() -> Result<CliArgs, String> {
    let mut headless_smoke = false;
    let mut show_help = false;
    let mut preset = GalleryPreset::Dark;
    let mut auto_close_ms = None;
    let mut receipt_path = PathBuf::from("./pn-first-hour.json");
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--headless-smoke" => headless_smoke = true,
            "--help" | "-h" => show_help = true,
            "--theme" => {
                let raw = iter
                    .next()
                    .ok_or_else(|| "missing value after --theme".to_owned())?;
                preset = GalleryPreset::parse_slug(&raw).ok_or_else(|| {
                    format!(
                        "invalid --theme value '{}' (expected dark, light, cvd-dark, cvd-light)",
                        sanitize_flag_name(&raw)
                    )
                })?;
            }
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
        preset,
        auto_close_ms,
        receipt_path,
    })
}

fn register_hits(win: &mut PnWindow, gallery: &ThemeGallery) {
    let (w, h) = win.dimensions();
    win.clear_hit_rects();
    for (id, rect) in gallery.hit_rects(w, h) {
        let _ = win.register_hit_rect(id, rect);
    }
}

fn run_headless_smoke(preset: GalleryPreset, receipt_path: &std::path::Path) -> Result<(), String> {
    let (w, h) = (GALLERY_DEFAULT_WIDTH, GALLERY_DEFAULT_HEIGHT);
    let mut win = PnWindow::open("Prangri Theme Gallery", w, h).map_err(|e| e.to_string())?;
    let mut gallery = ThemeGallery::new(preset);
    let mut digests = BTreeSet::new();
    let mut active_digest = 0u64;

    for candidate in GalleryPreset::ALL {
        gallery.set_preset(candidate);
        let frame = gallery.paint_for_window(w, h)?;
        if !frame.list.is_safety_sealed() {
            return Err(format!("preset {} failed Band 2 seal", candidate.slug()));
        }
        register_hits(&mut win, &gallery);
        let digest = win.present(&frame.list).map_err(|e| e.to_string())?;
        if digest == 0 {
            return Err(format!("preset {} produced zero digest", candidate.slug()));
        }
        if candidate == preset {
            active_digest = digest;
        }
        digests.insert(digest);
    }
    if digests.len() != GalleryPreset::ALL.len() {
        return Err(format!(
            "expected {} distinct digests, got {}",
            GalleryPreset::ALL.len(),
            digests.len()
        ));
    }
    let _ = gallery.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Char('s'),
        modifiers: pn_kit::KeyModifiers::none(),
        now_ms: 10,
    });
    if !gallery.safety_minimized() {
        return Err("safety capsule did not minimize on 's'".to_owned());
    }
    win.write_receipt(receipt_path).map_err(|e| e.to_string())?;
    println!(
        "pn-kit theme_gallery headless smoke passed (theme={}, presets={}, digest=0x{active_digest:016x}, receipt={}, status=fail).",
        preset.slug(),
        digests.len(),
        receipt_path.display()
    );
    Ok(())
}

fn run_live(
    preset: GalleryPreset,
    auto_close_ms: Option<u64>,
    receipt_path: &std::path::Path,
) -> Result<(), String> {
    let mut win = PnWindow::open_live(
        "Prangri Theme Gallery",
        GALLERY_DEFAULT_WIDTH,
        GALLERY_DEFAULT_HEIGHT,
    )
    .map_err(|err| {
        if err == KitError::WindowFailed {
            format!("failed opening live window: {err}")
        } else {
            err.to_string()
        }
    })?;
    let mut gallery = ThemeGallery::new(preset);
    let (w, h) = win.dimensions();
    let frame = gallery.paint_for_window(w, h)?;
    register_hits(&mut win, &gallery);
    let first_digest = win.present(&frame.list).map_err(|e| e.to_string())?;

    let start = Instant::now();
    while !win.close_requested() {
        if let Some(limit_ms) = auto_close_ms
            && u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX) >= limit_ms
        {
            break;
        }
        let mut needs_redraw = false;
        while let Some(ev) = win.poll() {
            if gallery.handle_event(&ev) {
                needs_redraw = true;
            }
        }
        if needs_redraw {
            let (cw, ch) = win.dimensions();
            let next = gallery.paint_for_window(cw, ch)?;
            register_hits(&mut win, &gallery);
            let _ = win.present(&next.list);
        }
        thread::sleep(Duration::from_millis(8));
    }
    win.write_receipt(receipt_path).map_err(|e| e.to_string())?;
    println!(
        "pn-kit theme_gallery live window exited cleanly (theme={}, digest=0x{first_digest:016x}, receipt={}, status=ok).",
        gallery.preset().slug(),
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
        run_headless_smoke(args.preset, &args.receipt_path)
    } else {
        run_live(args.preset, args.auto_close_ms, &args.receipt_path)
    };
    if let Err(err) = result {
        eprintln!("ERROR: {err}");
        std::process::exit(1);
    }
}
