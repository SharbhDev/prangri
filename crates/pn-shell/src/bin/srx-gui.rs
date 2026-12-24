//! Zero-dependency pure-Rust CLI for Prangri integrated workbench gates and previews.

#![forbid(unsafe_code)]

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_PPM_BYTES: u64 = 64 * 1024 * 1024;

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0100
    }
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0x1_0000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
    ))]
    {
        0x2_0000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0004
    }
    #[cfg(target_os = "linux")]
    {
        0x0800
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

fn reject_symlink_or_nonfile(path: &Path) -> Result<(), io::Error> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "path must be a regular non-symlink file",
                ));
            }
            Ok(())
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

fn read_regular_bytes_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, io::Error> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "path must be a regular non-symlink file",
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = opts.open(path)?;
    let fmeta = file.metadata()?;
    if !fmeta.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "path is not a regular file",
        ));
    }
    if fmeta.len() > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("file exceeds {max_bytes} byte limit"),
        ));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)?;
    if (buf.len() as u64) > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("file exceeds {max_bytes} byte limit"),
        ));
    }
    Ok(buf)
}

fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> Result<(), io::Error> {
    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
    reject_symlink_or_nonfile(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("ppm");
    let pid = std::process::id();
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{fname}.tmp.{pid}.{seq}"));

    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let mut file = opts.open(&tmp)?;
    if let Err(err) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    drop(file);

    if let Err(err) = reject_symlink_or_nonfile(path) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    Ok(())
}

use pn_core::{OverlayEntry, OverlayLayer, Rect};
use pn_diff::{
    PixelDiffConfig, decode_ppm, diff_surfaces, render_diff_heatmap, render_theme_swatch_sheet,
};
use pn_sbc::{PaneId, RiskTier, SbcThemeId, WorkspaceKind};
use pn_shell::{PrangriWorkbench, run_all_gates};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return ExitCode::SUCCESS;
    }

    match args[0].as_str() {
        "--help" | "-h" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "--version" | "-V" => {
            println!("srx-gui {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "gates" => cmd_gates(&args[1..]),
        "preview-ppm" => cmd_preview_ppm(&args[1..]),
        "diff-ppm" => cmd_diff_ppm(&args[1..]),
        "swatch-sheet" => cmd_swatch_sheet(&args[1..]),
        other => {
            eprintln!("ERR unknown command: {other}");
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        "srx-gui — Prangri integrated workbench and gate CLI\n\
         \n\
         USAGE:\n\
         \tsrx-gui gates [--json]\n\
         \tsrx-gui preview-ppm --out PATH [--width W] [--height H] [--theme SLUG] [--cvd] [--safety-modal]\n\
         \tsrx-gui diff-ppm --left PATH --right PATH [--tolerance N] [--max-ppm N] [--heatmap PATH]\n\
         \tsrx-gui swatch-sheet --theme SLUG --out PATH [--cvd]\n\
         \tsrx-gui --help | --version"
    );
}

fn cmd_gates(args: &[String]) -> ExitCode {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            other => {
                eprintln!("ERR unknown flag for gates: {other}");
                return ExitCode::FAILURE;
            }
        }
    }

    let report = run_all_gates();
    if json {
        println!("{}", report.to_json());
    } else {
        for g in &report.gates {
            let status = if g.passed { "OK" } else { "FAIL" };
            println!("{status} {} — {}", g.id, g.detail);
        }
        println!(
            "SUMMARY passed={} total={} all_passed={}",
            report.gates.iter().filter(|g| g.passed).count(),
            report.gates.len(),
            report.all_passed
        );
    }

    if report.all_passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn cmd_preview_ppm(args: &[String]) -> ExitCode {
    let mut out_path: Option<String> = None;
    let mut width: u32 = 1280;
    let mut height: u32 = 720;
    let mut theme = SbcThemeId::PrangriDark;
    let mut cvd_safe = false;
    let mut safety_modal = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --out");
                    return ExitCode::FAILURE;
                };
                out_path = Some(val.clone());
            }
            "--width" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --width");
                    return ExitCode::FAILURE;
                };
                let Ok(v) = raw.parse::<u32>() else {
                    eprintln!("ERR invalid u32 for --width: {raw}");
                    return ExitCode::FAILURE;
                };
                width = v;
            }
            "--height" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --height");
                    return ExitCode::FAILURE;
                };
                let Ok(v) = raw.parse::<u32>() else {
                    eprintln!("ERR invalid u32 for --height: {raw}");
                    return ExitCode::FAILURE;
                };
                height = v;
            }
            "--theme" => {
                i += 1;
                let Some(slug) = args.get(i) else {
                    eprintln!("ERR missing value for --theme");
                    return ExitCode::FAILURE;
                };
                let Some(parsed) = SbcThemeId::from_slug(slug) else {
                    eprintln!("ERR unknown theme slug: {slug}");
                    return ExitCode::FAILURE;
                };
                theme = parsed;
            }
            "--cvd" => cvd_safe = true,
            "--safety-modal" => safety_modal = true,
            other => {
                eprintln!("ERR unknown flag for preview-ppm: {other}");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let Some(path) = out_path else {
        eprintln!("ERR preview-ppm requires --out PATH");
        return ExitCode::FAILURE;
    };

    let risk = if safety_modal {
        RiskTier::High
    } else {
        RiskTier::Low
    };
    let mut wb =
        match PrangriWorkbench::new(width, height, theme, WorkspaceKind::IdeFull, risk, cvd_safe) {
            Ok(w) => w,
            Err(err) => {
                eprintln!("ERR workbench init failed: {err}");
                return ExitCode::FAILURE;
            }
        };

    wb.set_pane_text(
        PaneId::Rail,
        "EXPLORER\npg-core\npg-diff\npg-layout\npg-platform\npg-render\npg-sbc\npg-seam\npg-shell\npg-web\npg-widgets",
    );
    wb.set_pane_text(
        PaneId::Editor,
        "//! PrangriWorkbench preview\npub fn idle_hz() -> u32 { 0 }",
    );
    wb.set_pane_text(
        PaneId::Diff,
        "--- a/lib.rs\n+++ b/lib.rs\n+ // 20/20 gates passed",
    );
    wb.set_pane_text(
        PaneId::Terminal,
        "$ srx-gui gates --json\nOK all_passed=true",
    );

    if safety_modal {
        let mw = (width / 2).max(32);
        let mh = (height / 3).max(24);
        let mx = ((width.saturating_sub(mw)) / 2) as i32;
        let my = ((height.saturating_sub(mh)) / 2) as i32;
        if let Err(err) = wb.open_overlay(OverlayEntry {
            id: 900,
            layer: OverlayLayer::SafetyModal,
            title: "Cedar Approval Required".to_owned(),
            bounds: Rect::new(mx, my, mw, mh),
            traps_focus: true,
        }) {
            eprintln!("ERR open overlay failed: {err}");
            return ExitCode::FAILURE;
        }
    }

    if let Err(err) = wb.step_frame(0) {
        eprintln!("ERR frame render failed: {err}");
        return ExitCode::FAILURE;
    }

    let ppm = wb.encode_ppm();
    let digest = wb.fnv1a64();
    if let Err(err) = write_atomic_nofollow(Path::new(&path), &ppm) {
        eprintln!("ERR write failed for {path}: {err}");
        return ExitCode::FAILURE;
    }

    println!(
        "OK ppm={path} width={width} height={height} theme={} safety_modal={safety_modal} fnv1a64=0x{digest:016x}",
        theme.slug()
    );
    ExitCode::SUCCESS
}

