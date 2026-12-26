//! Zero-dependency pure-Rust CLI for Prangri integrated workbench gates and previews.

#![forbid(unsafe_code)]

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_PPM_FILE_BYTES: usize = 64 * 1024 * 1024;
const MAX_DIFF_RATIO_PPM: u32 = 1_000_000;

fn parse_expected_fnv1a(raw: &str) -> Option<u64> {
    let trimmed = raw.trim();
    let hex = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    if hex.is_empty() || hex.len() > 16 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u64::from_str_radix(hex, 16).ok()
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0x20000;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(
    unix,
    not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;

#[cfg(target_os = "linux")]
const UNIX_O_NONBLOCK: i32 = 0x800;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NONBLOCK: i32 = 0x0004;
#[cfg(all(
    unix,
    not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))
))]
const UNIX_O_NONBLOCK: i32 = 0;

fn read_regular_file_capped_nofollow(path: &Path, max_bytes: usize) -> io::Result<Vec<u8>> {
    let pre = fs::symlink_metadata(path)?;
    if pre.file_type().is_symlink() || !pre.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "refusing to read symlink or non-regular file {}",
                path.display()
            ),
        ));
    }
    if pre.len() > max_bytes as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "file {} exceeds {max_bytes} byte cap ({} bytes)",
                path.display(),
                pre.len()
            ),
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
    }
    let file = opts.open(path)?;
    let post = file.metadata()?;
    if !post.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("opened descriptor {} is not regular", path.display()),
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if pre.dev() != post.dev() || pre.ino() != post.ino() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("file {} changed identity while opening", path.display()),
            ));
        }
    }
    if post.len() > max_bytes as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "file {} exceeds {max_bytes} byte cap ({} bytes)",
                path.display(),
                post.len()
            ),
        ));
    }
    let cap = (max_bytes as u64).saturating_add(1);
    let mut buf = Vec::with_capacity((post.len() as usize).min(max_bytes));
    file.take(cap).read_to_end(&mut buf)?;
    if buf.len() > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "file {} exceeded {max_bytes} byte cap while reading",
                path.display()
            ),
        ));
    }
    Ok(buf)
}

