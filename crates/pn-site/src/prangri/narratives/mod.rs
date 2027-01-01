//! Declarative engineering narratives and verified references for all 47 Prangri games.

use crate::core::error::SiteError;
use crate::core::markdown::html_escape;
use std::collections::BTreeSet;
use std::path::Path;

const GITHUB_BLOB_BASE: &str = "https://github.com/Tantrh/prangri/blob/main/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameKind {
    Flagship,
    Arcade,
}

#[derive(Debug, Clone, Copy)]
pub struct GameNarrativeRecord {
    pub slug: &'static str,
    pub kind: GameKind,
    pub domain_title: &'static str,
    pub subsystem: &'static str,
    pub summary: &'static str,
    pub principle_id: &'static str,
    pub principle_ref: &'static str,
    pub spec_ref: &'static str,
    pub adr_ref: &'static str,
    pub crate_anchor: &'static str,
    pub research_domain: &'static str,
    pub paper_url: &'static str,
    pub paper_label: &'static str,
    pub mechanic_map: [(&'static str, &'static str); 3],
    pub studio_cta_href: &'static str,
    pub studio_cta_label: &'static str,
    pub cli_proof_cmd: &'static str,
}

macro_rules! rec {
    (
        $slug:literal, $kind:ident, $title:literal, $sub:literal, $sum:literal,
        $pid:literal, $pref:literal, $sref:literal, $aref:literal, $canchor:literal,
        $rdom:literal, $url:literal, $plbl:literal,
        [($m1:literal, $i1:literal), ($m2:literal, $i2:literal), ($m3:literal, $i3:literal)],
        $chref:literal, $clbl:literal, $cmd:literal $(,)?
    ) => {
        GameNarrativeRecord {
            slug: $slug,
            kind: GameKind::$kind,
            domain_title: $title,
            subsystem: $sub,
            summary: $sum,
            principle_id: $pid,
            principle_ref: $pref,
            spec_ref: $sref,
            adr_ref: $aref,
            crate_anchor: $canchor,
            research_domain: $rdom,
            paper_url: $url,
            paper_label: $plbl,
            mechanic_map: [($m1, $i1), ($m2, $i2), ($m3, $i3)],
            studio_cta_href: $chref,
            studio_cta_label: $clbl,
            cli_proof_cmd: $cmd,
        }
    };
}

pub const EXPECTED_FLAGSHIP_COUNT: usize = 44;
pub const EXPECTED_ARCADE_COUNT: usize = 6;

mod early;
mod recent;

const EARLY_COUNT: usize = early::RECORDS.len();
const RECENT_COUNT: usize = recent::RECORDS.len();
const TOTAL_COUNT: usize = EARLY_COUNT + RECENT_COUNT;

const fn merge_records() -> [GameNarrativeRecord; TOTAL_COUNT] {
    let mut out = [early::RECORDS[0]; TOTAL_COUNT];
    let mut i = 0;
    while i < EARLY_COUNT {
        out[i] = early::RECORDS[i];
        i += 1;
    }
    let mut j = 0;
    while j < RECENT_COUNT {
        out[EARLY_COUNT + j] = recent::RECORDS[j];
        j += 1;
    }
    out
}

#[allow(clippy::large_const_arrays)]
const ALL_NARRATIVES: [GameNarrativeRecord; TOTAL_COUNT] = merge_records();

pub const GAME_NARRATIVES: &[GameNarrativeRecord] = &ALL_NARRATIVES;

pub fn find_game_narrative(slug: &str) -> Option<&'static GameNarrativeRecord> {
    GAME_NARRATIVES.iter().find(|r| r.slug == slug)
}

fn doc_route(md_rel_path: &str) -> String {
    let stem = md_rel_path.strip_suffix(".md").unwrap_or(md_rel_path);
    format!("/docs/{stem}/")
}

