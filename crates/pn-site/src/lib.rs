#![forbid(unsafe_code)]

pub mod core;
#[allow(dead_code)]
#[path = "icons/file_icons.rs"]
pub(crate) mod file_icons;
#[allow(dead_code)]
#[path = "icons/ir.rs"]
pub(crate) mod ir;
pub mod prangri;
#[allow(dead_code)]
#[path = "icons/trinity_vectors.rs"]
pub(crate) mod trinity_vectors;
#[allow(dead_code)]
#[path = "icons/ui_icons.rs"]
pub(crate) mod ui_icons;

use crate::core::edge::{
    BuildManifest, ManifestVal, SiteTarget, resolve_git_sha, resolve_lastmod_date, sha256_hex,
    sha256_hex12, sha256_sri,
};
use crate::core::error::SiteError;
pub use crate::core::pages_deploy::{DeployOptions, DeployReport, deploy_pages};
use crate::core::url::{UrlResolver, compute_asset_versions};
use crate::core::verify::{
    FLAGSHIP_BOOT_JS_GZIP_HARD_CAP, FLAGSHIP_CSS_GZIP_HARD_CAP, FLAGSHIP_WASM_GZIP_HARD_CAP,
    deterministic_gzip_len, verify_brand_token_parity, verify_doc_headers, verify_plan_dag,
    verify_site_all,
};
use crate::prangri::cli::{BuildOptions, CheckOptions};
use crate::prangri::ingest::ingest_repo;
use crate::prangri::proofs::generate_proofs;
use crate::prangri::routes::{ArcadeAssets, FlagshipAssets, IslandAssets, emit_site};

const FLAGSHIP_CSS: &str = include_str!("../assets/flagship.css");
use crate::prangri::theme::{prune_unreferenced_brand_assets, write_theme_and_assets};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_STAGED_ASSET_BYTES: usize = 32 * 1024 * 1024;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0x20000;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(
    unix,
    not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;

#[cfg(target_os = "linux")]
const UNIX_O_NONBLOCK: i32 = 0x800;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NONBLOCK: i32 = 0x0004;
#[cfg(all(
    unix,
    not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))
))]
const UNIX_O_NONBLOCK: i32 = 0;

