//! Interactive multi-widget theme gallery example built on `pn-kit` (`--features window`).

#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use pn_core::{is_unsafe_ui_char, sanitize_bounded_ui_text};
use pn_kit::internal::{
    GALLERY_DEFAULT_HEIGHT, GALLERY_DEFAULT_WIDTH, GalleryPreset, ThemeGallery,
};
use pn_kit::{KitError, PnWindow, WidgetEvent, WidgetKey};

const MAX_AUTO_CLOSE_MS: u64 = 600_000;
const MAX_CLI_ARGS: usize = 32;
const MAX_CLI_ARG_BYTES: usize = 4_096;
const MAX_CLI_TOKEN_BYTES: usize = 96;
const MAX_CLI_OUTPUT_BYTES: usize = 256;

struct CliArgs {
    headless_smoke: bool,
    show_help: bool,
    preset: GalleryPreset,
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
    println!("Usage: theme_gallery [OPTIONS]");
    println!("Options:");
    println!("  --help, -h             Show this help text and exit.");
    println!("  --headless-smoke       Verify all four presets headlessly and write a receipt.");
    println!("  --theme <preset>       Initial preset (dark, light, cvd-dark, cvd-light).");
    println!("  --auto-close-ms <ms>   Close live window after 0..=600000 ms.");
    println!("  --receipt <path>       Write first-hour receipt JSON to <path>.");
}

fn parse_args_from(args: &[String]) -> Result<CliArgs, String> {
    let mut headless_smoke = false;
    let mut show_help = false;
    let mut preset_opt = None;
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
            flag @ ("--help" | "-h") => {
                if args.len() > 1 {
                    return Err(format!("unexpected extra arguments with {flag}"));
                }
                show_help = true;
            }
            "--theme" => {
                if preset_opt.is_some() {
                    return Err("duplicate flag --theme".to_owned());
                }
                i += 1;
                let raw = args
                    .get(i)
                    .ok_or_else(|| "missing value after --theme".to_owned())?;
                preset_opt = Some(GalleryPreset::parse_slug(raw).ok_or_else(|| {
                    format!(
                        "invalid --theme value '{}' (expected dark, light, cvd-dark, cvd-light)",
                        sanitize_cli_token(raw)
                    )
                })?);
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
        show_help,
        preset: preset_opt.unwrap_or(GalleryPreset::Dark),
        auto_close_ms,
        receipt_path: receipt_opt.unwrap_or_else(|| PathBuf::from("./pn-first-hour.json")),
    })
}

fn parse_args() -> Result<CliArgs, String> {
    let args = collect_bounded_args(std::env::args_os().skip(1))?;
    parse_args_from(&args)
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
            eprintln!("ERROR: {}", sanitize_cli_output(&err));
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
        assert!(parse_args_from(&mk(&["--theme", "dark", "--receipt", "/tmp/r.json"])).is_ok());
        for bad in [
            &["--help", "--theme", "dark"][..],
            &["--headless-smoke", "--headless-smoke"][..],
            &["--theme", "dark", "--theme", "light"][..],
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
            for args in [vec![sample], vec!["--theme", sample]] {
                let err = parse_args_from(&mk(&args)).err().unwrap_or_default();
                let clean = sanitize_cli_output(&err);
                assert!(
                    !clean.contains(canary)
                        && !clean.contains('\x1b')
                        && !clean.contains("1m")
                        && !clean.contains("PRIVATE KEY")
                        && !clean.chars().any(is_unsafe_ui_char)
                        && clean.contains("[REDACTED:secret]"),
                    "bad sanitization for {args:?}: {clean:?}"
                );
            }
        }
    }
}
