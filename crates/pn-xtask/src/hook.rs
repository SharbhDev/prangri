//! Git hook installer and pre-commit / commit-msg / pre-tool runners.

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::Path;
use std::process::Command;

const MAX_COMMIT_MSG_BYTES: u64 = 256 * 1024;

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0100
    }
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
    ))]
    {
        0x2_0000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0004
    }
    #[cfg(target_os = "linux")]
    {
        0x0800
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

fn read_regular_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, String> {
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(format!(
            "path '{}' must be a regular non-symlink file",
            path.display()
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = opts.open(path).map_err(|e| e.to_string())?;
    let fmeta = file.metadata().map_err(|e| e.to_string())?;
    if !fmeta.file_type().is_file() {
        return Err(format!("path '{}' is not a regular file", path.display()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if fmeta.dev() != meta.dev() || fmeta.ino() != meta.ino() {
            return Err(format!(
                "path '{}' changed identity between stat and open",
                path.display()
            ));
        }
    }
    if fmeta.len() > max_bytes {
        return Err(format!(
            "file '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() as u64 > max_bytes {
        return Err(format!(
            "file '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    String::from_utf8(buf).map_err(|e| format!("invalid UTF-8: {e}"))
}

pub const HOOK_NAMES: &[&str] = &["pre-commit", "commit-msg", "pre-push"];

pub const STANDALONE_FMT_MANIFESTS: &[&str] = &[
    "crates/pn-xtask/Cargo.toml",
    "crates/pn-ffi/Cargo.toml",
    "crates/pn-site/Cargo.toml",
    "crates/pn-arcade/Cargo.toml",
    "crates/pn-arcade-sys/Cargo.toml",
    "crates/pn-flagship/Cargo.toml",
    "crates/pn-flagship-sys/Cargo.toml",
    "crates/pn-island/Cargo.toml",
    "crates/pn-island-sys/Cargo.toml",
    "probes/web/Cargo.toml",
    "probes/graduation/Cargo.toml",
    "probes/sbc/Cargo.toml",
    "examples/rust/Cargo.toml",
    "fuzz/Cargo.toml",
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
        let hooks_dir = repo_root.join(".githooks");
        let dir_meta = fs::symlink_metadata(&hooks_dir)
            .map_err(|e| format!("Failed inspecting {}: {e}", hooks_dir.display()))?;
        if dir_meta.file_type().is_symlink() || !dir_meta.file_type().is_dir() {
            return Err(format!(
                "{} must be a regular non-symlink directory.",
                hooks_dir.display()
            ));
        }
        for name in HOOK_NAMES {
            let path = hooks_dir.join(name);
            if fs::symlink_metadata(&path)
                .is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_file())
            {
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
            '\u{00AD}'
                | '\u{034F}'
                | '\u{061C}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{E0000}'..='\u{E007F}'
        )
}

fn is_valid_dco_email(email: &str) -> bool {
    if email.is_empty()
        || email
            .chars()
            .any(|c| c.is_whitespace() || is_bidi_or_control(c) || matches!(c, '<' | '>'))
    {
        return false;
    }
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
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
                return Err(
                    "Signed-off-by trailer contains control, invisible, or BiDi characters."
                        .to_owned(),
                );
            }
            if let Some((name, email_part)) = value.rsplit_once('<')
                && let Some(email) = email_part.strip_suffix('>')
            {
                let name = name.trim();
                let email = email.trim();
                if !name.is_empty() && is_valid_dco_email(email) {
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
    if args.len() != 1 {
        return Err(
            "commit-msg hook requires exactly one commit message file path argument.".to_owned(),
        );
    }
    let msg_path = &args[0];
    if msg_path.is_empty() || msg_path.chars().any(is_bidi_or_control) {
        return Err(
            "commit-msg path must be non-empty without control/invisible chars.".to_owned(),
        );
    }
    let path = if Path::new(msg_path).is_absolute() {
        Path::new(msg_path).to_path_buf()
    } else {
        repo_root.join(msg_path)
    };
    let content = read_regular_utf8_capped(&path, MAX_COMMIT_MSG_BYTES)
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
    let content = read_regular_utf8_capped(&reuse_path, MAX_COMMIT_MSG_BYTES)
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
        for bad in [
            "feat: x\n\nSigned-off-by: Dev <@>\n",
            "feat: x\n\nSigned-off-by: Dev <a@>\n",
            "feat: x\n\nSigned-off-by: Dev <@example.com>\n",
            "feat: x\n\nSigned-off-by: Dev <a@b@example.com>\n",
            "feat: x\n\nSigned-off-by: Dev <a@example..com>\n",
            "feat: x\n\nSigned-off-by: Dev <a@localhost>\n",
            "feat: x\n\nSigned-off-by: Dev\u{200B} <dev@example.com>\n",
            "feat: x\n\nSigned-off-by: Dev\u{E0001} <dev@example.com>\n",
        ] {
            assert!(
                validate_dco_message(bad).is_err(),
                "expected DCO rejection for {bad:?}"
            );
        }
    }

    #[test]
    fn commit_msg_enforces_size_cap_and_rejects_symlinks() {
        use std::fs;
        use std::time::{SystemTime, UNIX_EPOCH};

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("pn-xtask-hook-{}-{nanos}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let msg = dir.join("COMMIT_EDITMSG");
        let _ = fs::write(&msg, "feat: ok\n\nSigned-off-by: Dev <dev@example.com>\n");
        assert!(super::commit_msg(&dir, &["COMMIT_EDITMSG".to_owned()]).is_ok());
        assert!(
            super::commit_msg(&dir, &["COMMIT_EDITMSG".to_owned(), "EXTRA_ARG".to_owned()])
                .is_err()
        );
        assert!(super::commit_msg(&dir, &["bad\0msg".to_owned()]).is_err());

        let big = dir.join("BIG_MSG");
        let _ = fs::write(&big, vec![b'a'; (super::MAX_COMMIT_MSG_BYTES as usize) + 1]);
        assert!(super::commit_msg(&dir, &["BIG_MSG".to_owned()]).is_err());

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let link = dir.join("LINK_MSG");
            let _ = symlink(&msg, &link);
            assert!(super::commit_msg(&dir, &["LINK_MSG".to_owned()]).is_err());
        }

        let _ = fs::remove_dir_all(&dir);
    }
}
