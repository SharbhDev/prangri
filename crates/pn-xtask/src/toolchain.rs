//! `cargo xtask toolchain check|record`: reproducible Rust and C11 toolchain pins.
//!
//! * `rust-toolchain.toml` pins one exact `MAJOR.MINOR.PATCH` Rust release.
//! * Every `dtolnay/rust-toolchain` step in `.github/workflows/*.yml` passes
//!   the same `toolchain:` value (`nightly` is allowed for Miri only).
//! * Every `.srx/c11-toolchains.yaml` target has a 64-hex `sha256` digest or an
//!   explicit `pin: "host-dev"` marker.
//! * `record` writes the actual `rustc`, `cargo`, and C11 compiler versions.

use crate::{read_regular_utf8_capped, to_posix};
use std::path::Path;
use std::process::Command;

const MAX_FILE_BYTES: u64 = 1024 * 1024;
const MAX_BANNER_CHARS: usize = 160;
const ACTION: &str = "dtolnay/rust-toolchain@";
const HOST_DEV: &str = "host-dev";

/// One target entry from `.srx/c11-toolchains.yaml`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct C11Target {
    pub target: String,
    pub cc: String,
    pub version_min: String,
    pub pin: Option<String>,
    pub sha256: Option<String>,
}

fn unquote(raw: &str) -> String {
    raw.trim().trim_matches('"').to_owned()
}

fn is_exact_release(v: &str) -> bool {
    let parts: Vec<&str> = v.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| {
            !p.is_empty()
                && p.len() <= 9
                && p.bytes().all(|b| b.is_ascii_digit())
                && !(p.len() > 1 && p.starts_with('0'))
        })
}

/// Return the exact Rust release pinned by `rust-toolchain.toml`.
pub fn pinned_rust(toolchain_toml: &str) -> Result<String, String> {
    let channel = toolchain_toml
        .lines()
        .map(str::trim)
        .find_map(|l| {
            let rest = l.strip_prefix("channel")?.trim_start();
            rest.strip_prefix('=').map(unquote)
        })
        .ok_or_else(|| "rust-toolchain.toml: missing `channel`.".to_owned())?;
    if !is_exact_release(&channel) {
        return Err(format!(
            "rust-toolchain.toml: channel '{channel}' must be an exact release such as \"1.101.0\"."
        ));
    }
    Ok(channel)
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// Report `dtolnay/rust-toolchain` steps in one workflow that do not pin `pinned`.
pub fn workflow_drift(rel: &str, text: &str, pinned: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut errors = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        let t = t.strip_prefix("- ").unwrap_or(t);
        if !t.starts_with("uses:") || !t.contains(ACTION) {
            continue;
        }
        // Sibling keys of `uses:` share the indentation of the `uses` key.
        let key_indent = indent_of(line) + (line.trim_start().len() - t.len());
        let mut toolchain = None;
        let mut in_with = false;
        for next in &lines[i + 1..] {
            if next.trim().is_empty() || next.trim_start().starts_with('#') {
                continue;
            }
            let ind = indent_of(next);
            if ind < key_indent || (ind == key_indent && next.trim_start().starts_with("- ")) {
                break;
            }
            if ind == key_indent {
                in_with = next.trim() == "with:";
                continue;
            }
            if in_with && let Some(v) = next.trim().strip_prefix("toolchain:") {
                toolchain = Some(unquote(v));
            }
        }
        match toolchain.as_deref() {
            None => errors.push(format!(
                "{rel}:{}: {ACTION} step has no `with: toolchain: {pinned}`.",
                i + 1
            )),
            Some(v) if v == pinned || v == "nightly" => {}
            Some(v) => errors.push(format!(
                "{rel}:{}: toolchain '{v}' must equal rust-toolchain.toml channel '{pinned}'.",
                i + 1
            )),
        }
    }
    errors
}

/// Parse the `targets:` list of `.srx/c11-toolchains.yaml`.
pub fn parse_c11_targets(yaml: &str) -> Vec<C11Target> {
    let mut out: Vec<C11Target> = Vec::new();
    for line in yaml.lines() {
        let t = line.trim();
        if let Some(v) = t.strip_prefix("- target:") {
            out.push(C11Target {
                target: unquote(v),
                ..C11Target::default()
            });
            continue;
        }
        let Some(cur) = out.last_mut() else {
            continue;
        };
        if let Some(v) = t.strip_prefix("cc:") {
            cur.cc = unquote(v);
        } else if let Some(v) = t.strip_prefix("version_min:") {
            cur.version_min = unquote(v);
        } else if let Some(v) = t.strip_prefix("pin:") {
            cur.pin = Some(unquote(v));
        } else if let Some(v) = t.strip_prefix("sha256:") {
            cur.sha256 = Some(unquote(v));
        }
    }
    out
}

