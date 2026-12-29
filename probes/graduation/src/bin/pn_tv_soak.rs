//! CLI runner for the accelerated headless `72 h` TV kiosk soak (`TV-72H-SOAK`).

#![forbid(unsafe_code)]

use std::process::ExitCode;

use pn_core::sanitize::strip_unsafe_ui_chars;
use pn_core::telemetry::scrub_k_inv_12;
use pn_graduation::tv_soak::{TvSoakConfig, run_tv_soak};

const MAX_CLI_TOKEN_BYTES: usize = 96;
const MAX_CLI_OUTPUT_BYTES: usize = 256;

enum CliAction {
    Help,
    Run(TvSoakConfig),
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
    println!("Usage: pn-tv-soak [OPTIONS]");
    println!("Options:");
    println!("  --help, -h     Show this help text and exit.");
    println!("  --ticks <N>    Number of soak ticks to simulate.");
    println!("  --hours <H>    Number of simulated kiosk hours.");
}

fn parse_args() -> Result<CliAction, String> {
    let mut cfg = TvSoakConfig::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => return Ok(CliAction::Help),
            "--ticks" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --ticks".to_owned())?;
                cfg.ticks = raw
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --ticks '{}': {e}", sanitize_cli_token(&raw)))?;
            }
            "--hours" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing integer value for --hours".to_owned())?;
                cfg.simulated_hours = raw
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --hours '{}': {e}", sanitize_cli_token(&raw)))?;
            }
            other => {
                return Err(format!(
                    "unknown argument '{}' (expected --help, --ticks N, or --hours H)",
                    sanitize_cli_token(other)
                ));
            }
        }
    }
    Ok(CliAction::Run(cfg))
}

fn main() -> ExitCode {
    let cfg = match parse_args() {
        Ok(CliAction::Help) => {
            print_help();
            return ExitCode::SUCCESS;
        }
        Ok(CliAction::Run(c)) => c,
        Err(err) => {
            eprintln!("pn-tv-soak error: {}", sanitize_cli_output(&err));
            return ExitCode::FAILURE;
        }
    };
    let report = match run_tv_soak(cfg) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("pn-tv-soak error: {}", sanitize_cli_output(&err));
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
