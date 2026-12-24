//! Git hook installer and pre-commit / commit-msg / pre-tool runners.

use std::fs;
use std::path::Path;
use std::process::Command;

pub const HOOK_NAMES: &[&str] = &["pre-commit", "commit-msg", "pre-push"];

pub const STANDALONE_FMT_MANIFESTS: &[&str] = &[
    "crates/pn-xtask/Cargo.toml",
    "crates/pn-ffi/Cargo.toml",
    "crates/pn-site/Cargo.toml",
    "crates/pn-arcade/Cargo.toml",
    "crates/pn-arcade-sys/Cargo.toml",
    "crates/pn-island/Cargo.toml",
    "crates/pn-island-sys/Cargo.toml",
    "probes/web/Cargo.toml",
    "probes/graduation/Cargo.toml",
    "probes/sbc/Cargo.toml",
    "examples/rust/Cargo.toml",
];

pub fn install_hooks(repo_root: &Path) -> Result<(), String> {
    let status = Command::new("git")
        .current_dir(repo_root)
        .args(["config", "core.hooksPath", ".githooks"])
        .status()
        .map_err(|e| format!("Failed running git config core.hooksPath: {e}"))?;
    if !status.success() {
        return Err(format!("git config core.hooksPath exited with {status}."));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for name in HOOK_NAMES {
            let path = repo_root.join(".githooks").join(name);
            if path.is_file() {
                fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
                    .map_err(|e| format!("Cannot chmod 0755 {}: {e}", path.display()))?;
            }
        }
    }
    println!("OK: configured core.hooksPath = .githooks.");
    Ok(())
}

fn is_bidi_or_control(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
        )
}

pub fn validate_dco_message(text: &str) -> Result<(), String> {
    let mut has_valid_sob = false;
    for line in text.lines() {
        if line == "# ------------------------ >8 ------------------------" {
            break;
        }
        if line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("Signed-off-by:") {
            let value = rest.trim();
            if value.chars().any(is_bidi_or_control) {
                return Err("Signed-off-by trailer contains control or BiDi characters.".to_owned());
            }
            if let Some((name, email_part)) = value.rsplit_once('<')
                && let Some(email) = email_part.strip_suffix('>')
            {
                let name = name.trim();
                let email = email.trim();
                if !name.is_empty() && email.contains('@') && !email.contains(' ') {
                    has_valid_sob = true;
                }
            }
        }
    }
    if !has_valid_sob {
        return Err(
            "Missing valid DCO 1.1 `Signed-off-by: Name <email>` trailer. Commit with `git commit -s`."
                .to_owned(),
        );
    }
    Ok(())
}

pub fn commit_msg(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let Some(msg_path) = args.first() else {
        return Err("Missing commit message file path for commit-msg hook.".to_owned());
    };
    let path = if Path::new(msg_path).is_absolute() {
        Path::new(msg_path).to_path_buf()
    } else {
        repo_root.join(msg_path)
    };
    let content = fs::read_to_string(&path)
        .map_err(|e| format!("Failed reading commit message '{}': {e}", path.display()))?;
    validate_dco_message(&content)
}

pub fn pre_commit(repo_root: &Path) -> Result<(), String> {
    crate::docs::check(repo_root)?;
    crate::plan::check(repo_root)?;
    crate::agents::check(repo_root)?;
    crate::gates::check(repo_root)?;
    crate::changelog::check(repo_root)?;
    crate::abi::check(repo_root)?;
    crate::abi::sbom(repo_root, &["--check".to_owned()])?;

    let status = Command::new("cargo")
        .current_dir(repo_root)
        .args(["fmt", "--all", "--", "--check"])
        .status()
        .map_err(|e| format!("Failed running cargo fmt: {e}"))?;
    if !status.success() {
        return Err("cargo fmt --all -- --check failed.".to_owned());
    }
    for rel in STANDALONE_FMT_MANIFESTS {
        let manifest = repo_root.join(rel);
        if !manifest.is_file() {
            continue;
        }
        let s = Command::new("cargo")
            .current_dir(repo_root)
            .args(["fmt", "--manifest-path", rel, "--", "--check"])
            .status()
            .map_err(|e| format!("Failed running cargo fmt for {rel}: {e}"))?;
        if !s.success() {
            return Err(format!(
                "cargo fmt --manifest-path {rel} -- --check failed."
            ));
        }
    }
    println!("OK: pre-commit checks passed.");
    Ok(())
}

pub fn pre_tool() -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{STANDALONE_FMT_MANIFESTS, validate_dco_message};
    use std::path::PathBuf;

    #[test]
    fn standalone_fmt_manifests_exist_in_repo() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap_or_default();
        for rel in STANDALONE_FMT_MANIFESTS {
            assert!(
                root.join(rel).is_file(),
                "missing standalone manifest {rel}"
            );
        }
    }

    #[test]
    fn dco_accepts_valid_and_noreply_trailers() {
        assert!(validate_dco_message("feat: x\n\nSigned-off-by: Dev <dev@example.com>\n").is_ok());
        assert!(
            validate_dco_message(
                "fix: y\n\nSigned-off-by: Dev <123+dev@users.noreply.github.com>\n# comment\n"
            )
            .is_ok()
        );
    }

    #[test]
    fn dco_rejects_missing_or_commented_trailer() {
        assert!(validate_dco_message("feat: x\n").is_err());
        assert!(validate_dco_message("feat: x\n# Signed-off-by: Dev <dev@example.com>\n").is_err());
        assert!(validate_dco_message("feat: x\n\nSigned-off-by: <dev@example.com>\n").is_err());
        assert!(validate_dco_message("feat: x\n\nSigned-off-by: Dev <invalid>\n").is_err());
    }
}
