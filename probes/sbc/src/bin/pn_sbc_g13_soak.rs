//! CLI runner for the headless `G13` `C8`/`RGB565` KMS soak harness (`G13-HW-KMS-SOAK`).

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use pn_sbc_probe::g13::{G13SoakConfig, run_g13_soak};
use pn_sbc_probe::{
    collect_bounded_cli_args, sanitize_cli_output, sanitize_cli_token, write_report_json,
};

enum CliAction {
    Help,
    Run(CliArgs),
}

struct CliArgs {
    cfg: G13SoakConfig,
    out_json: Option<PathBuf>,
    evidence_commit: Option<String>,
}

fn print_help() {
    println!("Usage: pn-sbc-g13-soak [OPTIONS]");
    println!("Options:");
    println!("  --help, -h             Show this help text and exit.");
    println!("  --frames <N>           Set frame count per pixel format.");
    println!("  --width <W>            Set surface width in pixels.");
    println!("  --height <H>           Set surface height in pixels.");
    println!("  --out-json <PATH>      Write JSON report atomically to PATH.");
    println!("  --require-kms          Require Linux KMS/DRM scanout.");
    println!("  --evidence-commit <ID> Emit evidence JSON for a 40-char hex commit.");
}

fn parse_args() -> Result<CliAction, String> {
    let raw_args = collect_bounded_cli_args(std::env::args_os().skip(1))?;
    if raw_args.len() == 1 && matches!(raw_args[0].as_str(), "--help" | "-h") {
        return Ok(CliAction::Help);
    }

    let mut cfg = G13SoakConfig::default();
    let mut out_json = None;
    let mut evidence_commit = None;
    let mut seen_frames = false;
    let mut seen_width = false;
    let mut seen_height = false;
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
                cfg.frames = raw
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
            "--evidence-commit" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing commit value for --evidence-commit".to_owned())?;
                let full =
                    raw.len() == 40 && raw.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
                if !full || evidence_commit.is_some() {
                    return Err("--evidence-commit needs one 40-digit lowercase hex id".to_owned());
                }
                evidence_commit = Some(raw);
            }
            "--require-kms" => {
                cfg.require_kms = true;
            }
            other => {
                return Err(format!(
                    "unknown argument '{}' (run with --help for usage)",
                    sanitize_cli_token(other)
                ));
            }
        }
    }
    if evidence_commit.is_some() && !cfg.require_kms {
        return Err("--evidence-commit requires --require-kms".to_owned());
    }
    if evidence_commit.is_some() && !cfg!(feature = "sbc-kms") {
        return Err("--evidence-commit requires a build with --features sbc-kms".to_owned());
    }
    Ok(CliAction::Run(CliArgs {
        cfg,
        out_json,
        evidence_commit,
    }))
}

fn main() -> ExitCode {
    let parsed = match parse_args() {
        Ok(CliAction::Help) => {
            print_help();
            return ExitCode::SUCCESS;
        }
        Ok(CliAction::Run(c)) => c,
        Err(err) => {
            eprintln!("pn-sbc-g13-soak error: {}", sanitize_cli_output(&err));
            return ExitCode::FAILURE;
        }
    };
    let cfg = parsed.cfg;
    let report = match run_g13_soak(cfg) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("pn-sbc-g13-soak error: {}", sanitize_cli_output(&err));
            return ExitCode::FAILURE;
        }
    };
    let json = report.to_json();
    if let Some(out_path) = parsed.out_json
        && let Err(err) = write_report_json(&out_path, &json)
    {
        eprintln!("pn-sbc-g13-soak error: {}", sanitize_cli_output(&err));
        return ExitCode::FAILURE;
    }
    let Some(commit) = parsed.evidence_commit else {
        println!("{json}");
        return if report.passed {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    };
    print_evidence(&report, cfg, &commit)
}

/// Prints one `G13-HW-KMS-SOAK` record on stdout. The report JSON goes to stderr.
#[cfg(feature = "sbc-kms")]
fn print_evidence(
    report: &pn_sbc_probe::g13::G13SoakReport,
    cfg: G13SoakConfig,
    commit: &str,
) -> ExitCode {
    use pn_ffi::sbc_evidence::{HostInfo, now_unix};
    let host = match HostInfo::read() {
        Ok(host) => host,
        Err(err) => {
            eprintln!("pn-sbc-g13-soak error: {}", sanitize_cli_output(&err));
            return ExitCode::FAILURE;
        }
    };
    eprintln!("{}", report.to_json());
    let record = pn_sbc_probe::g13::g13_evidence_record(report, cfg, commit, &host, now_unix());
    println!("{record}");
    if report.evidence_results().passed() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(not(feature = "sbc-kms"))]
fn print_evidence(
    _report: &pn_sbc_probe::g13::G13SoakReport,
    _cfg: G13SoakConfig,
    _commit: &str,
) -> ExitCode {
    eprintln!("pn-sbc-g13-soak error: --evidence-commit requires --features sbc-kms");
    ExitCode::FAILURE
}