fn read_regular_asset_capped(path: &Path, label: &str) -> Result<Vec<u8>, SiteError> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        reject_symlink_ancestors(parent)?;
    }
    let pre = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Err(SiteError::InvalidInput(format!(
                "Missing staged {label} '{}'.",
                path.display()
            )));
        }
        Err(err) => return Err(SiteError::Io(err)),
    };
    if pre.file_type().is_symlink() || !pre.file_type().is_file() {
        return Err(SiteError::InvalidInput(format!(
            "Refusing symlink or non-regular staged {label} '{}'.",
            path.display()
        )));
    }
    if pre.len() > MAX_STAGED_ASSET_BYTES as u64 {
        return Err(SiteError::InvalidInput(format!(
            "Staged {label} '{}' exceeds {MAX_STAGED_ASSET_BYTES} byte cap.",
            path.display()
        )));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
    }
    let file = opts.open(path)?;
    let post = file.metadata()?;
    if !post.file_type().is_file() {
        return Err(SiteError::InvalidInput(format!(
            "Opened staged {label} '{}' is not a regular file.",
            path.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if pre.dev() != post.dev() || pre.ino() != post.ino() {
            return Err(SiteError::InvalidInput(format!(
                "Staged {label} '{}' changed identity while opening.",
                path.display()
            )));
        }
    }
    if post.len() > MAX_STAGED_ASSET_BYTES as u64 {
        return Err(SiteError::InvalidInput(format!(
            "Staged {label} '{}' exceeds {MAX_STAGED_ASSET_BYTES} byte cap.",
            path.display()
        )));
    }
    let cap = (MAX_STAGED_ASSET_BYTES as u64).saturating_add(1);
    let mut buf = Vec::with_capacity((post.len() as usize).min(MAX_STAGED_ASSET_BYTES));
    file.take(cap).read_to_end(&mut buf)?;
    if buf.len() > MAX_STAGED_ASSET_BYTES {
        return Err(SiteError::InvalidInput(format!(
            "Staged {label} '{}' exceeded {MAX_STAGED_ASSET_BYTES} byte cap.",
            path.display()
        )));
    }
    Ok(buf)
}

fn is_system_root_symlink(path: &Path) -> bool {
    #[cfg(target_os = "macos")]
    {
        matches!(path.to_str(), Some("/var" | "/tmp" | "/etc"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        false
    }
}

fn reject_symlink_dir(dir: &Path) -> Result<(), SiteError> {
    match fs::symlink_metadata(dir) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                return Err(SiteError::InvalidInput(format!(
                    "Refusing symlink or non-directory ancestor '{}'.",
                    dir.display()
                )));
            }
            Ok(())
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(SiteError::Io(err)),
    }
}

fn reject_symlink_ancestors(dir: &Path) -> Result<(), SiteError> {
    for ancestor in dir.ancestors() {
        if ancestor.as_os_str().is_empty()
            || ancestor.parent().is_none()
            || is_system_root_symlink(ancestor)
        {
            continue;
        }
        reject_symlink_dir(ancestor)?;
    }
    Ok(())
}

fn verify_existing_real_dir(dir: &Path) -> Result<(), SiteError> {
    reject_symlink_ancestors(dir)?;
    if is_system_root_symlink(dir) {
        let meta = fs::metadata(dir)?;
        if !meta.file_type().is_dir() {
            return Err(SiteError::InvalidInput(format!(
                "Refusing non-directory '{}'.",
                dir.display()
            )));
        }
        return Ok(());
    }
    let meta = fs::symlink_metadata(dir)?;
    if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
        return Err(SiteError::InvalidInput(format!(
            "Refusing symlink or non-directory '{}'.",
            dir.display()
        )));
    }
    Ok(())
}

fn ensure_safe_dir_nofollow(dir: &Path) -> Result<(), SiteError> {
    if dir.as_os_str().is_empty() {
        return Ok(());
    }
    let mut to_create: Vec<PathBuf> = Vec::new();
    let mut cur = dir;
    loop {
        match fs::symlink_metadata(cur) {
            Ok(_) => {
                verify_existing_real_dir(cur)?;
                break;
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                to_create.push(cur.to_path_buf());
                match cur.parent() {
                    Some(parent) if !parent.as_os_str().is_empty() && parent != cur => {
                        cur = parent;
                    }
                    _ => break,
                }
            }
            Err(err) => return Err(SiteError::Io(err)),
        }
    }
    for sub in to_create.into_iter().rev() {
        match fs::create_dir(&sub) {
            Ok(()) => {}
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(SiteError::Io(err)),
        }
        verify_existing_real_dir(&sub)?;
    }
    verify_existing_real_dir(dir)
}

fn check_regular_target_or_missing(path: &Path) -> Result<(), SiteError> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(SiteError::InvalidInput(format!(
                    "Refusing to overwrite symlink or non-regular '{}'.",
                    path.display()
                )));
            }
            Ok(())
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(SiteError::Io(err)),
    }
}

fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> Result<(), SiteError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        ensure_safe_dir_nofollow(parent)?;
    }
    check_regular_target_or_missing(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let base = path.file_name().and_then(|s| s.to_str()).unwrap_or("asset");
    let pid = std::process::id();
    let mut opened = None;
    for _ in 0..64u32 {
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp = parent.join(format!(".{base}.tmp.{pid}.{seq}"));
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            opts.mode(0o644)
                .custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
        }
        match opts.open(&tmp) {
            Ok(file) => {
                opened = Some((tmp, file));
                break;
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(SiteError::Io(err)),
        }
    }
    let Some((tmp, mut file)) = opened else {
        return Err(SiteError::InvalidInput(format!(
            "Failed allocating unique temp file for '{}'.",
            path.display()
        )));
    };
    let write_res = (|| -> io::Result<()> {
        let meta = file.metadata()?;
        if !meta.file_type().is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "temp file is not regular",
            ));
        }
        file.write_all(bytes)?;
        file.sync_all()
    })();
    drop(file);
    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(SiteError::Io(err));
    }
    if let Err(err) = reject_symlink_ancestors(parent) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    if let Err(err) = check_regular_target_or_missing(path) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(SiteError::Io(err));
    }
    Ok(())
}

