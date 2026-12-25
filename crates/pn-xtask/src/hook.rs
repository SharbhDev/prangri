//! Git hook installer and pre-commit / commit-msg / pre-tool runners.

use std::collections::BTreeSet;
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

pub fn parse_reuse_patterns(content: &str) -> Result<Vec<String>, String> {
    let mut patterns = Vec::new();
    let mut in_path_array = false;
    let mut in_string = false;
    let mut escaped = false;
    let mut current = String::new();

    for raw_line in content.lines() {
        let mut chars = raw_line.chars().peekable();
        if !in_path_array {
            let trimmed = raw_line.trim_start();
            if trimmed.starts_with('#') {
                continue;
            }
            if let Some(rest) = trimmed.strip_prefix("path") {
                let after_eq = rest.trim_start();
                if let Some(rhs) = after_eq.strip_prefix('=') {
                    let rhs = rhs.trim_start();
                    if let Some(after_open) = rhs.strip_prefix('[') {
                        in_path_array = true;
                        chars = after_open.chars().peekable();
                    } else {
                        continue;
                    }
                } else {
                    continue;
                }
            } else {
                continue;
            }
        }

        for ch in chars {
            if in_string {
                if escaped {
                    current.push(ch);
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    if current == "**" {
                        return Err("REUSE.toml must not use a bare '**' catch-all.".to_owned());
                    }
                    patterns.push(std::mem::take(&mut current));
                    in_string = false;
                } else {
                    current.push(ch);
                }
            } else {
                match ch {
                    '#' => break,
                    '"' => in_string = true,
                    ']' => {
                        in_path_array = false;
                        break;
                    }
                    _ => {}
                }
            }
        }
    }

    if in_string {
        return Err("REUSE.toml contains an unterminated string in a path array.".to_owned());
    }
    if in_path_array {
        return Err("REUSE.toml contains an unterminated path array.".to_owned());
    }
    if patterns.is_empty() {
        return Err("REUSE.toml contains no path entries.".to_owned());
    }
    Ok(patterns)
}

pub fn reuse_pattern_matches(pattern: &str, rel_path: &str) -> bool {
    if let Some(prefix) = pattern.strip_suffix("/**") {
        rel_path.starts_with(prefix) && rel_path.as_bytes().get(prefix.len()) == Some(&b'/')
    } else if let Some(prefix) = pattern.strip_suffix("/*") {
        rel_path.starts_with(prefix)
            && rel_path.as_bytes().get(prefix.len()) == Some(&b'/')
            && !rel_path[prefix.len() + 1..].contains('/')
    } else {
        pattern == rel_path
    }
}

fn git_file_list(repo_root: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .current_dir(repo_root)
        .args(args)
        .output()
        .map_err(|e| format!("Failed running git {}: {e}", args.join(" ")))?;
    if !output.status.success() {
        return Err(format!(
            "git {} exited with {}.",
            args.join(" "),
            output.status
        ));
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|e| format!("Non-UTF-8 output from git {}: {e}", args.join(" ")))?;
    Ok(text
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect())
}

pub fn check_reuse_coverage(repo_root: &Path) -> Result<(), String> {
    let reuse_path = repo_root.join("REUSE.toml");
    let content = fs::read_to_string(&reuse_path)
        .map_err(|e| format!("Failed reading {}: {e}", reuse_path.display()))?;
    let patterns = parse_reuse_patterns(&content)?;

    let mut files = BTreeSet::new();
    for path in git_file_list(repo_root, &["ls-files"])? {
        files.insert(path);
    }
    for path in git_file_list(
        repo_root,
        &["diff", "--cached", "--name-only", "--diff-filter=ACMR"],
    )? {
        files.insert(path);
    }

    let mut uncovered = Vec::new();
    for file in &files {
        if !patterns.iter().any(|p| reuse_pattern_matches(p, file)) {
            uncovered.push(file.as_str());
        }
    }

    if !uncovered.is_empty() {
        let sample = uncovered
            .iter()
            .take(10)
            .copied()
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!(
            "REUSE.toml does not cover {} tracked/staged file(s): {sample}. Add explicit paths to REUSE.toml.",
            uncovered.len()
        ));
    }
    Ok(())
}

pub fn pre_commit(repo_root: &Path) -> Result<(), String> {
    crate::docs::check(repo_root)?;
    crate::plan::check(repo_root)?;
    crate::agents::check(repo_root)?;
    crate::gates::check(repo_root)?;
    crate::changelog::check(repo_root)?;
    crate::abi::check(repo_root)?;
    crate::abi::sbom(repo_root, &["--check".to_owned()])?;
    check_reuse_coverage(repo_root)?;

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
    use super::{
        STANDALONE_FMT_MANIFESTS, check_reuse_coverage, parse_reuse_patterns,
        reuse_pattern_matches, validate_dco_message,
    };
    use std::path::PathBuf;

    #[test]
    fn reuse_toml_covers_all_tracked_files() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap_or_default();
        assert_eq!(check_reuse_coverage(&root), Ok(()));
    }

    #[test]
    fn reuse_parser_rejects_bare_catchall_and_matches_globs() {
        let bad = "[[annotations]]\npath = [\"**\"]\n";
        assert!(parse_reuse_patterns(bad).is_err());

        let ok = "[[annotations]]\n# path = [\"ignored\"]\npath = [\n  \"Cargo.toml\",\n  \"examples/**\", # comment\n  \"top/*\"\n]\n";
        assert_eq!(
            parse_reuse_patterns(ok),
            Ok(vec![
                "Cargo.toml".to_owned(),
                "examples/**".to_owned(),
                "top/*".to_owned(),
            ])
        );

        assert!(reuse_pattern_matches("Cargo.toml", "Cargo.toml"));
        assert!(!reuse_pattern_matches("Cargo.toml", "crates/Cargo.toml"));
        assert!(reuse_pattern_matches("examples/**", "examples/README.md"));
        assert!(reuse_pattern_matches(
            "examples/**",
            "examples/rust/src/lib.rs"
        ));
        assert!(!reuse_pattern_matches("examples/**", "examples2/a.rs"));
        assert!(reuse_pattern_matches("top/*", "top/a.rs"));
        assert!(!reuse_pattern_matches("top/*", "top/sub/a.rs"));
    }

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
