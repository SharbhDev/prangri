//! CLI runner for the headless `W1`-`W5` graduation benchmark (`W1-W4-GPU-GPUI-BEAT`).

#![forbid(unsafe_code)]

use std::process::ExitCode;

use pn_graduation::w1_w5::run_w1_w5_bench;

const DEFAULT_ITERS: u32 = 50;

fn parse_iters() -> Result<u32, String> {
    let mut iters = DEFAULT_ITERS;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--iters" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --iters".to_owned())?;
                iters = raw
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --iters '{raw}': {e}"))?;
            }
            other => {
                return Err(format!("unknown argument '{other}' (expected --iters N)"));
            }
        }
    }
    Ok(iters)
}

fn main() -> ExitCode {
    let iters = match parse_iters() {
        Ok(n) => n,
        Err(err) => {
            eprintln!("pn-w1-w5-bench error: {err}");
            return ExitCode::FAILURE;
        }
    };
    let report = match run_w1_w5_bench(iters) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("pn-w1-w5-bench error: {err}");
            return ExitCode::FAILURE;
        }
    };
    println!("{}", report.to_json());
    if report.all_passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
