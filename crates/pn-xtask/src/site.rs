//! Static site check delegator for `crates/pn-site`.

use std::path::Path;
use std::process::Command;

pub fn check(repo_root: &Path) -> Result<(), String> {
    for target in ["website", "gh-pages"] {
        let status = Command::new("cargo")
            .current_dir(repo_root)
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