pub fn render_game_brief(rec: &GameNarrativeRecord, href: &dyn Fn(&str) -> String) -> String {
    let mut rows = String::new();
    for (mech, inv) in rec.mechanic_map {
        rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td></tr>",
            html_escape(mech),
            html_escape(inv)
        ));
    }
    let principle_href = href(&doc_route(rec.principle_ref));
    let spec_href = href(&doc_route(rec.spec_ref));
    let adr_href = href(&doc_route(rec.adr_ref));
    let research_href = href(&format!("/docs/research/{}/", rec.research_domain));
    let crate_url = format!("{GITHUB_BLOB_BASE}{}", rec.crate_anchor);
    let cta_href = href(rec.studio_cta_href);
    format!(
        "<aside class=\"card game-brief\" aria-label=\"Engineering Brief\">\n\
<div class=\"eyebrow\">ENGINEERING BRIEF &middot; {}</div>\n\
<p><span class=\"status-pill status-pill--info\">Interactive Concept Trainer &middot; Not a Runtime Benchmark</span></p>\n\
<h2>{}</h2>\n\
<p>{}</p>\n\
<div class=\"table-scroll\"><table><thead><tr><th>Game Mechanic</th><th>Prangri Invariant</th></tr></thead><tbody>{rows}</tbody></table></div>\n\
<p class=\"muted\">Verified references: \
<a href=\"{}\">{}</a> &middot; \
<a href=\"{}\"><code>{}</code></a> &middot; \
<a href=\"{}\"><code>{}</code></a> &middot; \
<a href=\"{}\">Research: {}</a> &middot; \
<a href=\"{}\" rel=\"noopener noreferrer\">{}</a> &middot; \
<a href=\"{}\" rel=\"noopener noreferrer\"><code>{}</code></a>.</p>\n\
<div class=\"btn-row\"><a class=\"btn\" href=\"{}\">{}</a><span class=\"muted\">CLI check: <code>{}</code></span></div>\n\
</aside>\n",
        html_escape(rec.subsystem),
        html_escape(rec.domain_title),
        html_escape(rec.summary),
        html_escape(&principle_href),
        html_escape(rec.principle_id),
        html_escape(&spec_href),
        html_escape(rec.spec_ref),
        html_escape(&adr_href),
        html_escape(rec.adr_ref),
        html_escape(&research_href),
        html_escape(rec.research_domain),
        html_escape(rec.paper_url),
        html_escape(rec.paper_label),
        html_escape(&crate_url),
        html_escape(rec.crate_anchor),
        html_escape(&cta_href),
        html_escape(rec.studio_cta_label),
        html_escape(rec.cli_proof_cmd),
    )
}

