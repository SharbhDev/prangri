//! Documentation, header, link, Mermaid, arXiv, banned-token, STE prose, and version checks.

use crate::{collect_files_with_ext, read_version, to_posix};
use std::fs::{self, DirEntry, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_DOC_BYTES: u64 = 4 * 1024 * 1024;
const MAX_DIR_ENTRIES: usize = 4096;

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

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_dir())
}

fn is_real_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_file())
}

fn reject_symlink_or_nonfile(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(format!(
                    "path '{}' must be a regular non-symlink file",
                    path.display()
                ));
            }
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("failed inspecting '{}': {e}", path.display())),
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
    if (buf.len() as u64) > max_bytes {
        return Err(format!(
            "file '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    String::from_utf8(buf).map_err(|e| format!("invalid UTF-8 in '{}': {e}", path.display()))
}

fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> Result<(), String> {
    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
    reject_symlink_or_nonfile(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("doc");
    let pid = std::process::id();
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{fname}.tmp.{pid}.{seq}"));

    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let mut file = opts
        .open(&tmp)
        .map_err(|e| format!("failed creating temp file '{}': {e}", tmp.display()))?;
    if let Err(e) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(format!("failed writing temp file '{}': {e}", tmp.display()));
    }
    drop(file);

    if let Err(e) = reject_symlink_or_nonfile(path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("failed replacing '{}': {e}", path.display()));
    }
    Ok(())
}

fn read_dir_bounded(dir: &Path, label: &str, max_entries: usize) -> Result<Vec<DirEntry>, String> {
    if !is_real_dir(dir) {
        return Err(format!("{label} must be a regular non-symlink directory"));
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("Failed reading {label}: {e}"))? {
        if out.len() >= max_entries {
            return Err(format!("{label} exceeds {max_entries} entry limit"));
        }
        let entry = entry.map_err(|e| format!("Failed iterating {label}: {e}"))?;
        out.push(entry);
    }
    out.sort_by_key(DirEntry::file_name);
    Ok(out)
}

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
        Ok(m) if !m.file_type().is_symlink() && m.is_file() => {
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
        Ok(m) if !m.file_type().is_symlink() && m.is_file() => {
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
                    "/.srx/allowed_signers",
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
    if meta.file_type().is_symlink() || !meta.is_file() {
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

pub fn validate_markdown_doc(
    repo_root: &Path,
    path: &Path,
    rel: &str,
    content: &str,
    version: &str,
    errors: &mut Vec<String>,
) {
    let skip_header = rel == "README.md"
        || rel.starts_with("plan/epics/")
        || rel.starts_with("plan/tasks/")
        || rel == ".agents/README.md";
    if !skip_header {
        let head = strip_front_matter(content);
        let header_window: String = head.lines().take(24).collect::<Vec<_>>().join("\n");
        let expected_ver = format!("`{version}`");
        if !header_window.contains("Author:") {
            errors.push(format!("{rel}: missing 'Author:' header field."));
        }
        if !header_window.contains("Version:") || !header_window.contains(&expected_ver) {
            errors.push(format!(
                "{rel}: missing 'Version:' header matching {expected_ver}."
            ));
        }
        if !header_window.contains("Status:") {
            errors.push(format!("{rel}: missing 'Status:' header field."));
        }
        if !header_window.contains("ASD-STE100 Issue 9") {
            errors.push(format!(
                "{rel}: missing 'Standard: ASD-STE100 Issue 9' header field."
            ));
        }
    }

    let mut in_fence = false;
    let mut in_mermaid = false;
    for (idx, line) in content.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            if !in_fence {
                in_fence = true;
                in_mermaid = trimmed.starts_with("```mermaid");
            } else {
                in_fence = false;
                in_mermaid = false;
            }
            continue;
        }
        if in_fence {
            if in_mermaid {
                check_mermaid_line(rel, line_no, line, errors);
            }
            continue;
        }

        let prose = strip_inline_code(line);
        check_ste_prose(rel, line_no, &prose, errors);
        if rel != "design/gui.md" {
            let token_prose = prose
                .replace(" (Reviewed via EGM Stages 5–9)", "")
                .replace(" (Reviewed via EGM Stages 5-9)", "");
            check_banned_tokens(rel, line_no, &token_prose, errors);
        }
        check_bare_arxiv(rel, line_no, &prose, errors);
        check_relative_links(repo_root, path, rel, line_no, &prose, errors);
    }

    if rel.starts_with("dossiers/") && rel != "dossiers/README.md" && rel.ends_with("/README.md") {
        check_dossier_frameworks(rel, content, errors);
    }
}

pub fn check_dossier_frameworks(rel: &str, content: &str, errors: &mut Vec<String>) {
    for heading in [
        "## How Prangri Surpasses or Uses This",
        "## SWOT Analysis",
        "## STRIDE Threat Model",
        "## Competitive Positioning and TCO",
        "## Jobs-to-be-Done, Personas, and Switching Costs",
        "## Failure-Mode and Effects Analysis (FMEA)",
        "## Go-to-Market (GTM) Strategy",
    ] {
        if !content.contains(heading) {
            errors.push(format!("{rel}: missing required section '{heading}'."));
        }
    }
}

fn strip_front_matter(content: &str) -> &str {
    if let Some(rest) = content.strip_prefix("---\n")
        && let Some(end) = rest.find("\n---\n")
    {
        return &rest[end + 5..];
    }
    content
}

fn strip_inline_code(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
            out.push(' ');
        } else if !in_code {
            out.push(ch);
        }
    }
    out
}

