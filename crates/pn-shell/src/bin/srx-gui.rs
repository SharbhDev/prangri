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

fn is_system_root_symlink(path: &Path) -> bool {
    #[cfg(target_os = "macos")]
    {
        matches!(path.to_str(), Some("/var" | "/tmp" | "/etc"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        false
    }
}

fn check_safe_ancestors_nofollow(dir: &Path) -> io::Result<()> {
    for ancestor in dir.ancestors() {
        if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
            continue;
        }
        match fs::symlink_metadata(ancestor) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!(
                            "refusing symlink or non-directory ancestor {}",
                            ancestor.display()
                        ),
                    ));
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            Err(err) => return Err(err),
        }
    }
    Ok(())
}

fn ensure_safe_dir_nofollow(dir: &Path) -> io::Result<()> {
    check_safe_ancestors_nofollow(dir)?;
    fs::create_dir_all(dir)?;
    let meta = fs::symlink_metadata(dir)?;
    if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("refusing to write under symlink parent {}", dir.display()),
        ));
    }
    Ok(())
}

fn read_regular_file_capped_nofollow(path: &Path, max_bytes: usize) -> io::Result<Vec<u8>> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        check_safe_ancestors_nofollow(parent)?;
    }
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
        ensure_safe_dir_nofollow(parent)?;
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

use pn_core::{ChromePosture, OverlayEntry, OverlayLayer, Rect};
use pn_diff::{
    PixelDiffConfig, decode_ppm, diff_surfaces, render_diff_heatmap, render_theme_swatch_sheet,
};
use pn_sbc::{PaneId, RiskTier, SbcThemeId, WorkspaceKind};
use pn_shell::{
    DEFAULT_MAX_REPLAY_FILE_BYTES, PrangriWorkbench, SnapshotCaps, WorkbenchM3bChrome,
    dump_workbench_state_json, morph_probe_json, run_all_gates, run_replay_json, run_showcase,
};

fn set_once_path(slot: &mut Option<String>, val: &str, flag: &str) -> Result<(), String> {
    if val.is_empty() {
        return Err(format!("empty value for {flag}"));
    }
    if slot.is_some() {
        return Err(format!("duplicate flag {flag}"));
    }
    *slot = Some(val.to_owned());
    Ok(())
}

fn set_once_val<T>(slot: &mut Option<T>, val: T, flag: &str) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("duplicate flag {flag}"));
    }
    *slot = Some(val);
    Ok(())
}

fn set_once_flag(slot: &mut bool, flag: &str) -> Result<(), String> {
    if *slot {
        return Err(format!("duplicate flag {flag}"));
    }
    *slot = true;
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    ExitCode::from(run_cli_code(&args))
}

fn run_cli_code(args: &[String]) -> u8 {
    if args.is_empty() {
        print_help();
        return 0;
    }

    match args[0].as_str() {
        "--help" | "-h" | "help" => {
            if args.len() > 1 {
                eprintln!(
                    "ERR unexpected trailing argument for {}: {}",
                    args[0], args[1]
                );
                return 1;
            }
            print_help();
            0
        }
        "--version" | "-V" => {
            if args.len() > 1 {
                eprintln!(
                    "ERR unexpected trailing argument for {}: {}",
                    args[0], args[1]
                );
                return 1;
            }
            println!("srx-gui {}", env!("CARGO_PKG_VERSION"));
            0
        }
        "gates" => cmd_gates(&args[1..]),
        "showcase" => cmd_showcase(&args[1..]),
        "morph-probe" => cmd_morph_probe(&args[1..]),
        "bench-compositor" => cmd_bench_compositor(&args[1..]),
        "dump-state" => cmd_dump_state(&args[1..]),
        "replay" => cmd_replay(&args[1..]),
        "preview-ppm" => cmd_preview_ppm(&args[1..]),
        "diff-ppm" => cmd_diff_ppm(&args[1..]),
        "swatch-sheet" => cmd_swatch_sheet(&args[1..]),
        other => {
            eprintln!("ERR unknown command: {other}");
            print_help();
            1
        }
    }
}

