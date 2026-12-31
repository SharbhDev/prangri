//! Zero-dependency pure-Rust CLI for Prangri integrated workbench gates and previews.

#![forbid(unsafe_code)]

use std::env;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::path::{Component, Path};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

#[path = "srx-gui/fsio.rs"]
mod fsio;
#[path = "srx-gui/render.rs"]
mod render;
#[path = "srx-gui/state.rs"]
mod state;

use fsio::{ensure_safe_dir_nofollow, read_regular_file_capped_nofollow, write_atomic_nofollow};
use render::{cmd_bench_compositor, cmd_diff_ppm, cmd_preview_ppm, cmd_swatch_sheet};
use state::{cmd_dump_state, cmd_replay};

const MAX_PPM_FILE_BYTES: usize = 64 * 1024 * 1024;
const MAX_DIFF_RATIO_PPM: u32 = 1_000_000;
const MAX_CLI_ARGS: usize = 64;
const MAX_CLI_ARG_BYTES: usize = 4_096;
const MAX_CLI_ERR_BYTES: usize = 256;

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

fn sanitize_cli_err(raw: &str) -> String {
    pn_core::sanitize_bounded_ui_text(raw, MAX_CLI_ERR_BYTES)
}

fn parse_strict_u8(raw: &str) -> Option<u8> {
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    raw.parse::<u8>().ok()
}

fn parse_strict_u32(raw: &str) -> Option<u32> {
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    raw.parse::<u32>().ok()
}

fn parse_strict_usize(raw: &str) -> Option<usize> {
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    raw.parse::<usize>().ok()
}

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
    if val.trim().is_empty() || val != val.trim() {
        return Err(format!("empty or padded path value for {flag}"));
    }
    if val.len() > MAX_CLI_ARG_BYTES {
        return Err(format!(
            "value for {flag} exceeds {MAX_CLI_ARG_BYTES} byte cap"
        ));
    }
    if val
        .chars()
        .any(|c| c.is_control() || pn_core::is_unsafe_ui_char(c))
    {
        return Err(format!(
            "value for {flag} contains control or invisible characters"
        ));
    }
    for comp in Path::new(val).components() {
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
            return Err(format!("unsafe path segment for {flag}"));
        }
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

fn collect_bounded_args<I>(iter: I) -> Result<Vec<String>, (u8, String)>
where
    I: IntoIterator<Item = OsString>,
{
    let mut args = Vec::new();
    let mut bad_arg_exit = 1u8;
    for raw in iter {
        if args.len() >= MAX_CLI_ARGS {
            return Err((
                bad_arg_exit,
                format!("ERR too many CLI arguments (max {MAX_CLI_ARGS})"),
            ));
        }
        if raw.as_encoded_bytes().len() > MAX_CLI_ARG_BYTES {
            return Err((
                bad_arg_exit,
                format!("ERR CLI argument exceeds {MAX_CLI_ARG_BYTES} byte cap"),
            ));
        }
        let Ok(arg) = raw.into_string() else {
            return Err((
                bad_arg_exit,
                String::from("ERR CLI argument is not valid UTF-8"),
            ));
        };
        if args.is_empty() && matches!(arg.as_str(), "dump-state" | "replay") {
            bad_arg_exit = 2;
        }
        args.push(arg);
    }
    Ok(args)
}

fn main() -> ExitCode {
    let args = match collect_bounded_args(env::args_os().skip(1)) {
        Ok(args) => args,
        Err((code, msg)) => {
            eprintln!("{msg}");
            return ExitCode::from(code);
        }
    };
    ExitCode::from(run_cli_code(&args))
}

fn run_cli_code(args: &[String]) -> u8 {
    if args.is_empty() {
        print_help();
        return 0;
    }
    let bad_arg_exit = if matches!(args[0].as_str(), "dump-state" | "replay") {
        2
    } else {
        1
    };
    if args.len() > MAX_CLI_ARGS {
        eprintln!("ERR too many CLI arguments (max {MAX_CLI_ARGS})");
        return bad_arg_exit;
    }
    if args.iter().any(|arg| arg.len() > MAX_CLI_ARG_BYTES) {
        eprintln!("ERR CLI argument exceeds {MAX_CLI_ARG_BYTES} byte cap");
        return bad_arg_exit;
    }

    match args[0].as_str() {
        "--help" | "-h" | "help" => {
            if args.len() > 1 {
                eprintln!(
                    "ERR unexpected trailing argument for {}: {}",
                    sanitize_cli_err(&args[0]),
                    sanitize_cli_err(&args[1])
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
                    sanitize_cli_err(&args[0]),
                    sanitize_cli_err(&args[1])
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
            eprintln!("ERR unknown command: {}", sanitize_cli_err(other));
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
                eprintln!("ERR unknown flag for gates: {}", sanitize_cli_err(other));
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
                eprintln!("ERR unknown flag for showcase: {}", sanitize_cli_err(other));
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
            eprintln!(
                "ERR showcase failed: {}",
                sanitize_cli_err(&err.to_string())
            );
            return 1;
        }
    };

    if let Some(dir_str) = dump_dir {
        let dir = Path::new(&dir_str);
        if let Err(err) = ensure_safe_dir_nofollow(dir) {
            eprintln!(
                "ERR failed preparing showcase dir {}: {}",
                sanitize_cli_err(&dir.display().to_string()),
                sanitize_cli_err(&err.to_string())
            );
            return 1;
        }
        for scene in &report.scenes {
            let Some(bytes) = scene.ppm_bytes.as_deref() else {
                continue;
            };
            let out = dir.join(format!("{}.ppm", scene.id));
            if let Err(err) = write_atomic_nofollow(&out, bytes) {
                eprintln!(
                    "ERR failed writing {}: {}",
                    sanitize_cli_err(&out.display().to_string()),
                    sanitize_cli_err(&err.to_string())
                );
                return 1;
            }
        }
        for preset in &report.presets {
            let Some(bytes) = preset.ppm_bytes.as_deref() else {
                continue;
            };
            let out = dir.join(format!("{}.ppm", preset.preset));
            if let Err(err) = write_atomic_nofollow(&out, bytes) {
                eprintln!(
                    "ERR failed writing {}: {}",
                    sanitize_cli_err(&out.display().to_string()),
                    sanitize_cli_err(&err.to_string())
                );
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
                eprintln!(
                    "ERR unknown flag for morph-probe: {}",
                    sanitize_cli_err(other)
                );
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

#[cfg(test)]
#[path = "srx-gui/tests.rs"]
mod tests;