fn cmd_diff_ppm(args: &[String]) -> ExitCode {
    let mut left_path: Option<String> = None;
    let mut right_path: Option<String> = None;
    let mut heatmap_path: Option<String> = None;
    let mut tolerance: u8 = 0;
    let mut max_ppm: u32 = 0;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--left" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --left");
                    return ExitCode::FAILURE;
                };
                left_path = Some(val.clone());
            }
            "--right" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --right");
                    return ExitCode::FAILURE;
                };
                right_path = Some(val.clone());
            }
            "--heatmap" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --heatmap");
                    return ExitCode::FAILURE;
                };
                heatmap_path = Some(val.clone());
            }
            "--tolerance" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --tolerance");
                    return ExitCode::FAILURE;
                };
                let Ok(v) = raw.parse::<u8>() else {
                    eprintln!("ERR invalid u8 for --tolerance: {raw}");
                    return ExitCode::FAILURE;
                };
                tolerance = v;
            }
            "--max-ppm" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --max-ppm");
                    return ExitCode::FAILURE;
                };
                let Ok(v) = raw.parse::<u32>() else {
                    eprintln!("ERR invalid u32 for --max-ppm: {raw}");
                    return ExitCode::FAILURE;
                };
                max_ppm = v;
            }
            other => {
                eprintln!("ERR unknown flag for diff-ppm: {other}");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let (Some(lp), Some(rp)) = (left_path, right_path) else {
        eprintln!("ERR diff-ppm requires --left PATH and --right PATH");
        return ExitCode::FAILURE;
    };
    let (Ok(lbytes), Ok(rbytes)) = (
        read_regular_bytes_capped(Path::new(&lp), MAX_PPM_BYTES),
        read_regular_bytes_capped(Path::new(&rp), MAX_PPM_BYTES),
    ) else {
        eprintln!("ERR failed to read input PPM files");
        return ExitCode::FAILURE;
    };
    let (Ok(left), Ok(right)) = (decode_ppm(&lbytes), decode_ppm(&rbytes)) else {
        eprintln!("ERR failed to decode input PPM files");
        return ExitCode::FAILURE;
    };

    let cfg = PixelDiffConfig {
        max_channel_delta: tolerance,
        max_diff_ratio_ppm: max_ppm,
    };
    let report = match diff_surfaces(&left, &right, cfg) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("ERR diff failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    if let Some(hp) = heatmap_path {
        let heatmap = match render_diff_heatmap(&left, &right, tolerance) {
            Ok(h) => h,
            Err(err) => {
                eprintln!("ERR heatmap failed: {err}");
                return ExitCode::FAILURE;
            }
        };
        if let Err(err) = write_atomic_nofollow(Path::new(&hp), &heatmap.encode_ppm()) {
            eprintln!("ERR write failed for {hp}: {err}");
            return ExitCode::FAILURE;
        }
    }

    println!("{}", report.to_json());
    if report.passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn cmd_swatch_sheet(args: &[String]) -> ExitCode {
    let mut theme_slug: Option<String> = None;
    let mut out_path: Option<String> = None;
    let mut cvd_safe = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--theme" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --theme");
                    return ExitCode::FAILURE;
                };
                theme_slug = Some(val.clone());
            }
            "--out" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --out");
                    return ExitCode::FAILURE;
                };
                out_path = Some(val.clone());
            }
            "--cvd" => cvd_safe = true,
            other => {
                eprintln!("ERR unknown flag for swatch-sheet: {other}");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let (Some(slug), Some(path)) = (theme_slug, out_path) else {
        eprintln!("ERR swatch-sheet requires --theme SLUG and --out PATH");
        return ExitCode::FAILURE;
    };
    let Some(theme) = SbcThemeId::from_slug(&slug) else {
        eprintln!("ERR unknown theme slug: {slug}");
        return ExitCode::FAILURE;
    };
    let (surf, summary) = match render_theme_swatch_sheet(theme, cvd_safe) {
        Ok(res) => res,
        Err(err) => {
            eprintln!("ERR swatch-sheet failed: {err}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(err) = write_atomic_nofollow(Path::new(&path), &surf.encode_ppm()) {
        eprintln!("ERR write failed for {path}: {err}");
        return ExitCode::FAILURE;
    }
    println!(
        "OK swatch={path} theme={} cvd_safe={cvd_safe} width={} height={} fnv1a64=0x{:016x}",
        theme.slug(),
        summary.width,
        summary.height,
        summary.fnv1a64
    );
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ppm_io_enforces_caps_and_rejects_symlinks() {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = env::temp_dir().join(format!(
            "pn-shell-gui-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        assert!(fs::create_dir_all(&dir).is_ok());

        let file = dir.join("frame.ppm");
        assert!(write_atomic_nofollow(&file, b"P6\n1 1\n255\n\x00\x00\x00").is_ok());
        assert!(read_regular_bytes_capped(&file, 64).is_ok());
        assert!(read_regular_bytes_capped(&file, 4).is_err());

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let link = dir.join("link.ppm");
            assert!(symlink(&file, &link).is_ok());
            assert!(read_regular_bytes_capped(&link, 64).is_err());
            assert!(write_atomic_nofollow(&link, b"nope").is_err());
        }
        let _ = fs::remove_dir_all(&dir);
    }
}