fn check_regular_target_or_missing(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "refusing to overwrite symlink or non-regular {}",
                        path.display()
                    ),
                ));
            }
            Ok(())
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
        let meta = fs::symlink_metadata(parent)?;
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "refusing to write under symlink parent {}",
                    parent.display()
                ),
            ));
        }
    }
    check_regular_target_or_missing(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let base = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("preview.ppm");
    let pid = std::process::id();
    let mut opened = None;
    for _ in 0..64u32 {
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp = parent.join(format!(".{base}.tmp.{pid}.{seq}"));
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            opts.mode(0o600)
                .custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
        }
        match opts.open(&tmp) {
            Ok(file) => {
                opened = Some((tmp, file));
                break;
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }
    let Some((tmp, mut file)) = opened else {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("failed allocating unique temp file for {}", path.display()),
        ));
    };
    let write_res = (|| -> io::Result<()> {
        let meta = file.metadata()?;
        if !meta.file_type().is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("temp file {} is not regular", tmp.display()),
            ));
        }
        file.write_all(bytes)?;
        file.sync_all()
    })();
    drop(file);
    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    if let Err(err) = check_regular_target_or_missing(path) {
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
use pn_shell::{
    DEFAULT_MAX_REPLAY_FILE_BYTES, PrangriWorkbench, SnapshotCaps, dump_workbench_state_json,
    morph_probe_json, run_all_gates, run_replay_json,
};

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
        "morph-probe" => cmd_morph_probe(&args[1..]),
        "dump-state" => cmd_dump_state(&args[1..]),
        "replay" => cmd_replay(&args[1..]),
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
         \tsrx-gui morph-probe [--json]\n\
         \tsrx-gui dump-state [--out PATH] [--width W] [--height H] [--theme SLUG] [--cvd] [--safety-modal] [--max-bytes N] [--max-ops N]\n\
         \tsrx-gui replay --events PATH [--expected-fnv1a HEX] [--out PATH] [--max-bytes N] [--max-ops N]\n\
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

fn cmd_morph_probe(args: &[String]) -> ExitCode {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            other => {
                eprintln!("ERR unknown flag for morph-probe: {other}");
                return ExitCode::FAILURE;
            }
        }
    }

    if json {
        println!("{}", morph_probe_json());
    } else {
        println!(
            "source=headless-simulated effective=F3 requested=F4 clamp_mask=0x0008 probe_health=unsupported"
        );
    }
    ExitCode::SUCCESS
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
        "EXPLORER\npn-core\npn-diff\npn-layout\npn-platform\npn-render\npn-sbc\npn-seam\npn-shell\npn-web\npn-widgets",
    );
    wb.set_pane_text(
        PaneId::Editor,
        "//! PrangriWorkbench preview\npub fn idle_hz() -> u32 { 0 }",
    );
    wb.set_pane_text(
        PaneId::Diff,
        "--- a/lib.rs\n+++ b/lib.rs\n+ // 22/22 gates passed",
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
                if v > MAX_DIFF_RATIO_PPM {
                    eprintln!("ERR --max-ppm must be <= {MAX_DIFF_RATIO_PPM}: {v}");
                    return ExitCode::FAILURE;
                }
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
        read_regular_file_capped_nofollow(Path::new(&lp), MAX_PPM_FILE_BYTES),
        read_regular_file_capped_nofollow(Path::new(&rp), MAX_PPM_FILE_BYTES),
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

fn cmd_dump_state(args: &[String]) -> ExitCode {
    let mut out_path: Option<String> = None;
    let mut width = 640u32;
    let mut height = 360u32;
    let mut theme = SbcThemeId::PrangriDark;
    let mut cvd_safe = false;
    let mut safety_modal = false;
    let mut caps = SnapshotCaps::default();

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --out");
                    return ExitCode::from(2);
                };
                out_path = Some(val.clone());
            }
            "--width" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| s.parse::<u32>().ok()) else {
                    eprintln!("ERR invalid value for --width");
                    return ExitCode::from(2);
                };
                width = val;
            }
            "--height" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| s.parse::<u32>().ok()) else {
                    eprintln!("ERR invalid value for --height");
                    return ExitCode::from(2);
                };
                height = val;
            }
            "--theme" => {
                i += 1;
                let Some(slug) = args.get(i) else {
                    eprintln!("ERR missing value for --theme");
                    return ExitCode::from(2);
                };
                let Some(parsed) = SbcThemeId::from_slug(slug) else {
                    eprintln!("ERR unknown theme slug: {slug}");
                    return ExitCode::from(2);
                };
                theme = parsed;
            }
            "--max-bytes" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| s.parse::<usize>().ok()) else {
                    eprintln!("ERR invalid value for --max-bytes");
                    return ExitCode::from(2);
                };
                caps.max_bytes = val;
            }
            "--max-ops" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| s.parse::<usize>().ok()) else {
                    eprintln!("ERR invalid value for --max-ops");
                    return ExitCode::from(2);
                };
                caps.max_ops = val;
            }
            "--cvd" => cvd_safe = true,
            "--safety-modal" => safety_modal = true,
            other => {
                eprintln!("ERR unknown flag for dump-state: {other}");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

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
                return ExitCode::from(1);
            }
        };
    wb.set_pane_text(PaneId::Rail, "EXPLORER\npn-core\npn-shell");
    wb.set_pane_text(
        PaneId::Editor,
        "//! Prangri snapshot\npub fn idle() -> u32 { 0 }",
    );
    wb.set_pane_text(PaneId::Diff, "--- a/lib.rs\n+++ b/lib.rs");
    wb.set_pane_text(PaneId::Terminal, "$ srx-gui dump-state");
    if safety_modal && let Err(err) = wb.open_lane_b_quarantine_diff("snapshot-1", "+review", 0) {
        eprintln!("ERR safety modal init failed: {err}");
        return ExitCode::from(1);
    }
    if let Err(err) = wb.step_frame(0) {
        eprintln!("ERR step_frame failed: {err}");
        return ExitCode::from(3);
    }

    let json = dump_workbench_state_json(&wb, caps);
    if let Some(path) = out_path {
        if let Err(err) = write_atomic_nofollow(Path::new(&path), json.as_bytes()) {
            eprintln!("ERR write failed for {path}: {err}");
            return ExitCode::from(1);
        }
    } else {
        println!("{json}");
    }
    ExitCode::SUCCESS
}