fn check_mermaid_line(rel: &str, line_no: usize, line: &str, errors: &mut Vec<String>) {
    let lower = line.to_ascii_lowercase();
    for bad_tag in [
        "<br>", "<br/>", "<br />", "<b>", "</b>", "<i>", "</i>", "<span>", "</div>",
    ] {
        if lower.contains(bad_tag) {
            errors.push(format!(
                "{rel}:{line_no}: HTML tag '{bad_tag}' is forbidden inside Mermaid diagram."
            ));
        }
    }
    for directive in ["%%{", "classdef ", "style "] {
        if lower.trim_start().starts_with(directive) {
            errors.push(format!(
                "{rel}:{line_no}: directive '{directive}' is forbidden inside Mermaid diagram."
            ));
        }
    }
}

fn check_ste_prose(rel: &str, line_no: usize, prose: &str, errors: &mut Vec<String>) {
    let stripped = strip_link_urls(prose);
    let lower = stripped.to_ascii_lowercase();
    for word in BANNED_FILLER_VERBS {
        if contains_word(&lower, word) {
            errors.push(format!(
                "{rel}:{line_no}: banned ASD-STE100 filler verb '{word}'."
            ));
        }
    }
    let normalized = lower.replace('\u{2019}', "'");
    for contraction in BANNED_CONTRACTIONS {
        if contains_word(&normalized, contraction) {
            errors.push(format!(
                "{rel}:{line_no}: banned ASD-STE100 contraction '{contraction}'."
            ));
        }
    }
}

fn check_banned_tokens(rel: &str, line_no: usize, prose: &str, errors: &mut Vec<String>) {
    let stripped = strip_link_urls(prose).to_ascii_lowercase();
    if contains_word(&stripped, "prx") {
        errors.push(format!(
            "{rel}:{line_no}: forbidden legacy prefix 'prx' detected."
        ));
    }
    for token in BANNED_WORKFLOW_TOKENS {
        if stripped.contains(token) {
            errors.push(format!(
                "{rel}:{line_no}: forbidden internal workflow token '{token}' detected."
            ));
        }
    }
}

