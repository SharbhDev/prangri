#![forbid(unsafe_code)]

pub mod core;
pub mod prangri;

use crate::core::edge::{
    BuildManifest, ManifestVal, SiteTarget, resolve_git_sha, sha256_hex12, sha256_sri,
};
use crate::core::error::SiteError;
pub use crate::core::pages_deploy::{DeployOptions, DeployReport, deploy_pages};
use crate::core::url::{UrlResolver, compute_asset_versions};
use crate::core::verify::{
    deterministic_gzip_len, verify_brand_token_parity, verify_doc_headers, verify_plan_dag,
    verify_site_full,
};
use crate::prangri::cli::{BuildOptions, CheckOptions};
use crate::prangri::ingest::ingest_repo;
use crate::prangri::proofs::generate_proofs;
use crate::prangri::routes::{ArcadeAssets, IslandAssets, emit_site};
use crate::prangri::theme::{prune_unreferenced_brand_assets, write_theme_and_assets};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

fn stage_arcade_assets(arcade_dir: &Path, out_dir: &Path) -> Result<ArcadeAssets, SiteError> {
    let wasm_src = arcade_dir.join("pn_arcade.wasm");
    let boot_src = arcade_dir.join("boot.js");
    if !wasm_src.is_file() {
        return Err(SiteError::InvalidInput(format!(
            "Missing staged arcade WASM '{}'.",
            wasm_src.display()
        )));
    }
    if !boot_src.is_file() {
        return Err(SiteError::InvalidInput(format!(
            "Missing staged arcade boot.js '{}'.",
            boot_src.display()
        )));
    }
    let wasm_bytes = fs::read(&wasm_src)?;
    let boot_bytes = fs::read(&boot_src)?;
    let dst_dir = out_dir.join("assets/arcade");
    fs::create_dir_all(&dst_dir)?;
    fs::write(dst_dir.join("pn_arcade.wasm"), &wasm_bytes)?;
    fs::write(dst_dir.join("boot.js"), &boot_bytes)?;
    Ok(ArcadeAssets {
        wasm_sri: sha256_sri(&wasm_bytes),
        boot_sri: sha256_sri(&boot_bytes),
        wasm_gzip_bytes: deterministic_gzip_len(&wasm_bytes)?,
        boot_js_gzip_bytes: deterministic_gzip_len(&boot_bytes)?,
    })
}

fn stage_island_assets(island_dir: &Path, out_dir: &Path) -> Result<IslandAssets, SiteError> {
    let wasm_src = island_dir.join("pn_island.wasm");
    let boot_src = island_dir.join("boot.js");
    if !wasm_src.is_file() {
        return Err(SiteError::InvalidInput(format!(
            "Missing staged island WASM '{}'.",
            wasm_src.display()
        )));
    }
    if !boot_src.is_file() {
        return Err(SiteError::InvalidInput(format!(
            "Missing staged island boot.js '{}'.",
            boot_src.display()
        )));
    }
    let wasm_bytes = fs::read(&wasm_src)?;
    let boot_bytes = fs::read(&boot_src)?;
    let wasm_name = format!("{}-pn_island.wasm", sha256_hex12(&wasm_bytes));
    let boot_name = format!("{}-pn_island.js", sha256_hex12(&boot_bytes));
    let dst_dir = out_dir.join("assets/islands");
    fs::create_dir_all(&dst_dir)?;
    fs::write(dst_dir.join(&wasm_name), &wasm_bytes)?;
    fs::write(dst_dir.join(&boot_name), &boot_bytes)?;
    Ok(IslandAssets {
        wasm_rel: format!("islands/{wasm_name}"),
        boot_rel: format!("islands/{boot_name}"),
        wasm_sri: sha256_sri(&wasm_bytes),
        boot_sri: sha256_sri(&boot_bytes),
        wasm_gzip_bytes: deterministic_gzip_len(&wasm_bytes)?,
        boot_js_gzip_bytes: deterministic_gzip_len(&boot_bytes)?,
    })
}

