//! CLI runner for the headless `G13` `C8`/`RGB565` KMS soak harness (`G13-HW-KMS-SOAK`).

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use pn_sbc_probe::g13::{G13SoakConfig, run_g13_soak};
use pn_sbc_probe::write_report_json;

struct CliArgs {
    cfg: G13SoakConfig,
    out_json: Option<PathBuf>,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut cfg = G13SoakConfig::default();
    let mut out_json = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--frames" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --frames".to_owned())?;
                cfg.frames = raw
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
            "--require-kms" => {
                cfg.require_kms = true;
            }
            other => {
                return Err(format!(
                    "unknown argument '{other}' (expected --frames N --width W --height H --out-json PATH --require-kms)"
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
            eprintln!("pn-sbc-g13-soak error: {err}");
            return ExitCode::FAILURE;
        }
    };
    let report = match run_g13_soak(parsed.cfg) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("pn-sbc-g13-soak error: {err}");
            return ExitCode::FAILURE;
        }
    };
    let json = report.to_json();
    if let Some(out_path) = parsed.out_json
        && let Err(err) = write_report_json(&out_path, &json)
    {
        eprintln!("pn-sbc-g13-soak error: {err}");
        return ExitCode::FAILURE;
    }
    println!("{json}");
    if report.passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
