//! `cargo xtask version set|check`: one-pass SemVer bump and drift check.
//!
//! Version sites:
//! * `VERSION`.
//! * Every `Cargo.toml`: `[package]` / `[workspace.package]` `version`, and
//!   inline path dependency `version` keys in `*dependencies` tables.
//! * Every `Cargo.lock`: local `pn-*` packages without a `source` key.
//! * Every authored Markdown doc (`.md`, `.mdc`): the `**Version:**` header
//!   field and the `SemVer from `VERSION` (`X`)` pointer.
//! * Fixed metadata keys in `.srx/abi-golden.yaml`,
//!   `.srx/reference-facts.yaml`, and `.srx/ste-glossary.toml`.
//! * Every `sn.toml` `[package]` version and `sn.lock` `package_version`.
//!   Each lock `manifest_sha256` follows the new `sn.toml` bytes.
//! * `vX.Y.Z` tokens in the brand copy lines of `brand/narrative.yaml`
//!   and `brand/VOICE.md`.
//! * The `publish = false` guard of each crate in the publish order
//!   (`ADR-0016`). The guard exists only at [`UNPUBLISHED_VERSION`].

use crate::{read_regular_utf8_capped, read_version, release, sha256, to_posix};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_DEPTH: usize = 32;
const MAX_ENTRIES: usize = 65_536;
const HEADER_WINDOW_LINES: usize = 30;
const SEMVER_POINTER: &str = "SemVer from `VERSION` (`";
const PUBLISH_GUARD: &str = "publish = false";
/// The only version at which the publish-order crates stay unpublished.
pub const UNPUBLISHED_VERSION: &str = "0.0.1";
const SKIP_DIRS: &[&str] = &[
    "target",
    ".git",
    "dist",
    "drafts",
    "node_modules",
    "learn-scratch",
    "research-cache",
    "mutants.out",
];
const METADATA: &[(&str, FileKind)] = &[
    (".srx/abi-golden.yaml", FileKind::YamlKey("pn_version")),
    (".srx/reference-facts.yaml", FileKind::YamlKey("version")),
    (".srx/ste-glossary.toml", FileKind::TomlTopKey("version")),
    (
        "brand/narrative.yaml",
        FileKind::Prose(&["meta_description:", "github_description:", "tagline:"]),
    ),
    (
        "brand/VOICE.md",
        FileKind::MarkdownProse(&[
            "| `og_description`",
            "| `bio_x`",
            "| `bio_linkedin_about`",
            "| `bio_github`",
            "* **Current status:**",
        ]),
    ),
];

/// File classes that carry version sites.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Manifest,
    Lockfile,
    Markdown,
    YamlKey(&'static str),
    TomlTopKey(&'static str),
    /// `vX.Y.Z` tokens on lines that start with one of the prefixes.
    Prose(&'static [&'static str]),
    /// [`FileKind::Markdown`] sites plus [`FileKind::Prose`] sites.
    MarkdownProse(&'static [&'static str]),
}

fn parse_num(part: &str) -> Result<(), String> {
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("'{part}' is not a decimal number"));
    }
    if part.len() > 1 && part.starts_with('0') {
        return Err(format!("'{part}' has a leading zero"));
    }
    if part.len() > 9 {
        return Err(format!("'{part}' exceeds 9 digits"));
    }
    Ok(())
}

