//! Zero-dependency pure-Rust release pipeline for Prangri (`dist`, `smoke`, `assemble`, `verify`).

use crate::sha256::sha256_file;
use std::collections::BTreeMap;
use std::env;
use std::fs::{self, DirEntry};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
#[cfg(test)]
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

mod assemble;
mod dist;
mod fsio;
mod smoke;

pub use assemble::{
    Artifact, assemble_dir, channel_for_release, release_tag_for_version, render_homebrew_formula,
    render_scoop_manifest, resolve_release_tag, verify_dir,
};
use assemble::{cmd_assemble, cmd_verify};
use dist::cmd_dist;
pub use dist::{
    SHIPPED_ABI_HEADERS, TOOLCHAIN_RECORD_FILE, bundle_toolchain_record,
    check_bundle_toolchain_record, check_shipped_headers, copy_abi_headers,
};
#[cfg(all(test, unix))]
use dist::{create_tar_gz, header_file_name};
use fsio::{
    ensure_safe_dir_nofollow, is_real_dir, is_real_file, open_regular_nofollow,
    prepare_archive_output, read_dir_bounded, read_regular_bytes_capped, read_regular_utf8_capped,
    remove_regular_dir_if_exists, write_atomic_nofollow,
};
use smoke::cmd_smoke;
#[cfg(all(test, unix))]
use smoke::validate_tar_entries;
#[cfg(test)]
use smoke::{validate_archive_entry_path, validate_zip_entries};

const REPO_URL: &str = "https://github.com/Tantrh/prangri";
const PENDING: &str = "<SHA256_PENDING>";
const RELEASE_BINS: &[&str] = &["srx-sbc", "srx-gui"];
pub const PUBLISH_ORDER: &[&str] = &[
    "pn-core",
    "pn-layout",
    "pn-sbc",
    "pn-platform",
    "pn-render",
    "pn-seam",
    "pn-web",
    "pn-widgets",
    "pn-desktop",
    "pn-kit",
];
const STANDALONE_PUBLISH_CRATES: &[&str] = &["pn-desktop", "pn-kit"];
const DESKTOP_RELEASE_BIN: &str = "pn-gui";
const MAX_RELEASE_META_BYTES: u64 = 4 * 1024 * 1024;
const MAX_RELEASE_EXEC_BYTES: u64 = 512 * 1024 * 1024;
const MAX_DIR_ENTRIES: usize = 4096;

fn cargo_target_dir(default: PathBuf) -> PathBuf {
    env::var_os("CARGO_TARGET_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or(default)
}

fn is_safe_artifact_filename(name: &str) -> bool {
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains('\0') {
        return false;
    }
    let mut comps = Path::new(name).components();
    matches!(comps.next(), Some(Component::Normal(_))) && comps.next().is_none()
}

pub fn channel_for_version(version: &str) -> &'static str {
    if version.contains("-alpha.") {
        "alpha"
    } else if version.contains("-beta.") {
        "beta"
    } else if version.contains("-rc.") {
        "rc"
    } else {
        "stable"
    }
}

pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let Some(sub) = args.first().map(String::as_str) else {
        print_usage();
        return Err("Missing release subcommand.".to_owned());
    };
    match sub {
        "dist" => cmd_dist(repo_root, &args[1..]),
        "smoke" => cmd_smoke(&args[1..]),
        "assemble" => cmd_assemble(repo_root, &args[1..]),
        "verify" => cmd_verify(&args[1..]),
        "publish-check" => cmd_publish_check(repo_root, &args[1..]),
        "-h" | "--help" | "help" => {
            print_usage();
            Ok(())
        }
        other => {
            print_usage();
            Err(format!("Unknown release subcommand '{other}'."))
        }
    }
}

fn print_usage() {
    println!("Usage: cargo xtask release <dist|smoke|assemble|verify|publish-check> [args]");
    println!("  dist --triple <t> [--profile dist|release] [--out <dir>]");
    println!("  smoke --archive <path>");
    println!("  assemble [--out <dir>]");
    println!("  verify [--out <dir>] [--signers <path> --principal <id>]");
    println!("  publish-check [--package-list]");
}

fn next_val<'a>(args: &'a [String], idx: &mut usize, flag: &str) -> Result<&'a str, String> {
    *idx += 1;
    args.get(*idx)
        .map(String::as_str)
        .ok_or_else(|| format!("{flag} requires a value."))
}

fn resolve_abs(path: &Path) -> Result<PathBuf, String> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    let cwd = env::current_dir().map_err(|e| format!("Cannot read cwd: {e}"))?;
    Ok(cwd.join(path))
}

