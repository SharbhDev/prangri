//! Repository and output tree walks.

use super::*;

#[derive(Default)]
pub(super) struct WalkAcc {
    pub(super) js_files: Vec<String>,
    pub(super) wasm_files: Vec<String>,
    pub(super) total_bytes: u64,
    pub(super) html_files: Vec<PathBuf>,
    pub(super) all_rel_paths: Vec<String>,
}

pub(super) fn count_repo_js_files(repo_root: &Path) -> Result<usize, SiteError> {
    let mut count = 0usize;
    let mut visited = 0usize;
    walk_repo_for_js(repo_root, 0, &mut visited, &mut count)?;
    Ok(count)
}

pub(super) fn walk_repo_for_js(
    dir: &Path,
    depth: usize,
    visited: &mut usize,
    count: &mut usize,
) -> Result<(), SiteError> {
    if depth > MAX_VERIFY_SCAN_DEPTH {
        return Err(SiteError::BudgetExceeded(format!(
            "Repository JS scan depth exceeded {MAX_VERIFY_SCAN_DEPTH} at '{}'.",
            dir.display()
        )));
    }
    if !is_real_dir(dir) {
        return Ok(());
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        if *visited >= MAX_VERIFY_SCAN_ENTRIES {
            return Err(SiteError::BudgetExceeded(format!(
                "Repository JS scan exceeded {MAX_VERIFY_SCAN_ENTRIES} entries at '{}'.",
                dir.display()
            )));
        }
        *visited += 1;
        entries.push(entry?);
    }
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name();
        let name_s = name.to_string_lossy();
        if matches!(
            name_s.as_ref(),
            ".git" | "target" | "dist" | "node_modules" | "third_party"
        ) {
            continue;
        }
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if crate::is_symlink_or_reparse(&meta) {
            continue;
        }
        if meta.file_type().is_dir() {
            walk_repo_for_js(&path, depth + 1, visited, count)?;
        } else if meta.file_type().is_file()
            && matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("js") | Some("mjs")
            )
        {
            *count += 1;
        }
    }
    Ok(())
}

pub(super) fn walk_out(
    root: &Path,
    dir: &Path,
    depth: usize,
    visited: &mut usize,
    acc: &mut WalkAcc,
) -> Result<(), SiteError> {
    if depth > MAX_VERIFY_SCAN_DEPTH {
        return Err(SiteError::BudgetExceeded(format!(
            "Output scan depth exceeded {MAX_VERIFY_SCAN_DEPTH} at '{}'.",
            dir.display()
        )));
    }
    let dir_meta = fs::symlink_metadata(dir)?;
    if crate::is_symlink_or_reparse(&dir_meta) || !dir_meta.file_type().is_dir() {
        return Err(SiteError::SecurityViolation(format!(
            "Output directory '{}' must be a regular non-symlink directory.",
            dir.display()
        )));
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        if *visited >= MAX_VERIFY_SCAN_ENTRIES {
            return Err(SiteError::BudgetExceeded(format!(
                "Output scan exceeded {MAX_VERIFY_SCAN_ENTRIES} entries at '{}'.",
                dir.display()
            )));
        }
        *visited += 1;
        entries.push(entry?);
    }
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if crate::is_symlink_or_reparse(&meta) {
            return Err(SiteError::SecurityViolation(format!(
                "Output entry '{}' must not be a symlink.",
                path.display()
            )));
        }
        if meta.file_type().is_dir() {
            walk_out(root, &path, depth + 1, visited, acc)?;
        } else if meta.file_type().is_file() {
            acc.total_bytes = acc.total_bytes.saturating_add(meta.len());
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            match path.extension().and_then(|e| e.to_str()) {
                Some("js") | Some("mjs") => acc.js_files.push(rel.clone()),
                Some("wasm") => acc.wasm_files.push(rel.clone()),
                Some("html") => acc.html_files.push(path),
                _ => {}
            }
            acc.all_rel_paths.push(rel);
        }
    }
    Ok(())
}

pub(super) fn find_inline_event_handler(lower_html: &str) -> Option<String> {
    let bytes = lower_html.as_bytes();
    let mut i = 0usize;
    let mut in_tag = false;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            // Skip HTML comments
            if lower_html[i..].starts_with("<!--")
                && let Some(end) = lower_html[i + 4..].find("-->")
            {
                i += 4 + end + 3;
                continue;
            }
            in_tag = true;
            i += 1;
            continue;
        }
        if bytes[i] == b'>' {
            in_tag = false;
            i += 1;
            continue;
        }
        if in_tag
            && bytes[i].is_ascii_whitespace()
            && i + 3 < bytes.len()
            && bytes[i + 1] == b'o'
            && bytes[i + 2] == b'n'
        {
            let mut j = i + 3;
            while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
                j += 1;
            }
            if j > i + 3 && j < bytes.len() && bytes[j] == b'=' {
                return Some(lower_html[i + 1..=j].to_owned());
            }
        }
        i += 1;
    }
    None
}

pub(super) fn resolve_contained_real_file(out_dir: &Path, rel: &str) -> Option<PathBuf> {
    if rel.is_empty() || rel.contains('\\') || rel.starts_with('/') {
        return None;
    }
    let mut cur = out_dir.to_path_buf();
    let mut comps = Path::new(rel).components().peekable();
    let mut saw_normal = false;
    while let Some(comp) = comps.next() {
        let seg = match comp {
            std::path::Component::Normal(s) => s,
            std::path::Component::CurDir => continue,
            std::path::Component::ParentDir
            | std::path::Component::RootDir
            | std::path::Component::Prefix(_) => return None,
        };
        saw_normal = true;
        cur.push(seg);
        if comps.peek().is_some() {
            if !is_real_dir(&cur) {
                return None;
            }
        } else if !is_real_file(&cur) {
            return None;
        }
    }
    saw_normal.then_some(cur)
}

pub(super) fn check_external_assets(rel_out: &str, html: &str) -> Result<(), SiteError> {
    for attr in ["src=\"", "srcset=\""] {
        let mut rest = html;
        while let Some(pos) = rest.find(attr) {
            let after = &rest[pos + attr.len()..];
            let Some(end) = after.find('"') else { break };
            let val = &after[..end];
            if attr == "srcset=\"" {
                for cand in val.split(',') {
                    let url = cand.split_whitespace().next().unwrap_or("");
                    let lower = url.to_ascii_lowercase();
                    if lower.starts_with("http://")
                        || lower.starts_with("https://")
                        || lower.starts_with("//")
                    {
                        return Err(SiteError::SecurityViolation(format!(
                            "{rel_out}: external asset reference '{val}'."
                        )));
                    }
                }
            } else {
                let lower = val.trim().to_ascii_lowercase();
                if lower.starts_with("http://")
                    || lower.starts_with("https://")
                    || lower.starts_with("//")
                {
                    return Err(SiteError::SecurityViolation(format!(
                        "{rel_out}: external asset reference '{val}'."
                    )));
                }
            }
            rest = &after[end + 1..];
        }
    }
    Ok(())
}
