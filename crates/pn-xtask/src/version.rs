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

use crate::{read_regular_utf8_capped, read_version, to_posix};
use std::fs;
use std::path::{Path, PathBuf};

const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_DEPTH: usize = 32;
const MAX_ENTRIES: usize = 65_536;
const HEADER_WINDOW_LINES: usize = 30;
const SEMVER_POINTER: &str = "SemVer from `VERSION` (`";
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
];

/// File classes that carry version sites.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Manifest,
    Lockfile,
    Markdown,
    YamlKey(&'static str),
    TomlTopKey(&'static str),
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
    for (i, (a, b)) in found {
        let line = &lines[i];
        lines[i] = format!("{}{new}{}", &line[..a], &line[b..]);
    }
    lines.join("\n")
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
        if meta.file_type().is_symlink() {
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
        "Cargo.toml" => Some(FileKind::Manifest),
        "Cargo.lock" => Some(FileKind::Lockfile),
        _ if name.ends_with(".md") || name.ends_with(".mdc") => Some(FileKind::Markdown),
        _ => None,
    }
}

/// Collect `(rel, kind, text)` for every file that carries a version site.
fn collect(repo_root: &Path) -> Result<Vec<(String, FileKind, String)>, String> {
    let mut paths = Vec::new();
    let mut seen = 0;
    walk(repo_root, 0, &mut seen, &mut paths)?;
    let mut out = Vec::new();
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
        if !sites(kind, &text).is_empty() {
            out.push((rel, kind, text));
        }
    }
    Ok(out)
}

/// Set every version site to `new`. With `dry_run`, report and write nothing.
pub fn set(repo_root: &Path, new: &str, dry_run: bool) -> Result<(), String> {
    parse_semver(new)?;
    let old = read_version(repo_root)?;
    let files = collect(repo_root)?;
    let mut changed = Vec::new();
    for (rel, kind, text) in &files {
        let next = rewrite(*kind, text, new);
        if next != *text {
            changed.push((rel.clone(), next));
        }
    }
    let version_changed = old != new;
    if dry_run {
        println!(
            "DRY RUN: version {old} -> {new}: {} file(s) plus VERSION would change.",
            changed.len()
        );
        for (rel, _) in &changed {
            println!("  {rel}");
        }
        return Ok(());
    }
    for (rel, next) in &changed {
        fs::write(repo_root.join(rel), next).map_err(|e| format!("Failed writing '{rel}': {e}"))?;
    }
    if version_changed {
        fs::write(repo_root.join("VERSION"), format!("{new}\n"))
            .map_err(|e| format!("Failed writing VERSION: {e}"))?;
    }
    println!(
        "OK: version {old} -> {new}: updated {} file(s). Run `cargo xtask version check` and `cargo xtask docs check` next.",
        changed.len() + usize::from(version_changed)
    );
    Ok(())
}

/// Fail when any version site disagrees with `VERSION`.
pub fn check(repo_root: &Path) -> Result<(), String> {
    let version = read_version(repo_root)?;
    parse_semver(&version)?;
    let mut errors = Vec::new();
    let mut count = 0usize;
    for (rel, kind, text) in collect(repo_root)? {
        for (line, value) in values(kind, &text) {
            count += 1;
            if value != version {
                errors.push(format!(
                    "{rel}:{line}: found '{value}', expected '{version}'"
                ));
            }
        }
    }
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
