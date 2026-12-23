//! CLI runner for the headless `G14` SBC workload and flood benchmark (`G14-HW-PI-ZERO`).

#![forbid(unsafe_code)]

use std::process::ExitCode;

use pn_sbc_probe::g14::{G14BenchConfig, run_g14_bench};

fn parse_args() -> Result<G14BenchConfig, String> {
    let mut cfg = G14BenchConfig::default();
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
            eprintln!("pn-sbc-g14-bench error: {err}");
            return ExitCode::FAILURE;
        }
    };
    let report = match run_g14_bench(cfg) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("pn-sbc-g14-bench error: {err}");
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