fn strip_link_urls(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b']' && i + 1 < bytes.len() && bytes[i + 1] == b'(' {
            out.push(']');
            i += 2;
            let mut depth = 1usize;
            while i < bytes.len() && depth > 0 {
                if bytes[i] == b'(' {
                    depth += 1;
                } else if bytes[i] == b')' {
                    depth -= 1;
                }
                i += 1;
            }
            out.push(' ');
            continue;
        }
        if let Some(ch) = s[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn contains_word(haystack: &str, needle: &str) -> bool {
    let bytes = haystack.as_bytes();
    let mut start = 0usize;
    while let Some(pos) = haystack[start..].find(needle) {
        let abs = start + pos;
        let end = abs + needle.len();
        let left_ok =
            abs == 0 || (!bytes[abs - 1].is_ascii_alphanumeric() && bytes[abs - 1] != b'_');
        let right_ok =
            end >= bytes.len() || (!bytes[end].is_ascii_alphanumeric() && bytes[end] != b'_');
        if left_ok && right_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

fn check_bare_arxiv(rel: &str, line_no: usize, prose: &str, errors: &mut Vec<String>) {
    let lower = prose.to_ascii_lowercase();
    let mut start = 0usize;
    while let Some(pos) = lower[start..].find("arxiv:") {
        let abs = start + pos;
        let after = &lower[abs + 6..];
        let digits: String = after
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        if digits.len() >= 9 && digits.contains('.') {
            let line_prefix = &prose[..abs];
            if !line_prefix.ends_with('[') && !line_prefix.contains("https://arxiv.org/abs/") {
                errors.push(format!(
                    "{rel}:{line_no}: bare 'arXiv:{digits}' must be a clickable https://arxiv.org/abs/{digits} link."
                ));
            }
        }
        start = abs + 6;
    }
}

fn check_relative_links(
    repo_root: &Path,
    path: &Path,
    rel: &str,
    line_no: usize,
    prose: &str,
    errors: &mut Vec<String>,
) {
    let Some(parent) = path.parent() else {
        return;
    };
    let mut rest = prose;
    while let Some(open) = rest.find("](") {
        let after = &rest[open + 2..];
        let Some(close) = after.find(')') else {
            break;
        };
        let target = after[..close].trim();
        rest = &after[close + 1..];
        if target.is_empty()
            || target.starts_with('#')
            || target.starts_with("http://")
            || target.starts_with("https://")
            || target.starts_with("mailto:")
        {
            continue;
        }
        let target_no_frag = target.split('#').next().unwrap_or(target);
        if target_no_frag.is_empty() {
            continue;
        }
        let posix_target = target_no_frag.replace('\\', "/");
        let joined = if let Some(abs) = posix_target.strip_prefix('/') {
            repo_root.join(abs)
        } else {
            parent.join(&posix_target)
        };
        let normalized = normalize_path(&joined);
        if !normalized.exists() {
            errors.push(format!("{rel}:{line_no}: broken relative link '{target}'."));
        }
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

#[derive(Debug, Clone)]
struct RepoInventory {
    wave2_modules: Vec<String>,
    wave3_packages: Vec<String>,
    oracle_crates: usize,
    adr_count: usize,
    adr_first: String,
    adr_last: String,
    live_gate_count: usize,
}

fn collect_repo_inventory(repo_root: &Path) -> Result<RepoInventory, String> {
    let wave2_modules = collect_wave2_modules(repo_root)?;
    let wave3_packages = collect_wave3_packages(repo_root)?;
    let oracle_crates = count_workspace_members(repo_root)?;
    let (adr_count, adr_first, adr_last) = collect_adr_summary(repo_root)?;
    let live_gate_count = count_live_gates(repo_root)?;
    Ok(RepoInventory {
        wave2_modules,
        wave3_packages,
        oracle_crates,
        adr_count,
        adr_first,
        adr_last,
        live_gate_count,
    })
}

fn collect_wave2_modules(repo_root: &Path) -> Result<Vec<String>, String> {
    let wave2 = repo_root.join("wave2");
    if !wave2.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in read_dir_bounded(&wave2, "wave2/", MAX_DIR_ENTRIES)? {
        let mod_dir = entry.path();
        if !is_real_dir(&mod_dir) {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if is_real_file(&mod_dir.join(format!("{name}.sn"))) {
            out.push(name);
        }
    }
    out.sort();
    Ok(out)
}

fn collect_wave3_packages(repo_root: &Path) -> Result<Vec<String>, String> {
    let wave3 = repo_root.join("wave3");
    if !wave3.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in read_dir_bounded(&wave3, "wave3/", MAX_DIR_ENTRIES)? {
        let pkg_dir = entry.path();
        if !is_real_dir(&pkg_dir) {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if is_real_file(&pkg_dir.join("sn.toml")) {
            out.push(name);
        }
    }
    out.sort();
    Ok(out)
}

fn count_workspace_members(repo_root: &Path) -> Result<usize, String> {
    let cargo_path = repo_root.join("Cargo.toml");
    let text = read_regular_utf8_capped(&cargo_path, MAX_DOC_BYTES)
        .map_err(|e| format!("Failed reading root Cargo.toml: {e}"))?;
    let mut in_members = false;
    let mut count = 0usize;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("members") && trimmed.contains('[') {
            in_members = true;
            continue;
        }
        if in_members {
            if trimmed.starts_with(']') {
                break;
            }
            let cleaned = trimmed.trim_end_matches(',').trim().trim_matches('"');
            if !cleaned.is_empty() {
                count += 1;
            }
        }
    }
    Ok(count)
}

fn collect_adr_summary(repo_root: &Path) -> Result<(usize, String, String), String> {
    let adr_dir = repo_root.join("adr");
    if !adr_dir.exists() {
        return Ok((0, "0000".to_owned(), "0000".to_owned()));
    }
    let mut ids = Vec::new();
    for entry in read_dir_bounded(&adr_dir, "adr/", MAX_DIR_ENTRIES)? {
        if !is_real_file(&entry.path()) {
            continue;
        }
        let Some(fname) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if fname.ends_with(".md")
            && fname.len() >= 8
            && fname.as_bytes()[4] == b'-'
            && fname.as_bytes()[..4].iter().all(u8::is_ascii_digit)
        {
            ids.push(fname[..4].to_owned());
        }
    }
    ids.sort();
    let first = ids.first().cloned().unwrap_or_else(|| "0000".to_owned());
    let last = ids.last().cloned().unwrap_or_else(|| "0000".to_owned());
    Ok((ids.len(), first, last))
}

fn count_live_gates(repo_root: &Path) -> Result<usize, String> {
    let gates_path = repo_root.join(".srx/gates.yaml");
    if !is_real_file(&gates_path) {
        return Ok(0);
    }
    let text = read_regular_utf8_capped(&gates_path, MAX_DOC_BYTES)
        .map_err(|e| format!("Failed reading .srx/gates.yaml: {e}"))?;
    let mut in_live = false;
    let mut count = 0usize;
    for line in text.lines() {
        let trimmed = line.trim();
        if !line.starts_with(' ') && !line.starts_with('\t') && trimmed.ends_with(':') {
            in_live = trimmed == "live_gates:";
            continue;
        }
        if in_live && trimmed.starts_with("- id:") {
            count += 1;
        }
    }
    Ok(count)
}

pub fn render_readme_inventory_block(repo_root: &Path) -> Result<String, String> {
    let inv = collect_repo_inventory(repo_root)?;
    let total_sn = inv.wave2_modules.len() + inv.wave3_packages.len();
    let wave3_list = inv
        .wave3_packages
        .iter()
        .map(|p| format!("`{p}`"))
        .collect::<Vec<_>>()
        .join(", ");
    Ok(format!(
        "**Verified repository inventory (`cargo xtask docs sync`):** `{}` Wave 2 `.sn` modules, `{}` Wave 3 multi-module `.sn` packages ({wave3_list}), `{total_sn}` total Shulni UI modules/packages, `{}` zero-dependency Rust differential oracle crates, `{}/{}` live verification gates (`.srx/gates.yaml`), and `{}` ADRs (`{}`–`{}`).",
        inv.wave2_modules.len(),
        inv.wave3_packages.len(),
        inv.oracle_crates,
        inv.live_gate_count,
        inv.live_gate_count,
        inv.adr_count,
        inv.adr_first,
        inv.adr_last,
    ))
}

fn replace_sync_block(
    content: &str,
    start_marker: &str,
    end_marker: &str,
    replacement: &str,
) -> Result<String, String> {
    let start_pos = content
        .find(start_marker)
        .ok_or_else(|| format!("Missing sync start marker '{start_marker}'."))?;
    let body_start = start_pos + start_marker.len();
    let end_rel = content[body_start..]
        .find(end_marker)
        .ok_or_else(|| format!("Missing sync end marker '{end_marker}'."))?;
    let end_pos = body_start + end_rel;
    let mut out = String::with_capacity(content.len() + replacement.len());
    out.push_str(&content[..body_start]);
    out.push('\n');
    out.push_str(replacement);
    out.push('\n');
    out.push_str(&content[end_pos..]);
    Ok(out)
}

fn check_readme_inventory_sync(repo_root: &Path, errors: &mut Vec<String>) -> Result<(), String> {
    let readme_path = repo_root.join("README.md");
    if !is_real_file(&readme_path) {
        return Ok(());
    }
    let current = read_regular_utf8_capped(&readme_path, MAX_DOC_BYTES)
        .map_err(|e| format!("Failed reading README.md: {e}"))?;
    let expected = render_readme_inventory_block(repo_root)?;
    match replace_sync_block(&current, README_INV_START, README_INV_END, &expected) {
        Ok(synced) if synced == current => {}
        Ok(_) => errors.push(
            "README.md: readme_inventory sync block is out of date. Run `cargo xtask docs sync`."
                .to_owned(),
        ),
        Err(err) => errors.push(format!("README.md: {err}")),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        README_INV_END, README_INV_START, check_narrative_manifest, check_sovereignty_guards,
        read_dir_bounded, read_regular_utf8_capped, replace_sync_block, write_atomic_nofollow,
    };
    use std::env;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[test]
    fn sync_block_replaces_content_and_detects_drift() -> Result<(), String> {
        let input = format!("head\n{README_INV_START}\nstale\n{README_INV_END}\ntail\n");
        let updated = replace_sync_block(&input, README_INV_START, README_INV_END, "fresh")?;
        assert_eq!(
            updated,
            format!("head\n{README_INV_START}\nfresh\n{README_INV_END}\ntail\n")
        );
        assert_ne!(updated, input);

        let idempotent = replace_sync_block(&updated, README_INV_START, README_INV_END, "fresh")?;
        assert_eq!(idempotent, updated);

        assert!(replace_sync_block("no markers", README_INV_START, README_INV_END, "x").is_err());
        Ok(())
    }

    #[test]
    fn hardened_io_enforces_caps_and_bounds() {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = env::temp_dir().join(format!(
            "pn-xtask-docs-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        assert!(fs::create_dir_all(&dir).is_ok());
        let file = dir.join("doc.md");
        assert!(write_atomic_nofollow(&file, b"hello world").is_ok());
        assert_eq!(
            read_regular_utf8_capped(&file, 64).as_deref(),
            Ok("hello world")
        );
        assert!(read_regular_utf8_capped(&file, 4).is_err());

        let extra = dir.join("b.md");
        assert!(write_atomic_nofollow(&extra, b"ok").is_ok());
        assert!(read_dir_bounded(&dir, "tmp/", 1).is_err());
        assert_eq!(read_dir_bounded(&dir, "tmp/", 4).map(|v| v.len()), Ok(2));

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let link = dir.join("link.md");
            assert!(symlink(&file, &link).is_ok());
            assert!(read_regular_utf8_capped(&link, 64).is_err());
            assert!(write_atomic_nofollow(&link, b"nope").is_err());
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sovereignty_guards_reject_retired_key_bare_codeowners_and_mit_manifests() {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = env::temp_dir().join(format!(
            "pn-xtask-sov-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        assert!(fs::create_dir_all(dir.join(".srx")).is_ok());
        assert!(fs::create_dir_all(dir.join(".github")).is_ok());
        assert!(fs::create_dir_all(dir.join("crates/pn-demo")).is_ok());
        assert!(fs::create_dir_all(dir.join("fuzz")).is_ok());
        assert!(
            fs::write(
                dir.join(".srx/allowed_signers"),
                "sarvex@sharbh namespaces=\"file,git\" ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIFT4YLf2P+HKJipB0rJGdey15CWgiO5mDYHEycHkpEXP\n"
            )
            .is_ok()
        );
        assert!(fs::write(dir.join(".github/CODEOWNERS"), "* @sarvex\n").is_ok());
        assert!(
            fs::write(
                dir.join("crates/pn-demo/Cargo.toml"),
                "[package]\nname = \"pn-demo\"\nlicense = \"MIT\"\n"
            )
            .is_ok()
        );
        assert!(
            fs::write(
                dir.join("fuzz/Cargo.toml"),
                "[package]\nname = \"pn-fuzz\"\nlicense = \"MIT\"\n"
            )
            .is_ok()
        );
        let mut errs = Vec::new();
        check_sovereignty_guards(&dir, &mut errs);
        assert!(errs.iter().any(|e| e.contains("retired CI signing key")));
        assert!(errs.iter().any(|e| e.contains("CODEOWNERS missing")));
        assert!(errs.iter().any(|e| e.contains("crates/pn-demo/Cargo.toml")));
        assert!(errs.iter().any(|e| e.contains("fuzz/Cargo.toml")));

        assert!(
            fs::write(
                dir.join(".srx/allowed_signers"),
                "sarvex@sharbh namespaces=\"file,git\" ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIGcKMrbhsbiPIB+ldrxoVjnPuZPPqbSfPUMksLO7VSTk\n"
            )
            .is_ok()
        );
        assert!(
            fs::write(
                dir.join(".github/CODEOWNERS"),
                "/LICENSE @sarvex\n/NOTICE @sarvex\n/DCO @sarvex\n/TRADEMARKS.md @sarvex\n/REUSE.toml @sarvex\n/.srx/allowed_signers @sarvex\n/.github/workflows/ @sarvex\n* @sarvex\n"
            )
            .is_ok()
        );
        assert!(
            fs::write(
                dir.join("crates/pn-demo/Cargo.toml"),
                "[package]\nname = \"pn-demo\"\nlicense.workspace = true\n"
            )
            .is_ok()
        );
        assert!(
            fs::write(
                dir.join("fuzz/Cargo.toml"),
                "[package]\nname = \"pn-fuzz\"\nlicense = \"Apache-2.0\"\n"
            )
            .is_ok()
        );
        let mut errs = Vec::new();
        check_sovereignty_guards(&dir, &mut errs);
        assert!(errs.is_empty(), "expected clean guards, got {errs:?}");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn narrative_manifest_check_passes_valid_and_rejects_drift() {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = env::temp_dir().join(format!(
            "pn-xtask-nar-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        assert!(fs::create_dir_all(dir.join("brand")).is_ok());
        let valid = r#"schema_version: 1
owner: "brand/narrative.yaml"
standard: "ASD-STE100 Issue 9"
site:
  canonical_url: "https://prangri.dev"
  title: "Prangri"
  meta_description: "Meta."
  github_description: "GH."
positioning:
  headline: "Render."
  tagline: "Tag."
  subhead: "Sub."
maturity:
  stage: "pre_ga"
  label: "Pre-GA"
trinity:
  sharbh: "S"
  shulni: "L"
  prangri: "P"
"#;
        assert!(fs::write(dir.join("brand/narrative.yaml"), valid).is_ok());
        let mut errs = Vec::new();
        check_narrative_manifest(&dir, &mut errs);
        assert!(errs.is_empty(), "expected clean narrative, got {errs:?}");

        let bad = valid
            .replace("schema_version: 1", "schema_version: 2")
            .replace("  prangri: \"P\"\n", "");
        assert!(fs::write(dir.join("brand/narrative.yaml"), bad).is_ok());
        let mut errs = Vec::new();
        check_narrative_manifest(&dir, &mut errs);
        assert!(errs.iter().any(|e| e.contains("schema_version")));
        assert!(errs.iter().any(|e| e.contains("trinity.prangri")));

        let _ = fs::remove_dir_all(&dir);
    }
}