fn print_help() {
    println!(
        "srx-gui — Prangri integrated workbench and gate CLI\n\
         \n\
         USAGE:\n\
         \tsrx-gui gates [--json]\n\
         \tsrx-gui showcase [--verify] [--dump-ppm DIR | --ppm-dir DIR] [--json]\n\
         \tsrx-gui morph-probe [--json]\n\
         \tsrx-gui bench-compositor [--json]\n\
         \tsrx-gui dump-state [--out PATH] [--width W] [--height H] [--theme SLUG] [--chrome-posture MODE] [--cvd] [--safety-modal] [--max-bytes N] [--max-ops N]\n\
         \tsrx-gui replay --events PATH [--expected-fnv1a HEX] [--out PATH] [--max-bytes N] [--max-ops N]\n\
         \tsrx-gui preview-ppm --out PATH [--width W] [--height H] [--theme SLUG] [--chrome-posture MODE] [--cvd] [--safety-modal] [--m3b-chrome]\n\
         \tsrx-gui diff-ppm --left PATH --right PATH [--tolerance N] [--max-ppm N] [--heatmap PATH]\n\
         \tsrx-gui swatch-sheet --theme SLUG --out PATH [--cvd]\n\
         \tsrx-gui --help | --version"
    );
}

fn cmd_gates(args: &[String]) -> u8 {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => {
                if let Err(err) = set_once_flag(&mut json, "--json") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            other => {
                eprintln!("ERR unknown flag for gates: {other}");
                return 1;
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

    if report.all_passed { 0 } else { 1 }
}

fn cmd_showcase(args: &[String]) -> u8 {
    let mut verify = false;
    let mut json = false;
    let mut dump_dir: Option<String> = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--verify" => {
                if let Err(err) = set_once_flag(&mut verify, "--verify") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--json" => {
                if let Err(err) = set_once_flag(&mut json, "--json") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--dump-ppm" | "--ppm-dir" => {
                let flag = args[i].as_str();
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for {flag}");
                    return 1;
                };
                if let Err(err) = set_once_path(&mut dump_dir, val, "--dump-ppm") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            other => {
                eprintln!("ERR unknown flag for showcase: {other}");
                return 1;
            }
        }
        i += 1;
    }

    let _ = verify;
    let capture_ppm = dump_dir.is_some();
    let report = match run_showcase(capture_ppm) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("ERR showcase failed: {err}");
            return 1;
        }
    };

    if let Some(dir_str) = dump_dir {
        let dir = Path::new(&dir_str);
        if let Err(err) = ensure_safe_dir_nofollow(dir) {
            eprintln!("ERR failed preparing showcase dir {}: {err}", dir.display());
            return 1;
        }
        for scene in &report.scenes {
            let Some(bytes) = scene.ppm_bytes.as_deref() else {
                continue;
            };
            let out = dir.join(format!("{}.ppm", scene.id));
            if let Err(err) = write_atomic_nofollow(&out, bytes) {
                eprintln!("ERR failed writing {}: {err}", out.display());
                return 1;
            }
        }
        for preset in &report.presets {
            let Some(bytes) = preset.ppm_bytes.as_deref() else {
                continue;
            };
            let out = dir.join(format!("{}.ppm", preset.preset));
            if let Err(err) = write_atomic_nofollow(&out, bytes) {
                eprintln!("ERR failed writing {}: {err}", out.display());
                return 1;
            }
        }
    }

    if json {
        println!("{}", report.to_json());
    } else {
        for s in &report.scenes {
            let status = if s.passed { "OK" } else { "FAIL" };
            println!(
                "{status} {} fnv1a=0x{:016x} — {}",
                s.id, s.fnv1a64, s.detail
            );
        }
        for p in &report.presets {
            let status = if p.passed { "OK" } else { "FAIL" };
            println!(
                "{status} preset={} {}x{} fnv1a=0x{:016x}",
                p.preset, p.width, p.height, p.fnv1a64
            );
        }
        println!(
            "SUMMARY tier1={} ({}) tier2={} ({}/{}) dormancy={} tier3={} all_passed={}",
            report.tier1_passed,
            report.tier1_states_checked,
            report.tier2_passed,
            report.tier2_catalog_covered,
            report.tier2_catalog_total,
            report.tier2_dormancy_passed,
            report.tier3_passed,
            report.all_passed
        );
    }

    if report.all_passed { 0 } else { 1 }
}

