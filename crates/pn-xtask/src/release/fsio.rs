//! Bounded, symlink-safe file access for release tooling.

use super::*;

pub(super) fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|m| !crate::is_symlink_or_reparse(&m) && m.file_type().is_dir())
}

pub(super) fn is_real_file(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|m| !crate::is_symlink_or_reparse(&m) && m.file_type().is_file())
}

pub(super) fn open_regular_nofollow(path: &Path) -> Result<fs::File, String> {
    crate::fsio::open_regular_nofollow(path).map(|(file, _)| file)
}

pub(super) fn read_regular_bytes_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    crate::fsio::read_regular_bytes_capped(path, max_bytes)
}

pub(super) fn read_regular_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, String> {
    crate::fsio::read_regular_utf8_capped(path, max_bytes)
}

pub(super) fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> Result<(), String> {
    crate::fsio::write_regular_atomic_nofollow(path, bytes)
}

pub(super) fn ensure_safe_dir_nofollow(dir: &Path) -> Result<(), String> {
    crate::fsio::ensure_safe_dir_nofollow(dir)
}

pub(super) fn prepare_archive_output(abs_out: &Path, remove_existing: bool) -> Result<(), String> {
    if let Some(parent) = abs_out.parent().filter(|p| !p.as_os_str().is_empty()) {
        crate::reject_symlink_ancestors(parent)?;
    }
    match fs::symlink_metadata(abs_out) {
        Ok(meta) => {
            if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
                return Err(format!(
                    "archive output path '{}' must be a regular non-symlink file",
                    abs_out.display()
                ));
            }
            if remove_existing {
                fs::remove_file(abs_out)
                    .map_err(|e| format!("Cannot remove {}: {e}", abs_out.display()))?;
            }
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Cannot stat {}: {e}", abs_out.display())),
    }
}

pub(super) fn remove_regular_dir_if_exists(dir: &Path) -> Result<(), String> {
    crate::reject_symlink_ancestors(dir)?;
    match fs::symlink_metadata(dir) {
        Ok(meta) => {
            if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
                return Err(format!(
                    "directory '{}' must be a regular non-symlink directory",
                    dir.display()
                ));
            }
            fs::remove_dir_all(dir).map_err(|e| format!("Cannot remove {}: {e}", dir.display()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Cannot stat {}: {e}", dir.display())),
    }
}

pub(super) fn read_dir_bounded(dir: &Path, max_entries: usize) -> Result<Vec<DirEntry>, String> {
    crate::reject_symlink_ancestors(dir)?;
    if !is_real_dir(dir) {
        return Err(format!(
            "directory '{}' must be a regular non-symlink directory",
            dir.display()
        ));
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("Cannot read {}: {e}", dir.display()))? {
        if out.len() >= max_entries {
            return Err(format!(
                "Directory {} exceeds {max_entries} entry limit",
                dir.display()
            ));
        }
        let entry = entry.map_err(|e| format!("Cannot iterate {}: {e}", dir.display()))?;
        out.push(entry);
    }
    out.sort_by_key(DirEntry::file_name);
    Ok(out)
}
