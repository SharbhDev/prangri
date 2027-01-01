//! Documentation, header, link, Mermaid, arXiv, banned-token, STE prose, and version checks.

use crate::{collect_files_with_ext, read_version, to_posix};
use std::fs::{self, DirEntry, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

mod fsio;
mod inventory;
mod markdown;

use fsio::{
    is_real_dir, is_real_file, read_dir_bounded, read_regular_utf8_capped, write_atomic_nofollow,
};
pub use inventory::render_readme_inventory_block;
use inventory::{check_readme_inventory_sync, replace_sync_block};
pub use markdown::{check_dossier_frameworks, validate_markdown_doc};

const MAX_DOC_BYTES: u64 = 4 * 1024 * 1024;
const MAX_DIR_ENTRIES: usize = 4096;

const DOC_DIRS: &[&str] = &[
    "design",
    "principles",
    "specs",
    "adr",
    "features",
    "brand",
    "dossiers",
    "research",
    "plan",
    "learn",
    "examples",
    "scripts",
    "CHANGELOG.d",
];

const ROOT_DOCS: &[&str] = &[
    "README.md",
    "AGENTS.md",
    "GEMINI.md",
    "CONTRIBUTING.md",
    "DEFERRED.md",
    "CRITIQUE.md",
];

const BANNED_FILLER_VERBS: &[&str] = &[
    "utilize",
    "utilizes",
    "utilized",
    "leverage",
    "leverages",
    "leveraged",
    "ensure",
    "ensures",
    "ensured",
];

const BANNED_CONTRACTIONS: &[&str] = &[
    "don't",
    "can't",
    "won't",
    "isn't",
    "aren't",
    "doesn't",
    "haven't",
    "it's",
    "didn't",
    "wasn't",
    "weren't",
    "couldn't",
    "wouldn't",
    "shouldn't",
];

const BANNED_WORKFLOW_TOKENS: &[&str] = &[
    "goldfish",
    "egm-zoom-out",
    "egm-synthesizer",
    "reviewed via egm",
];

const README_INV_START: &str = "<!-- srx:sync:start:readme_inventory -->";
const README_INV_END: &str = "<!-- srx:sync:end:readme_inventory -->";

pub fn sync(repo_root: &Path) -> Result<(), String> {
    let readme_path = repo_root.join("README.md");
    let current = read_regular_utf8_capped(&readme_path, MAX_DOC_BYTES)
        .map_err(|e| format!("Failed reading README.md: {e}"))?;
    let block = render_readme_inventory_block(repo_root)?;
    let updated = replace_sync_block(&current, README_INV_START, README_INV_END, &block)?;
    if updated != current {
        write_atomic_nofollow(&readme_path, updated.as_bytes())
            .map_err(|e| format!("Failed writing README.md: {e}"))?;
        println!("OK: synced README.md inventory block.");
    } else {
        println!("OK: README.md inventory block already up to date.");
    }
    Ok(())
}

pub fn check(repo_root: &Path) -> Result<(), String> {
    let version = read_version(repo_root)?;
    let mut errors = Vec::new();

    check_crate_versions(repo_root, &version, &mut errors)?;
    check_sovereignty_guards(repo_root, &mut errors);
    check_narrative_manifest(repo_root, &mut errors);
    check_no_shell_scripts(repo_root, &mut errors)?;
    check_wave2_abi_headers(repo_root, &mut errors)?;
    check_wave3_packages(repo_root, &mut errors)?;
    check_readme_inventory_sync(repo_root, &mut errors)?;

    let mut files = Vec::new();
    for rel in ROOT_DOCS {
        let p = repo_root.join(rel);
        if is_real_file(&p) {
            files.push(p);
        }
    }
    for dir in DOC_DIRS {
        let found = collect_files_with_ext(&repo_root.join(dir), "md")?;
        files.extend(found);
    }
    files.sort();
    files.dedup();

    for path in &files {
        let rel = path
            .strip_prefix(repo_root)
            .map(to_posix)
            .unwrap_or_else(|_| to_posix(path));
        let content = read_regular_utf8_capped(path, MAX_DOC_BYTES)
            .map_err(|e| format!("Failed reading '{}': {e}", path.display()))?;
        validate_markdown_doc(repo_root, path, &rel, &content, &version, &mut errors);
    }

    if is_real_file(&repo_root.join("DEFERRED.md")) {
        let deferred = read_regular_utf8_capped(&repo_root.join("DEFERRED.md"), MAX_DOC_BYTES)
            .map_err(|e| format!("Failed reading DEFERRED.md: {e}"))?;
        if !deferred.contains("| ID |") {
            errors.push("DEFERRED.md missing register table header '| ID |'.".to_owned());
        }
    }

    if is_real_file(&repo_root.join(".srx/reference-facts.yaml"))
        && let Err(ref_errs) = crate::refcheck::check(repo_root)
    {
        errors.extend(ref_errs);
    }

    if !errors.is_empty() {
        return Err(format!(
            "docs check failed with {} error(s):\n  - {}",
            errors.len(),
            errors.join("\n  - ")
        ));
    }
    println!(
        "OK: docs check passed ({} markdown files, VERSION={version}).",
        files.len()
    );
    Ok(())
}

fn unquote_yaml_scalar(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        trimmed[1..trimmed.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\\\", "\\")
    } else if trimmed.len() >= 2 && trimmed.starts_with('\'') && trimmed.ends_with('\'') {
        trimmed[1..trimmed.len() - 1].to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn check_narrative_manifest(repo_root: &Path, errors: &mut Vec<String>) {
    let path = repo_root.join("brand/narrative.yaml");
    if !is_real_file(&path) {
        errors.push("Missing required canonical file 'brand/narrative.yaml'.".to_owned());
        return;
    }
    let raw = match read_regular_utf8_capped(&path, MAX_DOC_BYTES) {
        Ok(s) => s,
        Err(e) => {
            errors.push(format!("Failed reading 'brand/narrative.yaml': {e}"));
            return;
        }
    };
    let mut top = std::collections::BTreeMap::new();
    let mut sections: std::collections::BTreeMap<
        String,
        std::collections::BTreeMap<String, String>,
    > = std::collections::BTreeMap::new();
    let mut current_section: Option<String> = None;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if indent == 0 {
            if let Some((k, v)) = trimmed.split_once(':') {
                let key = k.trim();
                let val = v.trim();
                if val.is_empty() {
                    current_section = Some(key.to_owned());
                    sections.entry(key.to_owned()).or_default();
                } else {
                    current_section = None;
                    top.insert(key.to_owned(), unquote_yaml_scalar(val));
                }
            }
        } else if indent == 2
            && let Some(sec) = current_section.as_deref()
            && let Some((k, v)) = trimmed.split_once(':')
        {
            sections
                .entry(sec.to_owned())
                .or_default()
                .insert(k.trim().to_owned(), unquote_yaml_scalar(v));
        }
    }
    if top.get("schema_version").map(String::as_str) != Some("1") {
        errors.push("brand/narrative.yaml: schema_version must equal 1.".to_owned());
    }
    if top.get("owner").map(String::as_str) != Some("brand/narrative.yaml") {
        errors.push("brand/narrative.yaml: owner must equal 'brand/narrative.yaml'.".to_owned());
    }
    if top.get("standard").map(String::as_str) != Some("ASD-STE100 Issue 9") {
        errors.push("brand/narrative.yaml: standard must equal 'ASD-STE100 Issue 9'.".to_owned());
    }
    for (sec, key) in [
        ("site", "canonical_url"),
        ("site", "title"),
        ("site", "meta_description"),
        ("site", "github_description"),
        ("positioning", "headline"),
        ("positioning", "tagline"),
        ("positioning", "subhead"),
        ("maturity", "stage"),
        ("maturity", "label"),
        ("trinity", "sharbh"),
        ("trinity", "shulni"),
        ("trinity", "prangri"),
    ] {
        let present = sections
            .get(sec)
            .and_then(|m| m.get(key))
            .is_some_and(|v| !v.is_empty());
        if !present {
            errors.push(format!(
                "brand/narrative.yaml: missing required key '{sec}.{key}'."
            ));
        }
    }
}

fn check_sovereignty_guards(repo_root: &Path, errors: &mut Vec<String>) {
    // 1. .srx/allowed_signers: regular file, no private key, ssh-ed25519 present, retired key banned.
    let signers_path = repo_root.join(".srx/allowed_signers");
    match fs::symlink_metadata(&signers_path) {
        Ok(m) if !crate::is_symlink_or_reparse(&m) && m.file_type().is_file() => {
            if let Ok(content) = read_regular_utf8_capped(&signers_path, MAX_DOC_BYTES) {
                if content.to_ascii_lowercase().contains("private key") {
                    errors
                        .push(".srx/allowed_signers must never contain a private key.".to_owned());
                }
                if !content.contains("ssh-ed25519 ") {
                    errors.push(
                        ".srx/allowed_signers missing required ssh-ed25519 entry.".to_owned(),
                    );
                }
                const RETIRED_CI_KEY: &str =
                    "AAAAC3NzaC1lZDI1NTE5AAAAIFT4YLf2P+HKJipB0rJGdey15CWgiO5mDYHEycHkpEXP";
                let active_lines: String = content
                    .lines()
                    .map(|l| l.split('#').next().unwrap_or(""))
                    .collect::<Vec<_>>()
                    .join("\n");
                if active_lines.contains(RETIRED_CI_KEY) {
                    errors.push(".srx/allowed_signers contains retired CI signing key.".to_owned());
                }
            } else {
                errors.push("Cannot read .srx/allowed_signers.".to_owned());
            }
        }
        _ => errors.push("Missing or non-regular .srx/allowed_signers file.".to_owned()),
    }

    // 2. Path-locked .github/CODEOWNERS.
    let co_path = repo_root.join(".github/CODEOWNERS");
    match fs::symlink_metadata(&co_path) {
        Ok(m) if !crate::is_symlink_or_reparse(&m) && m.file_type().is_file() => {
            if let Ok(content) = read_regular_utf8_capped(&co_path, MAX_DOC_BYTES) {
                let entries: Vec<&str> = content
                    .lines()
                    .map(|l| l.split('#').next().unwrap_or("").trim())
                    .filter(|l| !l.is_empty())
                    .filter_map(|l| l.split_whitespace().next())
                    .collect();
                for lock in [
                    "/LICENSE",
                    "/NOTICE",
                    "/DCO",
                    "/TRADEMARKS.md",
                    "/REUSE.toml",
                    "/Cargo.lock",
                    "/deny.toml",
                    "/.srx/allowed_signers",
                    "/.srx/ratchet.toml",
                    "/.github/workflows/",
                ] {
                    if !entries.contains(&lock) {
                        errors.push(format!(
                            ".github/CODEOWNERS missing required sovereignty path lock '{lock}'."
                        ));
                    }
                }
            } else {
                errors.push("Cannot read .github/CODEOWNERS.".to_owned());
            }
        }
        _ => errors.push("Missing or non-regular .github/CODEOWNERS file.".to_owned()),
    }

    // 3. Crate & fuzz manifest licenses (sole Apache-2.0).
    let crates_dir = repo_root.join("crates");
    if let Ok(entries) = fs::read_dir(&crates_dir) {
        let mut names = Vec::new();
        for entry in entries.flatten() {
            let p = entry.path();
            if (p.join("Cargo.toml").exists() || fs::symlink_metadata(p.join("Cargo.toml")).is_ok())
                && let Some(n) = p.file_name().and_then(|s| s.to_str())
            {
                names.push(n.to_owned());
            }
        }
        names.sort();
        for name in names {
            let rel = format!("crates/{name}/Cargo.toml");
            check_manifest_license(&repo_root.join(&rel), &rel, errors);
        }
    }
    let fuzz_manifest = repo_root.join("fuzz/Cargo.toml");
    if fs::symlink_metadata(&fuzz_manifest).is_ok() {
        check_manifest_license(&fuzz_manifest, "fuzz/Cargo.toml", errors);
    }
}

fn check_manifest_license(path: &Path, rel: &str, errors: &mut Vec<String>) {
    let Ok(meta) = fs::symlink_metadata(path) else {
        errors.push(format!("Cannot inspect {rel}."));
        return;
    };
    if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
        errors.push(format!("{rel} must be a regular non-symlink file."));
        return;
    }
    let Ok(content) = read_regular_utf8_capped(path, MAX_DOC_BYTES) else {
        errors.push(format!("Cannot read {rel}."));
        return;
    };
    let normalized: String = content
        .lines()
        .map(|l| l.split('#').next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
        .chars()
        .filter(|c| !c.is_ascii_whitespace())
        .collect();
    if !normalized.contains("license.workspace=true")
        && !normalized.contains("license=\"Apache-2.0\"")
    {
        errors.push(format!(
            "{rel}: must declare `license.workspace = true` or `license = \"Apache-2.0\"`."
        ));
    }
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn check_crate_versions(
    repo_root: &Path,
    version: &str,
    errors: &mut Vec<String>,
) -> Result<(), String> {
    let root_cargo = repo_root.join("Cargo.toml");
    let root_text = read_regular_utf8_capped(&root_cargo, MAX_DOC_BYTES)
        .map_err(|e| format!("Failed reading root Cargo.toml: {e}"))?;
    let expected = format!("version = \"{version}\"");
    if !root_text.lines().any(|l| l.trim() == expected) {
        errors.push(format!(
            "Cargo.toml: missing workspace version matching {expected}."
        ));
    }

    let crates_dir = repo_root.join("crates");
    if !crates_dir.exists() {
        return Ok(());
    }
    let entries = read_dir_bounded(&crates_dir, "crates/", MAX_DIR_ENTRIES)?;
    for entry in entries {
        let cargo = entry.path().join("Cargo.toml");
        if !is_real_file(&cargo) {
            continue;
        }
        let rel = cargo
            .strip_prefix(repo_root)
            .map(to_posix)
            .unwrap_or_else(|_| to_posix(&cargo));
        let text = read_regular_utf8_capped(&cargo, MAX_DOC_BYTES)
            .map_err(|e| format!("Failed reading '{rel}': {e}"))?;
        let inherits = text.lines().any(|l| l.trim() == "version.workspace = true");
        let literal = text.lines().any(|l| l.trim() == expected);
        if !inherits && !literal {
            errors.push(format!(
                "{rel}: crate version must match {expected} or version.workspace = true."
            ));
        }
    }
    Ok(())
}

fn check_no_shell_scripts(repo_root: &Path, errors: &mut Vec<String>) -> Result<(), String> {
    for dir_name in ["scripts", "benches"] {
        let dir = repo_root.join(dir_name);
        if !dir.is_dir() {
            continue;
        }
        for ext in ["sh", "bash", "ps1"] {
            for path in collect_files_with_ext(&dir, ext)? {
                let rel = path
                    .strip_prefix(repo_root)
                    .map(to_posix)
                    .unwrap_or_else(|_| to_posix(&path));
                errors.push(format!(
                    "{rel}: shell/PowerShell script is forbidden under {dir_name}/."
                ));
            }
        }
    }
    Ok(())
}

pub fn check_wave2_abi_headers(repo_root: &Path, errors: &mut Vec<String>) -> Result<(), String> {
    let wave2 = repo_root.join("wave2");
    if !wave2.exists() {
        return Ok(());
    }
    let entries = read_dir_bounded(&wave2, "wave2/", MAX_DIR_ENTRIES)?;
    for entry in entries {
        let mod_dir = entry.path();
        if !is_real_dir(&mod_dir) {
            continue;
        }
        let Some(mod_name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let sn_file = mod_dir.join(format!("{mod_name}.sn"));
        if !is_real_file(&sn_file) {
            continue;
        }
        let header_path = mod_dir.join("abi").join(format!("{mod_name}.h"));
        let rel = format!("wave2/{mod_name}/abi/{mod_name}.h");
        if !is_real_file(&header_path) {
            errors.push(format!(
                "{rel}: missing tracked C11 ABI header for wave2/{mod_name}/{mod_name}.sn."
            ));
            continue;
        }
        let header = read_regular_utf8_capped(&header_path, MAX_DOC_BYTES)
            .map_err(|e| format!("Failed reading '{rel}': {e}"))?;
        if !header.contains("#define SRX_ABI_VERSION 1u") {
            errors.push(format!("{rel}: missing '#define SRX_ABI_VERSION 1u'."));
        }
    }
    Ok(())
}

pub fn check_wave3_packages(repo_root: &Path, errors: &mut Vec<String>) -> Result<(), String> {
    let wave3 = repo_root.join("wave3");
    if !wave3.exists() {
        return Ok(());
    }
    let entries = read_dir_bounded(&wave3, "wave3/", MAX_DIR_ENTRIES)?;
    for entry in entries {
        let pkg_dir = entry.path();
        if !is_real_dir(&pkg_dir) {
            continue;
        }
        let Some(pkg_name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        for required in ["sn.toml", "sn.lock", "src/lib.sn"] {
            if !is_real_file(&pkg_dir.join(required)) {
                errors.push(format!(
                    "wave3/{pkg_name}/{required}: missing required Wave 3 package file."
                ));
            }
        }
        let header_path = pkg_dir.join("abi").join(format!("{pkg_name}.h"));
        let rel = format!("wave3/{pkg_name}/abi/{pkg_name}.h");
        if !is_real_file(&header_path) {
            errors.push(format!(
                "{rel}: missing tracked C11 ABI header for wave3/{pkg_name}."
            ));
            continue;
        }
        let header = read_regular_utf8_capped(&header_path, MAX_DOC_BYTES)
            .map_err(|e| format!("Failed reading '{rel}': {e}"))?;
        if !header.contains("#define SRX_ABI_VERSION 1u") {
            errors.push(format!("{rel}: missing '#define SRX_ABI_VERSION 1u'."));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
