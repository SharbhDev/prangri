#![forbid(unsafe_code)]

use pn_site::core::error::SiteError;
use pn_site::prangri::cli::{
    Command, MAX_CLI_ARG_BYTES, MAX_CLI_ARGS, parse_args, sanitize_terminal_text, usage_text,
};
use pn_site::{build_site, check_site, deploy_pages};
use std::env;
use std::process::ExitCode;

fn run() -> Result<(), SiteError> {
    let mut args: Vec<String> = Vec::new();
    for raw in env::args_os().skip(1) {
        if args.len() >= MAX_CLI_ARGS {
            return Err(SiteError::CliUsage(format!(
                "Too many CLI arguments (max {MAX_CLI_ARGS})."
            )));
        }
        if raw.len() > MAX_CLI_ARG_BYTES {
            return Err(SiteError::CliUsage(format!(
                "CLI argument exceeds maximum length of {MAX_CLI_ARG_BYTES} bytes."
            )));
        }
        let s = raw
            .into_string()
            .map_err(|_| SiteError::CliUsage("CLI arguments must be valid UTF-8.".to_owned()))?;
        args.push(s);
    }

    match parse_args(&args)? {
        Command::Help => {
            println!("{}", usage_text());
        }
        Command::Version => {
            println!("pn-site {}", env!("CARGO_PKG_VERSION"));
        }
        Command::Build(opts) => {
            let m = build_site(&opts)?;
            println!(
                "Built {} routes to {} (origin={}, js={}, wasm={}, broken_links={}, max_gzip={}B, total={}B)",
                m.route_count,
                opts.out.display(),
                m.origin,
                m.js_file_count,
                m.wasm_file_count,
                m.broken_link_count,
                m.max_page_gzip_bytes,
                m.total_bytes
            );
        }
        Command::Check(opts) => {
            let m = check_site(&opts)?;
            println!(
                "Check passed: {} routes (js={}, wasm={}, broken_links={}, max_gzip={}B, total={}B)",
                m.route_count,
                m.js_file_count,
                m.wasm_file_count,
                m.broken_link_count,
                m.max_page_gzip_bytes,
                m.total_bytes
            );
        }
        Command::Deploy(opts) => {
            let r = deploy_pages(&opts)?;
            if r.dry_run {
                println!(
                    "Dry-run OK: project={} branch={} files={} unique={} batches={} headers={} redirects={}",
                    r.project,
                    r.branch,
                    r.total_files,
                    r.unique_assets,
                    r.batch_count,
                    r.has_headers,
                    r.has_redirects
                );
            } else {
                println!(
                    "Deployed project={} branch={} files={} unique={} uploaded={} batches={} id={} url={}",
                    r.project,
                    r.branch,
                    r.total_files,
                    r.unique_assets,
                    r.uploaded_assets,
                    r.batch_count,
                    r.deployment_id.as_deref().unwrap_or("unknown"),
                    r.deployment_url.as_deref().unwrap_or("unknown")
                );
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("ERROR: {}", sanitize_terminal_text(&err.to_string()));
            ExitCode::FAILURE
        }
    }
}
