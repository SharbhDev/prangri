use crate::core::edge::{
    CLOUDFLARE_HEADERS, CLOUDFLARE_HEADERS_ARCADE_SECTION, CLOUDFLARE_HEADERS_FLAGSHIP_SECTION,
    CLOUDFLARE_HEADERS_ISLAND_SECTION, CLOUDFLARE_REDIRECTS, GH_PAGES_CSP, SiteTarget,
    build_changelog_rss, build_robots_txt_for_target, build_sitemap_xml,
};
use crate::core::error::SiteError;
use crate::core::markdown::{MarkdownContext, html_escape, protect_emails, render_markdown_doc};
use crate::core::png::probe_image_dimensions;
use crate::core::theme_toml::contrast_ratio_hex;
use crate::core::url::UrlResolver;
use crate::prangri::cli::DEFAULT_ORIGIN;
use crate::prangri::diagrams::render_strangler_seam_static_svg;
use crate::prangri::ingest::{DocPage, SiteData};
use crate::prangri::proofs::{ProofArtifact, ProofBundle};
use crate::prangri::theme::icon;
use std::collections::BTreeMap;
use std::path::Path;

mod arcade;
mod brand;
mod docs_routes;
mod flagship;
mod flagship_copy;
mod games;
mod home;
mod hubs;
mod play_routes;
mod reference;
mod shell;

use arcade::{ARCADE_TITLES, render_play_hub, trinity_arcades_section};
use brand::{
    build_llms_full_txt, build_llms_txt, build_route_map, render_brand_page, render_glossary_page,
};
use docs_routes::insert_docs_routes;
use flagship::render_flagship_body;
use flagship_copy::flagship_copy;
use games::{render_arcade_game_page, render_studio_page};
use home::{find_proof, render_home};
use hubs::{
    render_crates_page, render_docs_hub, render_proofs_page, render_search_directory,
    render_tantrh_cross_links,
};
use play_routes::insert_play_routes;
use reference::{
    emit_doc_section, render_doc_index, render_learn_doc_page, render_learn_hub,
    render_learn_katas, render_learn_quickstart, render_reference_abi_page, render_reference_page,
};
use shell::{ShellCtx, ShellMeta, page_shell, page_shell_with_meta, render_home_json_ld};

const REPO_URL: &str = "https://github.com/Tantrh/prangri";
const REPO_BLOB_BASE: &str = "https://github.com/Tantrh/prangri/blob/main";
const REPO_TREE_BASE: &str = "https://github.com/Tantrh/prangri/tree/main";

#[derive(Debug, Clone)]
pub struct ArcadeAssets {
    pub wasm_sri: String,
    pub boot_sri: String,
    pub wasm_gzip_bytes: usize,
    pub boot_js_gzip_bytes: usize,
}

#[derive(Debug, Clone)]
pub struct IslandAssets {
    pub wasm_rel: String,
    pub boot_rel: String,
    pub wasm_sri: String,
    pub boot_sri: String,
    pub wasm_gzip_bytes: usize,
    pub boot_js_gzip_bytes: usize,
}

#[derive(Debug, Clone)]
pub struct FlagshipAssets {
    pub wasm_rel: String,
    pub boot_rel: String,
    pub wasm_sri: String,
    pub boot_sri: String,
    pub wasm_gzip_bytes: usize,
    pub boot_js_gzip_bytes: usize,
}

