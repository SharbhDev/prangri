//! Zero-dependency pure-Rust repository automation for Prangri (`pn`).

pub mod abi;
pub mod agents;
pub mod changelog;
pub mod docs;
pub mod flow;
pub mod gates;
pub mod hook;
pub mod plan;
pub mod release;
pub mod sha256;
pub mod site;

use std::path::{Path, PathBuf};

/// Normalize a path string to POSIX forward slashes for cross-OS checks.
pub fn to_posix(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Read the repository `VERSION` string.
pub fn read_version(repo_root: &Path) -> Result<String, String> {
    let raw = std::fs::read_to_string(repo_root.join("VERSION"))
        .map_err(|e| format!("Failed reading VERSION: {e}"))?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("VERSION file is empty.".to_owned());
    }
    Ok(trimmed.to_owned())
}

/// Locate the repository root from the current directory or `CARGO_MANIFEST_DIR`.
pub fn detect_repo_root() -> Result<PathBuf, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("Failed reading cwd: {e}"))?;
    let mut cur = cwd.as_path();
    loop {
        if cur.join("VERSION").is_file()
            && cur.join("Cargo.toml").is_file()
            && cur.join("crates/pn-sbc/Cargo.toml").is_file()
        {
            return Ok(cur.to_path_buf());
        }
        match cur.parent() {
            Some(parent) => cur = parent,
            None => break,
        }
    }
    if let Some(manifest) = std::env::var_os("CARGO_MANIFEST_DIR") {
        let m = PathBuf::from(manifest);
        if let Some(root) = m.parent().and_then(Path::parent)
            && root.join("VERSION").is_file()
            && root.join("crates/pn-sbc/Cargo.toml").is_file()
        {
            return Ok(root.to_path_buf());
        }
    }
    Err(
        "Could not locate Prangri repository root (missing VERSION and crates/pn-sbc/Cargo.toml)."
            .to_owned(),
    )
}

/// Collect files with a given extension recursively in deterministic sorted order.
pub fn collect_files_with_ext(dir: &Path, ext: &str) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    walk_ext(dir, ext, &mut out)?;
    out.sort();
    Ok(out)
}

fn walk_ext(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut entries = std::fs::read_dir(dir)
        .map_err(|e| format!("Failed reading dir '{}': {e}", dir.display()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed iterating dir '{}': {e}", dir.display()))?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let meta = entry
            .metadata()
            .map_err(|e| format!("Failed reading metadata '{}': {e}", path.display()))?;
        if meta.is_dir() {
            let name = entry.file_name();
            if name == "target" || name == ".git" || name == "drafts" || name == "dist" {
                continue;
            }
            walk_ext(&path, ext, out)?;
        } else if meta.is_file() && path.extension().and_then(|e| e.to_str()) == Some(ext) {
            out.push(path);
        }
    }
    Ok(())
}