pub fn build_site(opts: &BuildOptions) -> Result<BuildManifest, SiteError> {
    if opts.target == SiteTarget::GhPages
        && (opts.arcade_dir.is_some() || opts.island_dir.is_some())
    {
        return Err(SiteError::CliUsage(
            "gh-pages target is strictly 0 B JS / 0 B WASM and cannot use --arcade-dir or --island-dir."
                .to_owned(),
        ));
    }
    let data = ingest_repo(&opts.repo)?;
    verify_plan_dag(&data.plan_nodes)?;
    verify_doc_headers(&data.principle_docs)?;
    verify_doc_headers(&data.design_docs)?;
    verify_doc_headers(&data.spec_docs)?;
    verify_doc_headers(&data.adr_docs)?;
    verify_doc_headers(&data.feature_docs)?;
    verify_doc_headers(&data.brand_docs)?;
    verify_doc_headers(&data.dossier_docs)?;
    verify_doc_headers(&data.research_docs)?;
    verify_doc_headers(&data.learn_docs)?;
    verify_brand_token_parity(&opts.repo, &data.themes)?;

    if opts.out.exists() {
        fs::remove_dir_all(&opts.out)?;
    }
    fs::create_dir_all(&opts.out)?;

    write_theme_and_assets(
        &opts.repo,
        &opts.out,
        &data.themes,
        opts.target,
        opts.fonts_dir.as_deref(),
    )?;
    let proofs = generate_proofs(&opts.out)?;
    crate::core::og::write_route_og_cards(&opts.out)?;
    let arcade = match opts.arcade_dir.as_deref() {
        Some(dir) => Some(stage_arcade_assets(dir, &opts.out)?),
        None => None,
    };
    let island = match (opts.target, opts.island_dir.as_deref()) {
        (SiteTarget::Website, Some(dir)) => Some(stage_island_assets(dir, &opts.out)?),
        _ => None,
    };

    // Compute asset version hashes AFTER proofs, CSS, arcade, and island assets are emitted.
    let asset_versions = compute_asset_versions(&opts.out.join("assets"))?;
    let resolver =
        UrlResolver::new(&opts.origin, &opts.base_path).with_asset_versions(asset_versions);
    let git_sha = resolve_git_sha(&opts.repo);

    let route_count = emit_site(
        &data,
        &proofs,
        opts.target,
        &resolver,
        &git_sha,
        arcade.as_ref(),
        island.as_ref(),
        &opts.out,
    )?;
    prune_unreferenced_brand_assets(&opts.out)?;

    let stats = verify_site_full(
        &opts.repo,
        &opts.out,
        &resolver.base_path,
        arcade.is_some(),
        island.is_some(),
        opts.target,
    )?;

    let gates_passed = proofs.gate_report.gates.iter().filter(|g| g.passed).count() as u64;
    let gates_total = proofs.gate_report.gates.len() as u64;

    let mut proof_digests = String::from("{");
    for (idx, p) in proofs.artifacts.iter().enumerate() {
        if idx > 0 {
            proof_digests.push_str(", ");
        }
        proof_digests.push_str(&format!(
            "\"{}\": {{\"width\": {}, \"height\": {}, \"bytes\": {}, \"fnv1a64\": \"{}\"}}",
            p.filename, p.width, p.height, p.bytes, p.fnv1a64
        ));
    }
    proof_digests.push('}');

    let mut extras = BTreeMap::new();
    extras.insert(
        "target".to_owned(),
        ManifestVal::Str(opts.target.as_str().to_owned()),
    );
    extras.insert(
        "security_header_mode".to_owned(),
        ManifestVal::Str(opts.target.security_header_mode().to_owned()),
    );
    if let Some(a) = &arcade {
        extras.insert(
            "arcade_wasm_gzip_bytes".to_owned(),
            ManifestVal::Int(a.wasm_gzip_bytes as u64),
        );
        extras.insert(
            "arcade_boot_js_gzip_bytes".to_owned(),
            ManifestVal::Int(a.boot_js_gzip_bytes as u64),
        );
    }
    if let Some(i) = &island {
        extras.insert(
            "island_wasm_gzip_bytes".to_owned(),
            ManifestVal::Int(i.wasm_gzip_bytes as u64),
        );
        extras.insert(
            "island_boot_js_gzip_bytes".to_owned(),
            ManifestVal::Int(i.boot_js_gzip_bytes as u64),
        );
    }
    extras.insert(
        "crate_count".to_owned(),
        ManifestVal::Int(data.crates.len() as u64),
    );
    extras.insert(
        "g13_states_checked".to_owned(),
        ManifestVal::Int(proofs.g13_audit.states_checked as u64),
    );
    extras.insert(
        "g13_min_fg_ratio".to_owned(),
        ManifestVal::Float(proofs.g13_audit.min_fg_canvas_ratio),
    );
    extras.insert(
        "g13_min_capsule_ratio".to_owned(),
        ManifestVal::Float(proofs.g13_audit.min_capsule_ratio),
    );
    extras.insert("gates_passed".to_owned(), ManifestVal::Int(gates_passed));
    extras.insert("gates_total".to_owned(), ManifestVal::Int(gates_total));
    extras.insert(
        "proof_artifacts".to_owned(),
        ManifestVal::RawJson(proof_digests),
    );

    let manifest = BuildManifest {
        git_sha,
        version: data.version,
        origin: resolver.origin,
        base_path: if resolver.base_path.is_empty() {
            "/".to_owned()
        } else {
            resolver.base_path
        },
        route_count,
        js_file_count: stats.js_file_count,
        wasm_file_count: stats.wasm_file_count,
        max_page_gzip_bytes: stats.max_page_gzip_bytes,
        total_bytes: stats.total_bytes,
        broken_link_count: stats.broken_link_count,
        extras,
    };
    manifest.write_to(&opts.out)?;
    Ok(manifest)
}

pub fn check_site(opts: &CheckOptions) -> Result<BuildManifest, SiteError> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let owned_temp;
    let out_dir = match &opts.out {
        Some(path) => path.clone(),
        None => {
            owned_temp =
                std::env::temp_dir().join(format!("pn-site-check-{}-{nanos}", std::process::id()));
            owned_temp
        }
    };
    let build_opts = BuildOptions {
        repo: opts.repo.clone(),
        out: out_dir.clone(),
        origin: opts.origin.clone(),
        base_path: opts.base_path.clone(),
        arcade_dir: opts.arcade_dir.clone(),
        island_dir: opts.island_dir.clone(),
        fonts_dir: opts.fonts_dir.clone(),
        target: opts.target,
    };
    let manifest = build_site(&build_opts)?;
    if opts.out.is_none() {
        let _ = fs::remove_dir_all(&out_dir);
    }
    Ok(manifest)
}