#[allow(clippy::too_many_arguments)]
pub fn emit_site(
    data: &SiteData,
    proofs: &ProofBundle,
    target: SiteTarget,
    resolver: &UrlResolver,
    git_sha: &str,
    lastmod: &str,
    arcade: Option<&ArcadeAssets>,
    island: Option<&IslandAssets>,
    flagship: Option<&FlagshipAssets>,
    out_dir: &Path,
) -> Result<usize, SiteError> {
    let route_map = build_route_map(data);
    let mut pages: BTreeMap<String, String> = BTreeMap::new();
    let mut static_files: BTreeMap<String, String> = BTreeMap::new();

    match target {
        SiteTarget::Website => {
            let mut headers = CLOUDFLARE_HEADERS.to_owned();
            if arcade.is_some() {
                headers.push_str(CLOUDFLARE_HEADERS_ARCADE_SECTION);
            }
            if island.is_some() {
                headers.push_str(CLOUDFLARE_HEADERS_ISLAND_SECTION);
            }
            if flagship.is_some() {
                headers.push_str(CLOUDFLARE_HEADERS_FLAGSHIP_SECTION);
            }
            static_files.insert("_headers".to_owned(), headers);
            static_files.insert("_redirects".to_owned(), CLOUDFLARE_REDIRECTS.to_owned());
        }
        SiteTarget::GhPages => {
            static_files.insert(".nojekyll".to_owned(), String::new());
        }
    }

    let ctx = ShellCtx {
        data,
        proofs,
        target,
        resolver,
        git_sha,
    };

    let island_enabled = island.is_some() && target == SiteTarget::Website;

    // Editorial Home
    let home_extra_head = render_home_json_ld(&data.version, &resolver.canonical("/"));
    pages.insert(
        "/".to_owned(),
        page_shell_with_meta(
            &ctx,
            "/",
            "Prangri",
            &data.narrative.meta_description,
            &render_home(data, proofs, target, island_enabled, resolver),
            ShellMeta {
                noindex: false,
                extra_head: &home_extra_head,
                ..ShellMeta::default()
            },
        ),
    );

    // Visual Proofs & Live Verification Gate Suite
    pages.insert(
        "/proofs/".to_owned(),
        page_shell_with_meta(
            &ctx,
            "/proofs/",
            "Visual Proofs & Gates",
            "Build-time deterministic framebuffer PNG proofs, G13 48-state palette audit, and live verification gates.",
            &render_proofs_page(proofs, resolver),
            ShellMeta {
                og_image: Some("og/proofs.png"),
                ..ShellMeta::default()
            },
        ),
    );

    // Crates & Wave 0/2 SBC ABI
    pages.insert(
        "/crates/".to_owned(),
        page_shell_with_meta(
            &ctx,
            "/crates/",
            "Crates & SBC ABI",
            &format!(
                "{} Wave 2 .sn modules, {} Wave 3 multi-module .sn packages, 120 Hz pn-ffi leaf, and {} zero-dependency Rust differential oracle crates.",
                data.wave2_modules.len(),
                data.wave3_packages.len(),
                data.crates.len()
            ),
            &render_crates_page(data, resolver),
            ShellMeta {
                canonical_route: Some("/reference/"),
                ..ShellMeta::default()
            },
        ),
    );
    pages.insert(
        "/reference/".to_owned(),
        page_shell(
            &ctx,
            "/reference/",
            "Prangri Reference",
            "Source-verified CLI commands, crates, 23 live gates, and canonical environment variables.",
            false,
            &render_reference_page(data, resolver),
        ),
    );
    pages.insert(
        "/reference/abi/".to_owned(),
        page_shell(
            &ctx,
            "/reference/abi/",
            "C11 ABI Golden Manifest",
            "All 20 Wave 2 and Wave 3 strict ISO C11 headers locked in .srx/abi-golden.yaml.",
            false,
            &render_reference_abi_page(data, resolver),
        ),
    );

    insert_docs_routes(&ctx, data, resolver, &route_map, &mut pages);

    // Brand & Theme Studio
    pages.insert(
        "/brand/".to_owned(),
        page_shell(
            &ctx,
            "/brand/",
            "Brand & Theme Studio",
            "Canonical prangri-dark and prangri-light OKLCH tokens, CVD overlays, vector marks, and origin story.",
            false,
            &render_brand_page(data, resolver, ctx.target),
        ),
    );

    // Morph Fidelity Showcase
    let showcase_html = crate::prangri::showcase::render_showcase_page(
        &resolver.href("/docs/"),
        &resolver.href("/proofs/"),
        &resolver.href("/components/"),
    );
    pages.insert(
        "/showcase/".to_owned(),
        page_shell(
            &ctx,
            "/showcase/",
            "Morph Fidelity Showcase",
            "Interactive zero-JS showcase of F0-F5 adaptive fidelity, Three-Zone Optical Graph, and uncapped VRR pacing.",
            false,
            &showcase_html,
        ),
    );

    // Component Gallery
    let components_html = crate::prangri::components_gallery::render_components_page(resolver);
    pages.insert(
        "/components/".to_owned(),
        page_shell(
            &ctx,
            "/components/",
            "Component Gallery",
            "Zero-JS interactive Prangri component kit and full six-surface widget catalog.",
            false,
            &components_html,
        ),
    );

    // Glossary & Gate Index
    pages.insert(
        "/glossary/".to_owned(),
        page_shell_with_meta(
            &ctx,
            "/glossary/",
            "Glossary & Gate Index",
            "Plain-English definitions for Prangri gates, invariants, tracks, and Tantrh prefixes.",
            &render_glossary_page(resolver),
            ShellMeta {
                canonical_route: Some("/reference/"),
                ..ShellMeta::default()
            },
        ),
    );

    insert_play_routes(
        &ctx,
        proofs,
        target,
        resolver,
        &mut pages,
        arcade,
        island,
        flagship,
        island_enabled,
    );

    // 404
    let not_found = format!(
        "<h1>404 — Page Not Found</h1>\n\
<p class=\"lead\">Return to <a href=\"{}\">Overview</a>, <a href=\"{}\">Visual Proofs</a>, <a href=\"{}\">Crates</a>, or <a href=\"{}\">Docs Hub</a>.</p>\n",
        html_escape(&resolver.href("/")),
        html_escape(&resolver.href("/proofs/")),
        html_escape(&resolver.href("/crates/")),
        html_escape(&resolver.href("/docs/")),
    );
    pages.insert(
        "/404.html".to_owned(),
        page_shell(
            &ctx,
            "/404.html",
            "Not Found",
            "Page not found.",
            true,
            &not_found,
        ),
    );

    let mut superseded_routes: std::collections::BTreeSet<String> =
        std::collections::BTreeSet::new();
    for (section_base, docs) in [
        ("/docs/design", &data.design_docs),
        ("/docs/specs", &data.spec_docs),
        ("/docs/adr", &data.adr_docs),
        ("/docs/guides", &data.guide_docs),
        ("/docs/principles", &data.principle_docs),
        ("/docs/features", &data.feature_docs),
        ("/docs/brand", &data.brand_docs),
        ("/docs/dossiers", &data.dossier_docs),
        ("/docs/research", &data.research_docs),
        ("/docs/learn", &data.learn_docs),
        ("/docs/plan", &data.plan_docs),
    ] {
        for d in docs {
            if d.is_superseded {
                superseded_routes.insert(format!("{section_base}/{}/", d.slug));
            }
        }
    }

    let mut sitemap_urls = Vec::new();
    for (route, html) in &pages {
        if route == "/404.html" {
            crate::prangri::proofs::write_regular_atomic(
                &out_dir.join("404.html"),
                html.as_bytes(),
            )?;
            continue;
        }
        let rel_dir = route.trim_matches('/');
        let dir = if rel_dir.is_empty() {
            out_dir.to_path_buf()
        } else {
            out_dir.join(rel_dir)
        };
        crate::prangri::proofs::ensure_real_dir(&dir)?;
        crate::prangri::proofs::write_regular_atomic(&dir.join("index.html"), html.as_bytes())?;
        if !superseded_routes.contains(route) {
            sitemap_urls.push(resolver.canonical(route));
        }
    }

    static_files.insert(
        "sitemap.xml".to_owned(),
        build_sitemap_xml(&sitemap_urls, lastmod),
    );
    static_files.insert(
        "robots.txt".to_owned(),
        build_robots_txt_for_target(resolver, target),
    );
    static_files.insert(
        "llms.txt".to_owned(),
        build_llms_txt(data, proofs, resolver),
    );
    static_files.insert("llms-full.txt".to_owned(), build_llms_full_txt(data));
    static_files.insert(
        "rss.xml".to_owned(),
        build_changelog_rss(
            "Prangri Changelog",
            "Security-hardened Apache-2.0 Shulni UI toolkit releases and repository updates.",
            &data.changelog_md,
            &format!("{REPO_BLOB_BASE}/CHANGELOG.md"),
            resolver,
            &data.version,
            "prangri-changelog",
        ),
    );

    for (rel, content) in &static_files {
        let dest = out_dir.join(rel);
        if let Some(parent) = dest.parent() {
            crate::prangri::proofs::ensure_real_dir(parent)?;
        }
        crate::prangri::proofs::write_regular_atomic(&dest, content.as_bytes())?;
    }

    Ok(pages.len())
}