fn cmd_morph_probe(args: &[String]) -> u8 {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => {
                if let Err(err) = set_once_flag(&mut json, "--json") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            other => {
                eprintln!("ERR unknown flag for morph-probe: {other}");
                return 1;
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
    0
}

fn build_bench_scene(width: u32, height: u32) -> (pn_core::SrxDisplayList, String) {
    use pn_core::{DisplayOp, RenderBand, SrxDisplayList};
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::with_capacity(256);
    let _ = list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(0, 0, width, height),
            color_argb: 0xFF05_1925,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    );
    let pane_w = (width / 2).saturating_sub(16);
    let pane_h = height.saturating_sub(48);
    let _ = list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(8, 32, pane_w, pane_h),
            color_argb: 0xFF0B_2230,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    );
    let sample = "Prangri Stage A · Café Straße ﬁle";
    let start = glyph_buf.len() as u32;
    glyph_buf.push_str(sample);
    let len = sample.len() as u32;
    let _ = list.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: Rect::new(16, 48, pane_w.saturating_sub(16), 16),
            cols: sample.chars().count() as u16,
            rows: 1,
            cell_w: 8,
            cell_h: 16,
            fg_argb: 0xFFEB_F3F9,
            bg_argb: 0x0000_0000,
            glyph_offset: start,
            glyph_len: len,
        },
    );
    let _ = list.push(
        RenderBand::Overlay,
        DisplayOp::FillRect {
            rect: Rect::new(0, 0, width, height),
            color_argb: 0x6600_0000,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    );
    let modal_w = (width / 2).min(420);
    let modal_h = (height / 2).min(200);
    let mx = ((width.saturating_sub(modal_w)) / 2) as i32;
    let my = ((height.saturating_sub(modal_h)) / 2) as i32;
    let _ = list.push(
        RenderBand::Overlay,
        DisplayOp::FillRect {
            rect: Rect::new(mx, my, modal_w, modal_h),
            color_argb: 0xFF10_2A3A,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    );
    (list, glyph_buf)
}

fn run_bench_workload(
    name: &str,
    width: u32,
    height: u32,
    frames: usize,
) -> Result<String, String> {
    use pn_core::RenderBackend as _;
    use pn_render::SoftwareCompositor;
    use std::time::Instant;

    let (list, glyph_buf) = build_bench_scene(width, height);
    let mut comp = SoftwareCompositor::new(width, height, 0xFF00_0000)
        .map_err(|e| format!("compositor init failed: {e}"))?;
    comp.set_glyph_buffer_str(&glyph_buf);

    let mut samples_us = Vec::with_capacity(frames);
    for _ in 0..frames {
        let t0 = Instant::now();
        comp.submit_frame(&list, &[])
            .map_err(|e| format!("submit_frame failed: {e}"))?;
        samples_us.push(t0.elapsed().as_micros() as u64);
    }
    samples_us.sort_unstable();
    let p50 = samples_us[frames / 2];
    let p95 = samples_us[(frames * 95) / 100];
    let max = samples_us[frames - 1];
    let stats = comp.stats();

    // Force overlapping multi-damage path to compare fast output against per-pixel reference.
    let mut ref_comp = SoftwareCompositor::new(width, height, 0xFF00_0000)
        .map_err(|e| format!("ref compositor init failed: {e}"))?;
    ref_comp.set_glyph_buffer_str(&glyph_buf);
    let half_w = width / 2 + 1;
    let overlap_dmg = [
        Rect::new(0, 0, half_w, height),
        Rect::new((width / 2).saturating_sub(1) as i32, 0, half_w, height),
    ];
    ref_comp
        .submit_frame(&list, &overlap_dmg)
        .map_err(|e| format!("ref submit_frame failed: {e}"))?;
    let diff_pixels = comp
        .surface()
        .pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(ref_comp.surface().pixels().as_chunks::<4>().0.iter())
        .filter(|(a, b)| a != b)
        .count() as u64;

    Ok(format!(
        "{{\"workload\":\"{name}\",\"width\":{width},\"height\":{height},\"frames\":{frames},\
         \"p50_us\":{p50},\"p95_us\":{p95},\"max_us\":{max},\
         \"band0_clears\":{},\"flat_rect_fast_fills\":{},\"diff_pixels\":{diff_pixels}}}",
        stats.band0_clears, stats.flat_rect_fast_fills
    ))
}

fn cmd_bench_compositor(args: &[String]) -> u8 {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => {
                if let Err(err) = set_once_flag(&mut json, "--json") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            other => {
                eprintln!("ERR unknown flag for bench-compositor: {other}");
                return 1;
            }
        }
    }
    let desktop = match run_bench_workload("desktop_1280x720", 1280, 720, 60) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("ERR {err}");
            return 1;
        }
    };
    let sbc = match run_bench_workload("sbc_640x480", 640, 480, 60) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("ERR {err}");
            return 1;
        }
    };
    if !desktop.contains("\"diff_pixels\":0") || !sbc.contains("\"diff_pixels\":0") {
        eprintln!("ERR compositor fast-path mismatch against overlapping-damage reference");
        return 1;
    }
    if json {
        println!(
            "{{\"schema_version\":1,\"hardware\":\"{}-{}\",\
             \"command\":\"srx-gui bench-compositor --json\",\
             \"workloads\":[{desktop},{sbc}]}}",
            std::env::consts::OS,
            std::env::consts::ARCH
        );
    } else {
        println!("desktop_1280x720 {desktop}");
        println!("sbc_640x480 {sbc}");
    }
    0
}

