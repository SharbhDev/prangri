//! CLI runner for the accelerated headless `72 h` TV kiosk soak (`TV-72H-SOAK`).

#![forbid(unsafe_code)]

use std::process::ExitCode;

use pn_graduation::tv_soak::{TvSoakConfig, run_tv_soak};

fn parse_args() -> Result<TvSoakConfig, String> {
    let mut cfg = TvSoakConfig::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--ticks" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --ticks".to_owned())?;
                cfg.ticks = raw
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --ticks '{raw}': {e}"))?;
            }
            "--hours" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --hours".to_owned())?;
                cfg.simulated_hours = raw
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --hours '{raw}': {e}"))?;
            }
            other => {
                return Err(format!(
                    "unknown argument '{other}' (expected --ticks N --hours H)"
                ));
            }
        }
    }
    Ok(cfg)
}

fn main() -> ExitCode {
    let cfg = match parse_args() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("pn-tv-soak error: {err}");
            return ExitCode::FAILURE;
        }
    };
    let report = match run_tv_soak(cfg) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("pn-tv-soak error: {err}");
            return ExitCode::FAILURE;
        }
    };
    println!("{}", report.to_json());
    if report.passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