/// Validate `MAJOR.MINOR.PATCH` with an optional `-alpha.N`, `-beta.N`, or `-rc.N`.
pub fn parse_semver(raw: &str) -> Result<(), String> {
    let fail = |why: String| {
        Err(format!(
            "invalid version {raw:?}: {why}. Use MAJOR.MINOR.PATCH[-alpha.N|-beta.N|-rc.N]."
        ))
    };
    if !raw.is_ascii() || raw.len() > 64 {
        return fail("non-ASCII or longer than 64 bytes".to_owned());
    }
    let (core, pre) = match raw.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (raw, None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() != 3 {
        return fail("core must have three parts".to_owned());
    }
    for p in parts {
        if let Err(e) = parse_num(p) {
            return fail(e);
        }
    }
    if let Some(pre) = pre {
        let Some((label, n)) = pre.split_once('.') else {
            return fail("prerelease needs a number".to_owned());
        };
        if !matches!(label, "alpha" | "beta" | "rc") {
            return fail(format!(
                "prerelease label '{label}' is not alpha, beta, or rc"
            ));
        }
        if let Err(e) = parse_num(n) {
            return fail(e);
        }
    }
    Ok(())
}

/// Byte range of the first `"value"` after `key` `=` in `line`.
fn quoted_value_after_key(line: &str, key: &str) -> Option<(usize, usize)> {
    let mut search = 0;
    while let Some(off) = line[search..].find(key) {
        let start = search + off;
        let before_ok = start == 0
            || !line[..start]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'));
        let rest = &line[start + key.len()..];
        let trimmed = rest.trim_start();
        if before_ok && let Some(after_eq) = trimmed.strip_prefix('=') {
            let after_eq_trim = after_eq.trim_start();
            if let Some(val) = after_eq_trim.strip_prefix('"') {
                let val_start = line.len() - val.len();
                let end = val.find('"')?;
                return Some((val_start, val_start + end));
            }
            return None;
        }
        search = start + key.len();
    }
    None
}

fn section_of(trimmed: &str) -> Option<String> {
    if !trimmed.starts_with('[') {
        return None;
    }
    let inner = trimmed.trim_start_matches('[');
    let end = inner.find(']')?;
    Some(inner[..end].trim().to_owned())
}

/// Byte ranges of the SemVer part of each `vX.Y.Z[-pre.N]` token in `line`.
fn v_tokens(line: &str) -> Vec<(usize, usize)> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    for (i, _) in line.match_indices('v') {
        if i > 0 && bytes[i - 1].is_ascii_alphanumeric() {
            continue;
        }
        let start = i + 1;
        let len = bytes[start..]
            .iter()
            .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'))
            .count();
        let token = line[start..start + len].trim_end_matches(['.', '-']);
        if parse_semver(token).is_ok() {
            out.push((start, start + token.len()));
        }
    }
    out
}

/// Return `(line_index, value_byte_range)` for every version site in `text`.
fn sites(kind: FileKind, text: &str) -> Vec<(usize, (usize, usize))> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out = Vec::new();
    match kind {
        FileKind::Manifest => {
            let mut section = String::new();
            for (i, line) in lines.iter().enumerate() {
                let t = line.trim_start();
                if let Some(s) = section_of(t) {
                    section = s;
                    continue;
                }
                if t.starts_with('#') {
                    continue;
                }
                let indent = line.len() - t.len();
                if section == "package" || section == "workspace.package" {
                    if t.starts_with("version")
                        && t["version".len()..].trim_start().starts_with('=')
                        && let Some((a, b)) = quoted_value_after_key(t, "version")
                    {
                        out.push((i, (indent + a, indent + b)));
                    }
                } else if section.ends_with("dependencies")
                    && t.contains('{')
                    && quoted_value_after_key(t, "path").is_some()
                    && let Some((a, b)) = quoted_value_after_key(t, "version")
                {
                    out.push((i, (indent + a, indent + b)));
                }
            }
        }
        FileKind::Lockfile => {
            let mut block_start: Option<usize> = None;
            let mut blocks = Vec::new();
            for (i, line) in lines.iter().enumerate() {
                if line.trim() == "[[package]]" {
                    if let Some(s) = block_start {
                        blocks.push((s, i));
                    }
                    block_start = Some(i);
                } else if line.starts_with('[')
                    && let Some(s) = block_start.take()
                {
                    blocks.push((s, i));
                }
            }
            if let Some(s) = block_start {
                blocks.push((s, lines.len()));
            }
            for (s, e) in blocks {
                let block = &lines[s..e];
                let local_pn = block.iter().any(|l| {
                    quoted_value_after_key(l, "name")
                        .is_some_and(|(a, b)| l.starts_with("name") && l[a..b].starts_with("pn-"))
                }) && !block.iter().any(|l| l.starts_with("source"));
                if !local_pn {
                    continue;
                }
                for (j, l) in block.iter().enumerate() {
                    if l.starts_with("version")
                        && let Some(r) = quoted_value_after_key(l, "version")
                    {
                        out.push((s + j, r));
                        break;
                    }
                }
            }
        }
        FileKind::Markdown => {
            let mut start = 0;
            if lines.first().is_some_and(|l| l.trim_end() == "---")
                && let Some(end) = lines.iter().skip(1).position(|l| l.trim_end() == "---")
            {
                start = end + 2;
            }
            let window_end = (start + HEADER_WINDOW_LINES).min(lines.len());
            for (i, line) in lines.iter().enumerate() {
                if (start..window_end).contains(&i) {
                    let t = line.trim_start();
                    let t2 = t
                        .strip_prefix("* ")
                        .or_else(|| t.strip_prefix("- "))
                        .unwrap_or(t);
                    if let Some(rest) = t2.strip_prefix("**Version:**") {
                        let rest_t = rest.trim_start();
                        if let Some(val) = rest_t.strip_prefix('`')
                            && let Some(end) = val.find('`')
                        {
                            let a = line.len() - val.len();
                            out.push((i, (a, a + end)));
                            continue;
                        }
                    }
                }
                if let Some(off) = line.find(SEMVER_POINTER) {
                    let a = off + SEMVER_POINTER.len();
                    if let Some(end) = line[a..].find('`') {
                        out.push((i, (a, a + end)));
                    }
                }
            }
        }
        FileKind::YamlKey(key) => {
            let prefix = format!("{key}:");
            for (i, line) in lines.iter().enumerate() {
                if let Some(rest) = line.strip_prefix(&prefix) {
                    let v = rest.trim();
                    let a0 = line.len() - rest.trim_start().len();
                    if let Some(inner) = v.strip_prefix('"')
                        && let Some(end) = inner.find('"')
                    {
                        out.push((i, (a0 + 1, a0 + 1 + end)));
                    } else if !v.is_empty() {
                        out.push((i, (a0, a0 + v.len())));
                    }
                }
            }
        }
        FileKind::TomlTopKey(key) => {
            for (i, line) in lines.iter().enumerate() {
                if line.trim_start().starts_with('[') {
                    break;
                }
                if line.starts_with(key)
                    && line[key.len()..].trim_start().starts_with('=')
                    && let Some(r) = quoted_value_after_key(line, key)
                {
                    out.push((i, r));
                }
            }
        }
        FileKind::Prose(prefixes) => {
            for (i, line) in lines.iter().enumerate() {
                let t = line.trim_start();
                if prefixes.iter().any(|p| t.starts_with(p)) {
                    out.extend(v_tokens(line).into_iter().map(|r| (i, r)));
                }
            }
        }
        FileKind::MarkdownProse(prefixes) => {
            out = sites(FileKind::Markdown, text);
            out.extend(sites(FileKind::Prose(prefixes), text));
        }
    }
    out
}

