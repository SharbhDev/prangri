//! CLI runner for the headless `W1`-`W5` graduation benchmark (`W1-W4-GPU-GPUI-BEAT`).

#![forbid(unsafe_code)]

use std::process::ExitCode;

use pn_core::sanitize::strip_unsafe_ui_chars;
use pn_core::telemetry::scrub_k_inv_12;
use pn_graduation::w1_w5::run_w1_w5_bench;

const DEFAULT_ITERS: u32 = 50;
const MAX_CLI_TOKEN_BYTES: usize = 96;
const MAX_CLI_OUTPUT_BYTES: usize = 256;

enum CliAction {
    Help,
    Run(u32),
}

fn truncate_utf8(raw: &str, max_bytes: usize) -> &str {
    if raw.len() <= max_bytes {
        return raw;
    }
    let mut end = max_bytes;
    while !raw.is_char_boundary(end) {
        end -= 1;
    }
    &raw[..end]
}

fn sanitize_cli_token(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(truncate_utf8(raw, MAX_CLI_TOKEN_BYTES));
    strip_unsafe_ui_chars(&scrubbed)
}

fn sanitize_cli_output(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(truncate_utf8(raw, MAX_CLI_OUTPUT_BYTES));
    strip_unsafe_ui_chars(&scrubbed)
}

fn print_help() {
    println!("Usage: pn-w1-w5-bench [OPTIONS]");
    println!("Options:");
    println!("  --help, -h    Show this help text and exit.");
    println!("  --iters <N>   Number of benchmark iterations (default: 50).");
}

fn parse_iters() -> Result<CliAction, String> {
    let mut iters = DEFAULT_ITERS;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => return Ok(CliAction::Help),
            "--iters" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --iters".to_owned())?;
                iters = raw
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --iters '{}': {e}", sanitize_cli_token(&raw)))?;
            }
            other => {
                return Err(format!(
                    "unknown argument '{}' (expected --help or --iters N)",
                    sanitize_cli_token(other)
                ));
            }
        }
    }
    Ok(CliAction::Run(iters))
}

fn main() -> ExitCode {
    let iters = match parse_iters() {
        Ok(CliAction::Help) => {
            print_help();
            return ExitCode::SUCCESS;
        }
        Ok(CliAction::Run(n)) => n,
        Err(err) => {
            eprintln!("pn-w1-w5-bench error: {}", sanitize_cli_output(&err));
            return ExitCode::FAILURE;
        }
    };
    let report = match run_w1_w5_bench(iters) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("pn-w1-w5-bench error: {}", sanitize_cli_output(&err));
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