fn cmd_preview_ppm(args: &[String]) -> u8 {
    let mut out_path: Option<String> = None;
    let mut width_opt: Option<u32> = None;
    let mut height_opt: Option<u32> = None;
    let mut theme_opt: Option<SbcThemeId> = None;
    let mut chrome_posture_opt: Option<ChromePosture> = None;
    let mut cvd_safe = false;
    let mut safety_modal = false;
    let mut m3b_chrome = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --out");
                    return 1;
                };
                if let Err(err) = set_once_path(&mut out_path, val, "--out") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--width" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --width");
                    return 1;
                };
                let Ok(v) = raw.parse::<u32>() else {
                    eprintln!("ERR invalid u32 for --width: {raw}");
                    return 1;
                };
                if let Err(err) = set_once_val(&mut width_opt, v, "--width") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--height" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --height");
                    return 1;
                };
                let Ok(v) = raw.parse::<u32>() else {
                    eprintln!("ERR invalid u32 for --height: {raw}");
                    return 1;
                };
                if let Err(err) = set_once_val(&mut height_opt, v, "--height") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--theme" => {
                i += 1;
                let Some(slug) = args.get(i) else {
                    eprintln!("ERR missing value for --theme");
                    return 1;
                };
                let Some(parsed) = SbcThemeId::from_slug(slug) else {
                    eprintln!("ERR unknown theme slug: {slug}");
                    return 1;
                };
                if let Err(err) = set_once_val(&mut theme_opt, parsed, "--theme") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--cvd" => {
                if let Err(err) = set_once_flag(&mut cvd_safe, "--cvd") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--safety-modal" => {
                if let Err(err) = set_once_flag(&mut safety_modal, "--safety-modal") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--chrome-posture" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --chrome-posture");
                    return 1;
                };
                let Some(posture) = ChromePosture::parse_str(raw) else {
                    eprintln!("ERR invalid chrome posture: {raw}");
                    return 1;
                };
                if let Err(err) = set_once_val(&mut chrome_posture_opt, posture, "--chrome-posture")
                {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--m3b-chrome" => {
                if let Err(err) = set_once_flag(&mut m3b_chrome, "--m3b-chrome") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            other => {
                eprintln!("ERR unknown flag for preview-ppm: {other}");
                return 1;
            }
        }
        i += 1;
    }

    let Some(path) = out_path else {
        eprintln!("ERR preview-ppm requires --out PATH");
        return 1;
    };
    let width = width_opt.unwrap_or(1280);
    let height = height_opt.unwrap_or(720);
    let theme = theme_opt.unwrap_or(SbcThemeId::PrangriDark);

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
                return 1;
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

    if let Some(posture) = chrome_posture_opt {
        let _ = wb.set_chrome_posture(posture, false);
    }

    if m3b_chrome {
        wb.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(theme, cvd_safe)));
    }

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
            return 1;
        }
    }

    if let Err(err) = wb.step_frame(0) {
        eprintln!("ERR frame render failed: {err}");
        return 1;
    }

    let ppm = wb.encode_ppm();
    let digest = wb.fnv1a64();
    if let Err(err) = write_atomic_nofollow(Path::new(&path), &ppm) {
        eprintln!("ERR write failed for {path}: {err}");
        return 1;
    }

    println!(
        "OK ppm={path} width={width} height={height} theme={} safety_modal={safety_modal} fnv1a64=0x{digest:016x}",
        theme.slug()
    );
    0
}