/// Return `(1-based line, value)` for every version site in `text`.
pub fn values(kind: FileKind, text: &str) -> Vec<(usize, String)> {
    let lines: Vec<&str> = text.split('\n').collect();
    sites(kind, text)
        .into_iter()
        .map(|(i, (a, b))| (i + 1, lines[i][a..b].to_owned()))
        .collect()
}

/// Replace every version site in `text` with `new`.
pub fn rewrite(kind: FileKind, text: &str, new: &str) -> String {
    let found = sites(kind, text);
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    // Reverse order keeps the earlier byte ranges of a line valid.
    for (i, (a, b)) in found.into_iter().rev() {
        let line = &lines[i];
        lines[i] = format!("{}{new}{}", &line[..a], &line[b..]);
    }
    lines.join("\n")
}

/// Add `publish = false` to `[package]` at [`UNPUBLISHED_VERSION`], else remove it.
///
/// The restored line follows `categories`, so a bump and its reverse are byte-identical.
pub fn publish_guard(text: &str, version: &str) -> String {
    let mut lines: Vec<&str> = text.split('\n').collect();
    let Some(head) = lines.iter().position(|l| l.trim() == "[package]") else {
        return text.to_owned();
    };
    let end = lines
        .iter()
        .skip(head + 1)
        .position(|l| l.trim_start().starts_with('['))
        .map_or(lines.len(), |n| head + 1 + n);
    let guard = (head + 1..end).find(|&i| lines[i].trim() == PUBLISH_GUARD);
    match (version == UNPUBLISHED_VERSION, guard) {
        (true, None) => {
            let after = (head + 1..end)
                .find(|&i| lines[i].starts_with("categories") && lines[i].trim_end().ends_with(']'))
                .or_else(|| (head..end).rev().find(|&i| !lines[i].trim().is_empty()))
                .unwrap_or(head);
            lines.insert(after + 1, PUBLISH_GUARD);
        }
        (false, Some(i)) => {
            lines.remove(i);
        }
        _ => {}
    }
    lines.join("\n")
}

