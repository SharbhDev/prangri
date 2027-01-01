//! CLI runner for the headless `W1`-`W5` graduation benchmark (`W1-W4-GPU-GPUI-BEAT`).

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::process::ExitCode;

use pn_core::sanitize_bounded_ui_text;
use pn_graduation::w1_w5::run_w1_w5_bench;

const DEFAULT_ITERS: u32 = 50;
const MAX_CLI_ARGS: usize = 32;
const MAX_CLI_ARG_BYTES: usize = 4_096;
const MAX_CLI_TOKEN_BYTES: usize = 96;
const MAX_CLI_OUTPUT_BYTES: usize = 256;

enum CliAction {
    Help,
    Run(u32),
}

fn sanitize_cli_token(raw: &str) -> String {
    sanitize_bounded_ui_text(raw, MAX_CLI_TOKEN_BYTES)
}

fn sanitize_cli_output(raw: &str) -> String {
    sanitize_bounded_ui_text(raw, MAX_CLI_OUTPUT_BYTES)
}

fn parse_strict_u32(raw: &str) -> Option<u32> {
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    raw.parse::<u32>().ok()
}

fn collect_bounded_args<I>(iter: I) -> Result<Vec<String>, String>
where
    I: IntoIterator<Item = OsString>,
{
    let mut args = Vec::new();
    for raw in iter {
        if args.len() >= MAX_CLI_ARGS {
            return Err(format!("too many CLI arguments (max {MAX_CLI_ARGS})"));
        }
        if raw.as_encoded_bytes().len() > MAX_CLI_ARG_BYTES {
            return Err(format!("CLI argument exceeds {MAX_CLI_ARG_BYTES} byte cap"));
        }
        let arg = raw
            .into_string()
            .map_err(|_| "CLI argument is not valid UTF-8".to_owned())?;
        args.push(arg);
    }
    Ok(args)
}

fn print_help() {
    println!("Usage: pn-w1-w5-bench [OPTIONS]");
    println!("Options:");
    println!("  --help, -h    Show this help text and exit.");
    println!("  --iters <N>   Number of benchmark iterations (default: 50).");
}

fn parse_iters_from(args: &[String]) -> Result<CliAction, String> {
    let mut iters_opt: Option<u32> = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            flag @ ("--help" | "-h") => {
                if args.len() > 1 {
                    return Err(format!("unexpected extra arguments with {flag}"));
                }
                return Ok(CliAction::Help);
            }
            "--iters" => {
                if iters_opt.is_some() {
                    return Err("duplicate flag --iters".to_owned());
                }
                i += 1;
                let raw = args
                    .get(i)
                    .ok_or_else(|| "missing integer value for --iters".to_owned())?;
                let val = parse_strict_u32(raw).ok_or_else(|| {
                    format!(
                        "invalid --iters '{}': expected unsigned integer",
                        sanitize_cli_token(raw)
                    )
                })?;
                iters_opt = Some(val);
            }
            other => {
                return Err(format!(
                    "unknown argument '{}' (expected --help or --iters N)",
                    sanitize_cli_token(other)
                ));
            }
        }
        i += 1;
    }
    Ok(CliAction::Run(iters_opt.unwrap_or(DEFAULT_ITERS)))
}

fn parse_iters() -> Result<CliAction, String> {
    let args = collect_bounded_args(std::env::args_os().skip(1))?;
    parse_iters_from(&args)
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