fn stage_arcade_assets(arcade_dir: &Path, out_dir: &Path) -> Result<ArcadeAssets, SiteError> {
    let wasm_src = arcade_dir.join("pn_arcade.wasm");
    let boot_src = arcade_dir.join("boot.js");
    let wasm_bytes = read_regular_asset_capped(&wasm_src, "arcade WASM")?;
    let boot_bytes = read_regular_asset_capped(&boot_src, "arcade boot.js")?;
    let dst_dir = out_dir.join("assets/arcade");
    ensure_safe_dir_nofollow(&dst_dir)?;
    write_atomic_nofollow(&dst_dir.join("pn_arcade.wasm"), &wasm_bytes)?;
    write_atomic_nofollow(&dst_dir.join("boot.js"), &boot_bytes)?;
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
    let wasm_bytes = read_regular_asset_capped(&wasm_src, "island WASM")?;
    let boot_bytes = read_regular_asset_capped(&boot_src, "island boot.js")?;
    let wasm_name = format!("{}-pn_island.wasm", sha256_hex12(&wasm_bytes));
    let boot_name = format!("{}-pn_island.js", sha256_hex12(&boot_bytes));
    let dst_dir = out_dir.join("assets/islands");
    ensure_safe_dir_nofollow(&dst_dir)?;
    write_atomic_nofollow(&dst_dir.join(&wasm_name), &wasm_bytes)?;
    write_atomic_nofollow(&dst_dir.join(&boot_name), &boot_bytes)?;
    Ok(IslandAssets {
        wasm_rel: format!("islands/{wasm_name}"),
        boot_rel: format!("islands/{boot_name}"),
        wasm_sri: sha256_sri(&wasm_bytes),
        boot_sri: sha256_sri(&boot_bytes),
        wasm_gzip_bytes: deterministic_gzip_len(&wasm_bytes)?,
        boot_js_gzip_bytes: deterministic_gzip_len(&boot_bytes)?,
    })
}

