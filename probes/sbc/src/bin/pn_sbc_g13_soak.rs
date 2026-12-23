//! CLI runner for the headless `G13` `C8`/`RGB565` KMS soak harness (`G13-HW-KMS-SOAK`).

#![forbid(unsafe_code)]

use std::process::ExitCode;

use pn_sbc_probe::g13::{G13SoakConfig, run_g13_soak};

fn parse_args() -> Result<G13SoakConfig, String> {
    let mut cfg = G13SoakConfig::default();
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
            other => {
                return Err(format!("unknown argument '{other}' (expected --frames N)"));
            }
        }
    }
    Ok(cfg)
}

fn main() -> ExitCode {
    let cfg = match parse_args() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("pn-sbc-g13-soak error: {err}");
            return ExitCode::FAILURE;
        }
    };
    let report = match run_g13_soak(cfg) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("pn-sbc-g13-soak error: {err}");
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