/// Report targets without a 64-hex digest or an explicit `host-dev` marker.
pub fn c11_pin_errors(targets: &[C11Target]) -> Vec<String> {
    let mut errors = Vec::new();
    for t in targets {
        let digest = t
            .sha256
            .as_deref()
            .is_some_and(|d| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit()));
        let host_dev = t.pin.as_deref() == Some(HOST_DEV);
        if !digest && !host_dev {
            errors.push(format!(
                ".srx/c11-toolchains.yaml: target '{}' needs a 64-hex `sha256` or `pin: \"{HOST_DEV}\"`.",
                t.target
            ));
        }
    }
    errors
}

/// Extract the first `N.N[.N]` token from a compiler banner line.
pub fn cc_version(banner: &str) -> Option<String> {
    banner
        .split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ','))
        .filter(|tok| tok.contains('.'))
        .find(|tok| {
            let parts: Vec<&str> = tok.split('.').collect();
            (2..=4).contains(&parts.len())
                && parts
                    .iter()
                    .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        })
        .map(str::to_owned)
}

/// Compare dotted numeric versions. Missing components count as zero.
pub fn version_at_least(found: &str, min: &str) -> bool {
    let nums = |v: &str| -> Vec<u64> {
        v.split('.')
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect()
    };
    let (a, b) = (nums(found), nums(min));
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (
            a.get(i).copied().unwrap_or(0),
            b.get(i).copied().unwrap_or(0),
        );
        if x != y {
            return x > y;
        }
    }
    true
}

fn read(repo_root: &Path, rel: &str) -> Result<String, String> {
    read_regular_utf8_capped(&repo_root.join(rel), MAX_FILE_BYTES)
        .map_err(|e| format!("Failed reading {rel}: {e}"))
}

fn workspace_msrv(root_cargo: &str) -> Option<String> {
    root_cargo.lines().find_map(|l| {
        let rest = l.trim().strip_prefix("rust-version")?.trim_start();
        rest.strip_prefix('=').map(unquote)
    })
}

/// Fail on any toolchain pin drift.
pub fn check(repo_root: &Path) -> Result<(), String> {
    let mut errors = Vec::new();
    let pinned = pinned_rust(&read(repo_root, "rust-toolchain.toml")?)?;

    if let Some(msrv) = workspace_msrv(&read(repo_root, "Cargo.toml")?)
        && !version_at_least(&pinned, &msrv)
    {
        errors.push(format!(
            "rust-toolchain.toml: pinned {pinned} is older than workspace rust-version {msrv}."
        ));
    }

    let wf_dir = repo_root.join(".github/workflows");
    let mut workflows = crate::collect_files_with_ext(&wf_dir, "yml")?;
    workflows.extend(crate::collect_files_with_ext(&wf_dir, "yaml")?);
    workflows.sort();
    for path in workflows {
        let rel = path
            .strip_prefix(repo_root)
            .map(to_posix)
            .unwrap_or_else(|_| to_posix(&path));
        let text = read_regular_utf8_capped(&path, MAX_FILE_BYTES)
            .map_err(|e| format!("Failed reading {rel}: {e}"))?;
        errors.extend(workflow_drift(&rel, &text, &pinned));
    }

    let targets = parse_c11_targets(&read(repo_root, ".srx/c11-toolchains.yaml")?);
    if targets.is_empty() {
        errors.push(".srx/c11-toolchains.yaml: no targets.".to_owned());
    }
    errors.extend(c11_pin_errors(&targets));

    if !errors.is_empty() {
        return Err(format!(
            "toolchain check failed with {} error(s):\n  - {}",
            errors.len(),
            errors.join("\n  - ")
        ));
    }
    println!(
        "OK: toolchain check passed (Rust {pinned}, {} C11 targets).",
        targets.len()
    );
    Ok(())
}

fn yaml_safe(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_control())
        .map(|c| if matches!(c, '"' | '\\') { '\'' } else { c })
        .take(MAX_BANNER_CHARS)
        .collect()
}

/// First non-empty output line of `<program> <args>`, from stdout or stderr.
fn first_line(repo_root: &Path, program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program)
        .current_dir(repo_root)
        .args(args)
        .output()
        .ok()?;
    let text = if out.stdout.is_empty() {
        out.stderr
    } else {
        out.stdout
    };
    String::from_utf8_lossy(&text)
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(yaml_safe)
}

fn rustc_field(verbose: &str, key: &str) -> String {
    verbose
        .lines()
        .find_map(|l| l.strip_prefix(key))
        .map(|v| yaml_safe(v.trim()))
        .unwrap_or_else(|| "unknown".to_owned())
}

