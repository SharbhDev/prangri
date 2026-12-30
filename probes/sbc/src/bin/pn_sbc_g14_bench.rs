//! CLI runner for the headless `G14` SBC workload and flood benchmark (`G14-HW-PI-ZERO`).

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use pn_sbc_probe::g14::{G14BenchConfig, run_g14_bench};
use pn_sbc_probe::{
    collect_bounded_cli_args, sanitize_cli_output, sanitize_cli_token, write_report_json,
};

enum CliAction {
    Help,
    Run(CliArgs),
}

struct CliArgs {
    cfg: G14BenchConfig,
    out_json: Option<PathBuf>,
}

fn print_help() {
    println!("Usage: pn-sbc-g14-bench [OPTIONS]");
    println!("Options:");
    println!("  --help, -h             Show this help text and exit.");
    println!("  --frames <N>           Set flood frame count.");
    println!("  --width <W>            Set surface width in pixels.");
    println!("  --height <H>           Set surface height in pixels.");
    println!("  --out-json <PATH>      Write JSON report atomically to PATH.");
    println!("  --require-linux-rss    Require /proc/self/status VmRSS under 32 MiB.");
    println!("  --idle-secs <N>        Sleep N seconds to sample dormant CPU.");
    println!("  --pace-30hz            Pace the flood loop at 30 Hz.");
    println!("  --require-physical-pi  Require Pi Zero 2 W identity and hardware limits.");
}

fn parse_args() -> Result<CliAction, String> {
    let raw_args = collect_bounded_cli_args(std::env::args_os().skip(1))?;
    if raw_args.len() == 1 && matches!(raw_args[0].as_str(), "--help" | "-h") {
        return Ok(CliAction::Help);
    }

    let mut cfg = G14BenchConfig::default();
    let mut out_json = None;
    let mut seen_frames = false;
    let mut seen_width = false;
    let mut seen_height = false;
    let mut seen_idle_secs = false;
    let mut args = raw_args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                return Err("--help does not accept extra arguments".to_owned());
            }
            "--frames" => {
                if seen_frames {
                    return Err("duplicate --frames argument".to_owned());
                }
                seen_frames = true;
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --frames".to_owned())?;
                cfg.flood_frames = raw
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --frames '{}': {e}", sanitize_cli_token(&raw)))?;
            }
            "--width" => {
                if seen_width {
                    return Err("duplicate --width argument".to_owned());
                }
                seen_width = true;
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --width".to_owned())?;
                cfg.width = raw
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --width '{}': {e}", sanitize_cli_token(&raw)))?;
            }
            "--height" => {
                if seen_height {
                    return Err("duplicate --height argument".to_owned());
                }
                seen_height = true;
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --height".to_owned())?;
                cfg.height = raw
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --height '{}': {e}", sanitize_cli_token(&raw)))?;
            }
            "--out-json" => {
                if out_json.is_some() {
                    return Err("duplicate --out-json argument".to_owned());
                }
                let raw = args
                    .next()
                    .ok_or_else(|| "missing path value for --out-json".to_owned())?;
                out_json = Some(PathBuf::from(raw));
            }
            "--require-linux-rss" => {
                cfg.require_linux_rss = true;
            }
            "--idle-secs" => {
                if seen_idle_secs {
                    return Err("duplicate --idle-secs argument".to_owned());
                }
                seen_idle_secs = true;
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --idle-secs".to_owned())?;
                cfg.idle_secs = raw.parse::<u32>().map_err(|e| {
                    format!("invalid --idle-secs '{}': {e}", sanitize_cli_token(&raw))
                })?;
            }
            "--pace-30hz" => {
                cfg.pace_30hz = true;
            }
            "--require-physical-pi" => {
                cfg.require_physical_pi = true;
                cfg.require_linux_rss = true;
                cfg.pace_30hz = true;
                if cfg.idle_secs < pn_sbc_probe::g14::PHYSICAL_IDLE_SECS {
                    cfg.idle_secs = pn_sbc_probe::g14::PHYSICAL_IDLE_SECS;
                }
            }
            other => {
                return Err(format!(
                    "unknown argument '{}' (run with --help for usage)",
                    sanitize_cli_token(other)
                ));
            }
        }
    }
    Ok(CliAction::Run(CliArgs { cfg, out_json }))
}

fn main() -> ExitCode {
    let parsed = match parse_args() {
        Ok(CliAction::Help) => {
            print_help();
            return ExitCode::SUCCESS;
        }
        Ok(CliAction::Run(c)) => c,
        Err(err) => {
            eprintln!("pn-sbc-g14-bench error: {}", sanitize_cli_output(&err));
            return ExitCode::FAILURE;
        }
    };
    let report = match run_g14_bench(parsed.cfg) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("pn-sbc-g14-bench error: {}", sanitize_cli_output(&err));
            return ExitCode::FAILURE;
        }
    };
    let json = report.to_json();
    if let Some(out_path) = parsed.out_json
        && let Err(err) = write_report_json(&out_path, &json)
    {
        eprintln!("pn-sbc-g14-bench error: {}", sanitize_cli_output(&err));
        return ExitCode::FAILURE;
    }
    println!("{json}");
    if report.passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
