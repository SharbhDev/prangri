//! CLI runner for the headless `G13` `C8`/`RGB565` KMS soak harness (`G13-HW-KMS-SOAK`).

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use pn_sbc_probe::g13::{G13SoakConfig, run_g13_soak};
use pn_sbc_probe::write_report_json;

struct CliArgs {
    cfg: G13SoakConfig,
    out_json: Option<PathBuf>,
    evidence_commit: Option<String>,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut cfg = G13SoakConfig::default();
    let mut out_json = None;
    let mut evidence_commit = None;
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
                    "unknown argument '{other}' (expected --frames N --width W --height H --out-json PATH --require-kms --evidence-commit SHA)"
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
    Ok(CliArgs {
        cfg,
        out_json,
        evidence_commit,
    })
}

fn main() -> ExitCode {
    let parsed = match parse_args() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("pn-sbc-g13-soak error: {err}");
            return ExitCode::FAILURE;
        }
    };
    let cfg = parsed.cfg;
    let report = match run_g13_soak(cfg) {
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
            eprintln!("pn-sbc-g13-soak error: {err}");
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