fn stage_flagship_assets(flagship_dir: &Path, out_dir: &Path) -> Result<FlagshipAssets, SiteError> {
    let wasm_src = flagship_dir.join("pn_flagship.wasm");
    let boot_src = flagship_dir.join("boot.js");
    let wasm_bytes = read_regular_asset_capped(&wasm_src, "flagship WASM")?;
    let boot_bytes = read_regular_asset_capped(&boot_src, "flagship boot.js")?;
    let wasm_gz = deterministic_gzip_len(&wasm_bytes)?;
    if wasm_gz > FLAGSHIP_WASM_GZIP_HARD_CAP {
        return Err(SiteError::BudgetExceeded(format!(
            "pn_flagship.wasm gzip {wasm_gz} B exceeds {FLAGSHIP_WASM_GZIP_HARD_CAP} B cap."
        )));
    }
    let boot_gz = deterministic_gzip_len(&boot_bytes)?;
    if boot_gz > FLAGSHIP_BOOT_JS_GZIP_HARD_CAP {
        return Err(SiteError::BudgetExceeded(format!(
            "flagship boot.js gzip {boot_gz} B exceeds {FLAGSHIP_BOOT_JS_GZIP_HARD_CAP} B cap."
        )));
    }
    let css_gz = deterministic_gzip_len(FLAGSHIP_CSS.as_bytes())?;
    if css_gz > FLAGSHIP_CSS_GZIP_HARD_CAP {
        return Err(SiteError::BudgetExceeded(format!(
            "flagship.css gzip {css_gz} B exceeds {FLAGSHIP_CSS_GZIP_HARD_CAP} B cap."
        )));
    }
    let wasm_name = format!("{}-pn_flagship.wasm", sha256_hex12(&wasm_bytes));
    let boot_name = format!("{}-pn_flagship.js", sha256_hex12(&boot_bytes));
    let dst_dir = out_dir.join("assets/flagship");
    ensure_safe_dir_nofollow(&dst_dir)?;
    write_atomic_nofollow(&dst_dir.join(&wasm_name), &wasm_bytes)?;
    write_atomic_nofollow(&dst_dir.join(&boot_name), &boot_bytes)?;
    crate::prangri::theme::write_hashed_css_asset(
        &out_dir.join("assets"),
        "flagship",
        FLAGSHIP_CSS.as_bytes(),
    )?;
    Ok(FlagshipAssets {
        wasm_rel: format!("flagship/{wasm_name}"),
        boot_rel: format!("flagship/{boot_name}"),
        wasm_sri: sha256_sri(&wasm_bytes),
        boot_sri: sha256_sri(&boot_bytes),
        wasm_gzip_bytes: wasm_gz,
        boot_js_gzip_bytes: boot_gz,
    })
}

fn prepare_clean_output_dir(out_dir: &Path) -> Result<(), SiteError> {
    reject_symlink_ancestors(out_dir)?;
    match fs::symlink_metadata(out_dir) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                return Err(SiteError::InvalidInput(format!(
                    "Refusing to remove symlink or non-directory output path '{}'.",
                    out_dir.display()
                )));
            }
            fs::remove_dir_all(out_dir)?;
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(SiteError::Io(err)),
    }
    ensure_safe_dir_nofollow(out_dir)
}

