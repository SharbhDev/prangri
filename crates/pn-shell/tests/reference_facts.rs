//! Golden parity gate for `.srx/reference-facts.yaml`.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

#[test]
fn reference_facts_manifest_matches_catalog_and_live_gates() -> Result<(), String> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .ok_or_else(|| "missing repo root".to_owned())?;
    let facts_path = repo_root.join(".srx/reference-facts.yaml");
    let rendered = pn_shell::ref_catalog::render_reference_facts_yaml();

    if std::env::var_os("SRX_UPDATE_FACTS").is_some() {
        fs::write(&facts_path, &rendered)
            .map_err(|e| format!("failed writing {}: {e}", facts_path.display()))?;
    }

    let on_disk = fs::read_to_string(&facts_path)
        .map_err(|e| {
            format!(
                "failed reading {}: {e} (run with SRX_UPDATE_FACTS=1)",
                facts_path.display()
            )
        })?
        .replace("\r\n", "\n");

    if on_disk != rendered {
        return Err(
            ".srx/reference-facts.yaml is out of date; run SRX_UPDATE_FACTS=1 cargo test -p pn-shell --test reference_facts".to_owned(),
        );
    }

    // Confirm GATE_IDS matches every gate executed by run_all_gates().
    let report = pn_shell::run_all_gates();
    let live_ids: BTreeSet<&str> = report.gates.iter().map(|g| g.id).collect();
    let catalog_ids: BTreeSet<&str> = pn_shell::gates::GATE_IDS.iter().copied().collect();
    if live_ids != catalog_ids {
        return Err(format!(
            "GATE_IDS drift: live={live_ids:?} catalog={catalog_ids:?}"
        ));
    }

    let mut has_schema = false;
    let mut has_repo = false;
    let mut cmds = BTreeSet::new();
    let mut crates = BTreeSet::new();
    let mut diags = BTreeSet::new();
    let mut envs = BTreeSet::new();
    for line in on_disk.lines() {
        if line == "schema: 1" {
            has_schema = true;
        } else if line == "repo: prangri" {
            has_repo = true;
        } else if let Some(rest) = line.strip_prefix("cmd: ") {
            let mut parts = rest.split('|');
            let b = parts.next().ok_or_else(|| "missing binary".to_owned())?;
            let s = parts
                .next()
                .ok_or_else(|| "missing subcommand".to_owned())?;
            if !cmds.insert((b.to_owned(), s.to_owned())) {
                return Err(format!("duplicate cmd {b} {s}"));
            }
        } else if let Some(rest) = line.strip_prefix("crate: ") {
            let name = rest
                .split('|')
                .next()
                .ok_or_else(|| "missing crate".to_owned())?;
            if !crates.insert(name.to_owned()) {
                return Err(format!("duplicate crate {name}"));
            }
        } else if let Some(rest) = line.strip_prefix("diag: ") {
            let code = rest
                .split('|')
                .next()
                .ok_or_else(|| "missing diag".to_owned())?;
            if !diags.insert(code.to_owned()) {
                return Err(format!("duplicate diag {code}"));
            }
        } else if let Some(rest) = line.strip_prefix("env: ") {
            let name = rest
                .split('|')
                .next()
                .ok_or_else(|| "missing env".to_owned())?;
            if !envs.insert(name.to_owned()) {
                return Err(format!("duplicate env {name}"));
            }
        }
    }
    if !has_schema || !has_repo {
        return Err("manifest must contain schema: 1 and repo: prangri".to_owned());
    }
    if cmds.is_empty() || crates.is_empty() || diags.is_empty() || envs.is_empty() {
        return Err("manifest must contain non-empty cmd, crate, diag, and env records".to_owned());
    }
    if !envs.contains("SRX_CORE_BACKEND") || envs.contains("SRX_GUI_BACKEND") {
        return Err("SRX_CORE_BACKEND must be the sole canonical backend env var".to_owned());
    }
    Ok(())
}
