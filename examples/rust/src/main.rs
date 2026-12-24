//! CLI entry point for the standalone pure-Rust Prangri starter.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::fs;
use std::path::PathBuf;

use pn_example_rust::{parse_theme, render_starter_frame};
use pn_sbc::SbcThemeId;

struct CliArgs {
    theme: SbcThemeId,
    cvd_safe: bool,
    out: Option<PathBuf>,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut theme = SbcThemeId::SharbhDark;
    let mut cvd_safe = false;
    let mut out = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--theme" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing value for --theme".to_owned())?;
                theme = parse_theme(&raw)?;
            }
            "--cvd-safe" => {
                cvd_safe = true;
            }
            "--out" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing path for --out".to_owned())?;
                out = Some(PathBuf::from(raw));
            }
            other => {
                return Err(format!(
                    "unknown argument '{other}' (expected --theme <slug>, --cvd-safe, or --out <path>)"
                ));
            }
        }
    }
    Ok(CliArgs {
        theme,
        cvd_safe,
        out,
    })
}

fn main() {
    let cli = match parse_args() {
        Ok(args) => args,
        Err(err) => {
            eprintln!("pn-example-rust error: {err}");
            std::process::exit(1);
        }
    };
    let (report, ppm) = match render_starter_frame(cli.theme, cli.cvd_safe) {
        Ok(res) => res,
        Err(err) => {
            eprintln!("pn-example-rust error: {err}");
            std::process::exit(1);
        }
    };
    if let Some(path) = cli.out {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
            && let Err(err) = fs::create_dir_all(parent)
        {
            eprintln!("pn-example-rust error: create dir failed: {err}");
            std::process::exit(1);
        }
        if let Err(err) = fs::write(&path, &ppm) {
            eprintln!("pn-example-rust error: write ppm failed: {err}");
            std::process::exit(1);
        }
    }
    println!("{}", report.to_json());
}
