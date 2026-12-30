//! Git hook installer and pre-commit / commit-msg / pre-tool runners.

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) fn shared_tools_target_dir() -> PathBuf {
    if let Some(explicit) = std::env::var_os("CARGO_TARGET_DIR")
        && !explicit.is_empty()
    {
        return PathBuf::from(explicit);
    }
    let state_root = std::env::var_os("SRX_STATE_ROOT")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(|h| PathBuf::from(h).join(".local").join("state").join("srx"))
        })
        .unwrap_or_else(|| PathBuf::from(".srx-state"));
    state_root.join("tools-target").join("prangri")
}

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

/// Manifests outside the root workspace. `pre-commit` runs `cargo fmt` and
/// `pre-push` runs Clippy and tests on each one.
pub const STANDALONE_MANIFESTS: &[&str] = &[
    "crates/pn-xtask/Cargo.toml",
    "crates/pn-ffi/Cargo.toml",
    "crates/pn-site/Cargo.toml",
    "crates/pn-desktop/Cargo.toml",
    "crates/pn-kit/Cargo.toml",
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
    "examples/sbc-kiosk/Cargo.toml",
    "fuzz/Cargo.toml",
];

/// Standalone manifests that `pre-push` lints but does not test.
///
/// `fuzz` targets are `libFuzzer` binaries without a test harness.
const PRE_PUSH_LINT_ONLY: &[&str] = &["fuzz/Cargo.toml"];

/// Standalone manifests whose tests run with `--release`.
///
/// Probe soaks and benches assert frame budgets that debug builds miss.
pub const PRE_PUSH_RELEASE_TESTS: &[&str] = &[
    "probes/web/Cargo.toml",
    "probes/graduation/Cargo.toml",
    "probes/sbc/Cargo.toml",
];

/// Standalone manifests with a known test failure tracked in an open issue.
///
/// `pre-push` still runs Clippy on them, skips their tests, and prints the issue.
/// Remove an entry when its issue closes.
pub const PRE_PUSH_TEST_SKIP: &[(&str, &str)] = &[];

/// Shared target directory for `pre-push` when `CARGO_TARGET_DIR` is unset.
///
/// One directory for all standalone manifests avoids one full build tree per crate.
pub const PRE_PUSH_TARGET_DIR: &str = "target/pre-push";

/// One `cargo` invocation in the `pre-push` plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrePushStep {
    pub args: Vec<String>,
}

impl PrePushStep {
    fn new(args: &[&str]) -> Self {
        Self {
            args: args.iter().map(|a| (*a).to_owned()).collect(),
        }
    }
}

/// Build the `pre-push` plan: workspace Clippy and tests, Clippy and tests for
/// each standalone manifest on disk, then `pn-site check`.
pub fn pre_push_steps(repo_root: &Path) -> Vec<PrePushStep> {
    let mut steps = vec![
        PrePushStep::new(&[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ]),
        PrePushStep::new(&["test", "--workspace"]),
    ];
    for rel in STANDALONE_MANIFESTS {
        if !repo_root.join(rel).is_file() {
            continue;
        }
        steps.push(PrePushStep::new(&[
            "clippy",
            "--manifest-path",
            rel,
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ]));
        if PRE_PUSH_LINT_ONLY.contains(rel) || PRE_PUSH_TEST_SKIP.iter().any(|(m, _)| m == rel) {
            continue;
        }
        if PRE_PUSH_RELEASE_TESTS.contains(rel) {
            steps.push(PrePushStep::new(&[
                "test",
                "--release",
                "--manifest-path",
                rel,
            ]));
        } else {
            steps.push(PrePushStep::new(&["test", "--manifest-path", rel]));
        }
    }
    steps.push(PrePushStep::new(&[
        "run",
        "--release",
        "--manifest-path",
        "crates/pn-site/Cargo.toml",
        "--",
        "check",
        "--repo",
        ".",
    ]));
    steps
}

/// Run the `pre-push` plan. Git passes the remote name and URL as arguments;
/// the plan does not depend on them.
pub fn pre_push(repo_root: &Path, args: &[String]) -> Result<(), String> {
    if args.len() > 2 || args.iter().any(|a| a.chars().any(is_bidi_or_control)) {
        return Err(
            "pre-push hook accepts at most <remote> <url> without control characters.".to_owned(),
        );
    }
    for (manifest, issue) in PRE_PUSH_TEST_SKIP {
        println!("pre-push: WARNING: skip tests for {manifest} (known failure, {issue}).");
    }
    let target_dir = shared_tools_target_dir();
    let steps = pre_push_steps(repo_root);
    let total = steps.len();
    for (idx, step) in steps.iter().enumerate() {
        let shown = format!("cargo {}", step.args.join(" "));
        println!("pre-push [{}/{total}]: {shown}", idx + 1);
        let mut cmd = Command::new("cargo");
        cmd.current_dir(repo_root)
            .env("CARGO_TARGET_DIR", &target_dir)
            .env("CARGO_INCREMENTAL", "0")
            .args(&step.args);
        let status = cmd
            .status()
            .map_err(|e| format!("Failed running {shown}: {e}"))?;
        if !status.success() {
            return Err(format!("pre-push step failed: {shown} ({status})."));
        }
    }
    println!("OK: pre-push checks passed ({total} steps).");
    Ok(())
}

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