/// Render a YAML record of the pinned and actual toolchain versions.
pub fn record(repo_root: &Path) -> Result<String, String> {
    let pinned = pinned_rust(&read(repo_root, "rust-toolchain.toml")?)?;
    let targets = parse_c11_targets(&read(repo_root, ".srx/c11-toolchains.yaml")?);
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_owned());
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let verbose = Command::new(&rustc)
        .current_dir(repo_root)
        .arg("-vV")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    let rustc_line = verbose
        .lines()
        .next()
        .map(yaml_safe)
        .unwrap_or_else(|| "not-found".to_owned());
    let host = rustc_field(&verbose, "host:");
    let policy = if targets.iter().all(|t| t.pin.as_deref() == Some(HOST_DEV)) {
        HOST_DEV
    } else if targets
        .iter()
        .all(|t| t.sha256.is_some() && t.pin.is_none())
    {
        "digest"
    } else {
        "mixed"
    };

    let mut out = String::new();
    out.push_str("# Prangri toolchain record. Generated by `cargo xtask toolchain record`.\n");
    out.push_str("schema_version: 1\n");
    out.push_str(&format!("rust_pinned: \"{pinned}\"\n"));
    out.push_str(&format!("rustc: \"{rustc_line}\"\n"));
    out.push_str(&format!(
        "rustc_commit: \"{}\"\n",
        rustc_field(&verbose, "commit-hash:")
    ));
    out.push_str(&format!("rustc_host: \"{host}\"\n"));
    out.push_str(&format!(
        "rust_matches_pin: {}\n",
        rustc_field(&verbose, "release:") == pinned
    ));
    let cargo_line = first_line(repo_root, &cargo, &["-V"]).unwrap_or_else(|| "not-found".into());
    out.push_str(&format!("cargo: \"{cargo_line}\"\n"));
    out.push_str(&format!("c11_pin_policy: \"{policy}\"\n"));
    out.push_str("c11:\n");
    let mut seen: Vec<&str> = Vec::new();
    for t in &targets {
        if t.cc.is_empty() || seen.contains(&t.cc.as_str()) {
            continue;
        }
        seen.push(&t.cc);
        let banner = first_line(repo_root, &t.cc, &["--version"]);
        let version = banner
            .as_deref()
            .and_then(cc_version)
            .unwrap_or_else(|| "not-found".to_owned());
        out.push_str(&format!("  - cc: \"{}\"\n", yaml_safe(&t.cc)));
        out.push_str(&format!("    version: \"{version}\"\n"));
        out.push_str(&format!(
            "    banner: \"{}\"\n",
            banner.unwrap_or_else(|| "not-found".to_owned())
        ));
        if let Some(host_t) = targets.iter().find(|h| h.target == host && h.cc == t.cc) {
            let meets = version != "not-found" && version_at_least(&version, &host_t.version_min);
            out.push_str(&format!(
                "    host_version_min: \"{}\"\n",
                yaml_safe(&host_t.version_min)
            ));
            out.push_str(&format!("    meets_host_min: {meets}\n"));
        }
    }
    Ok(out)
}

/// Dispatch `toolchain check` and `toolchain record [--out <path>]`.
pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match refs.as_slice() {
        ["check"] => check(repo_root),
        ["record"] => {
            print!("{}", record(repo_root)?);
            Ok(())
        }
        ["record", "--out", path] => {
            let text = record(repo_root)?;
            write_record(Path::new(path), &text)?;
            println!("OK: wrote toolchain record to {path}.");
            Ok(())
        }
        _ => Err(
            "Usage: cargo xtask toolchain check | cargo xtask toolchain record [--out <path>]"
                .to_owned(),
        ),
    }
}

fn write_record(path: &Path, text: &str) -> Result<(), String> {
    crate::fsio::write_regular_atomic_nofollow(path, text.as_bytes())
}

#[cfg(all(test, unix))]
mod tests {
    use super::write_record;
    use std::fs;
    use std::os::unix::fs::symlink;

    #[test]
    fn write_record_rejects_symlink_target_and_parent() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!("pn-xtask-toolchain-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let real = dir.join("real");
        fs::create_dir_all(&real).map_err(|e| e.to_string())?;
        let target = real.join("rec.yaml");
        write_record(&target, "schema_version: 1\n")?;
        assert_eq!(
            fs::read_to_string(&target).map_err(|e| e.to_string())?,
            "schema_version: 1\n"
        );

        let link_file = real.join("link.yaml");
        symlink(&target, &link_file).map_err(|e| e.to_string())?;
        assert!(write_record(&link_file, "evil").is_err());

        let link_dir = dir.join("link_dir");
        symlink(&real, &link_dir).map_err(|e| e.to_string())?;
        assert!(write_record(&link_dir.join("out.yaml"), "evil").is_err());

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
