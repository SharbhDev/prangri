use crate::core::error::SiteError;
use crate::core::theme_toml::{ParsedTheme, parse_theme_toml};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};

const MAX_INGEST_FILE_BYTES: u64 = 8 * 1024 * 1024;
const MAX_INGEST_DIR_ENTRIES: usize = 4_096;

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

fn read_regular_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, SiteError> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(SiteError::SecurityViolation(format!(
            "source file '{}' must be a regular non-symlink file",
            path.display()
        )));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = opts.open(path)?;
    let fmeta = file.metadata()?;
    if !fmeta.file_type().is_file() {
        return Err(SiteError::SecurityViolation(format!(
            "source file '{}' is not a regular file",
            path.display()
        )));
    }
    if fmeta.len() > max_bytes {
        return Err(SiteError::BudgetExceeded(format!(
            "source file '{}' exceeds {max_bytes} byte limit",
            path.display()
        )));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)?;
    if buf.len() as u64 > max_bytes {
        return Err(SiteError::BudgetExceeded(format!(
            "source file '{}' exceeds {max_bytes} byte limit",
            path.display()
        )));
    }
    String::from_utf8(buf).map_err(|e| {
        SiteError::InvalidInput(format!(
            "source file '{}' is not valid UTF-8: {e}",
            path.display()
        ))
    })
}

fn read_dir_bounded(dir: &Path) -> Result<Vec<fs::DirEntry>, SiteError> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        if entries.len() >= MAX_INGEST_DIR_ENTRIES {
            return Err(SiteError::BudgetExceeded(format!(
                "directory '{}' exceeded {MAX_INGEST_DIR_ENTRIES} entries",
                dir.display()
            )));
        }
        entries.push(entry?);
    }
    entries.sort_by_key(|e| e.file_name());
    Ok(entries)
}

#[derive(Debug, Clone)]
pub struct DocPage {
    pub rel_path: String,
    pub source_dir: String,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub status: String,
    pub is_superseded: bool,
    pub body_md: String,
}

#[derive(Debug, Clone)]
pub struct PlanMeta {
    pub key: String,
    pub kind: String,
    pub epic: Option<String>,
    pub depends_on: Vec<String>,
    pub rel_path: String,
}

#[derive(Debug, Clone)]
pub struct CrateInfo {
    pub name: String,
    pub description: String,
    pub path: String,
    pub external_deps: usize,
    pub forbids_unsafe: bool,
}

#[derive(Debug, Clone)]
pub struct WallpaperEntry {
    pub filename: String,
    pub device_kind: String,
    pub device_label: String,
    pub resolution: String,
    pub width: u32,
    pub height: u32,
    pub label: String,
}

#[derive(Debug, Clone)]
pub struct NarrativeConfig {
    pub canonical_url: String,
    pub title: String,
    pub meta_description: String,
    pub github_description: String,
    pub headline: String,
    pub tagline: String,
    pub subhead: String,
    pub maturity_stage: String,
    pub maturity_label: String,
    pub trinity_sharbh: String,
    pub trinity_shulni: String,
    pub trinity_prangri: String,
    pub trinity_mandrh: String,
}