fn cmd_diff_ppm(args: &[String]) -> u8 {
    let mut left_path: Option<String> = None;
    let mut right_path: Option<String> = None;
    let mut heatmap_path: Option<String> = None;
    let mut tolerance_opt: Option<u8> = None;
    let mut max_ppm_opt: Option<u32> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--left" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --left");
                    return 1;
                };
                if let Err(err) = set_once_path(&mut left_path, val, "--left") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--right" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --right");
                    return 1;
                };
                if let Err(err) = set_once_path(&mut right_path, val, "--right") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--heatmap" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --heatmap");
                    return 1;
                };
                if let Err(err) = set_once_path(&mut heatmap_path, val, "--heatmap") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--tolerance" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --tolerance");
                    return 1;
                };
                let Ok(v) = raw.parse::<u8>() else {
                    eprintln!("ERR invalid u8 for --tolerance: {raw}");
                    return 1;
                };
                if let Err(err) = set_once_val(&mut tolerance_opt, v, "--tolerance") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--max-ppm" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --max-ppm");
                    return 1;
                };
                let Ok(v) = raw.parse::<u32>() else {
                    eprintln!("ERR invalid u32 for --max-ppm: {raw}");
                    return 1;
                };
                if v > MAX_DIFF_RATIO_PPM {
                    eprintln!("ERR --max-ppm must be <= {MAX_DIFF_RATIO_PPM}: {v}");
                    return 1;
                }
                if let Err(err) = set_once_val(&mut max_ppm_opt, v, "--max-ppm") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            other => {
                eprintln!("ERR unknown flag for diff-ppm: {other}");
                return 1;
            }
        }
        i += 1;
    }

    let (Some(lp), Some(rp)) = (left_path, right_path) else {
        eprintln!("ERR diff-ppm requires --left PATH and --right PATH");
        return 1;
    };
    let tolerance = tolerance_opt.unwrap_or(0);
    let max_ppm = max_ppm_opt.unwrap_or(0);
    let (Ok(lbytes), Ok(rbytes)) = (
        read_regular_file_capped_nofollow(Path::new(&lp), MAX_PPM_FILE_BYTES),
        read_regular_file_capped_nofollow(Path::new(&rp), MAX_PPM_FILE_BYTES),
    ) else {
        eprintln!("ERR failed to read input PPM files");
        return 1;
    };
    let (Ok(left), Ok(right)) = (decode_ppm(&lbytes), decode_ppm(&rbytes)) else {
        eprintln!("ERR failed to decode input PPM files");
        return 1;
    };

    let cfg = PixelDiffConfig {
        max_channel_delta: tolerance,
        max_diff_ratio_ppm: max_ppm,
    };
    let report = match diff_surfaces(&left, &right, cfg) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("ERR diff failed: {err}");
            return 1;
        }
    };

    if let Some(hp) = heatmap_path {
        let heatmap = match render_diff_heatmap(&left, &right, tolerance) {
            Ok(h) => h,
            Err(err) => {
                eprintln!("ERR heatmap failed: {err}");
                return 1;
            }
        };
        if let Err(err) = write_atomic_nofollow(Path::new(&hp), &heatmap.encode_ppm()) {
            eprintln!("ERR write failed for {hp}: {err}");
            return 1;
        }
    }

    println!("{}", report.to_json());
    if report.passed { 0 } else { 1 }
}