fn is_bidi_control(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

fn validate_version(version: &str) -> Result<(), String> {
    if version.is_empty()
        || version
            .chars()
            .any(|c| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+')))
    {
        return Err(format!("Invalid release version '{version}'."));
    }
    Ok(())
}

fn validate_triple(triple: &str) -> Result<(), String> {
    if triple.is_empty()
        || triple.starts_with('-')
        || triple
            .chars()
            .any(|c| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_')))
    {
        return Err(format!("Invalid target triple '{triple}'."));
    }
    Ok(())
}

fn run_cmd(mut cmd: Command, label: &str) -> Result<(), String> {
    let status = cmd
        .status()
        .map_err(|e| format!("Failed to execute {label}: {e}"))?;
    if !status.success() {
        return Err(format!("{label} exited with status {status}."));
    }
    Ok(())
}

fn host_triple() -> String {
    match (env::consts::ARCH, env::consts::OS) {
        ("aarch64", "macos") => "aarch64-apple-darwin".to_owned(),
        ("x86_64", "macos") => "x86_64-apple-darwin".to_owned(),
        ("x86_64", "linux") => "x86_64-unknown-linux-gnu".to_owned(),
        ("aarch64", "linux") => "aarch64-unknown-linux-gnu".to_owned(),
        ("x86_64", "windows") => "x86_64-pc-windows-msvc".to_owned(),
        ("aarch64", "windows") => "aarch64-pc-windows-msvc".to_owned(),
        (a, o) => format!("{a}-unknown-{o}"),
    }
}

fn copy_exec(src: &Path, dst: &Path, is_win: bool) -> Result<(), String> {
    let bytes = read_regular_bytes_capped(src, MAX_RELEASE_EXEC_BYTES)?;
    write_atomic_nofollow(dst, &bytes)?;
    #[cfg(unix)]
    if !is_win {
        use std::os::unix::fs::PermissionsExt;
        let file = open_regular_nofollow(dst)?;
        let meta = file
            .metadata()
            .map_err(|e| format!("Cannot stat {}: {e}", dst.display()))?;
        if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
            return Err(format!(
                "Refusing to chmod symlink or non-regular file '{}'",
                dst.display()
            ));
        }
        let mut perms = meta.permissions();
        perms.set_mode(0o755);
        file.set_permissions(perms)
            .map_err(|e| format!("Cannot chmod {}: {e}", dst.display()))?;
    }
    #[cfg(not(unix))]
    let _ = is_win;
    Ok(())
}

fn extract_toml_section<'a>(text: &'a str, header: &str) -> Vec<&'a str> {
    let mut in_section = false;
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_section = trimmed == header;
            continue;
        }
        if in_section && !trimmed.is_empty() && !trimmed.starts_with('#') {
            out.push(trimmed);
        }
    }
    out
}

fn extract_quoted_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let idx = line.find(key)?;
    let rest = &line[idx + key.len()..];
    let eq = rest.strip_prefix('=')?.trim_start();
    let after_open = eq.strip_prefix('"')?;
    let end = after_open.find('"')?;
    Some(&after_open[..end])
}