const DEFAULT_MANDRH_BLURB: &str = "Mandrh isolates autonomous agents in hardware-verified compartments with a 12-op capability ABI, sealed Tier A/B fork_world(), zero-SSH hardened Linux UKI, and channel-bound attestation (ADR-0033).";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefCmd {
    pub binary: String,
    pub subcommand: String,
    pub anchor: String,
    pub maturity: String,
    pub flags: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefCrate {
    pub name: String,
    pub zero_dep: bool,
    pub maturity: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefDiag {
    pub code: String,
    pub category: String,
    pub fix_kind: String,
    pub auto_fix: bool,
    pub maturity: String,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefEnv {
    pub name: String,
    pub maturity: String,
    pub summary: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReferenceFacts {
    pub cmds: Vec<RefCmd>,
    pub crates: Vec<RefCrate>,
    pub diags: Vec<RefDiag>,
    pub envs: Vec<RefEnv>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbiHeaderEntry {
    pub path: String,
    pub wave: String,
    pub sha256: String,
    pub bytes: String,
    pub static_asserts: String,
    pub exports: String,
}

#[derive(Debug, Clone)]
pub struct SiteData {
    pub repo_root: PathBuf,
    pub version: String,
    pub narrative: NarrativeConfig,
    pub changelog_md: String,
    pub crates: Vec<CrateInfo>,
    pub wave2_modules: Vec<String>,
    pub wave3_packages: Vec<String>,
    pub probe_c_loc: usize,
    pub abi_version: String,
    pub abi_struct_count: usize,
    pub abi_headers: Vec<AbiHeaderEntry>,
    pub ref_facts: ReferenceFacts,
    pub katas: Vec<KataEntry>,
    pub themes: BTreeMap<String, ParsedTheme>,
    pub wallpapers: Vec<WallpaperEntry>,
    pub guide_docs: Vec<DocPage>,
    pub design_docs: Vec<DocPage>,
    pub spec_docs: Vec<DocPage>,
    pub adr_docs: Vec<DocPage>,
    pub principle_docs: Vec<DocPage>,
    pub plan_docs: Vec<DocPage>,
    pub feature_docs: Vec<DocPage>,
    pub brand_docs: Vec<DocPage>,
    pub dossier_docs: Vec<DocPage>,
    pub research_docs: Vec<DocPage>,
    pub learn_docs: Vec<DocPage>,
    pub plan_nodes: Vec<PlanMeta>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KataEntry {
    pub id: String,
    pub track: String,
    pub difficulty: String,
    pub verifier: String,
    pub entry_file: String,
    pub expected_fail_signature: String,
    pub title: String,
    pub summary: String,
    pub hint: String,
}

fn has_kata_forbidden_char(s: &str) -> bool {
    s.chars().any(|c| {
        c.is_control()
            || matches!(
                c,
                '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
            )
    })
}

fn parse_katas_yaml(raw: &str) -> Result<Vec<KataEntry>, SiteError> {
    let mut katas: Vec<KataEntry> = Vec::new();
    let mut hints: BTreeMap<String, String> = BTreeMap::new();
    for (idx, line) in raw.lines().enumerate() {
        let lineno = idx + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if has_kata_forbidden_char(trimmed) {
            return Err(SiteError::InvalidInput(format!(
                "learn/katas.yaml:{lineno}: forbidden control or BiDi character."
            )));
        }
        if let Some(rest) = trimmed.strip_prefix("kata:") {
            let parts: Vec<&str> = rest.trim().split('|').collect();
            if parts.len() != 8 {
                return Err(SiteError::InvalidInput(format!(
                    "learn/katas.yaml:{lineno}: expected 8 pipe fields in kata row."
                )));
            }
            katas.push(KataEntry {
                id: parts[0].trim().to_owned(),
                track: parts[1].trim().to_owned(),
                difficulty: parts[2].trim().to_owned(),
                verifier: parts[3].trim().to_owned(),
                entry_file: parts[4].trim().to_owned(),
                expected_fail_signature: parts[5].trim().to_owned(),
                title: parts[6].trim().to_owned(),
                summary: parts[7].trim().to_owned(),
                hint: String::new(),
            });
        } else if let Some(rest) = trimmed.strip_prefix("hint:")
            && let Some((id, h)) = rest.trim().split_once('|')
        {
            hints.insert(id.trim().to_owned(), h.trim().to_owned());
        }
    }
    for k in &mut katas {
        if let Some(h) = hints.remove(&k.id) {
            k.hint = h;
        }
    }
    Ok(katas)
}

pub fn ingest_repo(repo_root: &Path) -> Result<SiteData, SiteError> {
    let version = read_regular_utf8_capped(&repo_root.join("VERSION"), MAX_INGEST_FILE_BYTES)?
        .trim()
        .to_owned();
    let narrative_raw = read_regular_utf8_capped(
        &repo_root.join("brand/narrative.yaml"),
        MAX_INGEST_FILE_BYTES,
    )?;
    let narrative = parse_narrative_yaml(&narrative_raw)?;
    let changelog_md =
        read_regular_utf8_capped(&repo_root.join("CHANGELOG.md"), MAX_INGEST_FILE_BYTES)
            .unwrap_or_default();
    let themes_raw = read_regular_utf8_capped(
        &repo_root.join("brand/themes/prangri.toml"),
        MAX_INGEST_FILE_BYTES,
    )?;
    let themes = parse_theme_toml(&themes_raw)?;
    let wallpapers = discover_wallpapers(repo_root);

    let crates = ingest_workspace_crates(repo_root)?;
    let wave2_modules = discover_wave2_modules(repo_root);
    let wave3_packages = discover_wave3_packages(repo_root);

    let probe_c =
        read_regular_utf8_capped(&repo_root.join("probes/sbc/main.c"), MAX_INGEST_FILE_BYTES)
            .unwrap_or_default();
    let probe_c_loc = probe_c.lines().count();

    let sbc_h = read_regular_utf8_capped(
        &repo_root.join("wave2/sbc/abi/sbc.h"),
        MAX_INGEST_FILE_BYTES,
    )
    .unwrap_or_default();
    let abi_version = sbc_h
        .lines()
        .find_map(|l| {
            l.trim()
                .strip_prefix("#define SRX_ABI_VERSION")
                .map(|v| v.trim().to_owned())
        })
        .unwrap_or_else(|| "1u".to_owned());
    let abi_struct_count = sbc_h
        .lines()
        .filter(|l| l.trim_start().starts_with("typedef struct"))
        .count();

    let guide_specs = [
        ("README.md", "overview"),
        ("AGENTS.md", "agents"),
        ("CONTRIBUTING.md", "contributing"),
        ("DEFERRED.md", "deferred"),
        ("SECURITY.md", "security"),
        ("GOVERNANCE.md", "governance"),
    ];
    let mut guide_docs = Vec::new();
    for (rel, slug) in guide_specs {
        let path = repo_root.join(rel);
        if is_real_file(&path) {
            guide_docs.push(parse_doc(repo_root, rel, slug)?);
        }
    }

    let design_docs = ingest_dir_docs(repo_root, "design")?;
    let spec_docs = ingest_dir_docs(repo_root, "specs")?;
    let adr_docs = ingest_dir_docs(repo_root, "adr")?;
    let principle_docs = ingest_dir_docs(repo_root, "principles")?;
    let feature_docs = ingest_dir_docs(repo_root, "features")?;
    let brand_docs = ingest_brand_docs(repo_root)?;
    let dossier_docs = ingest_dossiers(repo_root)?;
    let research_docs = ingest_dir_docs(repo_root, "research")?;
    let learn_docs = ingest_dir_docs(repo_root, "learn")?;
    let (plan_docs, plan_nodes) = ingest_plan_docs(repo_root)?;
    let abi_golden_path = repo_root.join(".srx/abi-golden.yaml");
    let abi_headers = if is_real_file(&abi_golden_path) {
        let raw = read_regular_utf8_capped(&abi_golden_path, MAX_INGEST_FILE_BYTES)?;
        parse_abi_golden_headers(&raw)
    } else {
        Vec::new()
    };
    let ref_facts_path = repo_root.join(".srx/reference-facts.yaml");
    let ref_facts = if is_real_file(&ref_facts_path) {
        let raw = read_regular_utf8_capped(&ref_facts_path, MAX_INGEST_FILE_BYTES)?;
        parse_reference_facts(&raw)?
    } else {
        ReferenceFacts::default()
    };
    let katas_path = repo_root.join("learn/katas.yaml");
    let katas = if is_real_file(&katas_path) {
        let raw = read_regular_utf8_capped(&katas_path, MAX_INGEST_FILE_BYTES)?;
        parse_katas_yaml(&raw)?
    } else {
        Vec::new()
    };

    Ok(SiteData {
        repo_root: repo_root.to_path_buf(),
        version,
        narrative,
        changelog_md,
        crates,
        wave2_modules,
        wave3_packages,
        probe_c_loc,
        abi_version,
        abi_struct_count,
        abi_headers,
        ref_facts,
        katas,
        themes,
        wallpapers,
        guide_docs,
        design_docs,
        spec_docs,
        adr_docs,
        principle_docs,
        plan_docs,
        feature_docs,
        brand_docs,
        dossier_docs,
        research_docs,
        learn_docs,
        plan_nodes,
    })
}

fn unquote_yaml_value(raw: &str) -> String {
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

fn parse_narrative_yaml(text: &str) -> Result<NarrativeConfig, SiteError> {
    let mut sections: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut current_section: Option<String> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if indent == 0 {
            if let Some((k, v)) = trimmed.split_once(':') {
                let key = k.trim();
                if v.trim().is_empty() {
                    current_section = Some(key.to_owned());
                    sections.entry(key.to_owned()).or_default();
                } else {
                    current_section = None;
                }
            }
        } else if indent == 2
            && let Some(sec) = current_section.as_deref()
            && let Some((k, v)) = trimmed.split_once(':')
        {
            sections
                .entry(sec.to_owned())
                .or_default()
                .insert(k.trim().to_owned(), unquote_yaml_value(v));
        }
    }
    let req = |sec: &str, key: &str| {
        sections
            .get(sec)
            .and_then(|m| m.get(key))
            .filter(|v| !v.is_empty())
            .cloned()
            .ok_or_else(|| {
                SiteError::InvalidInput(format!("brand/narrative.yaml missing '{sec}.{key}'"))
            })
    };
    Ok(NarrativeConfig {
        canonical_url: req("site", "canonical_url")?,
        title: req("site", "title")?,
        meta_description: req("site", "meta_description")?,
        github_description: req("site", "github_description")?,
        headline: req("positioning", "headline")?,
        tagline: req("positioning", "tagline")?,
        subhead: req("positioning", "subhead")?,
        maturity_stage: req("maturity", "stage")?,
        maturity_label: req("maturity", "label")?,
        trinity_sharbh: req("trinity", "sharbh")?,
        trinity_shulni: req("trinity", "shulni")?,
        trinity_prangri: req("trinity", "prangri")?,
        trinity_mandrh: sections
            .get("trinity")
            .and_then(|m| m.get("mandrh"))
            .filter(|v| !v.is_empty())
            .cloned()
            .unwrap_or_else(|| DEFAULT_MANDRH_BLURB.to_owned()),
    })
}

fn ingest_workspace_crates(repo_root: &Path) -> Result<Vec<CrateInfo>, SiteError> {
    let root_toml = read_regular_utf8_capped(&repo_root.join("Cargo.toml"), MAX_INGEST_FILE_BYTES)?;
    let mut members = Vec::new();
    let mut in_members = false;
    for line in root_toml.lines() {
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
                members.push(cleaned.to_owned());
            }
        }
    }
    members.sort();

    let mut out = Vec::new();
    for rel in members {
        let cargo_path = repo_root.join(&rel).join("Cargo.toml");
        if !is_real_file(&cargo_path) {
            continue;
        }
        let raw = read_regular_utf8_capped(&cargo_path, MAX_INGEST_FILE_BYTES)?;
        let mut name = rel.clone();
        let mut description = String::new();
        let mut in_pkg = false;
        let mut in_deps = false;
        let mut external_deps = 0usize;

        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                in_pkg = trimmed == "[package]";
                in_deps = trimmed == "[dependencies]";
                continue;
            }
            if in_pkg {
                if let Some(v) = trimmed.strip_prefix("name =") {
                    name = v.trim().trim_matches('"').to_owned();
                } else if let Some(v) = trimmed.strip_prefix("description =") {
                    description = v.trim().trim_matches('"').to_owned();
                }
            } else if in_deps
                && !trimmed.is_empty()
                && !trimmed.starts_with('#')
                && !trimmed.contains("path =")
            {
                external_deps += 1;
            }
        }

        let lib_rs = read_regular_utf8_capped(
            &repo_root.join(&rel).join("src/lib.rs"),
            MAX_INGEST_FILE_BYTES,
        )
        .unwrap_or_default();
        let forbids_unsafe = lib_rs.contains("#![forbid(unsafe_code)]");

        out.push(CrateInfo {
            name,
            description,
            path: rel,
            external_deps,
            forbids_unsafe,
        });
    }
    Ok(out)
}

fn discover_wave2_modules(repo_root: &Path) -> Vec<String> {
    let dir = repo_root.join("wave2");
    if !is_real_dir(&dir) {
        return Vec::new();
    }
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in rd.take(MAX_INGEST_DIR_ENTRIES).filter_map(Result::ok) {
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
    out
}

fn discover_wave3_packages(repo_root: &Path) -> Vec<String> {
    let dir = repo_root.join("wave3");
    if !is_real_dir(&dir) {
        return Vec::new();
    }
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in rd.take(MAX_INGEST_DIR_ENTRIES).filter_map(Result::ok) {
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
    out
}

fn ingest_dir_docs(repo_root: &Path, dir_rel: &str) -> Result<Vec<DocPage>, SiteError> {
    let dir = repo_root.join(dir_rel);
    if !is_real_dir(&dir) {
        return Ok(Vec::new());
    }
    let entries = read_dir_bounded(&dir)?;

    let mut out = Vec::new();
    for entry in entries {
        let path = entry.path();
        if !is_real_file(&path) {
            continue;
        }
        let Some(fname) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if !fname.ends_with(".md") || fname.eq_ignore_ascii_case("README.md") {
            continue;
        }
        let slug = fname.trim_end_matches(".md").to_owned();
        let rel = format!("{dir_rel}/{fname}");
        out.push(parse_doc(repo_root, &rel, &slug)?);
    }
    Ok(out)
}

fn ingest_brand_docs(repo_root: &Path) -> Result<Vec<DocPage>, SiteError> {
    let mut out = Vec::new();
    for (rel, slug) in [
        ("brand/DESIGN.md", "design-system"),
        ("brand/ICONOGRAPHY.md", "iconography"),
        ("brand/VOICE.md", "voice-kit"),
    ] {
        if is_real_file(&repo_root.join(rel)) {
            out.push(parse_doc(repo_root, rel, slug)?);
        }
    }
    Ok(out)
}

fn ingest_dossiers(repo_root: &Path) -> Result<Vec<DocPage>, SiteError> {
    let dir = repo_root.join("dossiers");
    if !is_real_dir(&dir) {
        return Ok(Vec::new());
    }
    let entries = read_dir_bounded(&dir)?;

    let mut out = Vec::new();
    for entry in entries {
        let path = entry.path();
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if is_real_dir(&path) {
            let readme = path.join("README.md");
            if is_real_file(&readme) {
                let rel = format!("dossiers/{name}/README.md");
                out.push(parse_doc(repo_root, &rel, &name)?);
            }
        } else if is_real_file(&path) && name == "sources.md" {
            out.push(parse_doc(repo_root, "dossiers/sources.md", "sources")?);
        }
    }
    Ok(out)
}

fn ingest_plan_docs(repo_root: &Path) -> Result<(Vec<DocPage>, Vec<PlanMeta>), SiteError> {
    let mut docs = Vec::new();
    let mut nodes = Vec::new();

    for (subdir, prefix) in [("plan/epics", "epic"), ("plan/tasks", "task")] {
        let dir = repo_root.join(subdir);
        if !is_real_dir(&dir) {
            continue;
        }
        let entries = read_dir_bounded(&dir)?;
        for entry in entries {
            let path = entry.path();
            if !is_real_file(&path) {
                continue;
            }
            let Some(fname) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if !fname.ends_with(".md") {
                continue;
            }
            let stem = fname.trim_end_matches(".md");
            let rel = format!("{subdir}/{fname}");
            let slug = format!("{prefix}-{stem}");
            let page = parse_doc(repo_root, &rel, &slug)?;
            if let Some(meta) = parse_plan_meta(&page.body_md, &rel) {
                nodes.push(meta);
            }
            docs.push(page);
        }
    }
    Ok((docs, nodes))
}

fn parse_plan_meta(md: &str, rel_path: &str) -> Option<PlanMeta> {
    let after_marker = md.trim_start().strip_prefix("<!-- srx:plan:meta -->")?;
    let after_fence = after_marker.trim_start().strip_prefix("```toml")?;
    let end_idx = after_fence.find("\n```")?;
    let block = &after_fence[..end_idx];

    let mut key = None;
    let mut kind = None;
    let mut epic = None;
    let mut depends_on = Vec::new();

    for line in block.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            break;
        }
        if let Some(v) = t.strip_prefix("key =") {
            key = Some(v.trim().trim_matches('"').to_owned());
        } else if let Some(v) = t.strip_prefix("kind =") {
            kind = Some(v.trim().trim_matches('"').to_owned());
        } else if let Some(v) = t.strip_prefix("epic =") {
            epic = Some(v.trim().trim_matches('"').to_owned());
        } else if let Some(v) = t.strip_prefix("depends_on =") {
            let inner = v.trim().trim_start_matches('[').trim_end_matches(']');
            for item in inner.split(',') {
                let dep = item.trim().trim_matches('"');
                if !dep.is_empty() {
                    depends_on.push(dep.to_owned());
                }
            }
        }
    }

    Some(PlanMeta {
        key: key?,
        kind: kind?,
        epic,
        depends_on,
        rel_path: rel_path.to_owned(),
    })
}

fn strip_front_matter(md: &str) -> &str {
    let norm = md.strip_prefix('\u{feff}').unwrap_or(md);
    if !norm.starts_with("---\n") && !norm.starts_with("---\r\n") {
        return md;
    }
    let after_open = if norm.starts_with("---\r\n") { 5 } else { 4 };
    let rest = &norm[after_open..];
    let mut offset = 0usize;
    for line in rest.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\r', '\n']);
        offset += line.len();
        if trimmed == "---" {
            return &rest[offset..];
        }
    }
    md
}

fn parse_abi_golden_headers(raw: &str) -> Vec<AbiHeaderEntry> {
    let mut out = Vec::new();
    let mut cur: Option<AbiHeaderEntry> = None;
    for line in raw.lines() {
        let t = line.trim();
        if let Some(val) = t.strip_prefix("- path:") {
            if let Some(prev) = cur.take() {
                out.push(prev);
            }
            cur = Some(AbiHeaderEntry {
                path: val.trim().trim_matches('"').to_owned(),
                wave: String::new(),
                sha256: String::new(),
                bytes: String::new(),
                static_asserts: String::new(),
                exports: String::new(),
            });
        } else if let Some(entry) = cur.as_mut() {
            if let Some(val) = t.strip_prefix("wave:") {
                entry.wave = val.trim().to_owned();
            } else if let Some(val) = t.strip_prefix("sha256:") {
                entry.sha256 = val.trim().trim_matches('"').to_owned();
            } else if let Some(val) = t.strip_prefix("bytes:") {
                entry.bytes = val.trim().to_owned();
            } else if let Some(val) = t.strip_prefix("static_asserts:") {
                entry.static_asserts = val.trim().to_owned();
            } else if let Some(val) = t.strip_prefix("exports:") {
                entry.exports = val.trim().to_owned();
            }
        }
    }
    if let Some(last) = cur {
        out.push(last);
    }
    out
}

fn parse_reference_facts(raw: &str) -> Result<ReferenceFacts, SiteError> {
    if raw.chars().any(|c| {
        let code = c as u32;
        (c.is_control() && c != '\n' && c != '\t')
            || matches!(
                code,
                0x200E | 0x200F | 0x202A..=0x202E | 0x2066..=0x2069 | 0x061C
            )
    }) {
        return Err(SiteError::SecurityViolation(
            "Disallowed control or BiDi character in .srx/reference-facts.yaml.".to_owned(),
        ));
    }
    let mut facts = ReferenceFacts::default();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with('#')
            || trimmed.starts_with("schema:")
            || trimmed.starts_with("repo:")
            || trimmed.starts_with("version:")
        {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("cmd: ") {
            let parts: Vec<&str> = rest.split('|').collect();
            if parts.len() != 6 {
                return Err(SiteError::InvalidInput(
                    "Invalid cmd record in .srx/reference-facts.yaml.".to_owned(),
                ));
            }
            facts.cmds.push(RefCmd {
                binary: parts[0].to_owned(),
                subcommand: parts[1].to_owned(),
                anchor: parts[2].to_owned(),
                maturity: parts[3].to_owned(),
                flags: parts[4].to_owned(),
                summary: parts[5].to_owned(),
            });
        } else if let Some(rest) = trimmed.strip_prefix("crate: ") {
            let parts: Vec<&str> = rest.split('|').collect();
            if parts.len() != 4 {
                return Err(SiteError::InvalidInput(
                    "Invalid crate record in .srx/reference-facts.yaml.".to_owned(),
                ));
            }
            facts.crates.push(RefCrate {
                name: parts[0].to_owned(),
                zero_dep: parts[1] == "true",
                maturity: parts[2].to_owned(),
                summary: parts[3].to_owned(),
            });
        } else if let Some(rest) = trimmed.strip_prefix("diag: ") {
            let parts: Vec<&str> = rest.split('|').collect();
            if parts.len() != 6 {
                return Err(SiteError::InvalidInput(
                    "Invalid diag record in .srx/reference-facts.yaml.".to_owned(),
                ));
            }
            facts.diags.push(RefDiag {
                code: parts[0].to_owned(),
                category: parts[1].to_owned(),
                fix_kind: parts[2].to_owned(),
                auto_fix: parts[3] == "true",
                maturity: parts[4].to_owned(),
                summary: parts[5].to_owned(),
            });
        } else if let Some(rest) = trimmed.strip_prefix("env: ") {
            let parts: Vec<&str> = rest.split('|').collect();
            if parts.len() != 3 {
                return Err(SiteError::InvalidInput(
                    "Invalid env record in .srx/reference-facts.yaml.".to_owned(),
                ));
            }
            facts.envs.push(RefEnv {
                name: parts[0].to_owned(),
                maturity: parts[1].to_owned(),
                summary: parts[2].to_owned(),
            });
        }
    }
    Ok(facts)
}

fn parse_doc(repo_root: &Path, rel_path: &str, slug: &str) -> Result<DocPage, SiteError> {
    let raw_md = read_regular_utf8_capped(&repo_root.join(rel_path), MAX_INGEST_FILE_BYTES)?;
    let md = strip_front_matter(&raw_md).to_owned();
    let stripped = crate::core::markdown::strip_leading_metadata(&md);
    let title = stripped
        .lines()
        .find_map(|l| l.strip_prefix("# ").map(|t| t.trim().to_owned()))
        .unwrap_or_else(|| slug.to_owned())
        .replace('`', "");

    let status = stripped
        .lines()
        .take(24)
        .find_map(|l| {
            let t = l.trim();
            t.strip_prefix("* **Status:**")
                .or_else(|| t.strip_prefix("**Status:**"))
                .map(|v| {
                    v.trim()
                        .replace(" (Reviewed via EGM Stages 5–9)", "")
                        .replace(" (Reviewed via EGM Stages 5-9)", "")
                })
        })
        .unwrap_or_else(|| "Active".to_owned());

    let is_superseded = status.to_ascii_lowercase().starts_with("superseded");

    let cleaned_for_summary = crate::core::markdown::strip_internal_review_sections(&md);
    let summary = extract_summary(&cleaned_for_summary, &title);
    let source_dir = Path::new(rel_path)
        .parent()
        .and_then(Path::to_str)
        .unwrap_or("")
        .replace('\\', "/");

    Ok(DocPage {
        rel_path: rel_path.to_owned(),
        source_dir,
        slug: slug.to_owned(),
        title,
        summary,
        status,
        is_superseded,
        body_md: md,
    })
}

fn strip_md_links(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        if let Some(close) = after_open.find("](")
            && let Some(paren_end) = after_open[close + 2..].find(')')
        {
            out.push_str(&after_open[..close]);
            rest = &after_open[close + 2 + paren_end + 1..];
            continue;
        }
        out.push('[');
        rest = after_open;
    }
    out.push_str(rest);
    out
}