pub fn build_site(opts: &BuildOptions) -> Result<BuildManifest, SiteError> {
    if opts.target == SiteTarget::GhPages
        && (opts.arcade_dir.is_some() || opts.island_dir.is_some() || opts.flagship_dir.is_some())
    {
        return Err(SiteError::CliUsage(
            "gh-pages target is strictly 0 B JS / 0 B WASM and cannot use --arcade-dir, --island-dir, or --flagship-dir."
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

    prepare_clean_output_dir(&opts.out)?;

    write_theme_and_assets(
        &opts.repo,
        &opts.out,
        &data.themes,
        opts.target,
        opts.fonts_dir.as_deref(),
    )?;
    let proofs = generate_proofs(&opts.out)?;
    crate::core::og::write_route_og_cards(&opts.out)?;
    crate::core::og::write_favicons_from_repo(&opts.repo, &opts.out)?;
    let arcade = match opts.arcade_dir.as_deref() {
        Some(dir) => Some(stage_arcade_assets(dir, &opts.out)?),
        None => None,
    };
    let island = match (opts.target, opts.island_dir.as_deref()) {
        (SiteTarget::Website, Some(dir)) => Some(stage_island_assets(dir, &opts.out)?),
        _ => None,
    };
    let flagship = match (opts.target, opts.flagship_dir.as_deref()) {
        (SiteTarget::Website, Some(dir)) => Some(stage_flagship_assets(dir, &opts.out)?),
        _ => None,
    };

    // Compute asset version hashes AFTER proofs, CSS, arcade, island, and flagship assets are emitted.
    let asset_versions = compute_asset_versions(&opts.out.join("assets"))?;
    let resolver =
        UrlResolver::new(&opts.origin, &opts.base_path).with_asset_versions(asset_versions);
    let git_sha = resolve_git_sha(&opts.repo);
    let (lastmod_date, lastmod_source) = resolve_lastmod_date(&opts.repo, &data.changelog_md);

    let route_count = emit_site(
        &data,
        &proofs,
        opts.target,
        &resolver,
        &git_sha,
        &lastmod_date,
        arcade.as_ref(),
        island.as_ref(),
        flagship.as_ref(),
        &opts.out,
    )?;
    prune_unreferenced_brand_assets(&opts.out)?;

    let stats = verify_site_all(
        &opts.repo,
        &opts.out,
        &resolver.base_path,
        arcade.is_some(),
        island.is_some(),
        flagship.is_some(),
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
    extras.insert("pillar".to_owned(), ManifestVal::Str("prangri".to_owned()));
    extras.insert(
        "design_system_version".to_owned(),
        ManifestVal::Str("editorial-v3".to_owned()),
    );
    extras.insert(
        "webfont_mode".to_owned(),
        ManifestVal::Str("editorial-system".to_owned()),
    );
    extras.insert("webfont_total_bytes".to_owned(), ManifestVal::Int(0));
    extras.insert(
        "license".to_owned(),
        ManifestVal::Str("Apache-2.0".to_owned()),
    );
    extras.insert("maturity".to_owned(), ManifestVal::Str("pre_ga".to_owned()));
    extras.insert(
        "rss_path".to_owned(),
        ManifestVal::Str("/rss.xml".to_owned()),
    );
    extras.insert(
        "llms_path".to_owned(),
        ManifestVal::Str("/llms.txt".to_owned()),
    );
    extras.insert("json_ld_enabled".to_owned(), ManifestVal::Bool(true));
    extras.insert(
        "lastmod_source".to_owned(),
        ManifestVal::Str(lastmod_source.to_owned()),
    );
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
    if let Some(f) = &flagship {
        extras.insert(
            "flagship_wasm_gzip_bytes".to_owned(),
            ManifestVal::Int(f.wasm_gzip_bytes as u64),
        );
        extras.insert(
            "flagship_boot_js_gzip_bytes".to_owned(),
            ManifestVal::Int(f.boot_js_gzip_bytes as u64),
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
        nx_css_sha256: sha256_hex(crate::prangri::theme::NX_CSS.as_bytes()),
        tier1_js_bytes: stats.tier1_js_bytes,
        css_assets: stats.css_assets,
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
            let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            owned_temp = std::env::temp_dir().join(format!(
                "pn-site-check-{}-{nanos}-{seq}",
                std::process::id()
            ));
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
        flagship_dir: opts.flagship_dir.clone(),
        fonts_dir: opts.fonts_dir.clone(),
        target: opts.target,
    };
    let manifest = build_site(&build_opts)?;
    if opts.out.is_none() {
        let _ = fs::remove_dir_all(&out_dir);
    }
    Ok(manifest)
}

#[cfg(all(test, unix))]
mod lib_hardening_tests {
    use super::*;

    #[test]
    fn ensure_safe_dir_nofollow_rejects_symlink_ancestors() {
        use std::os::unix::fs::symlink;

        let base = std::env::temp_dir().join(format!("pn-site-lib-sym-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let real = base.join("real");
        let link = base.join("link");
        let _ = fs::create_dir_all(&real);
        let _ = symlink(&real, &link);

        assert!(ensure_safe_dir_nofollow(&link.join("nested")).is_err());
        assert!(!real.join("nested").exists());

        let existing_sub = real.join("existing_sub");
        let _ = fs::create_dir_all(&existing_sub);
        let secret = existing_sub.join("keep.txt");
        let _ = fs::write(&secret, b"keep");
        assert!(prepare_clean_output_dir(&link.join("existing_sub")).is_err());
        assert_eq!(fs::read(&secret).ok().as_deref(), Some(&b"keep"[..]));
        assert!(read_regular_asset_capped(&link.join("existing_sub/keep.txt"), "asset").is_err());
        assert!(write_atomic_nofollow(&link.join("existing_sub/out.bin"), b"nope").is_err());
        let _ = fs::remove_dir_all(&base);
    }
}