/// Byte range of the `manifest_sha256` value, with its 1-based line number.
fn locked_manifest_hash(lock: &str) -> Option<(usize, usize, usize)> {
    let mut offset = 0;
    for (i, line) in lock.split('\n').enumerate() {
        if line.starts_with("manifest_sha256")
            && let Some((a, b)) = quoted_value_after_key(line, "manifest_sha256")
        {
            return Some((i + 1, offset + a, offset + b));
        }
        offset += line.len() + 1;
    }
    None
}

/// Return `(lock_rel, lock_line, toml_rel)` for each stale `sn.lock` manifest hash.
fn stale_sn_locks(files: &Files) -> Vec<(String, usize, String)> {
    files
        .iter()
        .filter_map(|(lock_rel, (_, lock))| {
            let toml_rel = sn_manifest_of(lock_rel)?;
            let (_, toml) = files.get(&toml_rel)?;
            let (line, a, b) = locked_manifest_hash(lock)?;
            (lock[a..b] != sha256::sha256_hex(toml.as_bytes()))
                .then(|| (lock_rel.clone(), line, toml_rel))
        })
        .collect()
}

fn sn_manifest_of(lock_rel: &str) -> Option<String> {
    lock_rel
        .strip_suffix("sn.lock")
        .filter(|dir| dir.is_empty() || dir.ends_with('/'))
        .map(|dir| format!("{dir}sn.toml"))
}