fn extract_summary(md: &str, fallback: &str) -> String {
    for line in md.lines() {
        let t = line.trim();
        if t.is_empty()
            || t.starts_with('#')
            || t.starts_with('*')
            || t.starts_with('-')
            || t.starts_with('|')
            || t.starts_with('>')
            || t.starts_with('<')
            || t.starts_with("```")
        {
            continue;
        }
        let cleaned = strip_md_links(t)
            .replace("**", "")
            .replace('`', "")
            .replace("*(", "(")
            .replace(")*", ")");
        if cleaned.chars().count() > 28 {
            if cleaned.chars().count() > 165 {
                let prefix: String = cleaned.chars().take(162).collect();
                return format!("{prefix}...");
            }
            return cleaned;
        }
    }
    fallback.to_owned()
}

fn discover_wallpapers(repo_root: &Path) -> Vec<WallpaperEntry> {
    let dir = repo_root.join("brand/wallpapers");
    if !is_real_dir(&dir) {
        return Vec::new();
    }
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for entry in rd.take(MAX_INGEST_DIR_ENTRIES).filter_map(Result::ok) {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() || !ft.is_file() {
            continue;
        }
        let path = entry.path();
        let ext_ok = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
            matches!(
                e.to_ascii_lowercase().as_str(),
                "jpg" | "jpeg" | "png" | "webp"
            )
        });
        if !ext_ok {
            continue;
        }
        let Some(filename) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        entries.push(parse_wallpaper_entry(filename));
    }
    entries.sort_by(|a, b| {
        wallpaper_device_rank(&a.device_kind)
            .cmp(&wallpaper_device_rank(&b.device_kind))
            .then_with(|| a.filename.cmp(&b.filename))
    });
    entries
}

