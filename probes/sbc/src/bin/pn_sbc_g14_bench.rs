//! CLI runner for the headless `G14` SBC workload and flood benchmark (`G14-HW-PI-ZERO`).

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use pn_sbc_probe::g14::{G14BenchConfig, run_g14_bench};
use pn_sbc_probe::write_report_json;

struct CliArgs {
    cfg: G14BenchConfig,
    out_json: Option<PathBuf>,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut cfg = G14BenchConfig::default();
    let mut out_json = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--frames" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --frames".to_owned())?;
                cfg.flood_frames = raw
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --frames '{raw}': {e}"))?;
            }
            "--width" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --width".to_owned())?;
                cfg.width = raw
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --width '{raw}': {e}"))?;
            }
            "--height" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --height".to_owned())?;
                cfg.height = raw
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --height '{raw}': {e}"))?;
            }
            "--out-json" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing path value for --out-json".to_owned())?;
                out_json = Some(PathBuf::from(raw));
            }
            "--require-linux-rss" => {
                cfg.require_linux_rss = true;
            }
            "--idle-secs" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --idle-secs".to_owned())?;
                cfg.idle_secs = raw
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --idle-secs '{raw}': {e}"))?;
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
                    "unknown argument '{other}' (expected --frames N --width W --height H --out-json PATH --require-linux-rss --idle-secs N --pace-30hz --require-physical-pi)"
                ));
            }
        }
    }
    Ok(CliArgs { cfg, out_json })
}

fn main() -> ExitCode {
    let parsed = match parse_args() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("pn-sbc-g14-bench error: {err}");
            return ExitCode::FAILURE;
        }
    };
    let report = match run_g14_bench(parsed.cfg) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("pn-sbc-g14-bench error: {err}");
            return ExitCode::FAILURE;
        }
    };
    let json = report.to_json();
    if let Some(out_path) = parsed.out_json
        && let Err(err) = write_report_json(&out_path, &json)
    {
        eprintln!("pn-sbc-g14-bench error: {err}");
        return ExitCode::FAILURE;
    }
    println!("{json}");
    if report.passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