fn cmd_swatch_sheet(args: &[String]) -> u8 {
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
                    return 1;
                };
                if let Err(err) = set_once_path(&mut theme_slug, val, "--theme") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--out" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --out");
                    return 1;
                };
                if let Err(err) = set_once_path(&mut out_path, val, "--out") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--cvd" => {
                if let Err(err) = set_once_flag(&mut cvd_safe, "--cvd") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            other => {
                eprintln!("ERR unknown flag for swatch-sheet: {other}");
                return 1;
            }
        }
        i += 1;
    }

    let (Some(slug), Some(path)) = (theme_slug, out_path) else {
        eprintln!("ERR swatch-sheet requires --theme SLUG and --out PATH");
        return 1;
    };
    let Some(theme) = SbcThemeId::from_slug(&slug) else {
        eprintln!("ERR unknown theme slug: {slug}");
        return 1;
    };
    let (surf, summary) = match render_theme_swatch_sheet(theme, cvd_safe) {
        Ok(res) => res,
        Err(err) => {
            eprintln!("ERR swatch-sheet failed: {err}");
            return 1;
        }
    };
    if let Err(err) = write_atomic_nofollow(Path::new(&path), &surf.encode_ppm()) {
        eprintln!("ERR write failed for {path}: {err}");
        return 1;
    }
    println!(
        "OK swatch={path} theme={} cvd_safe={cvd_safe} width={} height={} fnv1a64=0x{:016x}",
        theme.slug(),
        summary.width,
        summary.height,
        summary.fnv1a64
    );
    0
}