fn wallpaper_device_rank(kind: &str) -> u8 {
    match kind {
        "desktop" => 0,
        "ultrawide" => 1,
        "mobile" => 2,
        _ => 3,
    }
}

fn parse_wallpaper_entry(filename: String) -> WallpaperEntry {
    let stem = filename
        .rsplit_once('.')
        .map_or(filename.as_str(), |(s, _)| s);
    let parts: Vec<&str> = stem.split('-').collect();
    let (device_kind, device_label, body_start) = match parts.first().copied() {
        Some("desktop") => ("desktop", "Desktop (16:9)", 1),
        Some("ultrawide") => ("ultrawide", "Ultrawide (21:9)", 1),
        Some("mobile") => ("mobile", "Mobile (9:19.5)", 1),
        _ => ("other", "Wallpaper", 0),
    };
    let (width, height, resolution, body_end) = if let Some(last) = parts.last().copied()
        && let Some((ws, hs)) = last.split_once('x')
        && let (Ok(w), Ok(h)) = (ws.parse::<u32>(), hs.parse::<u32>())
        && w > 0
        && h > 0
    {
        (w, h, format!("{w}×{h}"), parts.len().saturating_sub(1))
    } else {
        (2560, 1440, "Custom".to_owned(), parts.len())
    };
    let middle = if body_start < body_end {
        parts[body_start..body_end].join("-")
    } else {
        stem.to_owned()
    };
    let label = match middle.as_str() {
        "trinity" => "Tantrh Ecosystem".to_owned(),
        "sharbh" => "Harmonized Sharbh Hero".to_owned(),
        "shulni" => "Shulni Rising Hero".to_owned(),
        "prangri" => "Prangri Descending Hero".to_owned(),
        other => other
            .split('-')
            .filter(|w| !w.is_empty())
            .map(|w| {
                let mut chars = w.chars();
                match chars.next() {
                    Some(c) => format!("{}{}", c.to_ascii_uppercase(), chars.as_str()),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    };
    WallpaperEntry {
        filename,
        device_kind: device_kind.to_owned(),
        device_label: device_label.to_owned(),
        resolution,
        width,
        height,
        label,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(tag: &str) -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "pn-site-ingest-{tag}-{}-{nanos}-{seq}",
            std::process::id()
        ))
    }

    #[test]
    fn read_regular_utf8_capped_enforces_limit() {
        let dir = unique_temp_dir("cap");
        let _ = fs::create_dir_all(&dir);
        let doc = dir.join("doc.md");
        let _ = fs::write(&doc, "# Hello\n");
        assert!(read_regular_utf8_capped(&doc, 64).is_ok());
        assert!(read_regular_utf8_capped(&doc, 3).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_narrative_yaml_accepts_valid_and_rejects_missing_key() {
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
        let parsed = parse_narrative_yaml(valid);
        assert!(matches!(
            parsed,
            Ok(ref n)
                if n.canonical_url == "https://prangri.dev"
                    && n.maturity_label == "Pre-GA"
                    && n.trinity_prangri == "P"
        ));
        let missing = valid.replace("  prangri: \"P\"\n", "");
        assert!(parse_narrative_yaml(&missing).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn read_regular_utf8_capped_rejects_symlinks() {
        use std::os::unix::fs::symlink;

        let dir = unique_temp_dir("sym");
        let _ = fs::create_dir_all(&dir);
        let outside = dir.join("outside.md");
        let _ = fs::write(&outside, "# Secret\n");
        let link = dir.join("link.md");
        let _ = symlink(&outside, &link);
        assert!(read_regular_utf8_capped(&link, 64).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
