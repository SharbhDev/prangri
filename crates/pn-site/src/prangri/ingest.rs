use crate::core::error::SiteError;
use crate::core::theme_toml::{ParsedTheme, parse_theme_toml};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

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
pub struct SiteData {
    pub repo_root: PathBuf,
    pub version: String,
    pub changelog_md: String,
    pub crates: Vec<CrateInfo>,
    pub wave2_modules: Vec<String>,
    pub wave3_packages: Vec<String>,
    pub probe_c_loc: usize,
    pub abi_version: String,
    pub abi_struct_count: usize,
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

pub fn ingest_repo(repo_root: &Path) -> Result<SiteData, SiteError> {
    let version = fs::read_to_string(repo_root.join("VERSION"))?
        .trim()
        .to_owned();
    let changelog_md = fs::read_to_string(repo_root.join("CHANGELOG.md")).unwrap_or_default();
    let themes_raw = fs::read_to_string(repo_root.join("brand/themes/prangri.toml"))?;
    let themes = parse_theme_toml(&themes_raw)?;
    let wallpapers = discover_wallpapers(repo_root);

    let crates = ingest_workspace_crates(repo_root)?;
    let wave2_modules = discover_wave2_modules(repo_root);
    let wave3_packages = discover_wave3_packages(repo_root);

    let probe_c = fs::read_to_string(repo_root.join("probes/sbc/main.c")).unwrap_or_default();
    let probe_c_loc = probe_c.lines().count();

    let sbc_h = fs::read_to_string(repo_root.join("wave2/sbc/abi/sbc.h")).unwrap_or_default();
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
        if path.is_file() {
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

    Ok(SiteData {
        repo_root: repo_root.to_path_buf(),
        version,
        changelog_md,
        crates,
        wave2_modules,
        wave3_packages,
        probe_c_loc,
        abi_version,
        abi_struct_count,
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

fn ingest_workspace_crates(repo_root: &Path) -> Result<Vec<CrateInfo>, SiteError> {
    let root_toml = fs::read_to_string(repo_root.join("Cargo.toml"))?;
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
        if !cargo_path.is_file() {
            continue;
        }
        let raw = fs::read_to_string(&cargo_path)?;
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

        let lib_rs =
            fs::read_to_string(repo_root.join(&rel).join("src/lib.rs")).unwrap_or_default();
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
    if !dir.is_dir() {
        return Vec::new();
    }
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in rd.filter_map(Result::ok) {
        let mod_dir = entry.path();
        if !mod_dir.is_dir() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if mod_dir.join(format!("{name}.sn")).is_file() {
            out.push(name);
        }
    }
    out.sort();
    out
}

fn discover_wave3_packages(repo_root: &Path) -> Vec<String> {
    let dir = repo_root.join("wave3");
    if !dir.is_dir() {
        return Vec::new();
    }
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in rd.filter_map(Result::ok) {
        let pkg_dir = entry.path();
        if !pkg_dir.is_dir() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if pkg_dir.join("sn.toml").is_file() {
            out.push(name);
        }
    }
    out.sort();
    out
}

fn ingest_dir_docs(repo_root: &Path, dir_rel: &str) -> Result<Vec<DocPage>, SiteError> {
    let dir = repo_root.join(dir_rel);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut entries: Vec<_> = fs::read_dir(&dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());

    let mut out = Vec::new();
    for entry in entries {
        let path = entry.path();
        if !path.is_file() {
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
        if repo_root.join(rel).is_file() {
            out.push(parse_doc(repo_root, rel, slug)?);
        }
    }
    Ok(out)
}

fn ingest_dossiers(repo_root: &Path) -> Result<Vec<DocPage>, SiteError> {
    let dir = repo_root.join("dossiers");
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut entries: Vec<_> = fs::read_dir(&dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());

    let mut out = Vec::new();
    for entry in entries {
        let path = entry.path();
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if path.is_dir() {
            let readme = path.join("README.md");
            if readme.is_file() {
                let rel = format!("dossiers/{name}/README.md");
                out.push(parse_doc(repo_root, &rel, &name)?);
            }
        } else if name == "sources.md" {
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
        if !dir.is_dir() {
            continue;
        }
        let mut entries: Vec<_> = fs::read_dir(&dir)?.filter_map(Result::ok).collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            if !path.is_file() {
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

fn parse_doc(repo_root: &Path, rel_path: &str, slug: &str) -> Result<DocPage, SiteError> {
    let md = fs::read_to_string(repo_root.join(rel_path))?;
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
        let cleaned = t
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
    if !dir.is_dir() {
        return Vec::new();
    }
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for entry in rd.filter_map(Result::ok) {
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
        "trinity" => "Converging Trinity".to_owned(),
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