fn cmd_dump_state(args: &[String]) -> u8 {
    let mut out_path: Option<String> = None;
    let mut width_opt: Option<u32> = None;
    let mut height_opt: Option<u32> = None;
    let mut theme_opt: Option<SbcThemeId> = None;
    let mut chrome_posture_opt: Option<ChromePosture> = None;
    let mut cvd_safe = false;
    let mut safety_modal = false;
    let mut max_bytes_opt: Option<usize> = None;
    let mut max_ops_opt: Option<usize> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --out");
                    return 2;
                };
                if let Err(err) = set_once_path(&mut out_path, val, "--out") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--width" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| s.parse::<u32>().ok()) else {
                    eprintln!("ERR invalid value for --width");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut width_opt, val, "--width") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--height" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| s.parse::<u32>().ok()) else {
                    eprintln!("ERR invalid value for --height");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut height_opt, val, "--height") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--theme" => {
                i += 1;
                let Some(slug) = args.get(i) else {
                    eprintln!("ERR missing value for --theme");
                    return 2;
                };
                let Some(parsed) = SbcThemeId::from_slug(slug) else {
                    eprintln!("ERR unknown theme slug: {slug}");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut theme_opt, parsed, "--theme") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--chrome-posture" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --chrome-posture");
                    return 2;
                };
                let Some(posture) = ChromePosture::parse_str(raw) else {
                    eprintln!("ERR invalid chrome posture: {raw}");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut chrome_posture_opt, posture, "--chrome-posture")
                {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--max-bytes" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| s.parse::<usize>().ok()) else {
                    eprintln!("ERR invalid value for --max-bytes");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut max_bytes_opt, val, "--max-bytes") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--max-ops" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| s.parse::<usize>().ok()) else {
                    eprintln!("ERR invalid value for --max-ops");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut max_ops_opt, val, "--max-ops") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--cvd" => {
                if let Err(err) = set_once_flag(&mut cvd_safe, "--cvd") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--safety-modal" => {
                if let Err(err) = set_once_flag(&mut safety_modal, "--safety-modal") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            other => {
                eprintln!("ERR unknown flag for dump-state: {other}");
                return 2;
            }
        }
        i += 1;
    }

    let width = width_opt.unwrap_or(640);
    let height = height_opt.unwrap_or(360);
    let theme = theme_opt.unwrap_or(SbcThemeId::PrangriDark);
    let mut caps = SnapshotCaps::default();
    if let Some(v) = max_bytes_opt {
        caps.max_bytes = v;
    }
    if let Some(v) = max_ops_opt {
        caps.max_ops = v;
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
                return 1;
            }
        };
    wb.set_pane_text(PaneId::Rail, "EXPLORER\npn-core\npn-shell");
    wb.set_pane_text(
        PaneId::Editor,
        "//! Prangri snapshot\npub fn idle() -> u32 { 0 }",
    );
    wb.set_pane_text(PaneId::Diff, "--- a/lib.rs\n+++ b/lib.rs");
    wb.set_pane_text(PaneId::Terminal, "$ srx-gui dump-state");
    if let Some(posture) = chrome_posture_opt {
        let _ = wb.set_chrome_posture(posture, false);
    }
    if safety_modal && let Err(err) = wb.open_lane_b_quarantine_diff("snapshot-1", "+review", 0) {
        eprintln!("ERR safety modal init failed: {err}");
        return 1;
    }
    if let Err(err) = wb.step_frame(0) {
        eprintln!("ERR step_frame failed: {err}");
        return 3;
    }

    let json = dump_workbench_state_json(&wb, caps);
    if let Some(path) = out_path {
        if let Err(err) = write_atomic_nofollow(Path::new(&path), json.as_bytes()) {
            eprintln!("ERR write failed for {path}: {err}");
            return 1;
        }
    } else {
        println!("{json}");
    }
    0
}