/// Path-scoped execution plan for local `pre-commit` checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreCommitPlan {
    pub docs: bool,
    pub plan: bool,
    pub agents: bool,
    pub gates: bool,
    pub changelog: bool,
    pub abi: bool,
    pub fmt: bool,
}

impl PreCommitPlan {
    pub const fn all() -> Self {
        Self {
            docs: true,
            plan: true,
            agents: true,
            gates: true,
            changelog: true,
            abi: true,
            fmt: true,
        }
    }

    pub const fn none() -> Self {
        Self {
            docs: false,
            plan: false,
            agents: false,
            gates: false,
            changelog: false,
            abi: false,
            fmt: false,
        }
    }
}

/// Select `pre-commit` checks needed for the staged path list.
///
/// An empty staged list runs every check. `check_reuse_coverage` and
/// `commit_msg` DCO validation remain unconditional.
pub fn select_pre_commit_checks(staged: &[String]) -> PreCommitPlan {
    if staged.is_empty() {
        return PreCommitPlan::all();
    }
    let mut plan = PreCommitPlan::none();
    for raw in staged {
        let path = raw.replace('\\', "/");
        let is_md = path.ends_with(".md") || path == "VERSION";
        let is_rs_or_toml = path.ends_with(".rs") || path.ends_with("Cargo.toml");
        if is_md
            || path.starts_with("docs/")
            || path.starts_with("design/")
            || path.starts_with("specs/")
            || path.starts_with("adr/")
            || path.starts_with("learn/")
            || path.starts_with("principles/")
            || path.starts_with("dossiers/")
            || path.starts_with("brand/")
            || path == ".srx/reference-facts.yaml"
            || path.starts_with("crates/pn-xtask/src/refcheck")
            || path == "crates/pn-xtask/src/docs.rs"
            || path.starts_with("crates/pn-xtask/src/docs/")
        {
            plan.docs = true;
        }
        if path.starts_with("plan/") || path == "crates/pn-xtask/src/plan.rs" {
            plan.plan = true;
        }
        if path.starts_with(".agents/")
            || path.starts_with(".claude/")
            || path.starts_with(".codex/")
            || path.starts_with(".cursor/")
            || path.starts_with(".gemini/")
            || path.starts_with(".opencode/")
            || path.starts_with(".grok/")
            || path == "AGENTS.md"
            || path == "GEMINI.md"
            || path.starts_with("crates/pn-xtask/src/agents")
        {
            plan.agents = true;
        }
        if path.starts_with(".srx/gates")
            || path.starts_with("crates/pn-shell/")
            || path == "crates/pn-xtask/src/gates.rs"
            || path.starts_with("crates/pn-xtask/src/gates/")
            || path.starts_with(".srx/evidence/")
            || path.starts_with("crates/pn-xtask/src/evidence")
            || path == "DEFERRED.md"
        {
            plan.gates = true;
        }
        if path.starts_with("CHANGELOG") || path == "crates/pn-xtask/src/changelog.rs" {
            plan.changelog = true;
        }
        if path.starts_with("wave2/")
            || path.starts_with("wave3/")
            || path.starts_with(".srx/abi")
            || path.starts_with("crates/pn-ffi/")
            || path == "Cargo.lock"
            || path == "deny.toml"
            || path == "crates/pn-xtask/src/abi.rs"
            || path.starts_with("crates/pn-xtask/src/abi/")
        {
            plan.abi = true;
        }
        if is_rs_or_toml {
            plan.fmt = true;
        }
    }
    plan
}

pub fn pre_commit(repo_root: &Path) -> Result<(), String> {
    let staged = git_file_list(
        repo_root,
        &["diff", "--cached", "--name-only", "--diff-filter=ACMRD"],
    )
    .unwrap_or_default();
    let plan = select_pre_commit_checks(&staged);

    if plan.docs {
        crate::docs::check(repo_root)?;
    }
    if plan.docs || plan.fmt {
        crate::version::check(repo_root)?;
    }
    if plan.plan {
        crate::plan::check(repo_root)?;
    }
    if plan.agents {
        crate::agents::check(repo_root)?;
    }
    if plan.gates {
        crate::gates::check(repo_root)?;
    }
    if plan.changelog {
        crate::changelog::check(repo_root)?;
    }
    if plan.abi {
        crate::abi::check(repo_root)?;
        crate::abi::sbom(repo_root, &["--check".to_owned()])?;
    }
    check_reuse_coverage(repo_root)?;
    crate::toolchain::check(repo_root)?;
    crate::lines::check(repo_root)?;

    if plan.fmt {
        let status = Command::new("cargo")
            .current_dir(repo_root)
            .args(["fmt", "--all", "--", "--check"])
            .status()
            .map_err(|e| format!("Failed running cargo fmt: {e}"))?;
        if !status.success() {
            return Err("cargo fmt --all -- --check failed.".to_owned());
        }
        for rel in STANDALONE_MANIFESTS {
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
    }
    println!("OK: pre-commit checks passed.");
    Ok(())
}

pub fn pre_tool() -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests;
