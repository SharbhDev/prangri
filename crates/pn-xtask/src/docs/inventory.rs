//! Repository inventory counts and the README sync block.

use super::*;

#[derive(Debug, Clone)]
pub(super) struct RepoInventory {
    pub(super) wave2_modules: Vec<String>,
    pub(super) wave3_packages: Vec<String>,
    pub(super) oracle_crates: usize,
    pub(super) adr_count: usize,
    pub(super) adr_first: String,
    pub(super) adr_last: String,
    pub(super) live_gate_count: usize,
}

pub(super) fn collect_repo_inventory(repo_root: &Path) -> Result<RepoInventory, String> {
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

pub(super) fn collect_wave2_modules(repo_root: &Path) -> Result<Vec<String>, String> {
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

pub(super) fn collect_wave3_packages(repo_root: &Path) -> Result<Vec<String>, String> {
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

pub(super) fn count_workspace_members(repo_root: &Path) -> Result<usize, String> {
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

pub(super) fn collect_adr_summary(repo_root: &Path) -> Result<(usize, String, String), String> {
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

pub(super) fn count_live_gates(repo_root: &Path) -> Result<usize, String> {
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

pub(super) fn replace_sync_block(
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

pub(super) fn check_readme_inventory_sync(
    repo_root: &Path,
    errors: &mut Vec<String>,
) -> Result<(), String> {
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