fn walk(dir: &Path, depth: usize, seen: &mut usize, out: &mut Vec<PathBuf>) -> Result<(), String> {
    if depth > MAX_DEPTH {
        return Err(format!("recursion limit at '{}'", dir.display()));
    }
    let mut entries: Vec<_> = fs::read_dir(dir)
        .map_err(|e| format!("read_dir {}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        *seen += 1;
        if *seen > MAX_ENTRIES {
            return Err(format!("entry limit {MAX_ENTRIES} exceeded"));
        }
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        if crate::is_symlink_or_reparse(&meta) {
            continue;
        }
        if meta.is_dir() {
            if !SKIP_DIRS.contains(&name.as_str()) {
                walk(&path, depth + 1, seen, out)?;
            }
        } else if meta.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

fn classify(rel: &str) -> Option<FileKind> {
    if let Some((_, kind)) = METADATA.iter().find(|(p, _)| *p == rel) {
        return Some(*kind);
    }
    let name = rel.rsplit('/').next().unwrap_or(rel);
    match name {
        "Cargo.toml" | "sn.toml" => Some(FileKind::Manifest),
        "Cargo.lock" => Some(FileKind::Lockfile),
        "sn.lock" => Some(FileKind::TomlTopKey("package_version")),
        _ if name.ends_with(".md") || name.ends_with(".mdc") => Some(FileKind::Markdown),
        _ => None,
    }
}

type Files = BTreeMap<String, (FileKind, String)>;

/// Read every file of a class that can carry a version site.
fn collect(repo_root: &Path) -> Result<Files, String> {
    let mut paths = Vec::new();
    let mut seen = 0;
    walk(repo_root, 0, &mut seen, &mut paths)?;
    let mut out = Files::new();
    for path in paths {
        let rel = path
            .strip_prefix(repo_root)
            .map(to_posix)
            .unwrap_or_else(|_| to_posix(&path));
        let Some(kind) = classify(&rel) else {
            continue;
        };
        let text = read_regular_utf8_capped(&path, MAX_FILE_BYTES)
            .map_err(|e| format!("Failed reading '{rel}': {e}"))?;
        out.insert(rel, (kind, text));
    }
    Ok(out)
}

fn publish_manifests() -> impl Iterator<Item = String> {
    release::PUBLISH_ORDER
        .iter()
        .map(|name| format!("crates/{name}/Cargo.toml"))
}

/// Set every version site to `new`. With `dry_run`, report and write nothing.
pub fn set(repo_root: &Path, new: &str, dry_run: bool) -> Result<(), String> {
    parse_semver(new)?;
    let old = read_version(repo_root)?;
    let files = collect(repo_root)?;
    // Fail closed: a relock must not hide a manifest edit that nobody locked.
    if let Some((lock_rel, line, toml_rel)) = stale_sn_locks(&files).first() {
        return Err(format!(
            "{lock_rel}:{line}: manifest_sha256 does not match {toml_rel}. Run `srx-sn pkg-lock {toml_rel}` first."
        ));
    }
    let mut next: BTreeMap<&str, String> = files
        .iter()
        .map(|(rel, (kind, text))| (rel.as_str(), rewrite(*kind, text, new)))
        .collect();
    for rel in publish_manifests() {
        if let Some(text) = next.get_mut(rel.as_str()) {
            *text = publish_guard(text, new);
        }
    }
    for lock_rel in files.keys() {
        let Some(toml) = sn_manifest_of(lock_rel).and_then(|t| next.get(t.as_str())) else {
            continue;
        };
        let hash = sha256::sha256_hex(toml.as_bytes());
        if let Some(lock) = next.get_mut(lock_rel.as_str())
            && let Some((_, a, b)) = locked_manifest_hash(lock)
        {
            lock.replace_range(a..b, &hash);
        }
    }
    next.retain(|rel, text| files.get(*rel).is_some_and(|(_, old)| old != text));
    let version_changed = old != new;
    if dry_run {
        println!(
            "DRY RUN: version {old} -> {new}: {} file(s) plus VERSION would change.",
            next.len()
        );
        for rel in next.keys() {
            println!("  {rel}");
        }
        return Ok(());
    }
    for (rel, text) in &next {
        crate::fsio::write_regular_atomic_nofollow(&repo_root.join(rel), text.as_bytes())?;
    }
    if version_changed {
        crate::fsio::write_regular_atomic_nofollow(
            &repo_root.join("VERSION"),
            format!("{new}\n").as_bytes(),
        )?;
    }
    println!(
        "OK: version {old} -> {new}: updated {} file(s). Run `cargo xtask version check` and `cargo xtask docs check` next.",
        next.len() + usize::from(version_changed)
    );
    Ok(())
}

/// Fail when any version site disagrees with `VERSION`.
pub fn check(repo_root: &Path) -> Result<(), String> {
    let version = read_version(repo_root)?;
    parse_semver(&version)?;
    let mut errors = Vec::new();
    let mut count = 0usize;
    let files = collect(repo_root)?;
    for (rel, (kind, text)) in &files {
        for (line, value) in values(*kind, text) {
            count += 1;
            if value != version {
                errors.push(format!(
                    "{rel}:{line}: found '{value}', expected '{version}'"
                ));
            }
        }
    }
    for rel in publish_manifests() {
        if let Some((_, text)) = files.get(&rel)
            && publish_guard(text, &version) != *text
        {
            let want = if version == UNPUBLISHED_VERSION {
                "add"
            } else {
                "remove"
            };
            errors.push(format!(
                "{rel}: {want} '{PUBLISH_GUARD}' for version '{version}'"
            ));
        }
    }
    errors.extend(
        stale_sn_locks(&files)
            .into_iter()
            .map(|(lock, line, toml)| {
                format!(
                    "{lock}:{line}: manifest_sha256 does not match {toml}. Run `srx-sn pkg-lock {toml}`."
                )
            }),
    );
    if !errors.is_empty() {
        return Err(format!(
            "version check failed with {} drifted site(s). Run `cargo xtask version set {version}`:\n  - {}",
            errors.len(),
            errors.join("\n  - ")
        ));
    }
    println!("OK: version check passed ({count} sites, VERSION={version}).");
    Ok(())
}

/// Dispatch `version set <semver> [--dry-run]` and `version check`.
pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match refs.as_slice() {
        ["check"] => check(repo_root),
        ["set", v] => set(repo_root, v, false),
        ["set", v, "--dry-run"] | ["set", "--dry-run", v] => set(repo_root, v, true),
        _ => Err(
            "Usage: cargo xtask version check | cargo xtask version set <semver> [--dry-run]"
                .to_owned(),
        ),
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::set;
    use std::fs;
    use std::os::unix::fs::symlink;

    #[test]
    fn set_refuses_symlinked_version_file() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!("pn-xtask-version-sym-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let real = dir.join("real_version");
        fs::write(&real, "0.0.1\n").map_err(|e| e.to_string())?;
        symlink(&real, dir.join("VERSION")).map_err(|e| e.to_string())?;

        assert!(set(&dir, "0.0.2", false).is_err());
        assert_eq!(
            fs::read_to_string(&real).map_err(|e| e.to_string())?,
            "0.0.1\n"
        );

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