fn cmd_replay(args: &[String]) -> ExitCode {
    let mut events_path: Option<String> = None;
    let mut out_path: Option<String> = None;
    let mut expected_fnv1a: Option<u64> = None;
    let mut caps = SnapshotCaps::default();

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--events" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --events");
                    return ExitCode::from(2);
                };
                events_path = Some(val.clone());
            }
            "--out" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --out");
                    return ExitCode::from(2);
                };
                out_path = Some(val.clone());
            }
            "--expected-fnv1a" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --expected-fnv1a");
                    return ExitCode::from(2);
                };
                let Some(val) = parse_expected_fnv1a(raw) else {
                    eprintln!("ERR invalid hex digest for --expected-fnv1a: {raw}");
                    return ExitCode::from(2);
                };
                expected_fnv1a = Some(val);
            }
            "--max-bytes" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| s.parse::<usize>().ok()) else {
                    eprintln!("ERR invalid value for --max-bytes");
                    return ExitCode::from(2);
                };
                caps.max_bytes = val;
            }
            "--max-ops" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| s.parse::<usize>().ok()) else {
                    eprintln!("ERR invalid value for --max-ops");
                    return ExitCode::from(2);
                };
                caps.max_ops = val;
            }
            other => {
                eprintln!("ERR unknown flag for replay: {other}");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    let Some(path) = events_path else {
        eprintln!("ERR replay requires --events PATH");
        return ExitCode::from(2);
    };
    let raw_bytes =
        match read_regular_file_capped_nofollow(Path::new(&path), DEFAULT_MAX_REPLAY_FILE_BYTES) {
            Ok(b) => b,
            Err(err) => {
                eprintln!("ERR read failed for {path}: {err}");
                return ExitCode::from(1);
            }
        };
    let raw_str = match String::from_utf8(raw_bytes) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("ERR invalid UTF-8 in {path}: {err}");
            return ExitCode::from(2);
        }
    };

    let output = match run_replay_json(&raw_str, expected_fnv1a, caps) {
        Ok(out) => out,
        Err(err) => {
            eprintln!("ERR {err}");
            return ExitCode::from(err.exit_code());
        }
    };

    if let Some(path) = out_path {
        if let Err(err) = write_atomic_nofollow(Path::new(&path), output.snapshot_json.as_bytes()) {
            eprintln!("ERR write failed for {path}: {err}");
            return ExitCode::from(1);
        }
    } else {
        println!("{}", output.snapshot_json);
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn capped_read_and_atomic_write_handle_regular_and_symlink_paths() -> io::Result<()> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("pn-shell-cli-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir)?;
        let out = dir.join("preview.ppm");
        write_atomic_nofollow(&out, b"P6\n1 1\n255\n\x00\x00\x00")?;
        assert_eq!(
            read_regular_file_capped_nofollow(&out, 64)?,
            b"P6\n1 1\n255\n\x00\x00\x00"
        );
        assert!(read_regular_file_capped_nofollow(&out, 4).is_err());

        #[cfg(unix)]
        {
            let link = dir.join("link.ppm");
            std::os::unix::fs::symlink(&out, &link)?;
            assert!(read_regular_file_capped_nofollow(&link, 64).is_err());
            assert!(write_atomic_nofollow(&link, b"bad").is_err());
        }

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn parse_expected_fnv1a_handles_prefixes_and_rejects_signed_or_malformed_hex() {
        assert_eq!(
            parse_expected_fnv1a("0x0123456789abcdef"),
            Some(0x0123_4567_89ab_cdef)
        );
        assert_eq!(parse_expected_fnv1a("  0XdeadBEEF  "), Some(0xdead_beef));
        assert_eq!(parse_expected_fnv1a("ff"), Some(0xff));
        assert_eq!(parse_expected_fnv1a("+1234"), None);
        assert_eq!(parse_expected_fnv1a("0x+1234"), None);
        assert_eq!(parse_expected_fnv1a("-1"), None);
        assert_eq!(parse_expected_fnv1a("0x"), None);
        assert_eq!(parse_expected_fnv1a(""), None);
        assert_eq!(parse_expected_fnv1a("10000000000000000"), None);
        assert_eq!(parse_expected_fnv1a("0x123g"), None);
    }
}
