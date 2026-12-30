use crate::core::error::SiteError;
use crate::core::theme_toml::{ParsedTheme, parse_theme_toml};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};

mod docs;

use docs::{
    discover_wallpapers, ingest_brand_docs, ingest_dir_docs, ingest_dossiers, ingest_plan_docs,
    parse_abi_golden_headers, parse_doc, parse_reference_facts,
};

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

#[cfg(test)]
mod tests;