/// Validates metadata, READMEs, `publish` guard, versions, and strict topological publish order.
pub fn check_publish_order(repo_root: &Path) -> Result<String, String> {
    let version = read_regular_utf8_capped(&repo_root.join("VERSION"), 128)?
        .trim()
        .to_owned();
    validate_version(&version)?;

    let mut errors = Vec::new();
    let root_toml =
        read_regular_utf8_capped(&repo_root.join("Cargo.toml"), MAX_RELEASE_META_BYTES)?;
    let ws_pkg = extract_toml_section(&root_toml, "[workspace.package]");
    for required in [
        format!("version = \"{version}\""),
        "license = \"Apache-2.0\"".to_owned(),
        format!("repository = \"{REPO_URL}\""),
        "homepage = \"https://prangri.dev\"".to_owned(),
    ] {
        if !ws_pkg.contains(&required.as_str()) {
            errors.push(format!(
                "Cargo.toml [workspace.package] missing '{required}'."
            ));
        }
    }

    for (idx, crate_name) in PUBLISH_ORDER.iter().enumerate() {
        let crate_dir = repo_root.join("crates").join(crate_name);
        let manifest_path = crate_dir.join("Cargo.toml");
        let manifest = match read_regular_utf8_capped(&manifest_path, MAX_RELEASE_META_BYTES) {
            Ok(text) => text,
            Err(err) => {
                errors.push(format!("crates/{crate_name}/Cargo.toml: {err}"));
                continue;
            }
        };
        let readme_path = crate_dir.join("README.md");
        if !is_real_file(&readme_path) {
            errors.push(format!(
                "crates/{crate_name}/README.md must exist as a regular non-symlink file."
            ));
        }

        let pkg = extract_toml_section(&manifest, "[package]");
        let is_standalone = STANDALONE_PUBLISH_CRATES.contains(crate_name);
        let doc_url = format!("documentation = \"https://docs.rs/{crate_name}\"");
        let expected_name = format!("name = \"{crate_name}\"");
        for req in [
            expected_name.as_str(),
            "readme = \"README.md\"",
            doc_url.as_str(),
        ] {
            if !pkg.contains(&req) {
                errors.push(format!(
                    "crates/{crate_name}/Cargo.toml [package] missing '{req}'."
                ));
            }
        }
        for prefix in ["description = \"", "keywords = [", "categories = ["] {
            if !pkg.iter().any(|l| l.starts_with(prefix)) {
                errors.push(format!(
                    "crates/{crate_name}/Cargo.toml [package] missing '{prefix}...'."
                ));
            }
        }
        if is_standalone {
            let ver_line = format!("version = \"{version}\"");
            let repo_line = format!("repository = \"{REPO_URL}\"");
            for req in [
                ver_line.as_str(),
                "license = \"Apache-2.0\"",
                repo_line.as_str(),
                "homepage = \"https://prangri.dev\"",
            ] {
                if !pkg.contains(&req) {
                    errors.push(format!(
                        "crates/{crate_name}/Cargo.toml [package] missing '{req}'."
                    ));
                }
            }
        } else {
            for req in [
                "version.workspace = true",
                "license.workspace = true",
                "repository.workspace = true",
                "homepage.workspace = true",
            ] {
                if !pkg.contains(&req) {
                    errors.push(format!(
                        "crates/{crate_name}/Cargo.toml [package] missing '{req}'."
                    ));
                }
            }
        }

        let has_publish_false = pkg.contains(&"publish = false");
        if version == "0.0.1" && !has_publish_false {
            errors.push(format!(
                "crates/{crate_name}/Cargo.toml must keep publish = false while VERSION is 0.0.1."
            ));
        } else if version != "0.0.1" && has_publish_false {
            errors.push(format!(
                "crates/{crate_name}/Cargo.toml must remove publish = false for release VERSION {version}."
            ));
        }

        for section in ["[dependencies]", "[dev-dependencies]"] {
            for line in extract_toml_section(&manifest, section) {
                let Some(raw_dep) = line.split('=').next().map(str::trim) else {
                    continue;
                };
                if !raw_dep.starts_with("pn-") {
                    continue;
                }
                let Some(path_val) = extract_quoted_value(line, "path ")
                    .or_else(|| extract_quoted_value(line, "path"))
                else {
                    continue;
                };
                let dep_name = path_val
                    .strip_prefix("../")
                    .unwrap_or(path_val)
                    .trim_end_matches('/');
                match PUBLISH_ORDER.iter().position(|c| *c == dep_name) {
                    Some(dep_idx) if dep_idx < idx => {}
                    Some(dep_idx) => errors.push(format!(
                        "crates/{crate_name}/Cargo.toml {section} depends on '{dep_name}' (slot {}) before its own slot {}.",
                        dep_idx + 1,
                        idx + 1
                    )),
                    None => errors.push(format!(
                        "crates/{crate_name}/Cargo.toml {section} depends on unpublished crate '{dep_name}'."
                    )),
                }
                let dep_ver = extract_quoted_value(line, "version ")
                    .or_else(|| extract_quoted_value(line, "version"));
                if dep_ver != Some(version.as_str()) {
                    errors.push(format!(
                        "crates/{crate_name}/Cargo.toml {section} '{raw_dep}' must pin version = \"{version}\"."
                    ));
                }
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    Ok(version)
}

fn cmd_publish_check(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let mut run_pkg_list = false;
    for arg in args {
        match arg.as_str() {
            "--package-list" => run_pkg_list = true,
            other => return Err(format!("Unknown release publish-check argument '{other}'.")),
        }
    }
    let version = check_publish_order(repo_root)?;
    if run_pkg_list {
        for crate_name in PUBLISH_ORDER {
            let mut cmd = Command::new("cargo");
            cmd.current_dir(repo_root)
                .args(["package", "--list", "--allow-dirty"]);
            if STANDALONE_PUBLISH_CRATES.contains(crate_name) {
                cmd.args([
                    "--manifest-path",
                    &format!("crates/{crate_name}/Cargo.toml"),
                ]);
            } else {
                cmd.args(["-p", crate_name]);
            }
            let out = cmd.output().map_err(|e| {
                format!("Failed running cargo package --list for {crate_name}: {e}")
            })?;
            if !out.status.success() {
                return Err(format!(
                    "cargo package --list failed for {crate_name} (status {}).",
                    out.status
                ));
            }
            let listing = String::from_utf8_lossy(&out.stdout);
            if !listing.lines().any(|l| l.trim() == "README.md") {
                return Err(format!(
                    "cargo package --list for {crate_name} is missing README.md."
                ));
            }
        }
    }
    println!(
        "OK: release publish-check passed ({} crates, VERSION={version}, order verified).",
        PUBLISH_ORDER.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests;
