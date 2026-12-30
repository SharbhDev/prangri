//! Static site check delegator for `crates/pn-site`.

use std::path::Path;
use std::process::Command;

pub fn check(repo_root: &Path) -> Result<(), String> {
    for target in ["website", "gh-pages"] {
        let status = Command::new("cargo")
            .current_dir(repo_root)
            .env("CARGO_TARGET_DIR", crate::hook::shared_tools_target_dir())
            .args([
                "run",
                "--release",
                "--manifest-path",
                "crates/pn-site/Cargo.toml",
                "--",
                "check",
                "--repo",
                ".",
                "--target",
                target,
            ])
            .status()
            .map_err(|e| format!("Failed running pn-site check ({target}): {e}"))?;
        if !status.success() {
            return Err(format!(
                "pn-site check --target {target} exited with {status}."
            ));
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncMode {
    Sync,
    Check,
    Help,
}

pub fn parse_sync_args(args: &[String]) -> Result<SyncMode, String> {
    let mut check = false;
    for arg in args {
        match arg.as_str() {
            "--check" => check = true,
            "-h" | "--help" | "help" => return Ok(SyncMode::Help),
            other => return Err(format!("Unknown site sync argument: '{other}'.")),
        }
    }
    if check {
        Ok(SyncMode::Check)
    } else {
        Ok(SyncMode::Sync)
    }
}

pub fn sync(repo_root: &Path, args: &[String]) -> Result<(), String> {
    match parse_sync_args(args)? {
        SyncMode::Help => {
            println!("Usage: cargo xtask site sync [--check]");
            println!(
                "  (default)  Sync docs and plan, verify gates, and build website plus gh-pages"
            );
            println!("  --check    Verify docs, plan, gates, and both static site targets");
            Ok(())
        }
        SyncMode::Check => {
            crate::docs::check(repo_root)?;
            crate::plan::check(repo_root)?;
            crate::gates::check(repo_root)?;
            check(repo_root)?;
            println!("OK: site sync --check passed.");
            Ok(())
        }
        SyncMode::Sync => {
            crate::docs::sync(repo_root)?;
            crate::plan::sync(repo_root)?;
            crate::docs::check(repo_root)?;
            crate::gates::check(repo_root)?;
            for (target, out, origin, base_path) in [
                ("website", "dist/website", "https://prangri.dev", "/"),
                (
                    "gh-pages",
                    "dist/gh-pages",
                    "https://tantrh.github.io",
                    "/prangri",
                ),
            ] {
                let status = Command::new("cargo")
                    .current_dir(repo_root)
                    .env("CARGO_TARGET_DIR", crate::hook::shared_tools_target_dir())
                    .args([
                        "run",
                        "--release",
                        "--manifest-path",
                        "crates/pn-site/Cargo.toml",
                        "--",
                        "build",
                        "--target",
                        target,
                        "--repo",
                        ".",
                        "--out",
                        out,
                        "--origin",
                        origin,
                        "--base-path",
                        base_path,
                    ])
                    .status()
                    .map_err(|e| format!("Failed running pn-site build ({target}): {e}"))?;
                if !status.success() {
                    return Err(format!(
                        "pn-site build --target {target} exited with {status}."
                    ));
                }
            }
            check(repo_root)?;
            println!("OK: site sync updated docs, plan, dist/website, and dist/gh-pages.");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sync_args_handles_modes_and_rejects_unknown() {
        assert_eq!(parse_sync_args(&[]), Ok(SyncMode::Sync));
        assert_eq!(
            parse_sync_args(&["--check".to_owned()]),
            Ok(SyncMode::Check)
        );
        assert_eq!(parse_sync_args(&["--help".to_owned()]), Ok(SyncMode::Help));
        assert!(parse_sync_args(&["--bogus".to_owned()]).is_err());
    }
}