fn cmd_replay(args: &[String]) -> u8 {
    let mut events_path: Option<String> = None;
    let mut out_path: Option<String> = None;
    let mut expected_fnv1a: Option<u64> = None;
    let mut max_bytes_opt: Option<usize> = None;
    let mut max_ops_opt: Option<usize> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--events" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --events");
                    return 2;
                };
                if let Err(err) = set_once_path(&mut events_path, val, "--events") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--out" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --out");
                    return 2;
                };
                if let Err(err) = set_once_path(&mut out_path, val, "--out") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--expected-fnv1a" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --expected-fnv1a");
                    return 2;
                };
                let Some(val) = parse_expected_fnv1a(raw) else {
                    eprintln!("ERR invalid hex digest for --expected-fnv1a: {raw}");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut expected_fnv1a, val, "--expected-fnv1a") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--max-bytes" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| s.parse::<usize>().ok()) else {
                    eprintln!("ERR invalid value for --max-bytes");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut max_bytes_opt, val, "--max-bytes") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--max-ops" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| s.parse::<usize>().ok()) else {
                    eprintln!("ERR invalid value for --max-ops");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut max_ops_opt, val, "--max-ops") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            other => {
                eprintln!("ERR unknown flag for replay: {other}");
                return 2;
            }
        }
        i += 1;
    }

    let Some(path) = events_path else {
        eprintln!("ERR replay requires --events PATH");
        return 2;
    };
    let mut caps = SnapshotCaps::default();
    if let Some(v) = max_bytes_opt {
        caps.max_bytes = v;
    }
    if let Some(v) = max_ops_opt {
        caps.max_ops = v;
    }
    let raw_bytes =
        match read_regular_file_capped_nofollow(Path::new(&path), DEFAULT_MAX_REPLAY_FILE_BYTES) {
            Ok(b) => b,
            Err(err) => {
                eprintln!("ERR read failed for {path}: {err}");
                return 1;
            }
        };
    let raw_str = match String::from_utf8(raw_bytes) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("ERR invalid UTF-8 in {path}: {err}");
            return 2;
        }
    };

    let output = match run_replay_json(&raw_str, expected_fnv1a, caps) {
        Ok(out) => out,
        Err(err) => {
            eprintln!("ERR {err}");
            return err.exit_code();
        }
    };

    if let Some(path) = out_path {
        if let Err(err) = write_atomic_nofollow(Path::new(&path), output.snapshot_json.as_bytes()) {
            eprintln!("ERR write failed for {path}: {err}");
            return 1;
        }
    } else {
        println!("{}", output.snapshot_json);
    }
    0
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

            let outside = dir.join("outside");
            fs::create_dir_all(&outside)?;
            let dir_link = dir.join("escape");
            std::os::unix::fs::symlink(&outside, &dir_link)?;
            let nested = dir_link.join("sub").join("out.ppm");
            assert!(write_atomic_nofollow(&nested, b"nope").is_err());
            assert!(!outside.join("sub").exists());
            let target_file = outside.join("real.ppm");
            fs::write(&target_file, b"ok")?;
            assert!(read_regular_file_capped_nofollow(&dir_link.join("real.ppm"), 64).is_err());
        }

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn cli_rejects_trailing_help_version_duplicate_flags_and_empty_paths() {
        let mk = |items: &[&str]| items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(run_cli_code(&mk(&["--help", "extra"])), 1);
        assert_eq!(run_cli_code(&mk(&["--version", "extra"])), 1);
        assert_eq!(run_cli_code(&mk(&["gates", "--json", "--json"])), 1);
        assert_eq!(run_cli_code(&mk(&["showcase", "--verify", "--verify"])), 1);
        assert_eq!(run_cli_code(&mk(&["showcase", "--dump-ppm", ""])), 1);
        assert_eq!(
            run_cli_code(&mk(&["showcase", "--dump-ppm", "a", "--dump-ppm", "b"])),
            1
        );
        assert_eq!(run_cli_code(&mk(&["showcase", "--unknown"])), 1);
        assert_eq!(run_cli_code(&mk(&["morph-probe", "--json", "--json"])), 1);
        assert_eq!(
            run_cli_code(&mk(&["bench-compositor", "--json", "--json"])),
            1
        );
        assert_eq!(run_cli_code(&mk(&["bench-compositor", "--bogus"])), 1);
        assert_eq!(run_cli_code(&mk(&["preview-ppm", "--out", ""])), 1);
        assert_eq!(
            run_cli_code(&mk(&["preview-ppm", "--out", "a.ppm", "--out", "b.ppm"])),
            1
        );
        assert_eq!(
            run_cli_code(&mk(&["dump-state", "--width", "640", "--width", "800"])),
            2
        );
        assert_eq!(run_cli_code(&mk(&["replay", "--events", ""])), 2);
        assert_eq!(
            run_cli_code(&mk(&["replay", "--events", "a.json", "--events", "b.json"])),
            2
        );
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

    #[test]
    fn chrome_posture_flag_parses_and_rejects_duplicates_and_invalid_values() {
        let mk = |items: &[&str]| items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            run_cli_code(&mk(&["dump-state", "--chrome-posture", "quiet"])),
            0
        );
        assert_eq!(
            run_cli_code(&mk(&["dump-state", "--chrome-posture", "pinned"])),
            0
        );
        assert_eq!(
            run_cli_code(&mk(&["dump-state", "--chrome-posture", "bogus"])),
            2
        );
        assert_eq!(
            run_cli_code(&mk(&["dump-state", "--chrome-posture", "quiet\u{202E}"])),
            2
        );
        assert_eq!(
            run_cli_code(&mk(&[
                "dump-state",
                "--chrome-posture",
                "quiet",
                "--chrome-posture",
                "pinned"
            ])),
            2
        );
        assert_eq!(
            run_cli_code(&mk(&["preview-ppm", "--chrome-posture", "bogus"])),
            1
        );
    }
}
