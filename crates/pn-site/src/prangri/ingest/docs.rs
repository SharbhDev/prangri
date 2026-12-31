//! Document, plan, reference, and wallpaper ingestion.

use super::*;

pub(super) fn ingest_dir_docs(repo_root: &Path, dir_rel: &str) -> Result<Vec<DocPage>, SiteError> {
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

pub(super) fn ingest_brand_docs(repo_root: &Path) -> Result<Vec<DocPage>, SiteError> {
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

pub(super) fn ingest_dossiers(repo_root: &Path) -> Result<Vec<DocPage>, SiteError> {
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

pub(super) fn ingest_plan_docs(
    repo_root: &Path,
) -> Result<(Vec<DocPage>, Vec<PlanMeta>), SiteError> {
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

pub(super) fn parse_plan_meta(md: &str, rel_path: &str) -> Option<PlanMeta> {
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

pub(super) fn strip_front_matter(md: &str) -> &str {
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

pub(super) fn parse_abi_golden_headers(raw: &str) -> Vec<AbiHeaderEntry> {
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

pub(super) fn parse_reference_facts(raw: &str) -> Result<ReferenceFacts, SiteError> {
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

pub(super) fn parse_doc(
    repo_root: &Path,
    rel_path: &str,
    slug: &str,
) -> Result<DocPage, SiteError> {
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

pub(super) fn strip_md_links(input: &str) -> String {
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

pub(super) fn extract_summary(md: &str, fallback: &str) -> String {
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

pub(super) fn discover_wallpapers(repo_root: &Path) -> Vec<WallpaperEntry> {
    let dir = repo_root.join("brand/wallpapers");
    if !is_real_dir(&dir) {
        return Vec::new();
    }
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for entry in rd.take(MAX_INGEST_DIR_ENTRIES).filter_map(Result::ok) {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
            continue;
        }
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

pub(super) fn wallpaper_device_rank(kind: &str) -> u8 {
    match kind {
        "desktop" => 0,
        "ultrawide" => 1,
        "mobile" => 2,
        _ => 3,
    }
}

pub(super) fn parse_wallpaper_entry(filename: String) -> WallpaperEntry {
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