pub fn validate_game_narratives(repo_root: &Path) -> Result<(), SiteError> {
    let catalog_path = repo_root.join("research/catalog.yaml");
    let catalog_bytes = crate::read_regular_asset_capped(&catalog_path, "research catalog")?;
    let catalog_lower = String::from_utf8(catalog_bytes)
        .map_err(|e| SiteError::InvalidInput(format!("research/catalog.yaml is not UTF-8: {e}")))?
        .to_ascii_lowercase();

    let mut seen_slugs = BTreeSet::new();
    let mut flagship_count = 0usize;
    let mut arcade_count = 0usize;
    for rec in GAME_NARRATIVES {
        if rec.slug.is_empty() || !seen_slugs.insert(rec.slug) {
            return Err(SiteError::InvalidInput(format!(
                "Duplicate or empty game narrative slug '{}'.",
                rec.slug
            )));
        }
        match rec.kind {
            GameKind::Flagship => flagship_count += 1,
            GameKind::Arcade => arcade_count += 1,
        }
        if rec.domain_title.trim().is_empty()
            || rec.subsystem.trim().is_empty()
            || rec.summary.trim().is_empty()
            || rec.principle_id.trim().is_empty()
            || rec.paper_label.trim().is_empty()
            || rec.studio_cta_label.trim().is_empty()
            || rec.cli_proof_cmd.trim().is_empty()
        {
            return Err(SiteError::InvalidInput(format!(
                "Game narrative '{}' contains an empty required field.",
                rec.slug
            )));
        }
        if !rec.studio_cta_href.starts_with('/') || !rec.studio_cta_href.ends_with('/') {
            return Err(SiteError::InvalidInput(format!(
                "Game narrative '{}' studio_cta_href '{}' must start and end with '/'.",
                rec.slug, rec.studio_cta_href
            )));
        }
        for rel in [
            rec.principle_ref,
            rec.spec_ref,
            rec.adr_ref,
            rec.crate_anchor,
        ] {
            if !repo_root.join(rel).is_file() {
                return Err(SiteError::InvalidInput(format!(
                    "Game narrative '{}' references missing file '{rel}'.",
                    rec.slug
                )));
            }
        }
        let research_rel = format!("research/{}.md", rec.research_domain);
        if !repo_root.join(&research_rel).is_file() {
            return Err(SiteError::InvalidInput(format!(
                "Game narrative '{}' references missing research domain '{research_rel}'.",
                rec.slug
            )));
        }
        let url_lower = rec.paper_url.to_ascii_lowercase();
        if !url_lower.starts_with("https://") || !catalog_lower.contains(&url_lower) {
            return Err(SiteError::InvalidInput(format!(
                "Game narrative '{}' paper_url '{}' is invalid or absent from research/catalog.yaml.",
                rec.slug, rec.paper_url
            )));
        }
    }

    if flagship_count != EXPECTED_FLAGSHIP_COUNT || arcade_count != EXPECTED_ARCADE_COUNT {
        return Err(SiteError::InvalidInput(format!(
            "Expected {EXPECTED_FLAGSHIP_COUNT} flagship and {EXPECTED_ARCADE_COUNT} arcade narratives, found {flagship_count} and {arcade_count}."
        )));
    }
    for slug in crate::core::verify::flagship_slugs() {
        if find_game_narrative(slug).is_none_or(|r| r.kind != GameKind::Flagship) {
            return Err(SiteError::InvalidInput(format!(
                "Flagship route '{slug}' is missing a GameKind::Flagship narrative record."
            )));
        }
    }
    for slug in crate::core::verify::arcade_slugs() {
        if find_game_narrative(slug).is_none_or(|r| r.kind != GameKind::Arcade) {
            return Err(SiteError::InvalidInput(format!(
                "Arcade route '{slug}' is missing a GameKind::Arcade narrative record."
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap_or_else(|_| PathBuf::from("../.."))
    }

    #[test]
    fn all_47_game_narratives_resolve_against_repo() -> Result<(), SiteError> {
        validate_game_narratives(&repo_root())
    }

    #[test]
    fn render_game_brief_escapes_and_emits_required_elements() -> Result<(), String> {
        for slug in ["skyrail", "prismdive", "capsule"] {
            let rec = find_game_narrative(slug)
                .ok_or_else(|| format!("missing narrative for '{slug}'"))?;
            let html = render_game_brief(rec, &|p| format!("/prangri{p}"));
            assert!(html.contains("class=\"card game-brief\""));
            assert!(html.contains("Interactive Concept Trainer"));
            assert!(html.contains("Not a Runtime Benchmark"));
            for (mech, inv) in rec.mechanic_map {
                assert!(html.contains(mech));
                assert!(html.contains(inv));
            }
            assert!(html.contains("href=\"/prangri/docs/principles/"));
            assert!(html.contains("href=\"/prangri/docs/specs/"));
            assert!(html.contains("href=\"/prangri/docs/adr/"));
            assert!(html.contains("href=\"/prangri/docs/research/"));
            assert!(html.contains(rec.paper_url));
            assert!(html.contains(GITHUB_BLOB_BASE));
            assert!(html.contains("href=\"/prangri/play/studio/\""));
        }
        Ok(())
    }
}
