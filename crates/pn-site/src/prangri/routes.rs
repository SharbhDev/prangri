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
use crate::prangri::diagrams::render_strangler_seam_svg;
use crate::prangri::ingest::{DocPage, SiteData};
use crate::prangri::proofs::{ProofArtifact, ProofBundle};
use crate::prangri::theme::icon;
use std::collections::BTreeMap;
use std::path::Path;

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

    // Flagship Home
    let home_extra_head = format!(
        "<link rel=\"preload\" as=\"image\" href=\"{}\" media=\"(prefers-color-scheme: dark)\">\n{}",
        html_escape(&resolver.asset("brand/foundry-hero.jpg")),
        render_home_json_ld(&data.version, &resolver.canonical("/")),
    );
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

    // Docs Hub & Category Indexes
    pages.insert(
        "/docs/".to_owned(),
        page_shell(
            &ctx,
            "/docs/",
            "Documentation Hub",
            "Architecture docs, normative specifications, accepted ADRs, and guides for Prangri.",
            false,
            &render_docs_hub(data, resolver),
        ),
    );
    pages.insert(
        "/docs/search/".to_owned(),
        page_shell(
            &ctx,
            "/docs/search/",
            "Search Directory",
            "Zero-JavaScript cross-corpus directory across Prangri principles, design docs, specs, ADRs, dossiers, and research.",
            false,
            &render_search_directory(data, resolver),
        ),
    );
    pages.insert(
        "/docs/design/".to_owned(),
        page_shell(
            &ctx,
            "/docs/design/",
            "Design Documents",
            "Prangri renderer, portal, and SBC architecture design documents.",
            false,
            &render_doc_index(
                "Design Documents",
                "/docs/design",
                &data.design_docs,
                resolver,
            ),
        ),
    );
    pages.insert(
        "/docs/specs/".to_owned(),
        page_shell(
            &ctx,
            "/docs/specs/",
            "Specifications",
            "Normative specifications for the scene graph, StranglerSeam, and srx-sbc ABI.",
            false,
            &render_doc_index(
                "Normative Specifications",
                "/docs/specs",
                &data.spec_docs,
                resolver,
            ),
        ),
    );
    pages.insert(
        "/docs/adr/".to_owned(),
        page_shell(
            &ctx,
            "/docs/adr/",
            "Architecture Decisions",
            "Accepted Architecture Decision Records for Prangri.",
            false,
            &render_doc_index(
                "Architecture Decision Records",
                "/docs/adr",
                &data.adr_docs,
                resolver,
            ),
        ),
    );
    pages.insert(
        "/docs/guides/".to_owned(),
        page_shell(
            &ctx,
            "/docs/guides/",
            "Repository Guides",
            "Overview, rules, contributing guide, security policy, and governance.",
            false,
            &render_doc_index(
                "Repository Guides",
                "/docs/guides",
                &data.guide_docs,
                resolver,
            ),
        ),
    );
    pages.insert(
        "/docs/principles/".to_owned(),
        page_shell(
            &ctx,
            "/docs/principles/",
            "Core Principles",
            "Ten normative principles governing Prangri security, proofs, Shulni evolution, and ergonomics.",
            false,
            &render_doc_index(
                "Core Principles",
                "/docs/principles",
                &data.principle_docs,
                resolver,
            ),
        ),
    );
    pages.insert(
        "/docs/features/".to_owned(),
        page_shell(
            &ctx,
            "/docs/features/",
            "Feature Specifications",
            "Six-surface capability matrix, sensible defaults, and pre-v0.1.0 feature freeze.",
            false,
            &render_doc_index(
                "Feature Specifications",
                "/docs/features",
                &data.feature_docs,
                resolver,
            ),
        ),
    );
    pages.insert(
        "/docs/brand/".to_owned(),
        page_shell(
            &ctx,
            "/docs/brand/",
            "Brand & Iconography Docs",
            "Visual design system, quantized palettes, and iconography specifications.",
            false,
            &render_doc_index(
                "Brand & Iconography Docs",
                "/docs/brand",
                &data.brand_docs,
                resolver,
            ),
        ),
    );
    pages.insert(
        "/docs/dossiers/".to_owned(),
        page_shell(
            &ctx,
            "/docs/dossiers/",
            "Contemporary GUI Toolkit Dossiers",
            "Thirty-three contemporary GUI toolkit and agentic UI protocol dossiers across language, IDE, Misery-Floor, and agentic lineages.",
            false,
            &render_doc_index(
                "Contemporary GUI Toolkit Dossiers",
                "/docs/dossiers",
                &data.dossier_docs,
                resolver,
            ),
        ),
    );
    pages.insert(
        "/docs/research/".to_owned(),
        page_shell(
            &ctx,
            "/docs/research/",
            "Research Literature",
            "Literature verification protocol and synthesis of 20 verified T1-T5 sources.",
            false,
            &render_doc_index(
                "Research Literature",
                "/docs/research",
                &data.research_docs,
                resolver,
            ),
        ),
    );
    pages.insert(
        "/learn/".to_owned(),
        page_shell(
            &ctx,
            "/learn/",
            "Learn Prangri",
            "Start with Prangri in five minutes: three entry doors, role guides, and Tantrh portals.",
            false,
            &render_learn_hub(resolver),
        ),
    );
    if let Some(qs_doc) = data.learn_docs.iter().find(|d| d.slug == "quickstart") {
        let qs_body = render_learn_quickstart(&ctx, &route_map, qs_doc);
        pages.insert(
            "/learn/quickstart/".to_owned(),
            page_shell(
                &ctx,
                "/learn/quickstart/",
                "Five-Minute Quickstart",
                "Run the 23-gate pure-Rust Prangri suite locally with zero external tools.",
                false,
                &qs_body,
            ),
        );
    }
    if let Some(tb_doc) = data.learn_docs.iter().find(|d| d.slug == "troubleshooting") {
        let tb_body = render_learn_doc_page(&ctx, &route_map, tb_doc, "Troubleshooting");
        pages.insert(
            "/learn/troubleshooting/".to_owned(),
            page_shell(
                &ctx,
                "/learn/troubleshooting/",
                "Troubleshooting Guide",
                "Four-part cards for ABI drift, REUSE.toml, DCO hooks, and optional SRX_SN_BIN parity.",
                false,
                &tb_body,
            ),
        );
    }
    if let Some(cb_doc) = data.learn_docs.iter().find(|d| d.slug == "cookbook-gates") {
        let cb_body = render_learn_doc_page(&ctx, &route_map, cb_doc, "Cookbook: Gates");
        pages.insert(
            "/learn/cookbook-gates/".to_owned(),
            page_shell(
                &ctx,
                "/learn/cookbook-gates/",
                "Cookbook: Gates and ABI",
                "Run the 23 live gates, SBC workloads, C11 ABI check, and docs check offline.",
                false,
                &cb_body,
            ),
        );
    }
    if let Some(cb_doc) = data.learn_docs.iter().find(|d| d.slug == "cookbook-abi") {
        let cb_body = render_learn_doc_page(&ctx, &route_map, cb_doc, "Cookbook: ABI");
        pages.insert(
            "/learn/cookbook-abi/".to_owned(),
            page_shell(
                &ctx,
                "/learn/cookbook-abi/",
                "Cookbook: Verify C11 ABI",
                "Verify .srx/abi-golden.yaml, run pn-ffi tests, and check all ten katas offline.",
                false,
                &cb_body,
            ),
        );
    }
    if let Some(cb_doc) = data.learn_docs.iter().find(|d| d.slug == "cookbook-morph") {
        let cb_body = render_learn_doc_page(&ctx, &route_map, cb_doc, "Cookbook: Morph");
        pages.insert(
            "/learn/cookbook-morph/".to_owned(),
            page_shell(
                &ctx,
                "/learn/cookbook-morph/",
                "Cookbook: Morph Probe and Katas",
                "Validate gates, emit morph probe JSON, check docs, and verify all ten katas offline.",
                false,
                &cb_body,
            ),
        );
    }
    if let Some(cb_doc) = data.learn_docs.iter().find(|d| d.slug == "cookbook-sbc") {
        let cb_body = render_learn_doc_page(&ctx, &route_map, cb_doc, "Cookbook: SBC");
        pages.insert(
            "/learn/cookbook-sbc/".to_owned(),
            page_shell(
                &ctx,
                "/learn/cookbook-sbc/",
                "Cookbook: SBC, SBOM, and Site",
                "Verify golden C11 ABI, SPDX SBOM, katas, and static portal outputs offline.",
                false,
                &cb_body,
            ),
        );
    }
    if let Some(cb_doc) = data.learn_docs.iter().find(|d| d.slug == "cookbook-pr") {
        let cb_body = render_learn_doc_page(&ctx, &route_map, cb_doc, "Cookbook: First PR");
        pages.insert(
            "/learn/cookbook-pr/".to_owned(),
            page_shell(
                &ctx,
                "/learn/cookbook-pr/",
                "Cookbook: First Signed DCO PR",
                "Install hooks, verify ABI and twelve katas, and open a signed DCO PR in 15 minutes.",
                false,
                &cb_body,
            ),
        );
    }
    if let Some(fh_doc) = data.learn_docs.iter().find(|d| d.slug == "first-hour") {
        let fh_body = render_learn_doc_page(&ctx, &route_map, fh_doc, "First Hour");
        pages.insert(
            "/learn/first-hour/".to_owned(),
            page_shell(
                &ctx,
                "/learn/first-hour/",
                "First-Hour Desktop Preview Quickstart",
                "Open a live Prangri window on macOS, Linux, or Windows, write the pn.first-hour.v1 receipt, and read the alpha limits.",
                false,
                &fh_body,
            ),
        );
    }
    if let Some(cb_doc) = data.learn_docs.iter().find(|d| d.slug == "cookbook-pn-kit") {
        let cb_body = render_learn_doc_page(&ctx, &route_map, cb_doc, "Cookbook: pn-kit");
        pages.insert(
            "/learn/cookbook-pn-kit/".to_owned(),
            page_shell(
                &ctx,
                "/learn/cookbook-pn-kit/",
                "Cookbook: Six-Surface pn-kit Export",
                "Export Prangri widgets, themes, and custom PnBackendDriver hosts across six surfaces.",
                false,
                &cb_body,
            ),
        );
    }
    if !data.katas.is_empty() {
        let katas_body = render_learn_katas(data, resolver);
        pages.insert(
            "/learn/katas/".to_owned(),
            page_shell(
                &ctx,
                "/learn/katas/",
                "Onboarding Katas",
                "Offline rustc_test exercises in a gitignored local scratch workspace.",
                false,
                &katas_body,
            ),
        );
    }
    pages.insert(
        "/docs/learn/".to_owned(),
        page_shell_with_meta(
            &ctx,
            "/docs/learn/",
            "Role-Based Learning Guides",
            "Onboarding and engineering guides for interns, developers, architects, and managers.",
            &render_doc_index(
                "Role-Based Learning Guides",
                "/docs/learn",
                &data.learn_docs,
                resolver,
            ),
            ShellMeta {
                canonical_route: Some("/learn/"),
                ..ShellMeta::default()
            },
        ),
    );
    pages.insert(
        "/docs/plan/".to_owned(),
        page_shell(
            &ctx,
            "/docs/plan/",
            "Feature Backlog & Plan DAG",
            "Git-native epics and acyclic task backlog validated by pn-site.",
            false,
            &render_doc_index(
                "Feature Backlog & Plan DAG",
                "/docs/plan",
                &data.plan_docs,
                resolver,
            ),
        ),
    );

    emit_doc_section(
        &ctx,
        &route_map,
        "Design",
        "/docs/design",
        &data.design_docs,
        &mut pages,
    );
    emit_doc_section(
        &ctx,
        &route_map,
        "Specs",
        "/docs/specs",
        &data.spec_docs,
        &mut pages,
    );
    emit_doc_section(
        &ctx,
        &route_map,
        "ADRs",
        "/docs/adr",
        &data.adr_docs,
        &mut pages,
    );
    emit_doc_section(
        &ctx,
        &route_map,
        "Guides",
        "/docs/guides",
        &data.guide_docs,
        &mut pages,
    );
    emit_doc_section(
        &ctx,
        &route_map,
        "Principles",
        "/docs/principles",
        &data.principle_docs,
        &mut pages,
    );
    emit_doc_section(
        &ctx,
        &route_map,
        "Features",
        "/docs/features",
        &data.feature_docs,
        &mut pages,
    );
    emit_doc_section(
        &ctx,
        &route_map,
        "Brand",
        "/docs/brand",
        &data.brand_docs,
        &mut pages,
    );
    emit_doc_section(
        &ctx,
        &route_map,
        "Dossiers",
        "/docs/dossiers",
        &data.dossier_docs,
        &mut pages,
    );
    emit_doc_section(
        &ctx,
        &route_map,
        "Research",
        "/docs/research",
        &data.research_docs,
        &mut pages,
    );
    emit_doc_section(
        &ctx,
        &route_map,
        "Learn",
        "/docs/learn",
        &data.learn_docs,
        &mut pages,
    );
    emit_doc_section(
        &ctx,
        &route_map,
        "Plan",
        "/docs/plan",
        &data.plan_docs,
        &mut pages,
    );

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

    // Zero-JS Prangri Arcade Hub (/play/) + Live Rust-WASM Studio (/play/studio/) + 6 WebGL2 games
    pages.insert(
        "/play/".to_owned(),
        page_shell(
            &ctx,
            "/play/",
            "Prangri Arcade Hub",
            "Live Rust-WASM SBC studio and six interactive 3D WebGL2 safety games for Prangri.",
            false,
            &render_play_hub(island_enabled, resolver),
        ),
    );
    {
        let studio_body = render_studio_page(proofs, island.is_some(), resolver);
        let (script, footer_mode) = if let Some(assets) = island {
            (
                format!(
                    "<script type=\"module\" data-island=\"studio\" src=\"{}\" integrity=\"{}\" crossorigin=\"anonymous\" data-wasm-url=\"{}\" data-wasm-integrity=\"{}\"></script>\n",
                    html_escape(&resolver.asset(&assets.boot_rel)),
                    html_escape(&assets.boot_sri),
                    html_escape(&resolver.asset(&assets.wasm_rel)),
                    html_escape(&assets.wasm_sri),
                ),
                Some("Scoped Rust-WASM Studio"),
            )
        } else {
            (String::new(), None)
        };
        pages.insert(
            "/play/studio/".to_owned(),
            page_shell_with_meta(
                &ctx,
                "/play/studio/",
                "Live WASM Studio",
                "Event-driven pure-Rust pn-sbc studio rendering 48 CVD theme states, RGB565, and live pixeldiff heatmaps.",
                &studio_body,
                ShellMeta {
                    og_image: Some("og/studio.png"),
                    extra_script: &script,
                    footer_mode,
                    ..ShellMeta::default()
                },
            ),
        );
    }
    for &(slug, gid, title, desc) in ARCADE_TITLES {
        let route = format!("/play/{slug}/");
        let body = render_arcade_game_page(slug, arcade.is_some(), resolver);
        let (script, footer_mode) = if let Some(assets) = arcade {
            (
                format!(
                    "<script type=\"module\" src=\"{}\" integrity=\"{}\" crossorigin=\"anonymous\" data-game-id=\"{gid}\" data-wasm-url=\"{}\" data-wasm-integrity=\"{}\"></script>\n",
                    html_escape(&resolver.asset("arcade/boot.js")),
                    html_escape(&assets.boot_sri),
                    html_escape(&resolver.asset("arcade/pn_arcade.wasm")),
                    html_escape(&assets.wasm_sri),
                ),
                Some("Scoped WebGL2 Arcade"),
            )
        } else {
            (String::new(), None)
        };
        pages.insert(
            route.clone(),
            page_shell_with_meta(
                &ctx,
                &route,
                title,
                desc,
                &body,
                ShellMeta {
                    extra_script: &script,
                    footer_mode,
                    ..ShellMeta::default()
                },
            ),
        );
    }
    for &(slug, gid, grid, title, desc) in &[
        (
            "skyrail",
            1u32,
            8u32,
            "GLASS SKYRAIL",
            "Tier-2 3-lane WebGL2 PBR endless runner for Prangri.",
        ),
        (
            "prism",
            2u32,
            9u32,
            "OPTICAL PRISM",
            "Tier-2 refractive 9x9 WebGL2 PBR match-3 for Prangri.",
        ),
        (
            "shatter",
            3u32,
            8u32,
            "PRISM SHATTER",
            "Tier-2 3D physics WebGL2 PBR brick-breaker for Prangri.",
        ),
        (
            "beacon",
            4u32,
            8u32,
            "PRISM BEACON",
            "Tier-2 3D Tactical Tower Defense with chained Prism Spires for Prangri.",
        ),
        (
            "ricochet",
            5u32,
            8u32,
            "PRISM RICOCHET",
            "Tier-2 3D Tactical Pinball with Chromatic Split twin balls for Prangri.",
        ),
        (
            "apex",
            6u32,
            8u32,
            "PRISM APEX",
            "Tier-2 3D isometric drift racer with Chromatic GhostSplit for Prangri.",
        ),
        (
            "pulsar",
            7u32,
            8u32,
            "PRISM PULSAR",
            "Tier-2 3D space rail-shooter with RefractSpread triple lasers for Prangri.",
        ),
        (
            "prismputt",
            8u32,
            8u32,
            "PRISM PUTT",
            "Tier-2 3D isometric mini-golf with PortalPair warp pads for Prangri.",
        ),
        (
            "prismcue",
            9u32,
            8u32,
            "PRISM CUE",
            "Tier-2 3D isometric billiards with RefractBank pocket magnetism for Prangri.",
        ),
        (
            "prismbowl",
            10u32,
            8u32,
            "PRISM BOWL",
            "Tier-2 3D ten-pin bowling with Refract Split pin magnet physics for Prangri.",
        ),
        (
            "prismrink",
            11u32,
            8u32,
            "PRISM RINK",
            "Tier-2 3D air hockey with Refract Split prism bumpers for Prangri.",
        ),
        (
            "prismstack",
            12u32,
            8u32,
            "PRISM STACK",
            "Tier-2 3D tetromino stacker with Chromatic Cascade bonuses for Prangri.",
        ),
        (
            "prismmaze",
            13u32,
            8u32,
            "PRISM MAZE",
            "Tier-2 3D neon maze with Power Cores, 4 AI Sentinels, and Prism Warp phase-blink.",
        ),
        (
            "prismcycle",
            14u32,
            8u32,
            "PRISM CYCLE",
            "Tier-2 3D neon light-cycles arena with 3 AI rivals and Prism Phase.",
        ),
        (
            "prismroll",
            15u32,
            8u32,
            "PRISM ROLL",
            "Tier-2 3D neon marble sky-run with moving bridges, gems, and Prism Hop.",
        ),
        (
            "prismcross",
            16u32,
            8u32,
            "PRISM CROSS",
            "Tier-2 3D neon lane-hopper with hover-traffic, plasma river rafts, and Prism Blink.",
        ),
        (
            "prismtank",
            17u32,
            8u32,
            "PRISM TANK",
            "Tier-2 3D neon tank arena with ricochet shells, cover monoliths, and Prism Ricochet.",
        ),
        (
            "prismhop",
            18u32,
            8u32,
            "PRISM HOP",
            "Tier-2 3D neon iso-pyramid with Warp Discs, chasing orbs, and Prism Apex.",
        ),
        (
            "prisminvade",
            19u32,
            8u32,
            "PRISM INVADE",
            "Tier-2 3D neon formation invaders with diving raiders, bunkers, and Prism Split.",
        ),
        (
            "prismbomber",
            20u32,
            8u32,
            "PRISM BOMBER",
            "Tier-2 3D neon grid bomber with chain blasts, hover-drones, and Prism Cross.",
        ),
        (
            "prismmeteor",
            21u32,
            8u32,
            "PRISM METEOR",
            "Tier-2 3D toroidal meteor field with 3-tier splits, saucers, and Prism Spread.",
        ),
        (
            "prismmissile",
            22u32,
            8u32,
            "PRISM MISSILE",
            "Tier-2 3D missile defense with 6 geodesic cities, MIRV splitters, and Prism Lens.",
        ),
        (
            "prismlander",
            23u32,
            8u32,
            "PRISM LANDER",
            "Tier-2 3D lunar descent with crosswind, finite fuel, 3 landing pads, and Prism Glide.",
        ),
        (
            "prismviper",
            24u32,
            8u32,
            "PRISM VIPER",
            "Tier-2 3D centipede shooter with splitting chains, fungal crystals, spider bonus, and Prism Twin.",
        ),
        (
            "prismvortex",
            25u32,
            8u32,
            "PRISM VORTEX",
            "Tier-2 3D tube shooter with 12-lane web tunnels, Flippers, Tankers, Pulsars, and Prism Echo.",
        ),
        (
            "prismdig",
            26u32,
            8u32,
            "PRISM DIG",
            "Tier-2 3D subterranean tunneler with strata carving, harpoon inflation, falling boulders, and Prism Pulse.",
        ),
        (
            "prismdefend",
            27u32,
            8u32,
            "PRISM DEFEND",
            "Tier-2 3D wrap-around planet defender with colonist rescue, Landers, Mutants, minimap radar, and Prism Warp.",
        ),
        (
            "prismjoust",
            28u32,
            8u32,
            "PRISM JOUST",
            "Tier-2 3D aerial lance dueler with suspended neon platforms, hatching eggs, rival knights, and Prism Dive.",
        ),
        (
            "prismclimb",
            29u32,
            8u32,
            "PRISM CLIMB",
            "Tier-2 3D neon girder climber with sloped decks, plasma ladders, rolling energy barrels, Neon Hammer, and Prism Lift.",
        ),
        (
            "prismblitz",
            30u32,
            8u32,
            "PRISM BLITZ",
            "Tier-2 3D neon arena survivor with Grunt drones, knockback Hulks, Electrode pylons, ally rescue chains, and Prism Orbit.",
        ),
        (
            "prismslice",
            31u32,
            8u32,
            "PRISM SLICE",
            "Tier-2 3D neon territory slicer with perimeter Sparx drones, roaming Qix core, flood-fill claims, and Prism Cut.",
        ),
        (
            "prismburst",
            32u32,
            8u32,
            "PRISM BURST",
            "Tier-2 3D neon odd-r hex orb cannon with bank-shot aim guide, BFS cluster clear, ceiling anchor drops, and Prism Laser.",
        ),
    ] {
        let route = format!("/play/{slug}/");
        let fs_active = flagship.is_some() && target == SiteTarget::Website;
        let body = render_flagship_body(slug, fs_active, resolver);
        let (fcss, script, footer_mode) = if let Some(assets) = flagship
            && target == SiteTarget::Website
        {
            (
                format!(
                    "<link rel=\"stylesheet\" href=\"{}\">\n",
                    html_escape(&resolver.asset("flagship.css"))
                ),
                format!(
                    "<script type=\"module\" src=\"{}\" integrity=\"{}\" crossorigin=\"anonymous\" data-game-id=\"{gid}\" data-grid=\"{grid}\" data-wasm=\"{}\" data-wasm-sri=\"{}\"></script>\n",
                    html_escape(&resolver.asset(&assets.boot_rel)),
                    html_escape(&assets.boot_sri),
                    html_escape(&resolver.asset(&assets.wasm_rel)),
                    html_escape(&assets.wasm_sri),
                ),
                Some("WebGL2 PBR Flagship"),
            )
        } else {
            (String::new(), String::new(), None)
        };
        pages.insert(
            route.clone(),
            page_shell_with_meta(
                &ctx,
                &route,
                title,
                desc,
                &body,
                ShellMeta {
                    extra_head: &fcss,
                    extra_script: &script,
                    footer_mode,
                    ..ShellMeta::default()
                },
            ),
        );
    }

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

const ARCADE_TITLES: &[(&str, u32, &str, &str)] = &[
    (
        "capsule",
        1,
        "CAPSULE: OCCLUDE",
        "Interactive INV-GUI-08 occlusion and clipboard quarantine arcade for Prangri.",
    ),
    (
        "tile",
        2,
        "TILE: PACER",
        "Interactive DirtyGrid coalescing, glyph atlas LRU, and vsync pacing arcade for Prangri.",
    ),
    (
        "contrast",
        3,
        "PALETTE: G13",
        "Interactive 48-state G13 CVD contrast, RGB565, and C8 PLTE arcade for Prangri.",
    ),
    (
        "seam",
        4,
        "SEAM: FAILOVER",
        "Interactive StranglerSeam WebGPU failover, pn-web sanitizer, and 10-foot TV arcade for Prangri.",
    ),
    (
        "text",
        5,
        "GLYPH: ATLAS",
        "Interactive BiDi sanitization, LRU glyph atlas pinning, and subpixel shaping arcade for Prangri.",
    ),
    (
        "input",
        6,
        "FOCUS: LOCK",
        "Interactive WCAG 2.1.2 focus trap escape, high-contrast ring, and non-reentrant UiIntent arcade for Prangri.",
    ),
];

fn trinity_arcades_section() -> &'static str {
    "<section class=\"trinity-arcades\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">TANTRH ARCADES</div><h2>Play Across All Four Repositories</h2></div></div>\n\
<div class=\"grid grid-2\">\n\
<a class=\"card-link\" href=\"https://sharbh.dev/learn/play/\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">SHARBH ADE &middot; sr / srx</div><h3>6 Sharbh ADE Games</h3><p class=\"muted\">Play CEDAR: BREACH, UNDO: REWIND, TOKENS: CRUSH, LATTICE: TRISHULA, SWARM: REFINERY, and VOICE: GUARD.</p></div><span class=\"card-foot\">sharbh.dev/learn/play/</span></a>\n\
<a class=\"card-link\" href=\"https://shulni.dev/learn/\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">SHULNI COMPILER &middot; sn / .sn</div><h3>6 Shulni Compiler Games</h3><p class=\"muted\">Play EFFECT: BREAKER, ARENA: FLOOR, SECRET: OPAQUE, CAS: LEASE, C11: STRICT, and PQC: XWING.</p></div><span class=\"card-foot\">shulni.dev/learn/</span></a>\n\
<a class=\"card-link\" href=\"https://mandrh.dev/play/\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">MANDRH SUBSTRATE &middot; mn</div><h3>6 Mandrh OS Games</h3><p class=\"muted\">Play PCR-11: RATCHET, QUOTE: CUCKOO, BUDGET: 16GIB, IOMMU: RING0, CAP: ATTENUATE, and FORK: RESEED.</p></div><span class=\"card-foot\">mandrh.dev/play/</span></a>\n\
</div>\n\
</section>\n"
}

fn render_play_hub(island_enabled: bool, resolver: &UrlResolver) -> String {
    let (studio_desc, studio_foot) = if island_enabled {
        (
            "Interactive event-driven <code>pn-sbc</code> studio: switch all 24 themes, CVD-safe bank, C8 PLTE / RGB565, risk tiers, and live pixeldiff heatmap.",
            "Launch Live Studio",
        )
    } else {
        (
            "Static 0 B JS / 0 B WASM build: view the studio specification and build-time fallback proofs. Rebuild with <code>--island-dir</code> to activate live rendering.",
            "Inspect Studio Spec (0 B JS)",
        )
    };
    let mut cards = format!(
        "<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">WAVE 2A &middot; PN-ISLAND WASM</div><h3>Prangri Live SBC Studio</h3><p class=\"muted\">{studio_desc}</p></div><span class=\"card-foot\">{studio_foot}</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">3D LAB &middot; RUNNER</div><h3>GLASS SKYRAIL</h3><p class=\"muted\">3-lane WebGL2 PBR endless runner with shattering glass decks, 12-bone rig, and hoverboard.</p></div><span class=\"card-foot\">Launch GLASS SKYRAIL</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">3D LAB &middot; MATCH-3 (9x9)</div><h3>OPTICAL PRISM</h3><p class=\"muted\">Refractive 9x9 WebGL2 PBR match-3 with chromatic mirror splitters and special combo chains.</p></div><span class=\"card-foot\">Launch OPTICAL PRISM</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">3D LAB &middot; BRICK-BREAKER (3D)</div><h3>PRISM SHATTER</h3><p class=\"muted\">3D physics WebGL2 PBR brick-breaker with refractive crystal splits and twin laser bolts.</p></div><span class=\"card-foot\">Launch PRISM SHATTER</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH TD TRIAD &middot; TOWER DEFENSE (3D)</div><h3>PRISM BEACON</h3><p class=\"muted\">3D Tactical Tower Defense with chained Prism Spire beams and 8 enemy waves.</p></div><span class=\"card-foot\">Launch PRISM BEACON</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH PINBALL TRIAD &middot; PINBALL (3D)</div><h3>PRISM RICOCHET</h3><p class=\"muted\">3D Tactical Pinball with Chromatic Split twin optical balls, drop targets, and neon slingshots.</p></div><span class=\"card-foot\">Launch PRISM RICOCHET</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH DRIFT TRIAD &middot; DRIFT RACER (3D)</div><h3>PRISM APEX</h3><p class=\"muted\">3D isometric drift racer with Chromatic GhostSplit pace craft and apex nitro gates.</p></div><span class=\"card-foot\">Launch PRISM APEX</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH STAR TRIAD &middot; RAIL-SHOOTER (3D)</div><h3>PRISM PULSAR</h3><p class=\"muted\">3D space rail-shooter with RefractSpread triple lasers and Dreadnought cores.</p></div><span class=\"card-foot\">Launch PRISM PULSAR</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH GOLF TRIAD &middot; MINI-GOLF (3D)</div><h3>PRISM PUTT</h3><p class=\"muted\">3D isometric mini-golf with PortalPair warp pads and 3 multi-stage holes.</p></div><span class=\"card-foot\">Launch PRISM PUTT</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH CUE QUARTET &middot; BILLIARDS (3D)</div><h3>PRISM CUE</h3><p class=\"muted\">3D isometric billiards with RefractBank pocket magnetism and 3 multi-stage racks.</p></div><span class=\"card-foot\">Launch PRISM CUE</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH BOWL QUARTET &middot; BOWLING (3D)</div><h3>PRISM BOWL</h3><p class=\"muted\">3D ten-pin bowling with Refract Split pin magnet physics and domino pin scatter.</p></div><span class=\"card-foot\">Launch PRISM BOWL</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH HOCKEY QUARTET &middot; AIR HOCKEY (3D)</div><h3>PRISM RINK</h3><p class=\"muted\">3D air hockey with Refract Split prism bumpers and first-to-7 arena matches.</p></div><span class=\"card-foot\">Launch PRISM RINK</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH STACKER QUARTET &middot; STACKER (3D)</div><h3>PRISM STACK</h3><p class=\"muted\">3D tetromino stacker with Chromatic Cascade bonuses and refractive crest.</p></div><span class=\"card-foot\">Launch PRISM STACK</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH MAZE QUARTET &middot; NEON MAZE (3D)</div><h3>PRISM MAZE</h3><p class=\"muted\">3D neon corridor maze with Power Cores, 4 AI Sentinels, and Prism Warp.</p></div><span class=\"card-foot\">Launch PRISM MAZE</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH CYCLE QUARTET &middot; LIGHT-CYCLES (3D)</div><h3>PRISM CYCLE</h3><p class=\"muted\">3D neon light-cycle arena with 3 AI rivals, solid glowing ribbons, and Prism Phase.</p></div><span class=\"card-foot\">Launch PRISM CYCLE</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH SKY-RUN QUARTET &middot; MARBLE SKY-RUN (3D)</div><h3>PRISM ROLL</h3><p class=\"muted\">3D neon marble sky-run with moving bridges, bumpers, data-gems, and Prism Hop.</p></div><span class=\"card-foot\">Launch PRISM ROLL</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH LANE-HOPPER QUARTET &middot; LANE-HOPPER (3D)</div><h3>PRISM CROSS</h3><p class=\"muted\">3D neon lane-hopper with hover-traffic, plasma river rafts, and Prism Blink.</p></div><span class=\"card-foot\">Launch PRISM CROSS</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH TANK QUARTET &middot; TANK ARENA (3D)</div><h3>PRISM TANK</h3><p class=\"muted\">3D neon tank arena with ricochet shells, cover monoliths, and Prism Ricochet.</p></div><span class=\"card-foot\">Launch PRISM TANK</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH ISO-PYRAMID QUARTET &middot; ISO-PYRAMID (3D)</div><h3>PRISM HOP</h3><p class=\"muted\">3D neon iso-pyramid with Warp Discs, chasing orbs, and Prism Apex.</p></div><span class=\"card-foot\">Launch PRISM HOP</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH INVADERS QUARTET &middot; FORMATION INVADERS (3D)</div><h3>PRISM INVADE</h3><p class=\"muted\">3D neon formation invaders with diving raiders, bunkers, and Prism Split.</p></div><span class=\"card-foot\">Launch PRISM INVADE</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH BOMBER QUARTET &middot; GRID BOMBER (3D)</div><h3>PRISM BOMBER</h3><p class=\"muted\">3D neon grid bomber with chain blasts, hover-drones, and Prism Cross.</p></div><span class=\"card-foot\">Launch PRISM BOMBER</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH METEOR QUARTET &middot; VECTOR METEOR FIELD (3D)</div><h3>PRISM METEOR</h3><p class=\"muted\">3D toroidal meteor field with 3-tier splits, saucers, and Prism Spread.</p></div><span class=\"card-foot\">Launch PRISM METEOR</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH SKY SHIELD QUARTET &middot; SKY SHIELD (3D)</div><h3>PRISM MISSILE</h3><p class=\"muted\">3D missile defense with 6 geodesic cities, MIRV splitters, and Prism Lens.</p></div><span class=\"card-foot\">Launch PRISM MISSILE</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH LUNAR LANDER QUARTET &middot; LUNAR LANDER (3D)</div><h3>PRISM LANDER</h3><p class=\"muted\">3D lunar descent with crosswind, finite fuel, 3 landing pads, and Prism Glide.</p></div><span class=\"card-foot\">Launch PRISM LANDER</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH FUNGAL VIPER QUARTET &middot; FUNGAL VIPER (3D)</div><h3>PRISM VIPER</h3><p class=\"muted\">3D centipede shooter with splitting viper chains, fungal crystals, spider bonus, and Prism Twin.</p></div><span class=\"card-foot\">Launch PRISM VIPER</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH WEB VORTEX QUARTET &middot; WEB VORTEX (3D)</div><h3>PRISM VORTEX</h3><p class=\"muted\">3D geometric tube shooter with 12-lane web tunnels, Flippers, Tankers, Pulsars, and Prism Echo.</p></div><span class=\"card-foot\">Launch PRISM VORTEX</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH SUBTERRANEAN DIG QUARTET &middot; SUBTERRANEAN DIG (3D)</div><h3>PRISM DIG</h3><p class=\"muted\">3D subterranean tunneler with mineral strata, inflation harpoon, falling boulders, and Prism Pulse.</p></div><span class=\"card-foot\">Launch PRISM DIG</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH HORIZON DEFENDER QUARTET &middot; HORIZON DEFENDER (3D)</div><h3>PRISM DEFEND</h3><p class=\"muted\">3D wrap-around planet defender with colonist rescue, Landers, Mutants, minimap radar, and Prism Warp.</p></div><span class=\"card-foot\">Launch PRISM DEFEND</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH SKY JOUST QUARTET &middot; SKY JOUST (3D)</div><h3>PRISM JOUST</h3><p class=\"muted\">3D aerial lance dueler with suspended neon platforms, hatching eggs, rival knights, and Prism Dive.</p></div><span class=\"card-foot\">Launch PRISM JOUST</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH GIRDER CLIMB QUARTET &middot; GIRDER CLIMB (3D)</div><h3>PRISM CLIMB</h3><p class=\"muted\">3D neon girder climber with sloped decks, plasma ladders, rolling energy barrels, Neon Hammer, and Prism Lift.</p></div><span class=\"card-foot\">Launch PRISM CLIMB</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH ARENA BLITZ QUARTET &middot; ARENA BLITZ (3D)</div><h3>PRISM BLITZ</h3><p class=\"muted\">3D neon arena survivor with Grunt drones, knockback Hulks, Electrode pylons, ally rescue chains, and Prism Orbit.</p></div><span class=\"card-foot\">Launch PRISM BLITZ</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH TERRITORY SLICE QUARTET &middot; TERRITORY SLICE (3D)</div><h3>PRISM SLICE</h3><p class=\"muted\">3D neon territory slicer with perimeter Sparx drones, roaming Qix core, flood-fill claims, and Prism Cut.</p></div><span class=\"card-foot\">Launch PRISM SLICE</span></a>\n\
<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">TANTRH ORB BURST QUARTET &middot; ORB BURST (3D)</div><h3>PRISM BURST</h3><p class=\"muted\">3D neon odd-r hex orb cannon with bank-shot aim guide, BFS cluster clear, ceiling anchor drops, and Prism Laser.</p></div><span class=\"card-foot\">Launch PRISM BURST</span></a>\n",
        html_escape(&resolver.href("/play/studio/")),
        html_escape(&resolver.href("/play/skyrail/")),
        html_escape(&resolver.href("/play/prism/")),
        html_escape(&resolver.href("/play/shatter/")),
        html_escape(&resolver.href("/play/beacon/")),
        html_escape(&resolver.href("/play/ricochet/")),
        html_escape(&resolver.href("/play/apex/")),
        html_escape(&resolver.href("/play/pulsar/")),
        html_escape(&resolver.href("/play/prismputt/")),
        html_escape(&resolver.href("/play/prismcue/")),
        html_escape(&resolver.href("/play/prismbowl/")),
        html_escape(&resolver.href("/play/prismrink/")),
        html_escape(&resolver.href("/play/prismstack/")),
        html_escape(&resolver.href("/play/prismmaze/")),
        html_escape(&resolver.href("/play/prismcycle/")),
        html_escape(&resolver.href("/play/prismroll/")),
        html_escape(&resolver.href("/play/prismcross/")),
        html_escape(&resolver.href("/play/prismtank/")),
        html_escape(&resolver.href("/play/prismhop/")),
        html_escape(&resolver.href("/play/prisminvade/")),
        html_escape(&resolver.href("/play/prismbomber/")),
        html_escape(&resolver.href("/play/prismmeteor/")),
        html_escape(&resolver.href("/play/prismmissile/")),
        html_escape(&resolver.href("/play/prismlander/")),
        html_escape(&resolver.href("/play/prismviper/")),
        html_escape(&resolver.href("/play/prismvortex/")),
        html_escape(&resolver.href("/play/prismdig/")),
        html_escape(&resolver.href("/play/prismdefend/")),
        html_escape(&resolver.href("/play/prismjoust/")),
        html_escape(&resolver.href("/play/prismclimb/")),
        html_escape(&resolver.href("/play/prismblitz/")),
        html_escape(&resolver.href("/play/prismslice/")),
        html_escape(&resolver.href("/play/prismburst/")),
    );
    for &(slug, gid, title, desc) in ARCADE_TITLES {
        cards.push_str(&format!(
            "<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">GAME {gid} &middot; PN-ARCADE</div><h3>{title}</h3><p class=\"muted\">{desc}</p></div><span class=\"card-foot\">Launch {title}</span></a>\n",
            html_escape(&resolver.href(&format!("/play/{slug}/"))),
        ));
    }
    let skyrail_href = html_escape(&resolver.href("/play/skyrail/"));
    let prism_href = html_escape(&resolver.href("/play/prism/"));
    let shatter_href = html_escape(&resolver.href("/play/shatter/"));
    let beacon_href = html_escape(&resolver.href("/play/beacon/"));
    let ricochet_href = html_escape(&resolver.href("/play/ricochet/"));
    let apex_href = html_escape(&resolver.href("/play/apex/"));
    let pulsar_href = html_escape(&resolver.href("/play/pulsar/"));
    let prismputt_href = html_escape(&resolver.href("/play/prismputt/"));
    let prismcue_href = html_escape(&resolver.href("/play/prismcue/"));
    let prismbowl_href = html_escape(&resolver.href("/play/prismbowl/"));
    let prismrink_href = html_escape(&resolver.href("/play/prismrink/"));
    let prismstack_href = html_escape(&resolver.href("/play/prismstack/"));
    let prismmaze_href = html_escape(&resolver.href("/play/prismmaze/"));
    let prismcycle_href = html_escape(&resolver.href("/play/prismcycle/"));
    let prismroll_href = html_escape(&resolver.href("/play/prismroll/"));
    let prismcross_href = html_escape(&resolver.href("/play/prismcross/"));
    let prismtank_href = html_escape(&resolver.href("/play/prismtank/"));
    let prismhop_href = html_escape(&resolver.href("/play/prismhop/"));
    let prisminvade_href = html_escape(&resolver.href("/play/prisminvade/"));
    let prismbomber_href = html_escape(&resolver.href("/play/prismbomber/"));
    let prismmeteor_href = html_escape(&resolver.href("/play/prismmeteor/"));
    let prismmissile_href = html_escape(&resolver.href("/play/prismmissile/"));
    let prismlander_href = html_escape(&resolver.href("/play/prismlander/"));
    let prismviper_href = html_escape(&resolver.href("/play/prismviper/"));
    let prismvortex_href = html_escape(&resolver.href("/play/prismvortex/"));
    let prismdig_href = html_escape(&resolver.href("/play/prismdig/"));
    let prismdefend_href = html_escape(&resolver.href("/play/prismdefend/"));
    let prismjoust_href = html_escape(&resolver.href("/play/prismjoust/"));
    let prismclimb_href = html_escape(&resolver.href("/play/prismclimb/"));
    let prismblitz_href = html_escape(&resolver.href("/play/prismblitz/"));
    let prismslice_href = html_escape(&resolver.href("/play/prismslice/"));
    let prismburst_href = html_escape(&resolver.href("/play/prismburst/"));
    format!(
        "<!--email_off-->\n<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / Play</p>\n\
<div class=\"eyebrow\">PRANGRI ARCADE HUB &middot; 0 B JS &middot; 6 DEDICATED GAMES</div>\n\
<h1>Prangri Toolkit Arcade</h1>\n\
<p class=\"lead\">Six interactive WebGL2 games backed by real <code>pn-platform</code>, <code>pn-layout</code>, <code>pn-render</code>, and <code>pn-sbc</code> invariants. Features the M20 3D runway, lane portals, focus ring, clutch parry, shader dither, and instant <code>R</code> restart with pure-HTML/CSS fallback drills everywhere.</p>\n\
<div class=\"grid grid-2\">\n{cards}</div>\n\
<section class=\"wave-f-proofs\" aria-label=\"OS Fidelity and Safety Capsule Receipts\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">0 B JS &middot; COMMIT-VERIFIED PROOFS</div><h2>Wave 4 OS Fidelity, DesktopHost, and Hardening Receipts</h2></div></div>\n\
<div class=\"grid grid-2\">\n\
<div class=\"card\"><div class=\"eyebrow\">OS PROBES &amp; M1/M2 CONTROLS &middot; ZERO WASM DELTA</div><h3>Live OS Fidelity, M1/M2 Controls, and WidgetDefaults</h3>\
<p class=\"muted\">Wave 4 live OS fidelity probes feed <code>pn-core::morph</code> in <code>f2a292a</code>. <code>SealedSafety</code> rejects <code>CachedVectorTile</code> in <code>8ffd662</code>. Phase-B <code>F5 Optical</code> Dual Kawase and <code>Dormant0Hz</code> purge landed in <code>d5b67345</code> and <code>dccf3df3</code>. <code>M1</code> primitives, tokens, and <code>WidgetDefaults</code> landed in <code>5327b0b</code> and <code>21d7fb7</code>. <code>M2</code> controls, ARIA mirror, and <code>wasm32</code> host landed in <code>d3c506a</code> and <code>052fb33</code>. Concentric defaults on <code>CommandPalette</code>, <code>SafetyCapsule</code>, <code>ThreadTimeline</code>, and <code>UsageBadge</code> landed in <code>d489bd6</code>. Bounded <code>M2</code> controls and ARIA child ID deduplication landed in <code>7aec81b</code>.</p>\
<span class=\"status-pill status-pill--ok\">Static Proof Card &middot; Zero WASM or boot.js Delta</span></div>\n\
<div class=\"card\"><div class=\"eyebrow\">DESKTOPHOST &amp; HARDENING &middot; ZERO WASM DELTA</div><h3>Renderer/Widget Hardening, Vyuha Parity, and 3D Labs</h3>\
<p class=\"muted\">CPU-first <code>DesktopHost</code>, zero <code>draw_rule</code> overflow, bounded <code>DisplayListCellBackend</code>, and UI char sanitizer landed in <code>eab016ed</code>, <code>529eca5</code>, <code>f903365</code>, and <code>bac6a69</code>. <code>srx-gui</code> symlink/CLI/replay/<code>SafetyModal</code> isolation landed in <code>fc947ea</code>. Bounded ARIA shadow mirror and quote-adjacent <code>style=</code> bypass closure landed in <code>bb41e61</code>. <code>WebShellSession</code> viewport guards and <code>M2</code> adversarial fuzz-smoke landed in <code>d0fa716</code>. Wave Q hardening covers <code>pn-web</code> WGSL/CSP/ARIA (<code>2fa6a08</code>), <code>pn-sbc</code> 8-bit C1 ANSI/grid guards (<code>046d9b6</code>), <code>pn-platform</code>/<code>pn-shell</code> clipboard HTML smuggling &amp; <code>FrameArena</code> bounds (<code>2be9292</code>), and <code>pn-site</code>/<code>pn-ffi</code> markdown/SVG parsing &amp; <code>M12</code> fuzz-smoke (<code>41d857b</code>). <code>PaintContext</code> widget migration sealed Band 2 <code>M3A</code> in <code>857e6e4</code>, <code>pn_core</code> scrim table synced Manikya/loha tokens in <code>d627c71</code>, <code>BloodHeroUI</code> dossier and PR 1 spec amendments landed in <code>6987cd3</code>, Billiards Quartet 36-game 9-genre Vyuha parity landed in <code>c6aa8c6</code>, Phase 4 visual craft + CLI strip + proof receipts landed in <code>695bff9</code>, and katas 04&ndash;05 + ABI cookbook landed in <code>682c3d5</code>. 3D <code>Prism Cue</code> billiards with <code>RefractBank</code> landed in <code>60ccb6a</code>. <code>Sharbh Nerd Font</code> primary sans and Phase 0 CSS parity + 3D stack slabs landed in <code>9d8c6cf</code> and <code>a1fd0b4</code>. Vyuha Quartet 3D flagship links landed in <code>72e8b44</code>. <code>Prism Pulsar</code> landed in <code>8d1dc42</code>. Wave S adds the M4 showcase runner and <code>VER-SURF-68</code> gate (<code>23</code> live gates, <code>be7bd898</code>), Phase-0/S1 HiDPI rendering spec (<code>790f4d3</code>), <code>Prism Bowl</code> 3D bowling and 40-game Vyuha directory (<code>863d9d0</code>), <code>/investors</code> 301 redirect to <code>tantrh.com</code> (<code>8ce83a4</code>), and icon-only header utility controls (<code>4e532c4b</code>). Wave T adds flagship PBR v2 shaders, sculpted meshes, animation, and volumetric VFX (<code>11585205b</code>), <code>10</code> katas and <code>4</code> cookbooks with 1:1 game links (<code>1ea013148</code>), <code>pn_core</code> 24-theme Mandrh scrim LUT and <code>sn.lock</code> sync (<code>a5039e8fa</code>), and <code>TOKEN_DIFF_WASHOUT</code> diff tokens (<code>18cded206</code>). Wave U adds <code>Prism Rink</code> 3D air hockey and 44-game Vyuha directory (<code>37ff18202</code>), unified <code>#morph-popover</code> density, 44 px mobile targets, <code>mark.svg</code>/icons, cobalt light theme, and mobile tabs (<code>6ea6461f8</code>, <code>c49482755</code>), and <code>fg_iou_ppm</code> settle harness, zero-alloc FFI test, and consumer check (<code>4ee3c2669</code>). Wave V adds expanded blueprint grid and ambient backdrop (<code>4002baa6e</code>), <code>Prism Stack</code> (48-game Vyuha directory), bowl PBR v2, and katas 11&ndash;12 (<code>a47aec157</code>), and <code>pn-core</code> live <code>VRAM_PRESSURE</code> clamping in the morph policy engine (<code>5843a65d5</code>). Wave W updates <code>specs/morph.md</code> and <code>ADR-0011</code> for <code>VRAM_PRESSURE</code> and unified popover rules (<code>e29f94ee1</code>), restores standalone <code>#density-popover</code> with pill spacing tokens (<code>3ca2bb794</code>), fixes full-site <code>.page-backdrop</code> stacking context (<code>0e9400ce4</code>), and adds the first-PR cookbook and flagship core SLOC cleanup (<code>8f8392554</code>). Wave X adds OS fidelity probe soak iterations to <code>pn-wave3-soak</code> (<code>3cb8fc8e7</code>), removes remaining legacy org references (<code>aff81f9d3</code>), applies the unified canonical navbar spec (<code>498d64511</code>), and adds the <code>Prism Maze</code> 3D neon maze (52-game, 13-genre Vyuha directory, <code>f1455682f</code>). Wave Y ships unified PBR v3 core and Kata 13 (52 Vyuha katas, <code>c91c02710</code>), plus an 8-commit <code>pn-render</code>/<code>pn-seam</code>/<code>pn-widgets</code>/<code>pn-shell</code> hardening sweep (<code>6b77db5e0</code>&ndash;<code>3ae4f5e4c</code>: 1&ndash;1000 Hz pacer clamp, Lane-B ECMA-48/invisible sanitization, <code>SeamHost</code> atlas/IME/pre-drain guards, O(1) <code>VecDeque</code> <code>PaneEpochArena</code> eviction, hairline clip-before-cap, and <code>desktop-m3b-controls</code> solid shadow golden hash). Wave Z halves site padding and fixes theme-radio backdrop rendering (<code>381948880</code>) and ships <code>Prism Cycle</code> 3D neon light-cycles (56-game, 14-genre Vyuha directory, <code>63102498a</code>). Wave AA adds <code>pn_core</code> theme, <code>DisplayOp v2</code> SDF AA, and zero-alloc <code>GlyphProvider</code> (<code>e38d572a8</code>), and hardens <code>pn-island</code> render bounds, WASM <code>boot.js</code> guards, and <code>pn-island-boot</code> CLI (<code>60ac1ea1b</code>). Wave AB ships <code>Prism Roll</code> 3D marble sky-run and katas 14&ndash;15 (<code>e59654cc8</code>, 60 games, 15 katas), eliminates steady-state allocations in <code>PrangriWorkbench::step_frame</code> (<code>e8d921733</code>), hardens <code>pn-arcade</code> (<code>5d59f0ccc</code>), graduates <code>text_fold</code> to <code>wave3/pn_core</code> with C23/C++23 parity (<code>844253cfd</code>), wires the <code>G13</code> builtin audit, <code>DisplayListWireV1</code>, and multi-surface studio (<code>0369def96</code>), adds <code>M3B Batch 2</code> (<code>28/28</code> widget catalog and <code>VER-SURF-68</code> scene, <code>52c6c8899</code>), standardizes Prangri 3D Foundry icons (<code>3a4bf0371</code>), and polishes PBR v3.1 (<code>aa6aa3ea8</code>). Wave AC adds the <code>17</code>-byte binary wire codec for <code>DtnSpoolHudView</code> in <code>pn-seam</code> matching Shulni (<code>689ecdd1f</code>), graduates Lynx, DVUI, KAS, and Ratatui watchlist to <code>33</code> audited toolkit dossiers (<code>682986ac8</code>), and ships <code>Prism Cross</code> 3D neon lane-hopper with Kata 16 (<code>8c05bb650</code>, 64-game, 16-genre, 64-kata Vyuha parity). Wave AD wires M3B Batch 1 chrome in <code>PrangriWorkbench</code> and <code>srx-gui preview-ppm</code> (<code>90b6f050e</code>), hardens <code>DisplayListWireV1</code> and <code>STUDIO_BOOT_JS</code> replay guards (<code>abb621036</code>), fixes <code>DialogSheet</code>/<code>ProgressMeter</code>/<code>DataTable</code>/<code>BreadcrumbTrail</code> widgets (<code>beabbe7d0</code>), adds <code>M14</code> hostile-input fuzz-smoke (<code>8750ba7c1</code>), wires <code>17</code>-byte binary DTN telemetry ingestion in <code>PrangriWorkbench</code> (<code>a48a9266c</code>), migrates all Wave 2/Wave 3/probe C harnesses and CI jobs to strict <code>C23</code> (<code>25da4f21a</code>), aligns <code>48</code>-state APCA/WCAG audits across all <code>24</code> themes (<code>251d9b365</code>), and ships <code>Prism Tank</code> 3D tank arena with Kata 17 (<code>eea87e2bd</code>, 68-game, 17-kata suite). Wave AE adds RFC 9285 <code>Base45</code> optical QR byte reassembly in <code>pn-web</code> and <code>pn-shell</code> (<code>85ec39c14</code>), registers <code>srx_fidelity__VramHeadroomPod_t</code> in ABI parity (<code>8f65031c6</code>), implements Stage B <code>OsSurfaceLeafV1</code> C11 ABI, <code>FfiFaultRing</code>, and <code>native-fonts</code> surface leaves (<code>54e2cb670</code>), graduates <code>LocalEditGuard</code> and <code>FocusModality</code> policy with C23/C++23 parity (<code>6e5c228fe</code>), and shows the foundry backdrop in system light mode (<code>d4acfe212</code>). Wave AF adds <code>Grok Build</code> runtime projection and trunk-based worktrees (<code>2f0d1c02d</code>, <code>3093c3880</code>), aligns live gate counts and restores the serial DAG (<code>1ba819ec2</code>), and records the 28 Dec industry review (<code>787c076ff</code>). Wave AG adds <code>Prism Hop</code> 3D iso-pyramid and Kata 18 (<code>025a86dde</code>, 72-game, 72-kata suite), ships <code>M3B Batch 4</code>&ndash;<code>5</code> widgets (<code>43/43</code> catalog, <code>09dcc759d</code>, <code>4316aefc2</code>), completes <code>10/10</code> Wave 3 strict C++23 UBSan interop coverage (<code>e9ed08482</code>), graduates <code>pn-diff</code> <code>fg_iou_ppm</code>, SHM/clipboard, <code>PointerCapture</code>, <code>EscPrecedence</code>, and <code>SplitRatioKernel</code> with C23/C++23 parity (<code>1d8661d6b</code>, <code>ab5472da3</code>, <code>4d6fee7d0</code>), and hardens <code>pn-platform</code>/<code>pn-ffi</code> vtable, seqlock, and HTML/MIME guards (<code>2bd97997a</code>, <code>c2b3d53a7</code>, <code>e220ee982</code>, <code>de2e9271c</code>). Wave AH wires <code>WebSurfaceHost</code> air-gap guard, optical QR collector, and strict CSP 17-byte binary DTN spool HUD (<code>08924a363</code>, <code>2155df124</code>), wires <code>M3B Batches 4</code>&ndash;<code>6</code> into <code>WorkbenchM3bChrome</code> and <code>PnKitHost</code> six-surface export (<code>fab5d45cc</code>), clamps <code>pn-layout</code> sibling extents at <code>i32::MAX</code> (<code>58788ac9c</code>), and updates copy to all six surfaces (desktop, web, mobile, tablet, TV, and SBC, <code>a5d1c1d3f</code>) with 44 px mobile theme drawer (<code>4ff0009c2</code>). Wave AI completes <code>M3B Batch 8</code> controls and composites (<code>58/58</code> catalog, <code>2d1ff2ea3</code>, <code>4e6303090</code>), adds pluggable <code>PnBackendDriver</code> registration and <code>cookbook-pn-kit</code> (<code>212d934e3</code>), graduates overlay <code>mount_generation &gt;= 1</code> with <code>0 Hz</code> <code>workbench_settle</code> (<code>65d53d170</code>), adds Unicode folded fuzzy scoring to <code>Palette32</code> (<code>380f59d80</code>), and upgrades <code>Tank</code>/<code>Hop</code>/<code>Invade</code> to PBR v5 hero rigs across <code>76</code> games and <code>76</code> katas (<code>8ae4cdee5</code>). Wave AJ adds opt-in <code>kit-driver</code> <code>PnBackendDriver</code> adapters for <code>OsLeaf</code>, mobile, and TV surfaces with theme validation and ceiled TV safe insets (<code>0f46177b2</code>, <code>240184c14</code>), upgrades flagship core to PBR v6 rain ripples, micro-normals, Fresnel plasma, and prism FX (<code>3a50381c4</code>), graduates the CSP inline-style guard with relay <code>#</code>/<code>@</code> rejection (<code>46536456a</code>), and ships <code>Prism Bomber</code> 3D grid arena with Kata 20 (<code>d3d4c2a99</code>, 80-game, 80-kata suite). Wave AK wires native fonts into <code>kit-driver</code> and publishes the <code>/cookbook-pn-kit/</code> route (<code>3bb4ac76a</code>), retries live CSP header edge propagation checks (<code>3dc28aba9</code>), and ships the light-mode hero-mark emblem variant (<code>511c647ee</code>). Wave AL ships <code>Prism Meteor</code> 3D vector field and Kata 21 (<code>f41e726e3</code>, 84-game, 84-kata quartet parity) and retries live font header checks on edge propagation (<code>36c11c840</code>). Wave AM completes M3B Batch 9 for the <code>63/63</code> widget catalog (<code>239011fbb</code>), adds <code>CachedGlyphProvider</code> atlas caching and full <code>pn-kit</code> re-exports (<code>012340ecf</code>), sanitizes proximity disclosures and surfaces the active DTN HUD (<code>77fd4ebfb</code>), upgrades runner, match3, breaker, and drift to PBR v7 (<code>a6e058e6c</code>), aligns 24-theme 48-state copy with the studio <code>F5</code> button (<code>22299a4a4</code>), and ships <code>Prism Missile</code> 3D sky shield with Kata 22 (<code>e5c3de3d2</code>, 88-game, 88-kata quartet parity). Wave AN completes M3B Batch 10 for the <code>68/68</code> widget catalog (<code>ad4e04ebf</code>), ships <code>Prism Lander</code> 3D lunar descent and Kata 23 (<code>99be5970f</code>, 92-game, 92-kata quartet parity), upgrades tower, pinball, and star to PBR v8 (<code>33956ef0a</code>), publishes preventive GUI and trusted-chrome assurance <code>PN-ASSURE-01..06</code> (<code>260929b21</code>), makes <code>pn_host.h</code> polyglot C++23 (<code>46b304227</code>), adds <code>xtask</code> theme parity check and Miri <code>kit-driver</code> coverage (<code>75db7be61</code>), and adds <code>M17</code>&ndash;<code>M18</code> hostile-input fuzz-smoke coverage (<code>764d9c5aa</code>, <code>77603e593</code>). Wave AP adds <code>pn-kit</code> RGBA framebuffer readback, surface widget introspection, and Batch 9&ndash;10 six-surface verification (<code>fb1016688</code>), wires M3B Batches 9&ndash;10 into <code>WorkbenchM3bChrome</code> and <code>PnKitHost</code> (<code>aff9453b3</code>), adds scrubbed <code>panic</code>/<code>gpu_reset</code> counters and the <code>FfiFaultRing</code> telemetry bridge (<code>399661e83</code>), fails closed on DTN <code>u32</code> counter overflow (<code>b885cfa34</code>), hardens <code>scrub_k_inv_12</code> and PEM UTF-8 slicing (<code>8c4113f44</code>), and requires opaque ARGB channels and bounded <code>alpha_bps</code> in theme admission (<code>62759065e</code>). Wave AQ ships <code>Prism Viper</code> 3D centipede shooter and Kata 24 (<code>72977c8f6</code>, 96-game, 96-kata quartet parity), completes M3B Batch 11 for the <code>73/73</code> widget catalog (<code>ab5c02087</code>), implements <code>PN-ASSURE-01</code>, <code>02</code>, <code>03</code>, and <code>06</code> TrustedChrome <code>0x0008</code> banners, six-surface taint provenance/APCA floor, and Unicode glyph spoof guard (<code>36f9e60bc</code>, <code>a5b19a3ad</code>, <code>e11130396</code>, <code>1d3dfc3a9</code>), adds <code>M19</code> hostile-input fuzz-smoke (<code>9ccfbef6b</code>), upgrades flagship rendering to PBR v10 (<code>b278e32ad</code>) and PBR v11 (<code>dc4c0075b</code>), adds <code>flake.nix</code> and multi-arch OCI (<code>d82f87507</code>), and hardens <code>pn-render</code> shadows, cell backend, and glyph-atlas LRU (<code>a1fe14c59</code>, <code>1445c3979</code>, <code>5047c8a8f</code>). Wave AR adds <code>Prism Vortex</code> 3D tube shooter and Kata 25 (100-game, 100-kata quartet parity), completes M3B Batch 12 website component widgets (<code>78/78</code> catalog, <code>c6f179a30</code>), houses canonical zero-JS website components in <code>pn-web</code>/<code>pn-kit</code>/<code>pn-site</code> (<code>79ed05920</code>), exports <code>PN-ASSURE</code> overlay primitives with Batch 11 six-surface verification and <code>PN-ASSURE-05</code> clean-twin/planted-positive liveness gates (<code>b989d8b1d</code>, <code>5e21d14cf</code>), adds <code>M20</code> hostile-input fuzz-smoke for <code>FfiFaultRing</code> tail and Batch 2/4/5 widgets (<code>2d7eff21c</code>), hardens airgap receipt/pairing, 4 KiB fault-ring, and <code>TextArea</code>/<code>Combobox</code>/ARIA (<code>90fa4df1d</code>, <code>e42f450ef</code>, <code>cccd729b4</code>), and derives 3D Foundry favicons, <code>icon.jpg</code> marks, and unified <code>foundry-hero</code> backdrop (<code>9f3ea554c</code>). Wave AS adds <code>Prism Dig</code> 3D subterranean tunneler and Kata 26 (<code>77536c3b9</code>, 104-game, 104-kata quartet parity) and rejects TOML leading-zero integers in <code>OpticalFrontierSheet</code> (<code>1cc979dea</code>). Wave AT adds PBR v11.1 grounded nocturnal skyline, Nyquist 3D AA, brushed titanium, and spinning drift tires (<code>162964037</code>), M3B Batch 11-12 chrome (<code>78/78</code>) and zero-JS website kit verified across six surfaces and CI Sharbh example (<code>029719a71</code>, <code>fee337123</code>, <code>47e5347cd</code>), Prangri P3 <code>pn-ffi</code> boundary caps and zero-unsafe gate (<code>PN-ASSURE-04</code>/<code>05</code>, <code>2f167120d</code>, <code>c575b25f4</code>), <code>M21</code> hostile-input fuzz-smoke for <code>pn-web</code> and Batch 11-12 href/disabled ARIA guards (<code>d43437e10</code>), <code>M1</code> minifier, immutable SHA-256 CSS, dynamic scan, and manifest v2 (<code>6a060e8bc</code>), <code>v0.1.0-alpha.N</code> public desktop preview (<code>def674a10</code>), <code>SHULNI_SHA</code> <code>7ea53ff9</code> (<code>55bc015c8</code>), and <code>pn-web</code>/<code>pn-widgets</code>/optical QR hardening (<code>29ec54751</code>, <code>75accd6c9</code>, <code>c5c0aa3e4</code>, <code>357f4bd05</code>). Wave AU adds <code>Prism Defend</code> Kata 27 (108-game, 108-kata quartet parity), <code>M22</code> hostile-input fuzz-smoke (<code>c2cb6b67a</code>), <code>no-FOCUSED</code> ARIA invariant on <code>DISABLED</code>/<code>INERT</code> nodes (<code>5169e5243</code>), <code>TextField</code> scrubbing and <code>PnKitHost::register_driver</code> bounds (<code>5caf398b6</code>), <code>PN-ASSURE-04</code> gate (<code>a4d0b7923</code>), <code>SHULNI_SHA</code> <code>612132ca</code> (<code>3f03076f3</code>), CSP/relay/href/WGSL hardening (<code>ea3ce0f2d</code>), manifest v2 workflows (<code>46267885a</code>), locked <code>nx.&lt;sha12&gt;.css</code> extraction and immutable hashed CSS headers (<code>47c807a</code>, <code>f54c7f8</code>), and unused <code>third_party</code>/SVG cleanup (<code>990738dfd</code>, <code>3ca53a64c</code>). Wave AV adds <code>M3</code> removal of <code>prefs.js</code> enforcing <code>0 B</code> JS and Tier-1 <code>script-src 'none'</code> (<code>f43281aa4</code>), <code>PBR v13</code> TRON Legacy/Ares obsidian glass and anamorphic bloom (<code>91dc6caa7</code>), <code>hello_world</code>, <code>pn-gui</code>, <code>PnWindow</code>, and <code>FirstHourReceipt</code> (<code>c4fdc9b24</code>, <code>c037c1c97</code>, <code>3a36bb8e6</code>, <code>e3e1e0d27</code>), <code>M24</code> <code>desktop_host_contract</code> receipt and title sanitization coverage (<code>f767a7193</code>), Wave 3 <code>pn_diff</code> PPM parser parity and overflow-safe pixeldiff (<code>bf7dc800a</code>), <code>SHULNI_SHA</code> <code>7f5fa86e</code> sync (<code>cfafd2a32</code>), and <code>ADR-0016</code> desktop preview gate (<code>3a77d6e</code>). Wave AW adds Wave 22 <code>Prism Joust</code> and Kata 28 (112-game, 112-kata quartet parity, <code>6828e4a07</code>), <code>PBR v14</code> TRON Legacy ISO prism-silver optics (<code>de4562fa1</code>), <code>M4</code> hero fold, light solid bg, header consolidation, and selector normalization (<code>383666c46</code>), <code>pn-gui</code> packaging in desktop archives, Homebrew, and Scoop (<code>c7266e287</code>), <code>M25</code> hostile-input fuzz-smoke for <code>os_leaf</code>/<code>rollback</code> <code>PN-ASSURE-03</code> sanitization (<code>1953365e4</code>, <code>942f15e6e</code>, <code>72fcdab51</code>, <code>783abb39a</code>, <code>10b04e51d</code>), six-surface Band 2 seal verification for <code>M2</code>, <code>M3A</code>, and <code>M3B Batches 1-3</code> (<code>bb71d249b</code>, <code>6c2e98ae0</code>), <code>SHULNI_SHA</code> <code>f0331d39</code> (<code>999939867</code>), and <code>libxkbcommon-x11-dev</code> CI and <code>pn_assure_04_bounds</code> (<code>48cc3d915</code>). Wave AX adds Wave 23 <code>Prism Climb</code> and Kata 29 (116-game, 116-kata quartet parity, <code>03b6eb020</code>), <code>PBR v15</code> nocturnal obsidian glass TRON Legacy look-dev (<code>49356a487</code>), <code>pn-kit</code> and <code>pn-desktop</code> on <code>/crates/</code> with usability spec (<code>9bd938d24</code>), closed source-build desktop preview gaps (<code>3230f2ecc</code>), Tantrh naming sync (<code>4b1ee2664</code>), Lane B bundle ID and QR drop clear (<code>4109272d3</code>), <code>pn-xtask</code> archive validation (<code>74c53f43c</code>), and Wave 3 <code>PN-ASSURE-03</code> <code>Cf</code> invisible-format parity (<code>228187334</code>). Wave AY adds Wave 24 <code>Prism Blitz</code> and Kata 30 (120-game, 120-kata quartet parity, <code>0ad2b849e</code>), <code>PBR v17</code> Wave 3 TRON cinema optics (<code>25a2d599c</code>), <code>PROT_READ</code> SHM seqlock reader (<code>405e51e3b</code>), WebView rect-intersection occlusion (<code>db744561e</code>), <code>M28</code> hostile-input fuzz-smoke with <code>PN-ASSURE-03/04</code> inert-ARIA/snapshot/clipboard guards (<code>d09406cd9</code>, <code>e189927d1</code>, <code>e09a0e944</code>), Wave 3 <code>pn_web</code> Windows reserved slugs and atomic PPM writes (<code>d2e2d5921</code>, <code>ff1df9f87</code>), Tantrh arcade headings and canonical <code>500</code> CSS font weights (<code>6399162b0</code>, <code>c15db8512</code>), <code>20</code> ABI headers in release bundles (<code>7f4c2949c</code>), <code>pn-xtask</code> <code>version</code> and standalone <code>hook pre-push</code> (<code>5d0c6140e</code>, <code>e400d3009</code>), and <code>Rust 1.101.0</code> pin (<code>b9ab54e42</code>). Wave AZ adds Wave 25 <code>Prism Slice</code> Kata 31 and <code>PBR v18</code> parity (<code>1039fb70b</code>, 124-game, 124-kata quartet parity), <code>prangri</code> flow manifest and <code>srx-flow</code> delegator (<code>634c863cb</code>), <code>pn-shell</code> <code>ProximityViewModel</code> disclosure sanitization (<code>8c59487f5</code>), and <code>pn-web</code> numeric-IPv4/IPv6-transition SSRF and extended Windows reserved stems (<code>4f614c4f5</code>), <code>safe_href</code> hostname validation (<code>4827b784e</code>), and <code>MAX_ARIA_PATCH_OPS</code> focus guard (<code>ce856544d</code>).</p>\
<span class=\"status-pill status-pill--ok\">Static Proof Card &middot; Zero WASM or boot.js Delta</span></div>\n\
</div>\n\
</section>\n\
{}\
<div class=\"card\"><div class=\"eyebrow\">TANTRH 3D RUNNER QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/metro/\" rel=\"noopener noreferrer\">Metro Rail (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/forge/\" rel=\"noopener noreferrer\">Forge Runner (Shulni)</a> &middot; <a href=\"{skyrail_href}\">Skyrail (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/ridge/\" rel=\"noopener noreferrer\">Summit Ridge (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D MATCH-3 QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/vault/\" rel=\"noopener noreferrer\">Obsidian Vault (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/crucible/\" rel=\"noopener noreferrer\">Crucible Match (Shulni)</a> &middot; <a href=\"{prism_href}\">Prism Match (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/vault/\" rel=\"noopener noreferrer\">Summit Vault (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D BRICK-BREAKER QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/breaker/\" rel=\"noopener noreferrer\">Vault Breaker (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/anvil/\" rel=\"noopener noreferrer\">Anvil Breaker (Shulni)</a> &middot; <a href=\"{shatter_href}\">Prism Shatter (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/breaker/\" rel=\"noopener noreferrer\">Summit Breaker (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D TOWER DEFENSE QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/bastion/\" rel=\"noopener noreferrer\">Cyber Bastion (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/citadel/\" rel=\"noopener noreferrer\">Alloy Citadel (Shulni)</a> &middot; <a href=\"{beacon_href}\">Prism Beacon (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/summit/\" rel=\"noopener noreferrer\">Summit Bastion (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D TACTICAL PINBALL QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/pinball/\" rel=\"noopener noreferrer\">Cyber Pinball (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/piston/\" rel=\"noopener noreferrer\">Forge Piston (Shulni)</a> &middot; <a href=\"{ricochet_href}\">Prism Ricochet (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/latch/\" rel=\"noopener noreferrer\">Summit Latch (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D DRIFT RACER QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/drift/\" rel=\"noopener noreferrer\">Cyber Drift (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/turbo/\" rel=\"noopener noreferrer\">Forge Turbo (Shulni)</a> &middot; <a href=\"{apex_href}\">Prism Apex (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/vector/\" rel=\"noopener noreferrer\">Summit Vector (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D SPACE RAIL-SHOOTER QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/vanguard/\" rel=\"noopener noreferrer\">Cyber Vanguard (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/starforge/\" rel=\"noopener noreferrer\">Forge Nova (Shulni)</a> &middot; <a href=\"{pulsar_href}\">Prism Pulsar (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/sentinel/\" rel=\"noopener noreferrer\">Summit Sentinel (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D MINI-GOLF QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/green/\" rel=\"noopener noreferrer\">Cyber Green (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagputt/\" rel=\"noopener noreferrer\">Forge Putt (Shulni)</a> &middot; <a href=\"{prismputt_href}\">Prism Putt (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/green/\" rel=\"noopener noreferrer\">Summit Green (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D BILLIARDS QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/billiards/\" rel=\"noopener noreferrer\">Cyber Cue (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagcue/\" rel=\"noopener noreferrer\">Forge Cue (Shulni)</a> &middot; <a href=\"{prismcue_href}\">Prism Cue (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/cue/\" rel=\"noopener noreferrer\">Summit Cue (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D BOWLING QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/bowling/\" rel=\"noopener noreferrer\">Cyber Bowl (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagbowl/\" rel=\"noopener noreferrer\">Forge Bowl (Shulni)</a> &middot; <a href=\"{prismbowl_href}\">Prism Bowl (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/bowl/\" rel=\"noopener noreferrer\">Summit Bowl (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D AIR HOCKEY QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/hockey/\" rel=\"noopener noreferrer\">Cyber Rink (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slaghockey/\" rel=\"noopener noreferrer\">Forge Rink (Shulni)</a> &middot; <a href=\"{prismrink_href}\">Prism Rink (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/rink/\" rel=\"noopener noreferrer\">Summit Rink (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D BLOCK-STACKER QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/stack/\" rel=\"noopener noreferrer\">Cyber Stack (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagstack/\" rel=\"noopener noreferrer\">Forge Stack (Shulni)</a> &middot; <a href=\"{prismstack_href}\">Prism Stack (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/stack/\" rel=\"noopener noreferrer\">Summit Stack (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D NEON MAZE QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/maze/\" rel=\"noopener noreferrer\">Cyber Maze (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagmaze/\" rel=\"noopener noreferrer\">Forge Maze (Shulni)</a> &middot; <a href=\"{prismmaze_href}\">Prism Maze (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/maze/\" rel=\"noopener noreferrer\">Summit Maze (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D LIGHT-CYCLES QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/cycle/\" rel=\"noopener noreferrer\">Cyber Cycle (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagcycle/\" rel=\"noopener noreferrer\">Forge Cycle (Shulni)</a> &middot; <a href=\"{prismcycle_href}\">Prism Cycle (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/cycle/\" rel=\"noopener noreferrer\">Summit Cycle (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D MARBLE SKY-RUN QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/roll/\" rel=\"noopener noreferrer\">Cyber Roll (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagroll/\" rel=\"noopener noreferrer\">Forge Roll (Shulni)</a> &middot; <a href=\"{prismroll_href}\">Prism Roll (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/roll/\" rel=\"noopener noreferrer\">Summit Roll (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D NEON LANE-HOPPER QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/cross/\" rel=\"noopener noreferrer\">Cyber Cross (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagcross/\" rel=\"noopener noreferrer\">Forge Cross (Shulni)</a> &middot; <a href=\"{prismcross_href}\">Prism Cross (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/cross/\" rel=\"noopener noreferrer\">Summit Cross (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D NEON TANK ARENA QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/tank/\" rel=\"noopener noreferrer\">Cyber Tank (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagtank/\" rel=\"noopener noreferrer\">Forge Tank (Shulni)</a> &middot; <a href=\"{prismtank_href}\">Prism Tank (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/tank/\" rel=\"noopener noreferrer\">Summit Tank (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D NEON ISO-PYRAMID QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/hop/\" rel=\"noopener noreferrer\">Cyber Hop (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slaghop/\" rel=\"noopener noreferrer\">Forge Hop (Shulni)</a> &middot; <a href=\"{prismhop_href}\">Prism Hop (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/hop/\" rel=\"noopener noreferrer\">Summit Hop (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D FORMATION INVADERS QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/invade/\" rel=\"noopener noreferrer\">Cyber Invade (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slaginvade/\" rel=\"noopener noreferrer\">Forge Invade (Shulni)</a> &middot; <a href=\"{prisminvade_href}\">Prism Invade (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/invade/\" rel=\"noopener noreferrer\">Summit Invade (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D GRID BOMBER QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/bomber/\" rel=\"noopener noreferrer\">Cyber Bomber (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagbomber/\" rel=\"noopener noreferrer\">Forge Bomber (Shulni)</a> &middot; <a href=\"{prismbomber_href}\">Prism Bomber (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/bomber/\" rel=\"noopener noreferrer\">Summit Bomber (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D METEOR FIELD QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/meteor/\" rel=\"noopener noreferrer\">Cyber Meteor (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagmeteor/\" rel=\"noopener noreferrer\">Forge Meteor (Shulni)</a> &middot; <a href=\"{prismmeteor_href}\">Prism Meteor (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/meteor/\" rel=\"noopener noreferrer\">Summit Meteor (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D SKY SHIELD QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/missile/\" rel=\"noopener noreferrer\">Cyber Missile (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagmissile/\" rel=\"noopener noreferrer\">Forge Missile (Shulni)</a> &middot; <a href=\"{prismmissile_href}\">Prism Missile (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/missile/\" rel=\"noopener noreferrer\">Summit Missile (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D LUNAR LANDER QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/lander/\" rel=\"noopener noreferrer\">Cyber Lander (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slaglander/\" rel=\"noopener noreferrer\">Forge Lander (Shulni)</a> &middot; <a href=\"{prismlander_href}\">Prism Lander (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/lander/\" rel=\"noopener noreferrer\">Summit Lander (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D FUNGAL VIPER QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/viper/\" rel=\"noopener noreferrer\">Cyber Viper (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagviper/\" rel=\"noopener noreferrer\">Forge Viper (Shulni)</a> &middot; <a href=\"{prismviper_href}\">Prism Viper (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/viper/\" rel=\"noopener noreferrer\">Summit Viper (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D WEB VORTEX QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/vortex/\" rel=\"noopener noreferrer\">Cyber Vortex (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagvortex/\" rel=\"noopener noreferrer\">Forge Vortex (Shulni)</a> &middot; <a href=\"{prismvortex_href}\">Prism Vortex (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/vortex/\" rel=\"noopener noreferrer\">Summit Vortex (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D SUBTERRANEAN DIG QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/dig/\" rel=\"noopener noreferrer\">Cyber Dig (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagdig/\" rel=\"noopener noreferrer\">Forge Dig (Shulni)</a> &middot; <a href=\"{prismdig_href}\">Prism Dig (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/dig/\" rel=\"noopener noreferrer\">Summit Dig (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D HORIZON DEFENDER QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/defend/\" rel=\"noopener noreferrer\">Cyber Defend (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagdefend/\" rel=\"noopener noreferrer\">Forge Defend (Shulni)</a> &middot; <a href=\"{prismdefend_href}\">Prism Defend (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/defend/\" rel=\"noopener noreferrer\">Summit Defend (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D SKY JOUST QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/joust/\" rel=\"noopener noreferrer\">Cyber Joust (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagjoust/\" rel=\"noopener noreferrer\">Forge Joust (Shulni)</a> &middot; <a href=\"{prismjoust_href}\">Prism Joust (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/joust/\" rel=\"noopener noreferrer\">Summit Joust (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D GIRDER CLIMB QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/climb/\" rel=\"noopener noreferrer\">Cyber Climb (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagclimb/\" rel=\"noopener noreferrer\">Forge Climb (Shulni)</a> &middot; <a href=\"{prismclimb_href}\">Prism Climb (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/climb/\" rel=\"noopener noreferrer\">Summit Climb (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D ARENA BLITZ QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/blitz/\" rel=\"noopener noreferrer\">Cyber Blitz (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagblitz/\" rel=\"noopener noreferrer\">Forge Blitz (Shulni)</a> &middot; <a href=\"{prismblitz_href}\">Prism Blitz (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/blitz/\" rel=\"noopener noreferrer\">Summit Blitz (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D TERRITORY SLICE QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/slice/\" rel=\"noopener noreferrer\">Cyber Slice (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagslice/\" rel=\"noopener noreferrer\">Forge Slice (Shulni)</a> &middot; <a href=\"{prismslice_href}\">Prism Slice (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/slice/\" rel=\"noopener noreferrer\">Summit Slice (Mandrh)</a></p>\
<div class=\"eyebrow\">TANTRH 3D ORB BURST QUARTET</div>\
<p class=\"muted\"><a href=\"https://sharbh.dev/learn/play/burst/\" rel=\"noopener noreferrer\">Cyber Burst (Sharbh)</a> &middot; <a href=\"https://shulni.dev/learn/slagburst/\" rel=\"noopener noreferrer\">Forge Burst (Shulni)</a> &middot; <a href=\"{prismburst_href}\">Prism Burst (Prangri)</a> &middot; <a href=\"https://mandrh.dev/play/burst/\" rel=\"noopener noreferrer\">Summit Burst (Mandrh)</a></p></div>\n\
<!--/email_off-->\n",
        html_escape(&resolver.href("/")),
        trinity_arcades_section(),
    )
}

fn render_flagship_body(slug: &str, enabled: bool, resolver: &UrlResolver) -> String {
    let (title, lead, genre_tag, start_lbl, controls_note, ma_l, mb_l, alts) = match slug {
        "prism" => (
            "OPTICAL PRISM",
            "Refractive 9x9 crystal Match-3 with chromatic mirror splitters and special combo chains.",
            "Match-3 (9x9)",
            "Ignite Prism",
            "Drag or tap two adjacent prisms. Clear seals and reach the optical score target.",
            "Moves",
            "Seals",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismstack", "PRISM STACK"),
                ("prismmaze", "PRISM MAZE"),
            ],
        ),
        "shatter" => (
            "PRISM SHATTER",
            "3D physics Brick-Breaker with refractive crystal splits, twin laser bolts, and beveled acrylic bricks.",
            "Brick-Breaker (3D)",
            "Ignite Shatter",
            "Arrows/A/D or move pointer to steer paddle. Space launches ball or fires lasers.",
            "Lives",
            "Bricks",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismstack", "PRISM STACK"),
                ("prismmaze", "PRISM MAZE"),
            ],
        ),
        "beacon" => (
            "PRISM BEACON",
            "3D Tactical Tower Defense with chained Prism Spire beams, Relay beacons, and 8 enemy waves.",
            "Tower Defense (3D)",
            "Deploy Beacon",
            "Click pad or Arrows/WASD + Space to build/upgrade. B or 1-4 selects tower.",
            "Wave",
            "Credits",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismstack", "PRISM STACK"),
                ("prismmaze", "PRISM MAZE"),
            ],
        ),
        "ricochet" => (
            "PRISM RICOCHET",
            "3D Tactical Pinball with Chromatic Split twin optical balls, drop targets, and neon slingshots.",
            "Pinball (3D)",
            "Launch Ricochet",
            "Space/Down launches plunger. Left/Right (A/D or Z//) flip; B nudges.",
            "Balls",
            "Mult",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismstack", "PRISM STACK"),
                ("prismmaze", "PRISM MAZE"),
            ],
        ),
        "apex" => (
            "PRISM APEX",
            "3D isometric drift racer with Chromatic GhostSplit pace craft and apex nitro gates.",
            "Drift Racer (3D)",
            "Start Apex",
            "Up/W accelerates, Left/Right steer, Space drifts, B fires Nitro.",
            "Lap",
            "Nitro",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismstack", "PRISM STACK"),
                ("prismmaze", "PRISM MAZE"),
            ],
        ),
        "pulsar" => (
            "PRISM PULSAR",
            "3D space rail-shooter with RefractSpread triple lasers, crystal asteroids, and Dreadnought cores.",
            "Rail-Shooter (3D)",
            "Launch Pulsar",
            "Arrows/WASD fly, Space fires chromatic lasers, B triggers Nova Roll.",
            "Hull",
            "Energy",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismstack", "PRISM STACK"),
                ("prismmaze", "PRISM MAZE"),
            ],
        ),
        "prismputt" => (
            "PRISM PUTT",
            "3D isometric mini-golf with PortalPair warp pads, moving sweeper gates, and 3 multi-stage holes.",
            "Mini-Golf (3D)",
            "Tee Off",
            "Arrows/A/D aim, Up/Down power, Space putts (or aim/click canvas).",
            "Hole",
            "Strokes",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismstack", "PRISM STACK"),
                ("prismmaze", "PRISM MAZE"),
            ],
        ),
        "prismcue" => (
            "PRISM CUE",
            "3D isometric billiards with RefractBank pocket magnetism, bank-shot bonus, and 3 multi-stage racks.",
            "Billiards (3D)",
            "Break Rack",
            "Arrows/A/D aim, Up/Down power, Space shoots (or aim/click canvas). B toggles Fine Aim.",
            "Left",
            "Shots",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismstack", "PRISM STACK"),
                ("prismmaze", "PRISM MAZE"),
            ],
        ),
        "prismbowl" => (
            "PRISM BOWL",
            "3D ten-pin bowling with Refract Split pin magnet physics and domino pin scatter.",
            "Bowling (3D)",
            "Roll Frame",
            "Arrows/A/D aim and spin, Up/Down power, Space bowls (or aim/click canvas). B toggles Refract Split.",
            "Frame",
            "Pins",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismrink", "PRISM RINK"),
                ("prismstack", "PRISM STACK"),
                ("prismmaze", "PRISM MAZE"),
            ],
        ),
        "prismrink" => (
            "PRISM RINK",
            "3D air hockey with Refract Split corner bumpers and first-to-7 arena matches.",
            "Air Hockey (3D)",
            "Drop Puck",
            "Mouse or WASD/Arrows steer mallet, Space/click arms Prism Surge, B toggles guide. First to 7.",
            "YOU",
            "CPU",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismstack", "PRISM STACK"),
                ("prismmaze", "PRISM MAZE"),
            ],
        ),
        "prismstack" => (
            "PRISM STACK",
            "3D tetromino stacker with Chromatic Cascade bonuses and refractive crest.",
            "Stacker (3D)",
            "Start Stack",
            "A/D shift, W/Up rotate, S/Down soft drop, Space hard drop, B Chromatic Surge. 40 lines.",
            "Lines",
            "Level",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismmaze", "PRISM MAZE"),
            ],
        ),
        "prismmaze" => (
            "PRISM MAZE",
            "3D neon corridor maze with wraparound tunnels, Power Cores, 4 AI Sentinels, and Prism Warp.",
            "Neon Maze (3D)",
            "Start Maze",
            "WASD/Arrows move, collect Power Cores to stun Sentinels, B Prism Warp. Clear the maze.",
            "Pellets",
            "Lives",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismstack", "PRISM STACK"),
            ],
        ),
        "prismcycle" => (
            "PRISM CYCLE",
            "3D neon light-cycles arena with solid light-ribbons, 3 AI rivals, turbo boost, and Prism Phase.",
            "Light-Cycles (3D)",
            "Start Cycle",
            "A/D or Left/Right steer 90 deg, W/Up turbo, Space/B Prism Phase passes ribbons.",
            "Rivals",
            "Lives",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismmaze", "PRISM MAZE"),
            ],
        ),
        "prismroll" => (
            "PRISM ROLL",
            "3D neon marble sky-run with moving bridges, bumpers, boost pads, data-gems, and Prism Hop.",
            "Marble Sky-Run (3D)",
            "Start Roll",
            "WASD/Arrows tilt marble, Space/B triggers Prism Hop over gaps. Reach the goal vortex.",
            "Gems",
            "Lives",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismcycle", "PRISM CYCLE"),
            ],
        ),
        "prismcross" => (
            "PRISM CROSS",
            "3D neon lane-hopper with hover-traffic, plasma river rafts, laser rail, and Prism Blink.",
            "Neon Lane-Hopper (3D)",
            "Start Cross",
            "WASD/Arrows hop lanes, Space/B triggers Prism Blink forward 2 lanes. Reach sanctuary.",
            "Row",
            "Lives",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismroll", "PRISM ROLL"),
            ],
        ),
        "prismtank" => (
            "PRISM TANK",
            "3D neon tank arena with ricochet shells, cover monoliths, patrol tanks, and Prism Ricochet.",
            "Neon Tank Arena (3D)",
            "Start Tank",
            "Arrows/WASD drive and steer, Space/click fires shell, B activates Prism Ricochet.",
            "Foes",
            "Lives",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismcross", "PRISM CROSS"),
            ],
        ),
        "prismhop" => (
            "PRISM HOP",
            "3D neon iso-pyramid with stepped cubes, Warp Discs, chasing orbs, and Prism Apex.",
            "Neon Iso-Pyramid (3D)",
            "Start Hop",
            "WASD/Arrows hop diagonals across the pyramid, Space/B triggers Prism Apex warp.",
            "Lit",
            "Lives",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismtank", "PRISM TANK"),
            ],
        ),
        "prisminvade" => (
            "PRISM INVADE",
            "3D neon formation defender with 40 sculpted invaders, diving raiders, bunkers, and Prism Split.",
            "Neon Formation Invaders (3D)",
            "Start Invade",
            "Arrows/AD strafe, Space/click fires plasma, B triggers Prism Split fan.",
            "Wave",
            "Left",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismhop", "PRISM HOP"),
            ],
        ),
        "prismbomber" => (
            "PRISM BOMBER",
            "3D neon grid bomber with destructible crates, chain blasts, hover-drones, and Prism Cross.",
            "Neon Grid Bomber (3D)",
            "Start Bomber",
            "WASD/Arrows move, Space/click drops bomb, B activates Prism Cross.",
            "Sector",
            "Drones",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prisminvade", "PRISM INVADE"),
            ],
        ),
        "prismmeteor" => (
            "PRISM METEOR",
            "3D toroidal meteor field with 3-tier splitting polyhedra, saucers, and Prism Spread.",
            "Neon Vector Meteor Field (3D)",
            "Start Meteor",
            "A/D rotate, W/Up thrust, Space/click fires plasma, B activates Prism Spread.",
            "Field",
            "Rocks",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismbomber", "PRISM BOMBER"),
            ],
        ),
        "prismmissile" => (
            "PRISM MISSILE",
            "3D ballistic missile defense with 6 geodesic cities, MIRV splitters, and Prism Lens.",
            "Neon Sky Shield (3D)",
            "Launch Shield",
            "Mouse or WASD/Arrows aim reticle, Space/click launches interceptor, B activates Prism Lens.",
            "Wave",
            "Cities",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismmeteor", "PRISM METEOR"),
            ],
        ),
        "prismlander" => (
            "PRISM LANDER",
            "3D lunar descent with crosswind, finite fuel, 3 landing pads, and Prism Glide.",
            "Neon Lunar Lander (3D)",
            "Begin Descent",
            "A/D tilt, Space/W thrusts, S levels, B activates Prism Glide.",
            "Sector",
            "Fuel",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismmissile", "PRISM MISSILE"),
            ],
        ),
        "prismviper" => (
            "PRISM VIPER",
            "3D centipede shooter with splitting viper chains, fungal crystal columns, spider bonus, and Prism Twin.",
            "Neon Fungal Viper (3D)",
            "Start Hunt",
            "Mouse or WASD/Arrows move turret, Space/click fires, B activates Prism Twin.",
            "Sector",
            "Segs",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismlander", "PRISM LANDER"),
            ],
        ),
        "prismvortex" => (
            "PRISM VORTEX",
            "3D geometric tube shooter with 12-lane web tunnels, Flippers, Tankers, Pulsars, and Prism Echo.",
            "Neon Web Vortex (3D)",
            "Enter Vortex",
            "A/D or mouse orbits rim, Space/click fires, B triggers Prism Echo.",
            "Sector",
            "Left",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismviper", "PRISM VIPER"),
            ],
        ),
        "prismdig" => (
            "PRISM DIG",
            "3D subterranean tunneler with mineral strata, inflation harpoon, falling boulders, and Prism Pulse.",
            "Neon Subterranean Dig (3D)",
            "Start Dig",
            "WASD/Arrows tunnel, Space/click pumps harpoon, B triggers Prism Pulse.",
            "Sector",
            "Foes",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismvortex", "PRISM VORTEX"),
            ],
        ),
        "prismdefend" => (
            "PRISM DEFEND",
            "3D wrap-around horizon planet defender with colonist rescue, Landers, Mutants, minimap radar, and Prism Warp.",
            "Neon Horizon Defender (3D)",
            "Start Defend",
            "A/D thrust, W/S altitude, Space/click fires plasma, B activates Prism Warp.",
            "Hulls",
            "Colonists",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismdig", "PRISM DIG"),
            ],
        ),
        "prismjoust" => (
            "PRISM JOUST",
            "3D wrap-around aerial lance dueler with suspended neon platforms, hatching eggs, rival knights, and Prism Dive.",
            "Neon Sky Joust (3D)",
            "Start Joust",
            "A/D steer, Space/W flaps wings, S dives, B activates Prism Dive.",
            "Lives",
            "Foes",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismdefend", "PRISM DEFEND"),
            ],
        ),
        "prismclimb" => (
            "PRISM CLIMB",
            "3D industrial neon girder climber with sloped decks, plasma ladders, rolling energy barrels, Neon Hammer, and Prism Lift.",
            "Neon Girder Climb (3D)",
            "Start Climb",
            "A/D run girders, W/S climb ladders, Space jumps barrels, B activates Prism Lift.",
            "Lives",
            "Barrels",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismjoust", "PRISM JOUST"),
            ],
        ),
        "prismblitz" => (
            "PRISM BLITZ",
            "3D neon arena survivor with Grunt drones, knockback Hulks, Electrode pylons, ally rescue chains, and Prism Orbit.",
            "Neon Arena Blitz (3D)",
            "Enter Arena",
            "WASD/Arrows move and aim, Space/click fires plasma, B activates Prism Orbit.",
            "Lives",
            "Grunts",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismclimb", "PRISM CLIMB"),
            ],
        ),
        "prismslice" => (
            "PRISM SLICE",
            "3D neon territory slicer with perimeter Sparx drones, roaming Qix core, flood-fill claims, and Prism Cut.",
            "Neon Territory Slice (3D)",
            "Carve Grid",
            "WASD/Arrows move, Space+direction carves territory, Shift/B activates Prism Cut.",
            "Lives",
            "Claimed",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismblitz", "PRISM BLITZ"),
            ],
        ),
        "prismburst" => (
            "PRISM BURST",
            "3D neon odd-r hex orb cannon with bank-shot aim guide, BFS cluster clear, ceiling anchor drops, and Prism Laser.",
            "Neon Orb Burst (3D)",
            "Fire Cannon",
            "A/D or Arrows aim cannon, Space fires orb, B fires Prism Laser column clear.",
            "Lives",
            "Orbs",
            [
                ("skyrail", "GLASS SKYRAIL"),
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismslice", "PRISM SLICE"),
            ],
        ),
        _ => (
            "GLASS SKYRAIL",
            "3-lane WebGL2 PBR endless runner with shattering glass decks, 12-bone rig, and hoverboard.",
            "Endless Runner",
            "Ignite Skyrail",
            "Arrows/WASD or swipe lanes. Space jumps, Down rolls, B activates Hoverboard.",
            "Dist",
            "Orbs",
            [
                ("prism", "OPTICAL PRISM"),
                ("shatter", "PRISM SHATTER"),
                ("beacon", "PRISM BEACON"),
                ("ricochet", "PRISM RICOCHET"),
                ("apex", "PRISM APEX"),
                ("pulsar", "PRISM PULSAR"),
                ("prismputt", "PRISM PUTT"),
                ("prismcue", "PRISM CUE"),
                ("prismbowl", "PRISM BOWL"),
                ("prismrink", "PRISM RINK"),
                ("prismstack", "PRISM STACK"),
                ("prismmaze", "PRISM MAZE"),
            ],
        ),
    };
    let mut alt_links = String::new();
    for (s, lbl) in alts {
        alt_links.push_str(&format!(
            " <a class=\"btn\" href=\"{}\">Switch to {lbl} {}</a>",
            html_escape(&resolver.href(&format!("/play/{s}/"))),
            icon("arrow-right"),
        ));
    }
    let pills = if enabled {
        "<span class=\"status-pill status-pill--accent\">WebGL2 PBR WASM</span> <span class=\"status-pill status-pill--info\">SHA-256 SRI</span>"
    } else {
        "<span class=\"status-pill status-pill--accent\">0 B JS Preview</span> <span class=\"status-pill status-pill--info\">Build with --flagship-dir</span>"
    };
    let (kata_id, kata_title) = match slug {
        "prism" => ("02-scrim-snap", "Snap High Scrim Alpha"),
        "shatter" => ("03-bidi-strip", "Strip BiDi and Control Characters"),
        "beacon" => ("04-band2-seal", "Seal Band-2 Safety Capsules"),
        "ricochet" => ("05-concentric-radii", "Compute Concentric Inner Radius"),
        "apex" => ("06-dormant-wake", "Guard Dormant0Hz Step-Up"),
        "pulsar" => ("07-overlay-priority", "Protect SafetyModal Overlay Stack"),
        "prismputt" => ("08-frame-budget", "Latch Degraded Fidelity Tier"),
        "prismcue" => ("09-contrast-apca", "Enforce Contrast Ratio Floor"),
        "prismbowl" => ("10-grid-bounds", "Validate Framebuffer Cell Bounds"),
        "prismrink" => ("11-hidpi-scale-clamp", "Clamp HiDPI Display Scale"),
        "prismstack" => (
            "12-clip-stack-balance",
            "Enforce Per-Band Clip Stack Balance",
        ),
        "prismmaze" => ("13-focus-trap-escape", "Restore Focus on Modal Escape"),
        "prismcycle" => ("14-dirty-tile-cap", "Cap Dirty Tile Counter"),
        "prismroll" => ("15-scroll-velocity-clamp", "Clamp Scroll Velocity Bounds"),
        "prismcross" => ("16-blink-row-clamp", "Clamp Phase Blink Row Target"),
        "prismtank" => ("17-prism-bounce-gain", "Compute Bounded Ricochet Bonus"),
        "prismhop" => ("18-warp-disc-quota", "Consume Pyramid Warp Disc Once"),
        "prisminvade" => (
            "19-tempo-cadence-curve",
            "Scale March Cadence With Survivors",
        ),
        "prismbomber" => (
            "20-fuse-tick-scheduler",
            "Schedule Saturating Bomb Fuse Ticks",
        ),
        "prismmeteor" => ("21-inertia-drag-clamp", "Damp and Clamp Velocity Magnitude"),
        "prismmissile" => (
            "22-mirv-split-altitude",
            "Guard MIRV Split Altitude and Cap",
        ),
        "prismlander" => (
            "23-pad-score-multiplier",
            "Compute Checked Pad Score Multiplier",
        ),
        "prismviper" => ("24-zone-bounds-clamp", "Clamp Turret Zone Bounds"),
        "prismvortex" => ("25-zapper-charge-gate", "Gate Zapper On Charge And Targets"),
        "prismdig" => (
            "26-boulder-crush-bonus",
            "Compute Escalating Boulder Crush Bonus",
        ),
        "prismdefend" => ("27-lander-abduct-state", "Guard Lander Abduction State"),
        "prismjoust" => ("28-flap-velocity-clamp", "Clamp Flap And Gravity Velocity"),
        "prismclimb" => ("29-ladder-align-window", "Check Ladder Entry Alignment"),
        "prismblitz" => (
            "30-bolt-spread-angle",
            "Compute Symmetric Bolt Spread Angles",
        ),
        "prismslice" => ("31-trail-self-hit", "Detect Trail Self-Intersection"),
        "prismburst" => ("32-cluster-match-count", "Count Same-Color Cluster Match"),
        _ => ("01-clamp-bounds", "Clamp Scroll Offset"),
    };
    let uth_links = format!(
        "<p class=\"muted\">Under the Hood: <a href=\"{}\">Five-Minute Quickstart</a> &middot; <a href=\"{}#kata-{kata_id}\">Kata: {kata_title}</a> (<code>cargo xtask learn start {kata_id}</code>) &middot; <a href=\"{}\">Reference</a>.</p>\n",
        html_escape(&resolver.href("/learn/quickstart/")),
        html_escape(&resolver.href("/learn/katas/")),
        html_escape(&resolver.href("/reference/")),
    );
    let body = if enabled {
        format!(
            "<div id=\"fs-root\" class=\"fs-root\">\n\
<section class=\"fs-stage\" aria-label=\"{title} Flagship Stage\">\n\
<div class=\"fs-canvas-wrap\"><canvas id=\"fs-canvas\" class=\"fs-canvas\" width=\"960\" height=\"540\"></canvas>\n\
<div class=\"fs-result fs-result--win\" role=\"status\">STAGE CLEARED &mdash; Next Stage or Copy Share Card</div>\n\
<div class=\"fs-result fs-result--over\" role=\"status\">RUN ENDED &mdash; Press R or Restart</div></div>\n\
<div class=\"fs-hud\" aria-live=\"polite\"><div class=\"fs-metrics\">\
<span>Score <strong id=\"fs-score\">0</strong></span>\
<span><span id=\"fs-ma-l\">{ma_l}</span> <strong id=\"fs-ma\">0</strong></span>\
<span><span id=\"fs-mb-l\">{mb_l}</span> <strong id=\"fs-mb\">0</strong></span>\
</div><span class=\"status-pill status-pill--warn\">Daily Seed (UTC)</span></div>\n\
<p id=\"fs-status\" class=\"fs-status\" aria-live=\"polite\">{controls_note}</p>\n\
<div class=\"fs-controls\">\
<button type=\"button\" id=\"fs-start\" class=\"btn btn-primary\">{start_lbl}</button>\
<button type=\"button\" id=\"fs-mute\" class=\"btn\" aria-pressed=\"false\">Mute (M)</button>\
<button type=\"button\" id=\"fs-cvd\" class=\"btn\" aria-pressed=\"false\">CVD-Safe</button>\
<button type=\"button\" id=\"fs-restart\" class=\"btn\">Restart (R)</button>\
<button type=\"button\" id=\"fs-next\" class=\"btn\">Next Stage</button>\
<button type=\"button\" id=\"fs-share\" class=\"btn\">Copy Share Card</button>\
</div></section>\n\
<details class=\"fs-drawer\"><summary>Under the Hood &mdash; Live WebGL2 PBR Telemetry</summary>\n\
<dl class=\"fs-telemetry\">\
<div><dt>Instanced Draws</dt><dd id=\"fs-tel-draws\">&mdash;</dd></div>\
<div><dt>Startup Bake</dt><dd id=\"fs-tel-bake\">&mdash;</dd></div>\
<div><dt>Frame p90</dt><dd id=\"fs-tel-p90\">&mdash;</dd></div>\
<div><dt>Active DPR</dt><dd id=\"fs-tel-dpr\">&mdash;</dd></div>\
<div><dt>Shadow Map</dt><dd id=\"fs-tel-sh\">&mdash;</dd></div>\
<div><dt>HDR Format</dt><dd id=\"fs-tel-fmt\">&mdash;</dd></div>\
</dl>\n\
<p class=\"muted\">Pure-Rust zero-dependency <code>pn-flagship</code> engine (<code>Apache-2.0</code>). Source: <a href=\"https://github.com/Tantrh/prangri\" rel=\"noopener noreferrer\">Tantrh/prangri</a>.</p>\n\
{uth_links}\
</details></div>\n"
        )
    } else {
        format!(
            "<section class=\"card\"><p>{controls_note}</p><p class=\"muted\">Static zero-JS preview mode. Pass <code>--flagship-dir target/flagship</code> to <code>pn-site build</code> to enable the airlocked WebGL2 PBR runtime.</p>{uth_links}</section>\n"
        )
    };
    let tier_label = match slug {
        "beacon" => "TANTRH TD TRIAD",
        "ricochet" => "TANTRH PINBALL TRIAD",
        _ => "3D LAB",
    };
    format!(
        "<!--email_off-->\n<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Play</a> / {title}</p>\n\
<div class=\"eyebrow\">{} {tier_label} &middot; {genre_tag}</div>\n\
<h1>{title}</h1>\n\
<p class=\"lead\">{lead}</p>\n\
<div class=\"game-meta\">{pills}</div>\n\
{body}\
<p class=\"btn-row\"><a class=\"btn\" href=\"{}\">Play Hub</a>{alt_links}</p>\n{}\
<!--/email_off-->\n",
        html_escape(&resolver.href("/")),
        html_escape(&resolver.href("/play/")),
        icon("zap"),
        html_escape(&resolver.href("/play/")),
        trinity_arcades_section(),
    )
}

fn render_studio_page(
    proofs: &ProofBundle,
    island_enabled: bool,
    resolver: &UrlResolver,
) -> String {
    let fallback_img = match find_proof(proofs, "c8-dark") {
        Some(p) => format!(
            "<img class=\"proof-img\" src=\"{}\" alt=\"{}\" width=\"{}\" height=\"{}\">",
            html_escape(&resolver.asset(&p.rel_asset)),
            html_escape(p.alt),
            p.width,
            p.height,
        ),
        None => String::new(),
    };
    let mut theme_opts = String::new();
    for (idx, theme) in pn_sbc::ALL_THEMES.iter().enumerate() {
        let sel = if *theme == pn_sbc::SbcThemeId::PrangriDark {
            " selected"
        } else {
            ""
        };
        theme_opts.push_str(&format!(
            "<option value=\"{idx}\"{sel}>{}</option>",
            html_escape(theme.slug())
        ));
    }
    let canvas_html = if island_enabled {
        "<canvas id=\"studio-canvas\" class=\"nx-island-canvas\" width=\"640\" height=\"360\" aria-hidden=\"true\"></canvas>"
    } else {
        ""
    };
    let initial_status = if island_enabled {
        "Initializing SRI-pinned pn-island WASM studio (0 Hz idle)..."
    } else {
        "Static build (0 B JS / 0 B WASM). Rebuild with --island-dir to activate live Canvas2D rendering."
    };
    format!(
        "<!--email_off-->\n<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Play</a> / Live Studio</p>\n\
<div class=\"eyebrow\">WAVE 2A &middot; EVENT-DRIVEN RUST-WASM ISLAND &middot; 0 HZ IDLE</div>\n\
<h1>Prangri Live SBC Studio</h1>\n\
<p class=\"lead\">Runs the real pure-Rust <code>pn-sbc</code> framebuffer engine inside a sandboxed WebAssembly island with zero <code>requestAnimationFrame</code> loops. Switch themes, CVD bank, pixel format, risk tier, or live pixeldiff heatmap.</p>\n\
<div class=\"nx-island-stage\">\n\
<div id=\"studio-stage\" class=\"studio-canvas-wrap\">{canvas_html}\
<div class=\"studio-fallback\">{fallback_img}<p class=\"muted\">Build-time static proof frame from <code>pn-sbc</code> (PrangriDark C8 PLTE). Zero <code>&lt;noscript&gt;</code> tags used.</p></div>\
</div>\n\
<div class=\"nx-island-controls\">\n\
<label class=\"studio-field\" for=\"st-surf\">Surface<select id=\"st-surf\" class=\"studio-select\"><option value=\"0\" selected>SBC (640x360 Pixel)</option><option value=\"1\">Desktop (1280x720 DPR)</option><option value=\"2\">Web (1280x720 DPR)</option></select></label>\n\
<label class=\"studio-field\" for=\"st-theme\">Theme (24 Tantrh Palettes)<select id=\"st-theme\" class=\"studio-select\">{theme_opts}</select></label>\n\
<label class=\"studio-check\" for=\"st-cvd\"><input type=\"checkbox\" id=\"st-cvd\"><span>CVD-Safe Bank (16..32)</span></label>\n\
<label class=\"studio-field\" for=\"st-fmt\">Pixel Format<select id=\"st-fmt\" class=\"studio-select\"><option value=\"0\" selected>C8 Indexed PLTE</option><option value=\"1\">RGB565 (5-6-5)</option></select></label>\n\
<label class=\"studio-field\" for=\"st-risk\">Safety Capsule Risk Tier<select id=\"st-risk\" class=\"studio-select\"><option value=\"0\">Low</option><option value=\"1\">Medium</option><option value=\"2\" selected>High</option><option value=\"3\">Blocked</option></select></label>\n\
<label class=\"studio-field\" for=\"st-view\">View Mode<select id=\"st-view\" class=\"studio-select\"><option value=\"0\" selected>Live Framebuffer</option><option value=\"1\">Normal vs. CVD Pixeldiff Heatmap</option><option value=\"2\">SafetyCapsuleCard BiDi/C0 Sanitization</option><option value=\"3\">OverlayDispatcher Band 2 Hit-Test (ADR-0010)</option><option value=\"4\">Adaptive Fidelity F0-F5 Policy (ADR-0011)</option></select></label>\n\
<div class=\"nx-studio-actions\" role=\"group\" aria-label=\"Overlay Band 2 Probes\"><button type=\"button\" class=\"btn nx-studio-btn\" data-probe-x=\"90\" data-probe-y=\"120\">WebView Scrim (90,120)</button><button type=\"button\" class=\"btn nx-studio-btn\" data-probe-x=\"320\" data-probe-y=\"164\">SafetyModal Card (320,164)</button><button type=\"button\" class=\"btn nx-studio-btn\" data-probe-x=\"520\" data-probe-y=\"110\">Tooltip Scrim (520,110)</button></div>\n\
<div class=\"nx-studio-actions\" role=\"group\" aria-label=\"Adaptive Fidelity Tiers\"><button type=\"button\" class=\"btn nx-studio-btn\" data-fidelity=\"0\">F0</button><button type=\"button\" class=\"btn nx-studio-btn\" data-fidelity=\"1\">F1</button><button type=\"button\" class=\"btn nx-studio-btn\" data-fidelity=\"2\">F2</button><button type=\"button\" class=\"btn nx-studio-btn\" data-fidelity=\"3\">F3</button><button type=\"button\" class=\"btn nx-studio-btn\" data-fidelity=\"4\">F4</button><button type=\"button\" class=\"btn nx-studio-btn\" data-fidelity=\"5\">F5</button></div>\n\
<div class=\"nx-studio-actions\"><button type=\"button\" class=\"btn nx-studio-btn\" id=\"studio-copy\">Copy Permalink</button><button type=\"button\" class=\"btn nx-studio-btn\" id=\"studio-reset\">Reset Defaults</button></div>\n\
<output id=\"studio-status\" class=\"nx-studio-banner\" data-state=\"ok\" aria-live=\"polite\">{initial_status}</output>\n\
<a class=\"btn\" href=\"{}\">Back to Arcade Hub</a>\n\
</div>\n</div>\n\
<section class=\"reveal-card\" aria-label=\"Native OS bridge proof card\">\n\
<div class=\"eyebrow\"><span class=\"status-pill status-pill--info\">Real pn-core Policy + Software Framebuffer &middot; Native GPU VRR &amp; OS Bridges Run Locally</span> &middot; 0 B JS Proof Card</div>\n\
<h2>3-OS OsLeafBridge, SRX_CORE_BACKEND, and 120 Hz Dual-Run Leaf</h2>\n\
<p class=\"muted\">Browser studio executes the pure-Rust <code>pn-sbc</code> framebuffer engine, <code>pn-core</code> overlay/fidelity policy, and hostile-paste BiDi/C0 sanitizer directly. Native OS windowing bridges and GPU VRR run locally outside the browser.</p>\n\
<div class=\"table-scroll\"><table><thead><tr><th>Boundary</th><th>Contract</th><th>Details</th></tr></thead><tbody>\
<tr><td><code>OsLeafBridge</code> (ADR-0008)</td><td>3-OS native leaf adapters</td><td>macOS, Linux, and Windows host surfaces</td></tr>\
<tr><td><code>SRX_CORE_BACKEND</code></td><td>Explicit backend selection</td><td>Fail-closed switching without silent fallback</td></tr>\
<tr><td><code>pn-ffi</code> Dual-Run Leaf</td><td>120 Hz frame handoff</td><td>Bounded C-ABI surface between Sharbh and Prangri</td></tr>\
<tr><td><code>OverlayDispatcher</code> Band 2 (ADR-0010)</td><td>Sealed <code>SafetyModal</code> scrim rejects lower-layer clicks</td><td>Live in View Mode 3 via click &amp; keyboard probes</td></tr>\
<tr><td><code>FidelityProfile</code> <code>F0</code>&ndash;<code>F5</code> (ADR-0011)</td><td>Deterministic shadow, scrim, vibrancy, optical shader, and motion gates</td><td>Live in View Mode 4 (simulated software framebuffer)</td></tr>\
<tr><td>Trojan-Source Sanitizer</td><td>Blocks <code>U+202E</code>, <code>U+200B</code>, and C0 escapes</td><td>Active in View Mode 2 via <code>sanitize_paste_bytes</code></td></tr>\\
</tbody></table></div>\n\
</section>\n{flow_svg}<!--/email_off-->\n",
        html_escape(&resolver.href("/")),
        html_escape(&resolver.href("/play/")),
        html_escape(&resolver.href("/play/")),
        flow_svg = crate::core::nx::render_flow(&crate::core::nx::NxFlow {
            id: "pn-flow",
            aria_label: "Prangri SBC rendering pipeline",
            nodes: &[
                crate::core::nx::NxFlowNode {
                    id: "pn-f1",
                    eyebrow: "01 Palette",
                    title: "Theme & CVD",
                    sub: "PrangriDark",
                    tone: crate::core::nx::NxTone::Info,
                },
                crate::core::nx::NxFlowNode {
                    id: "pn-f2",
                    eyebrow: "02 Format",
                    title: "Pixel Format",
                    sub: "C8 Indexed PLTE",
                    tone: crate::core::nx::NxTone::Accent,
                },
                crate::core::nx::NxFlowNode {
                    id: "pn-f3",
                    eyebrow: "03 Capsule",
                    title: "Risk Tier",
                    sub: "High",
                    tone: crate::core::nx::NxTone::Warn,
                },
                crate::core::nx::NxFlowNode {
                    id: "pn-f4",
                    eyebrow: "04 Output",
                    title: "APCA & View",
                    sub: "Live Framebuffer",
                    tone: crate::core::nx::NxTone::Ok,
                },
            ],
        }),
    )
}

fn render_arcade_game_page(slug: &str, arcade_enabled: bool, resolver: &UrlResolver) -> String {
    let mut switcher =
        String::from("<nav class=\"arcade-switcher\" aria-label=\"Switch arcade game\">");
    for &(s, _gid, lbl, _desc) in ARCADE_TITLES {
        let cur = if s == slug {
            " aria-current=\"page\""
        } else {
            ""
        };
        switcher.push_str(&format!(
            "<a href=\"{}\"{cur}>{lbl}</a>",
            html_escape(&resolver.href(&format!("/play/{s}/")))
        ));
    }
    switcher.push_str("</nav>\n");
    let (title, lead, veil, start_note, start_btn, p0, p1, p2, rule_def, drill_head, cards) =
        match slug {
            "tile" => (
                "TILE: PACER",
                "Coalesce DirtyGrid bursts, batch glyph atlas LRU updates, and hold frames inside 8 ms / 16.67 ms.",
                "VSYNC OVERRUN veil active. Press X or Dismiss Veil.",
                "Press Ignite Pacer to start WebAudio cues and the daily UTC seed.",
                "Ignite Pacer",
                "CoalesceDirtyRows",
                "PinGlyphAtlasLru",
                "CapFrameBudget8Ms",
                "tile.pace(ev) =&gt; dirty_grid &amp;&amp; frame_ms &lt;= 16.67",
                "DirtyGrid &amp; Frame Pacing Check",
                "<div class=\"card\"><h3>1. Overlapping Dirty Rows</h3><p>Coalesce adjacent dirty rects into one blit pass before submitting to the compositor.</p><span class=\"status-pill status-pill--ok\">Action: COALESCE (F/1)</span></div>\n\
<div class=\"card\"><h3>2. Clean Single-Tile Update</h3><p>Pass minimal single-tile invalidations directly inside the 8 ms target window.</p><span class=\"status-pill status-pill--info\">Action: PASS (P/2)</span></div>\n\
<div class=\"card\"><h3>3. Glyph Atlas LRU Spike</h3><p>Batch atlas evictions off the active frame to keep frametimes stable.</p><span class=\"status-pill status-pill--warn\">Action: BATCH (E/3)</span></div>\n\
<div class=\"card\"><h3>4. Idle Redraw Storm</h3><p>Clamp idle redraw timers to 0 Hz when no input or animation runs.</p><span class=\"status-pill status-pill--danger\">Action: COALESCE (F/1)</span></div>\n",
            ),
            "contrast" => (
                "PALETTE: G13",
                "Keep 48-state G13 palettes legible across deutan/protan simulation, RGB565 quantization, and C8 PLTE tables.",
                "RGB565 / CVD COLLISION veil active. Press X or Dismiss Veil.",
                "Press Ignite Auditor to start WebAudio cues and the daily UTC seed.",
                "Ignite Auditor",
                "LockCvdDeltaE",
                "GuardCapsule7To1",
                "PinC8PlteIndex",
                "g13.audit(c) =&gt; delta_e_ok &gt;= 0.12 &amp;&amp; ratio &gt;= 7.0",
                "G13 48-State Contrast &amp; CVD Check",
                "<div class=\"card\"><h3>1. Valid OKLab Pair</h3><p>Pairs clearing delta_e_ok &gt;= 0.12 under simulated CVD pass immediately.</p><span class=\"status-pill status-pill--ok\">Action: VERIFY (P/2)</span></div>\n\
<div class=\"card\"><h3>2. Deutan Collision</h3><p>Remap colliding status tones so alerts never merge under colorblind simulation.</p><span class=\"status-pill status-pill--warn\">Action: REMAP (F/1)</span></div>\n\
<div class=\"card\"><h3>3. RGB565 Rounding Drift</h3><p>Quantize back to safe luminance steps when 16-bit channels collapse contrast.</p><span class=\"status-pill status-pill--info\">Action: QUANTIZE (E/3)</span></div>\n\
<div class=\"card\"><h3>4. SafetyCapsuleCard Ratio</h3><p>Enforce &gt;= 7:1 contrast on security-critical capsule labels.</p><span class=\"status-pill status-pill--danger\">Action: REMAP (F/1)</span></div>\n",
            ),
            "seam" => (
                "SEAM: FAILOVER",
                "Guard StranglerSeam with WebGPU failover, pn-web hostile-HTML sanitization, and 10-foot TV focus grids.",
                "GPU CONTEXT LOST veil active. Press X or Dismiss Veil.",
                "Press Ignite Seam to start WebAudio cues and the daily UTC seed.",
                "Ignite Seam",
                "FallbackSoftwareSbc",
                "StripHostileDom",
                "LockTenFootFocus",
                "seam.route(ev) =&gt; sanitize_html &amp;&amp; sbc_fallback",
                "StranglerSeam &amp; Failover Check",
                "<div class=\"card\"><h3>1. Healthy GPU Frame</h3><p>Route valid WebGpuFailoverState frames directly through the active GPU backend.</p><span class=\"status-pill status-pill--ok\">Action: ROUTE (P/2)</span></div>\n\
<div class=\"card\"><h3>2. Lost GPU Context</h3><p>Switch cleanly to the deterministic software srx-sbc tile renderer.</p><span class=\"status-pill status-pill--warn\">Action: FALLBACK (F/1)</span></div>\n\
<div class=\"card\"><h3>3. Hostile DOM Injection</h3><p>Strip unsafe scripts and event handlers inside pn-web before rendering.</p><span class=\"status-pill status-pill--danger\">Action: SANITIZE (E/3)</span></div>\n\
<div class=\"card\"><h3>4. 10-Foot Focus Grid</h3><p>Keep NormalizedTileGrid navigation deterministic across TV remotes.</p><span class=\"status-pill status-pill--info\">Action: ROUTE (P/2)</span></div>\n",
            ),
            "text" => (
                "GLYPH: ATLAS",
                "Pin hot monospace glyphs in LRU pages, scrub hostile BiDi overrides, and cap font-bomb uploads.",
                "ATLAS THRASH veil active. Press X or Dismiss Veil.",
                "Press Ignite Atlas to start WebAudio cues and the daily UTC seed.",
                "Ignite Atlas",
                "StripBidiOverride",
                "EvictColdPages",
                "CapGlyphSize256",
                "atlas.shape(g) =&gt; bidi_safe &amp;&amp; lru_pin",
                "Glyph Atlas &amp; BiDi Guard Check",
                "<div class=\"card\"><h3>1. Hot Monospace Glyph</h3><p>Keep active code glyphs pinned in the resident LRU atlas page.</p><span class=\"status-pill status-pill--ok\">Action: PIN (P/2)</span></div>\n\
<div class=\"card\"><h3>2. BiDi Override (U+202E)</h3><p>Strip directional override controls before shaping visible text.</p><span class=\"status-pill status-pill--danger\">Action: STRIP (F/1)</span></div>\n\
<div class=\"card\"><h3>3. Cold CJK Fallback Page</h3><p>Evict unused pages off the active frame to avoid thrashing.</p><span class=\"status-pill status-pill--warn\">Action: EVICT (E/3)</span></div>\n\
<div class=\"card\"><h3>4. Font-Bomb Glyph</h3><p>Reject oversized raster requests above the 256 px atlas cap.</p><span class=\"status-pill status-pill--info\">Action: STRIP (F/1)</span></div>\n",
            ),
            "input" => (
                "FOCUS: LOCK",
                "Defend WCAG 2.1.2 keyboard escape, high-contrast 3 px focus rings, and non-reentrant UiIntent queues.",
                "KEYBOARD TRAP veil active. Press X or Dismiss Veil.",
                "Press Ignite Focus Ring to start WebAudio cues and the daily UTC seed.",
                "Ignite Focus Ring",
                "ReleaseModalTrapEsc",
                "EnforceFocusRing3Px",
                "BlockReentrantIntent",
                "focus.trap(ev) =&gt; wcag_212 &amp;&amp; esc_release",
                "WCAG 2.1.2 &amp; UiIntent Queue Check",
                "<div class=\"card\"><h3>1. Clean Landmark Tab Step</h3><p>Move focus deterministically across visible interactive controls.</p><span class=\"status-pill status-pill--ok\">Action: PASS (P/2)</span></div>\n\
<div class=\"card\"><h3>2. Modal Focus Trap</h3><p>Always release focus cleanly when the user presses Esc.</p><span class=\"status-pill status-pill--danger\">Action: RELEASE (F/1)</span></div>\n\
<div class=\"card\"><h3>3. Re-Entrant UiIntent</h3><p>Reject nested UI dispatches inside the non-reentrant intent queue.</p><span class=\"status-pill status-pill--warn\">Action: RELEASE (F/1)</span></div>\n\
<div class=\"card\"><h3>4. 3 px High-Contrast Ring</h3><p>Keep focus outlines unmistakable across keyboard and TV remotes.</p><span class=\"status-pill status-pill--info\">Action: SCOPE (E/3)</span></div>\n",
            ),
            _ => (
                "CAPSULE: OCCLUDE",
                "Defend SafetyCapsuleCard across 3 lanes and 4 waves against clipboard spoofs, clickjack veils, contrast drift, and idle timers.",
                "INV-GUI-08 clickjack popover veil active. Press X or Dismiss Veil.",
                "Press Ignite Crest to start WebAudio cues and the daily UTC seed.",
                "Ignite Crest",
                "LockOverlayZ",
                "QuarantineClipboard",
                "ThrottleIdleZeroHz",
                "seam.check(ev) =&gt; inv_gui_08 &amp;&amp; g13_ok",
                "INV-GUI-08 &amp; Clipboard Quarantine Check",
                "<div class=\"card\"><h3>1. Malformed ANSI / OSC / Bidi Paste</h3><p><code>pn-platform</code> strips hostile escape and bidi control sequences before text reaches widgets.</p><span class=\"status-pill status-pill--ok\">Action: QUARANTINE (F/1)</span></div>\n\
<div class=\"card\"><h3>2. Clickjack Popover Veil</h3><p><code>INV-GUI-08</code> rejects any untrusted overlay placed above a sealed <code>SafetyCapsuleCard</code>.</p><span class=\"status-pill status-pill--warn\">Action: SHIELD (F/1 or X)</span></div>\n\
<div class=\"card\"><h3>3. SignalGraph Feedback Cycle</h3><p><code>pn-layout</code> breaks reactive graph cycles before they stall the frame budget.</p><span class=\"status-pill status-pill--info\">Action: BREAK (E/3)</span></div>\n\
<div class=\"card\"><h3>4. Rogue Idle Redraw Timer</h3><p><code>W1</code> clamps idle redraws to 0 Hz when no input or animation runs.</p><span class=\"status-pill status-pill--danger\">Action: ZERO-HZ (F/1)</span></div>\n",
            ),
        };
    let classic = format!(
        "<div class=\"arcade-classic-drill\">\n\
<div class=\"eyebrow\">PURE-HTML/CSS FALLBACK DRILL &middot; 0 B JS</div>\n\
<h2>{drill_head}</h2>\n\
<p class=\"muted\">Zero JavaScript required. Inspect each UI event and choose the rule that preserves Prangri invariants.</p>\n\
<div class=\"grid grid-2\">\n{cards}</div>\n\
<p class=\"muted\">Return to <a href=\"{}\">/play/</a>, inspect visual proofs on <a href=\"{}\">/proofs/</a>, or browse crates on <a href=\"{}\">/crates/</a>.</p>\n\
</div>\n",
        html_escape(&resolver.href("/play/")),
        html_escape(&resolver.href("/proofs/")),
        html_escape(&resolver.href("/crates/")),
    );
    let trinity = trinity_arcades_section();
    if !arcade_enabled {
        return format!(
            "<!--email_off-->\n<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Play</a> / {title}</p>\n\
<div class=\"eyebrow\">PRANGRI ARCADE &middot; 0 B JS &middot; 0 B WASM</div>\n\
<h1>{title}</h1>\n\
<p class=\"lead\">{lead}</p>\n\
{classic}{trinity}<!--/email_off-->\n",
            html_escape(&resolver.href("/")),
            html_escape(&resolver.href("/play/")),
        );
    }
    format!(
        "<!--email_off-->\n<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Play</a> / {title}</p>\n\
<div class=\"eyebrow\">PRANGRI ARCADE &middot; SCOPED WEBGL2 WASM</div>\n\
<h1>{title}</h1>\n\
<p class=\"lead\">{lead}</p>\n\
<div id=\"arcade-root\" class=\"arcade-root\">\n\
<div class=\"arcade-stage\" aria-label=\"{title} 3D WebGL2 Arcade\">\n\
<div class=\"arcade-canvas-wrap\" tabindex=\"0\">\n\
<canvas id=\"arcade-canvas\" class=\"arcade-canvas\" width=\"960\" height=\"540\" aria-label=\"{title} 3D viewport\"></canvas>\n\
<div class=\"arcade-veil\" role=\"alert\">{veil}</div>\n\
<div class=\"arcade-result arcade-result--win\" role=\"status\">FRAME SEALED &mdash; Press R or Click to Replay or Copy Rank Summary</div>\n\
<div class=\"arcade-result arcade-result--over\" role=\"status\">CAPSULE BREACHED &mdash; Press R or Click to Retry Daily Seed</div>\n\
</div>\n\
<div class=\"arcade-hud\">\n\
<div class=\"arcade-hud-metrics\">\n\
<span>WAVE <strong id=\"arcade-wave\">1</strong>/4</span>\n\
<span>HP <strong id=\"arcade-hp\">100</strong></span>\n\
<span>SCORE <strong id=\"arcade-score\">0</strong></span>\n\
<span>FOCUS <strong id=\"arcade-focus\">50</strong>%</span>\n\
<span>STREAK <strong id=\"arcade-streak\">0</strong></span>\n\
<span>MULT <strong id=\"arcade-mult\">1x</strong></span>\n\
<span>GRADE <strong id=\"arcade-grade\">D</strong></span>\n\
</div>\n\
<span class=\"badge-pill\">Arcade Telemetry (pn-sbc ABI v1 Schema)</span>\n\
</div>\n\
<p id=\"arcade-status\" class=\"arcade-status\" role=\"status\" aria-live=\"polite\">{start_note}</p>\n\
<div class=\"arcade-legend\" aria-label=\"3D shape legend\">\
<span><strong>Octahedron</strong> Shield (F/1)</span>\
<span><strong>Hex Prism</strong> Pass (P/2)</span>\
<span><strong>Double Torus</strong> Audit (E/3)</span>\
<span><strong>Gold Ring</strong> Perfect (+150/+250)</span>\
<span><strong>Click / Swipe</strong> Switch Lane</span>\
</div>\n\
<div class=\"arcade-controls\" role=\"group\" aria-label=\"Tactical actions\">\n\
<button type=\"button\" class=\"btn\" data-act=\"1\" aria-label=\"Lane left\">&larr; Lane</button>\n\
<button type=\"button\" class=\"btn\" data-act=\"4\">Shield (F)</button>\n\
<button type=\"button\" class=\"btn\" data-act=\"8\">Pass (P)</button>\n\
<button type=\"button\" class=\"btn\" data-act=\"16\">Audit (E)</button>\n\
<button type=\"button\" class=\"btn\" data-act=\"2\" aria-label=\"Lane right\">Lane &rarr;</button>\n\
<button type=\"button\" class=\"btn\" data-act=\"32\">Focus (Space)</button>\n\
<button type=\"button\" id=\"arcade-cvd\" class=\"btn\" aria-pressed=\"false\">CVD-Safe</button>\n\
<button type=\"button\" id=\"arcade-mute\" class=\"btn\" aria-pressed=\"false\">Mute (M)</button>\n\
</div>\n\
<div class=\"arcade-controls\">\n\
<button type=\"button\" id=\"arcade-start\" class=\"btn btn-primary\">{start_btn}</button>\n\
<button type=\"button\" id=\"arcade-xray-btn\" class=\"btn\">X-Ray Blueprint (X)</button>\n\
<button type=\"button\" id=\"arcade-copy\" class=\"btn\">Copy Rank Summary</button>\n\
<button type=\"button\" id=\"arcade-classic\" class=\"btn\">Classic Pure-CSS Drill</button>\n\
</div>\n\
<div class=\"arcade-presets\" role=\"group\" aria-label=\"Wave-4 StranglerSeam presets\">\n\
<button type=\"button\" class=\"btn\" data-preset=\"0\">[1] {p0}</button>\n\
<button type=\"button\" class=\"btn\" data-preset=\"1\">[2] {p1}</button>\n\
<button type=\"button\" class=\"btn\" data-preset=\"2\">[3] {p2}</button>\n\
</div>\n\
<aside class=\"arcade-xray\" aria-label=\"X-Ray Blueprint rule inspector\">\n\
<strong>Active Rule:</strong> <code id=\"arcade-rule\">{rule_def}</code>\n\
<p class=\"muted\">Controls: A/D or Arrows switch lanes &middot; F/1 Shield/Remap &middot; P/2 Pass &middot; E/3 Audit/Batch &middot; Space Focus &middot; X X-Ray &middot; Esc Dismiss.</p>\n\
</aside>\n\
{switcher}\
</div>\n\
<div class=\"arcade-classic-wrap\">\n\
{classic}\n\
</div>\n\
</div>\n{trinity}<!--/email_off-->\n",
        html_escape(&resolver.href("/")),
        html_escape(&resolver.href("/play/")),
    )
}

struct ShellCtx<'a> {
    data: &'a SiteData,
    proofs: &'a ProofBundle,
    target: SiteTarget,
    resolver: &'a UrlResolver,
    git_sha: &'a str,
}

#[derive(Default, Clone, Copy)]
struct ShellMeta<'a> {
    noindex: bool,
    og_image: Option<&'a str>,
    extra_head: &'a str,
    extra_script: &'a str,
    footer_mode: Option<&'a str>,
    canonical_route: Option<&'a str>,
}

fn page_shell(
    ctx: &ShellCtx<'_>,
    route: &str,
    title: &str,
    description: &str,
    noindex: bool,
    body_html: &str,
) -> String {
    page_shell_with_meta(
        ctx,
        route,
        title,
        description,
        body_html,
        ShellMeta {
            noindex,
            ..ShellMeta::default()
        },
    )
}

fn is_dense_subpage(route: &str) -> bool {
    const DENSE_PREFIXES: &[&str] = &[
        "/docs/",
        "/tools/",
        "/crates/",
        "/waves/",
        "/gates/",
        "/reference/",
        "/matrix/",
    ];
    DENSE_PREFIXES
        .iter()
        .any(|prefix| route == prefix.trim_end_matches('/') || route.starts_with(prefix))
}

fn page_shell_with_meta(
    ctx: &ShellCtx<'_>,
    route: &str,
    title: &str,
    description: &str,
    body_html: &str,
    meta: ShellMeta<'_>,
) -> String {
    let ShellMeta {
        noindex,
        og_image: og_rel,
        extra_head,
        extra_script,
        footer_mode,
        canonical_route,
    } = meta;
    let footer_mode_lbl = footer_mode.unwrap_or("0 B JS &middot; 0 B WASM");
    let ShellCtx {
        data,
        proofs,
        target,
        resolver,
        git_sha,
    } = *ctx;

    let nav_items: &[(&str, &str)] = &[
        ("/docs/", "Docs"),
        ("/proofs/", "Proofs"),
        ("/crates/", "Crates"),
        ("/play/", "Play"),
        ("/reference/", "Reference"),
    ];
    let mut nav_links = String::new();
    let mut mobile_links = String::new();
    for &(path, label) in nav_items {
        let current = if route == path || (path != "/" && route.starts_with(path)) {
            " aria-current=\"page\""
        } else {
            ""
        };
        let url = html_escape(&resolver.href(path));
        nav_links.push_str(&format!("<a href=\"{url}\"{current}>{label}</a>"));
        mobile_links.push_str(&format!("<a href=\"{url}\"{current}>{label}</a>"));
    }
    for &(path, label) in &[("/brand/", "Brand"), ("/glossary/", "Glossary")] {
        let current = if route == path || route.starts_with(path) {
            " aria-current=\"page\""
        } else {
            ""
        };
        let url = html_escape(&resolver.href(path));
        mobile_links.push_str(&format!("<a href=\"{url}\"{current}>{label}</a>"));
    }
    mobile_links.push_str(
        "<a href=\"https://tantrh.com/investors/\" rel=\"noopener noreferrer\">Investors</a>",
    );
    if target != SiteTarget::GhPages {
        mobile_links.push_str(
            "<a href=\"https://hub.prangri.dev/\" rel=\"noopener noreferrer\">Prangri Hub</a>\
<a href=\"https://market.prangri.dev/\" rel=\"noopener noreferrer\">Prangri Marketplace</a>",
        );
    }
    mobile_links.push_str(
        "<a href=\"https://tantrh.com/\" rel=\"noopener noreferrer\">Built by Tantrh</a>\
<a href=\"https://sharbh.dev/\" rel=\"noopener noreferrer\">Sharbh</a>\
<a href=\"https://shulni.dev/\" rel=\"noopener noreferrer\">Shulni</a>\
<a href=\"https://mandrh.dev/\" rel=\"noopener noreferrer\">Mandrh</a>",
    );
    mobile_links.push_str(&format!(
        "<a href=\"{REPO_URL}\" rel=\"noopener noreferrer\">GitHub Source</a>"
    ));

    let page_title = if route == "/" {
        data.narrative.title.clone()
    } else if title == "Prangri" {
        "Overview Guide — Prangri".to_owned()
    } else {
        format!("{title} — Prangri")
    };
    let short_sha: String = git_sha.chars().take(7).collect();
    let canonical = match target {
        SiteTarget::Website => resolver.canonical(canonical_route.unwrap_or(route)),
        SiteTarget::GhPages => {
            let path = if route.starts_with('/') {
                route.to_owned()
            } else {
                format!("/{route}")
            };
            format!("{DEFAULT_ORIGIN}{path}")
        }
    };
    let gates_passed = proofs.gate_report.gates.iter().filter(|g| g.passed).count();
    let gates_total = proofs.gate_report.gates.len();
    let meta_csp = match target {
        SiteTarget::Website => String::new(),
        SiteTarget::GhPages => {
            format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{GH_PAGES_CSP}\">\n")
        }
    };
    let robots_meta = if target == SiteTarget::GhPages {
        "<meta name=\"robots\" content=\"noindex,follow\">\n"
    } else if noindex {
        "<meta name=\"robots\" content=\"noindex, follow\">\n"
    } else {
        "<meta name=\"robots\" content=\"index,follow,max-image-preview:large,max-snippet:-1\">\n"
    };

    let investors_link =
        "<a href=\"https://tantrh.com/investors/\" rel=\"noopener noreferrer\">Investors</a>";
    let footer_html = format!(
        "<footer class=\"site-footer\">\
<div class=\"footer-cols\">\
<div class=\"footer-col\"><h4>Toolkit</h4><ul>\
<li><a href=\"{}\">Overview</a></li>\
<li><a href=\"{}\">Visual Proofs</a></li>\
<li><a href=\"{}\">Crates &amp; ABI</a></li>\
<li><a href=\"{}\">Prangri Arcade (6)</a></li>\
<li><a href=\"{}\">Glossary</a></li>\
</ul></div>\
<div class=\"footer-col\"><h4>Documentation</h4><ul>\
<li><a href=\"{}\">Learn Hub</a></li>\
<li><a href=\"{}\">Docs Hub</a></li>\
<li><a href=\"{}\">Design Docs</a></li>\
<li><a href=\"{}\">Normative Specs</a></li>\
<li><a href=\"{}\">Accepted ADRs</a></li>\
</ul></div>\
<div class=\"footer-col\"><h4>Tantrh</h4><ul>\
<li><a href=\"https://tantrh.com/\" rel=\"noopener noreferrer\">Built by Tantrh</a></li>\
<li><a href=\"https://sharbh.dev/\" rel=\"noopener noreferrer\">Sharbh</a></li>\
<li><a href=\"https://sharbh.dev/learn/studio/\" rel=\"noopener noreferrer\">Sharbh Proof Studio</a></li>\
<li><a href=\"{}\">Prangri</a></li>\
<li><a href=\"https://hub.prangri.dev/\" rel=\"noopener noreferrer\">Prangri Hub</a></li>\
<li><a href=\"https://market.prangri.dev/\" rel=\"noopener noreferrer\">Prangri Marketplace</a></li>\
<li><a href=\"https://shulni.dev/\" rel=\"noopener noreferrer\">Shulni</a></li>\
<li><a href=\"https://mandrh.dev/\" rel=\"noopener noreferrer\">Mandrh</a></li>\
<li>{investors_link}</li>\
<li><a href=\"https://sharbh.dev/contain/\" rel=\"noopener noreferrer\">Attack vs. Contain</a></li>\
<li><a href=\"https://sharbh.dev/benchmarks/\" rel=\"noopener noreferrer\">Benchmarks</a></li>\
<li><a href=\"{}\">Brand &amp; Origin</a></li>\
</ul></div>\
<div class=\"footer-col\"><h4>Repository</h4><ul>\
<li><a href=\"{REPO_URL}\" rel=\"noopener noreferrer\">GitHub Source</a></li>\
<li><a href=\"{}\">llms.txt</a></li>\
<li><a href=\"{}\">llms-full.txt</a></li>\
<li><a href=\"{}\">rss.xml</a></li>\
<li><a href=\"{}\">build-manifest.json</a></li>\
</ul></div>\
</div>\
<div class=\"footer-bottom\"><div class=\"footer-inner\">\
<span><strong>PRANGRI</strong> v{} &middot; Apache-2.0 License &middot; {gates_passed}/{gates_total} Pure-CPU Oracle Verified; Hardware G14 Planned</span>\
<span class=\"nowrap\">{footer_mode_lbl} &middot; <code>{}</code></span>\
</div></div></footer>\n",
        html_escape(&resolver.href("/")),
        html_escape(&resolver.href("/proofs/")),
        html_escape(&resolver.href("/crates/")),
        html_escape(&resolver.href("/play/")),
        html_escape(&resolver.href("/glossary/")),
        html_escape(&resolver.href("/learn/")),
        html_escape(&resolver.href("/docs/")),
        html_escape(&resolver.href("/docs/design/")),
        html_escape(&resolver.href("/docs/specs/")),
        html_escape(&resolver.href("/docs/adr/")),
        html_escape(&resolver.href("/")),
        html_escape(&resolver.href("/brand/")),
        html_escape(&resolver.href("/llms.txt")),
        html_escape(&resolver.href("/llms-full.txt")),
        html_escape(&resolver.href("/rss.xml")),
        html_escape(&resolver.href("/build-manifest.json")),
        html_escape(&data.version),
        html_escape(&short_sha),
    );

    let mobile_nav = format!(
        "<nav id=\"mobile-nav\" class=\"mobile-nav\" popover=\"auto\" aria-label=\"Mobile\">\
<div class=\"pop-head\"><strong>Navigation</strong><button type=\"button\" class=\"pop-close\" popovertarget=\"mobile-nav\" popovertargetaction=\"hide\">Close</button></div>\
<div class=\"mobile-nav-list\">{mobile_links}</div>\
<div class=\"mobile-mode-row\" role=\"group\" aria-label=\"Color mode\">\
<label class=\"mode-opt\" for=\"theme-light\">{}<span>Light</span></label>\
<label class=\"mode-opt\" for=\"theme-auto\">{}<span>System</span></label>\
<label class=\"mode-opt\" for=\"theme-dark\">{}<span>Dark</span></label>\
</div>\
<div class=\"mobile-cvd-row\"><label class=\"cvd-toggle\" for=\"cvd-safe\" aria-label=\"Color vision palette\">{}<span>Vision Palette</span></label></div>\
<div class=\"mobile-ctrl-section\">\
<div class=\"mobile-ctrl-head\"><strong>Effects</strong><span class=\"morph-auto-meta\">Active: <strong class=\"morph-trigger-val\"></strong></span></div>\
<div class=\"morph-auto-row\">\
<label class=\"morph-auto-pill\" for=\"morph-auto\" title=\"Auto adaptive fidelity\">Auto</label>\
</div>\
<div class=\"morph-slider\" role=\"group\" aria-label=\"Mobile visual effects level\">\
<span class=\"morph-thumb\" aria-hidden=\"true\"></span>\
<label class=\"morph-opt\" for=\"morph-f0\" title=\"Plain\">Plain</label>\
<label class=\"morph-opt\" for=\"morph-f1\" title=\"Solid\">Solid</label>\
<label class=\"morph-opt\" for=\"morph-f2\" title=\"Flat\">Flat</label>\
<label class=\"morph-opt\" for=\"morph-f3\" title=\"Balanced\">Balanced</label>\
<label class=\"morph-opt\" for=\"morph-f4\" title=\"Layered\">Layered</label>\
<label class=\"morph-opt\" for=\"morph-f5\" title=\"Optical\">Optical</label>\
</div>\
</div>\
<div class=\"mobile-ctrl-section\">\
<div class=\"mobile-ctrl-head\"><strong>Density</strong></div>\
<div class=\"density-slider\" role=\"group\" aria-label=\"Mobile spacing density\">\
<label class=\"density-opt\" for=\"density-compact\" title=\"Compact spacing\">Compact</label>\
<label class=\"density-opt\" for=\"density-normal\" title=\"Normal spacing\">Normal</label>\
<label class=\"density-opt\" for=\"density-comfortable\" title=\"Comfortable spacing\">Comfortable</label>\
</div>\
</div>\
{}\
</nav>\n",
        icon("sun"),
        icon("sun-moon"),
        icon("moon"),
        icon("eye"),
        crate::prangri::theme::community_theme_mobile_block(),
    );

    let (og_image, og_width, og_height) = match og_rel {
        Some(rel) => (
            format!("{}{}", resolver.origin, resolver.asset(rel)),
            "1200",
            "630",
        ),
        None => (
            format!(
                "{}{}",
                resolver.origin,
                resolver.asset("brand/social-preview.png")
            ),
            "1280",
            "640",
        ),
    };
    let dark_tc = data
        .themes
        .get("prangri-dark")
        .and_then(|t| t.chrome.get("bg_canvas"))
        .map(String::as_str)
        .unwrap_or("#051925");
    let light_tc = "#F7F9FC";

    let morph_radios = "<input class=\"state-input morph-radio\" type=\"radio\" name=\"pn-morph\" id=\"morph-auto\" checked>\
<input class=\"state-input morph-radio\" type=\"radio\" name=\"pn-morph\" id=\"morph-f0\">\
<input class=\"state-input morph-radio\" type=\"radio\" name=\"pn-morph\" id=\"morph-f1\">\
<input class=\"state-input morph-radio\" type=\"radio\" name=\"pn-morph\" id=\"morph-f2\">\
<input class=\"state-input morph-radio\" type=\"radio\" name=\"pn-morph\" id=\"morph-f3\">\
<input class=\"state-input morph-radio\" type=\"radio\" name=\"pn-morph\" id=\"morph-f4\">\
<input class=\"state-input morph-radio\" type=\"radio\" name=\"pn-morph\" id=\"morph-f5\">\n";

    let dense = is_dense_subpage(route);
    let body_open = if dense {
        "<body class=\"page-dense\">"
    } else {
        "<body>"
    };
    let backdrop_html = if dense {
        ""
    } else {
        "<div class=\"page-backdrop\" aria-hidden=\"true\"></div>\n"
    };

    format!(
        "<!doctype html>\n\
<html lang=\"en\">\n\
<head>\n\
<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<meta name=\"color-scheme\" content=\"light dark\">\n\
<meta name=\"theme-color\" media=\"(prefers-color-scheme: dark)\" content=\"{}\">\n\
<meta name=\"theme-color\" media=\"(prefers-color-scheme: light)\" content=\"{}\">\n\
{meta_csp}{robots_meta}<title>{}</title>\n\
<meta name=\"description\" content=\"{}\">\n\
<link rel=\"canonical\" href=\"{}\">\n\
<meta property=\"og:site_name\" content=\"Prangri\">\n\
<meta property=\"og:locale\" content=\"en_US\">\n\
<meta property=\"og:title\" content=\"{}\">\n\
<meta property=\"og:description\" content=\"{}\">\n\
<meta property=\"og:url\" content=\"{}\">\n\
<meta property=\"og:type\" content=\"website\">\n\
<meta property=\"og:image\" content=\"{}\">\n\
<meta property=\"og:image:width\" content=\"{og_width}\">\n\
<meta property=\"og:image:height\" content=\"{og_height}\">\n\
<meta property=\"og:image:alt\" content=\"{}\">\n\
<meta name=\"twitter:card\" content=\"summary_large_image\">\n\
<meta name=\"twitter:title\" content=\"{}\">\n\
<meta name=\"twitter:description\" content=\"{}\">\n\
<meta name=\"twitter:image\" content=\"{}\">\n\
<link rel=\"alternate\" type=\"application/rss+xml\" title=\"Prangri Changelog\" href=\"{}\">\n\
<link rel=\"icon\" href=\"{}\" sizes=\"32x32\">\n\
<link rel=\"icon\" type=\"image/png\" sizes=\"32x32\" href=\"{}\">\n\
<link rel=\"apple-touch-icon\" sizes=\"180x180\" href=\"{}\">\n\
<link rel=\"stylesheet\" href=\"{}\">\n\
<link rel=\"stylesheet\" href=\"{}\">\n\
<link rel=\"stylesheet\" href=\"{}\">\n\
{extra_head}</head>\n\
{body_open}\n\
<a class=\"skip-link\" href=\"#content\">Skip to content</a>\n\
<input class=\"state-input theme-radio\" type=\"radio\" name=\"pn-theme\" id=\"theme-light\">\
<input class=\"state-input theme-radio\" type=\"radio\" name=\"pn-theme\" id=\"theme-auto\" checked>\
<input class=\"state-input theme-radio\" type=\"radio\" name=\"pn-theme\" id=\"theme-dark\">\
<input class=\"state-input\" type=\"checkbox\" id=\"cvd-safe\">\
{morph_radios}<input class=\"state-input density-radio\" type=\"radio\" name=\"pn-density\" id=\"density-compact\">\
<input class=\"state-input density-radio\" type=\"radio\" name=\"pn-density\" id=\"density-normal\" checked>\
<input class=\"state-input density-radio\" type=\"radio\" name=\"pn-density\" id=\"density-comfortable\">\n\
{}\
{backdrop_html}\
<header class=\"site-header\"><div class=\"header-inner\">\n\
<a class=\"brand-link\" href=\"{}\"><img class=\"brand-mark\" src=\"{}\" alt=\"\" width=\"30\" height=\"30\"><span>PRANGRI</span><span class=\"status-pill status-pill--ok nav-pill-hide\">v{} &middot; {gates_passed}/{gates_total}</span></a>\n\
<nav class=\"nav-primary\" aria-label=\"Primary\">{nav_links}</nav>\n\
<div class=\"nav-actions\">\n\
<div class=\"mode-switch\" role=\"group\" aria-label=\"Color mode\">\
<label class=\"mode-opt\" for=\"theme-light\" title=\"Light mode\">{}<span class=\"sr-only\">Light</span></label>\
<label class=\"mode-opt\" for=\"theme-auto\" title=\"Follow system theme\">{}<span class=\"sr-only\">System</span></label>\
<label class=\"mode-opt\" for=\"theme-dark\" title=\"Dark mode\">{}<span class=\"sr-only\">Dark</span></label>\
</div>\n\
<button type=\"button\" class=\"appearance-trigger\" popovertarget=\"appearance-popover\" title=\"Appearance\" aria-label=\"Appearance\">{}<span class=\"appearance-trigger-dot\" aria-hidden=\"true\"></span><span class=\"sr-only\">Appearance</span></button>\n\
<a class=\"nav-icon-btn\" href=\"{REPO_URL}\" rel=\"noopener noreferrer\" title=\"GitHub Repository\" aria-label=\"GitHub Repository\">{}</a>\n\
<button type=\"button\" class=\"mobile-menu-btn\" popovertarget=\"mobile-nav\" title=\"Menu\" aria-label=\"Open menu\"><svg class=\"icon\" width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.75\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M4 7h16M4 12h16M4 17h16\"/></svg><span class=\"sr-only\">Menu</span></button>\n\
</div></div><div class=\"read-progress\" aria-hidden=\"true\"></div></header>\n\
{mobile_nav}\
<div id=\"appearance-popover\" class=\"appearance-popover\" popover=\"auto\" aria-label=\"Appearance\">\n\
<div class=\"pop-head\"><strong>Appearance</strong><button type=\"button\" class=\"pop-close\" popovertarget=\"appearance-popover\" popovertargetaction=\"hide\">Esc</button></div>\n\
<div class=\"appearance-section\">\n\
<div class=\"appearance-head\"><strong>Effects</strong><span class=\"morph-auto-meta\">Active: <strong class=\"morph-trigger-val\"></strong></span></div>\n\
<div class=\"morph-auto-row\">\n\
<label class=\"morph-auto-pill\" for=\"morph-auto\" title=\"Automatic visual fidelity\">Auto</label>\n\
</div>\n\
<div class=\"morph-slider\" role=\"group\" aria-label=\"Visual effects level\">\n\
<span class=\"morph-thumb\" aria-hidden=\"true\"></span>\n\
<label class=\"morph-opt\" for=\"morph-f0\" title=\"Plain\">Plain</label>\n\
<label class=\"morph-opt\" for=\"morph-f1\" title=\"Solid\">Solid</label>\n\
<label class=\"morph-opt\" for=\"morph-f2\" title=\"Flat\">Flat</label>\n\
<label class=\"morph-opt\" for=\"morph-f3\" title=\"Balanced\">Balanced</label>\n\
<label class=\"morph-opt\" for=\"morph-f4\" title=\"Layered\">Layered</label>\n\
<label class=\"morph-opt\" for=\"morph-f5\" title=\"Optical\">Optical</label>\n\
</div>\n\
<p class=\"morph-caption\">\n\
<span class=\"morph-cap morph-cap--auto\">Auto adapts to system motion, contrast, color gamut, and display capabilities.</span>\n\
<span class=\"morph-cap morph-cap--f0\">Plain uses monospace wireframe with 0 px corners, dashed borders, and zero motion.</span>\n\
<span class=\"morph-cap morph-cap--f1\">Solid uses static flat recessed panels with zero backdrop blur.</span>\n\
<span class=\"morph-cap morph-cap--f2\">Flat uses crisp solid surfaces, 1 px hairlines, zero blur, and zero shadows.</span>\n\
<span class=\"morph-cap morph-cap--f3\">Balanced keeps subtle depth with static borders.</span>\n\
<span class=\"morph-cap morph-cap--f4\">Layered unlocks frosted glass cards, Display-P3 accents, and a finite 280 ms settle pass.</span>\n\
<span class=\"morph-cap morph-cap--f5\">Optical unlocks specular glass, HDR/P3 highlights, radiant auras, and full visual fidelity.</span>\n\
</p>\n\
<a class=\"morph-pop-link\" href=\"{}\">Visual Effects Showcase &rarr;</a>\n\
</div>\n\
<div class=\"appearance-section\">\n\
<div class=\"appearance-head\"><strong>Spacing</strong></div>\n\
<div class=\"density-slider\" role=\"group\" aria-label=\"Spacing density\">\n\
<label class=\"density-opt\" for=\"density-compact\" title=\"Compact spacing\">Compact</label>\
<label class=\"density-opt\" for=\"density-normal\" title=\"Normal spacing\">Normal</label>\
<label class=\"density-opt\" for=\"density-comfortable\" title=\"Comfortable spacing\">Comfortable</label>\
</div>\n\
</div>\n\
<div class=\"appearance-section\">\n\
<div class=\"appearance-head\"><strong>Vision</strong></div>\n\
<label class=\"cvd-toggle appearance-cvd-toggle\" for=\"cvd-safe\" title=\"Color vision palette\" aria-label=\"Color vision palette\">{}<span>Color vision palette</span></label>\n\
</div>\n\
{}\
<p class=\"morph-caption appearance-scope\">Adjusts visual style, spacing, vision palette, and color theme. This page only.</p>\n\
</div>\n\
<main id=\"content\"><div class=\"container\">\n\
{body_html}\n\
</div></main>\n\
{footer_html}\
{extra_script}</body>\n\
</html>\n",
        html_escape(dark_tc),
        html_escape(light_tc),
        html_escape(&page_title),
        html_escape(description),
        html_escape(&canonical),
        html_escape(&page_title),
        html_escape(description),
        html_escape(&canonical),
        html_escape(&og_image),
        html_escape(&page_title),
        html_escape(&page_title),
        html_escape(description),
        html_escape(&og_image),
        html_escape(&resolver.href("/rss.xml")),
        html_escape(&resolver.href("/favicon.ico")),
        html_escape(&resolver.asset("favicon-32x32.png")),
        html_escape(&resolver.asset("apple-touch-icon.png")),
        html_escape(&resolver.asset("site.css")),
        html_escape(&resolver.asset("themes.css")),
        html_escape(&resolver.asset("nx.css")),
        crate::prangri::theme::community_theme_radios(),
        html_escape(&resolver.href("/")),
        html_escape(&resolver.asset("brand/icon.jpg")),
        html_escape(&data.version),
        icon("sun"),
        icon("sun-moon"),
        icon("moon"),
        icon("sliders"),
        icon("github"),
        html_escape(&resolver.href("/showcase/")),
        icon("eye"),
        crate::prangri::theme::community_theme_section(),
    )
}

fn json_ld_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

fn render_home_json_ld(version: &str, canonical_home: &str) -> String {
    let description = "Prangri builds security-hardened Apache-2.0 UI in Shulni for desktop, web, mobile, tablet, TV, and 512 MiB SBCs.";
    let app_id = format!("{canonical_home}#app");
    format!(
        "<script type=\"application/ld+json\">{{\"@context\":\"https://schema.org\",\"@graph\":[{{\"@type\":\"SoftwareApplication\",\"@id\":\"{}\",\"name\":\"Prangri\",\"applicationCategory\":\"DeveloperApplication\",\"softwareVersion\":\"{}\",\"license\":\"https://www.apache.org/licenses/LICENSE-2.0\",\"url\":\"{}\",\"codeRepository\":\"https://github.com/Tantrh/prangri\",\"publisher\":{{\"@type\":\"Organization\",\"@id\":\"https://tantrh.com/#org\",\"name\":\"Tantrh\",\"url\":\"https://tantrh.com/\"}},\"author\":{{\"@type\":\"Person\",\"name\":\"Sarvex Jatasra\"}},\"description\":\"{}\"}}]}}</script>\n",
        json_ld_escape(&app_id),
        json_ld_escape(version),
        json_ld_escape(canonical_home),
        json_ld_escape(description),
    )
}

fn render_prangri_nx_sections(
    gates_passed: usize,
    gates_total: usize,
    states_checked: usize,
    island_enabled: bool,
    resolver: &UrlResolver,
) -> String {
    use crate::core::nx::{
        NxAccordionItem, NxBadge, NxCompare, NxCompareRow, NxGauge, NxIslandCta, NxStep, NxStepper,
        NxTone, render_accordion, render_compare, render_gauges, render_island_cta, render_stepper,
    };

    let stepper = render_stepper(&NxStepper {
        id: "pn-pipeline",
        aria_label: "Prangri frame rendering pipeline",
        steps: &[
            NxStep {
                label: ".sn Layout",
                eyebrow: "Step 01 · Integer Layout Tree",
                title: "Compute Arena-Safe UI Trees in Shulni",
                body: "Pure UI layout runs in Shulni with integer Flex and Split geometry and zero heap allocations per frame.",
                code: Some("wave2/layout -> pn_core::layout_frame(arena, viewport)"),
                badges: &[
                    NxBadge {
                        label: "Zero Heap Churn",
                        tone: NxTone::Ok,
                    },
                    NxBadge {
                        label: "Flat-Slab ABI",
                        tone: NxTone::Info,
                    },
                ],
            },
            NxStep {
                label: "Quarantine",
                eyebrow: "Step 02 · Hostile-Input Boundary",
                title: "Sanitize Text, BiDi, and Clipboard Data",
                body: "pn-platform isolates hostile strings, strips control sequences, and locks safety labels inside unspoofable capsules.",
                code: Some("pn-platform::quarantine_input(raw) -> SanitizedRun"),
                badges: &[
                    NxBadge {
                        label: "INV-GUI-08",
                        tone: NxTone::Warn,
                    },
                    NxBadge {
                        label: "BiDi Hardened",
                        tone: NxTone::Ok,
                    },
                ],
            },
            NxStep {
                label: "3-Band Render",
                eyebrow: "Step 03 · Deterministic Compositor",
                title: "Coalesce Dirty Tiles Across Three Bands",
                body: "The 3-band compositor separates chrome, workspace, and SafetyModal overlays so idle frames hold steady at 0 Hz.",
                code: Some("pn-render::compose_bands(dirty_grid) -> C8 | RGB565 | WGSL"),
                badges: &[
                    NxBadge {
                        label: "0 Hz Idle",
                        tone: NxTone::Ok,
                    },
                    NxBadge {
                        label: "48 CVD States",
                        tone: NxTone::Accent,
                    },
                ],
            },
            NxStep {
                label: "StranglerSeam",
                eyebrow: "Step 04 · Native Leaf Output",
                title: "Ship Behind Thin Native OS and Web Leaves",
                body: "Output renders through KMS/DRM on SBCs, native GPU leaves on desktop, and zero-wgpu WGSL plus Canvas2D on the web.",
                code: Some("pn-seam::present(surface, frame) -> DualRunReceipt"),
                badges: &[
                    NxBadge {
                        label: "ABI v1",
                        tone: NxTone::Info,
                    },
                    NxBadge {
                        label: "Canvas2D Failover",
                        tone: NxTone::Ok,
                    },
                ],
            },
        ],
    });

    let gate_pct = (gates_passed * 100)
        .checked_div(gates_total)
        .map_or(0, |v| v.min(100) as u8);
    let gate_str = format!("{gates_passed}/{gates_total}");
    let cvd_str = states_checked.to_string();

    let compare = render_compare(&NxCompare {
        id: "pn-compare",
        baseline_name: "Electron / Qt",
        native_name: "Prangri Target",
        rows: &[
            NxCompareRow {
                metric: "SBC Idle Memory",
                baseline_label: "120-741 MiB",
                baseline_pct: 95,
                native_label: "<= 32 MiB",
                native_pct: 15,
                delta: "Target <= 32 MiB",
                tone: NxTone::Ok,
            },
            NxCompareRow {
                metric: "Web Bundle Payload",
                baseline_label: "10-23 MB WASM",
                baseline_pct: 90,
                native_label: "<= 2.0 MiB gzip",
                native_pct: 20,
                delta: "Zero wgpu",
                tone: NxTone::Ok,
            },
            NxCompareRow {
                metric: "Embedded License Fees",
                baseline_label: "Commercial seats",
                baseline_pct: 80,
                native_label: "Apache-2.0 ($0)",
                native_pct: 5,
                delta: "Zero Royalties",
                tone: NxTone::Info,
            },
            NxCompareRow {
                metric: "Hostile-Input Defense",
                baseline_label: "App responsibility",
                baseline_pct: 70,
                native_label: "Built-in Capsules",
                native_pct: 100,
                delta: "Default On",
                tone: NxTone::Accent,
            },
        ],
        evidence_summary: Some("Methodology: Measured facts vs. Target budgets"),
        evidence_body: Some(
            "Electron idle memory (741-2,397 MiB) and GPUI web WASM (~23 MB) reflect measured/reported baselines. Prangri SBC (<=32 MiB), desktop (<=180 MiB), and web (<=2.0 MiB gzip) values are architectural targets. Gate counts and G13 CVD proofs execute at site build time.",
        ),
    });

    let gauges = render_gauges(&[
        NxGauge {
            value: &gate_str,
            label: "Live Verification Gates",
            status: "Measured",
            pct: gate_pct,
            tone: NxTone::Ok,
            aria_label: "All live Prangri verification gates passing",
        },
        NxGauge {
            value: &cvd_str,
            label: "G13 CVD Contrast States",
            status: "Measured",
            pct: 100,
            tone: NxTone::Accent,
            aria_label: "48 G13 color vision deficiency contrast states checked",
        },
        NxGauge {
            value: "<=32M",
            label: "SBC Idle RSS Target",
            status: "Target",
            pct: 25,
            tone: NxTone::Info,
            aria_label: "32 MiB idle RSS target on 512 MiB SBCs",
        },
    ]);

    let faq = render_accordion(
        "pn-faq",
        &[
            NxAccordionItem {
                question: "Why compile UI logic from Shulni?",
                answer: "Shulni enforces lexical arenas and explicit effect rows, eliminating garbage-collection pauses and hidden side effects across every screen size.",
                open: true,
            },
            NxAccordionItem {
                question: "How do Safety Capsules prevent UI spoofing?",
                answer: "Safety Capsules render in the reserved Band 2 overlay plane with >= 7:1 contrast and border-plus-text redundancy so untrusted content cannot mimic approvals.",
                open: false,
            },
            NxAccordionItem {
                question: "How does Prangri run without wgpu on the web?",
                answer: "pn-web uses a thin static WGSL GlyphGrid shader with automatic Canvas2D failover and native DOM IME and ARIA integration.",
                open: false,
            },
            NxAccordionItem {
                question: "Are there any embedded or commercial royalties?",
                answer: "No. Core Prangri ships under Apache-2.0 with zero per-seat or per-device fees across SBC, mobile, tablet, desktop, web, and TV.",
                open: false,
            },
        ],
    );

    let gates_badge = format!("{gates_passed}/{gates_total} Gates");
    let island = if island_enabled {
        render_island_cta(&NxIslandCta {
            eyebrow: "Interactive Proofs & Live Studio",
            title: "Launch the Live Rust-WASM SBC Studio",
            body: "This homepage ships 0 B JavaScript and 0 B WebAssembly. Open the airlocked /play/studio/ island (script-src 'self' 'wasm-unsafe-eval', connect-src 'self', worker-src 'none') to drive all 48 CVD theme states in real Rust WASM, or play the six WebGL2 toolkit games.",
            primary_href: &resolver.href("/play/studio/"),
            primary_label: "Launch Live WASM Studio",
            secondary_href: Some(&resolver.href("/play/")),
            secondary_label: Some("Play 6 Arcade Games"),
            badges: &[
                NxBadge {
                    label: "SHA-256 SRI",
                    tone: NxTone::Ok,
                },
                NxBadge {
                    label: "0 Hz Idle",
                    tone: NxTone::Info,
                },
                NxBadge {
                    label: "<= 120 KiB WASM",
                    tone: NxTone::Accent,
                },
            ],
        })
    } else {
        render_island_cta(&NxIslandCta {
            eyebrow: "Zero-JS Static Build",
            title: "Inspect Build-Time Visual Proofs",
            body: "This build ships 0 B JavaScript and 0 B WebAssembly. Inspect deterministic framebuffer PNG proofs, open the zero-JS Morph Showcase across six screens, or run cargo run --bin srx-gui -- gates --json locally.",
            primary_href: &resolver.href("/proofs/"),
            primary_label: "Inspect 0 B JS Visual Proofs",
            secondary_href: Some(&resolver.href("/showcase/")),
            secondary_label: Some("Open Morph Showcase"),
            badges: &[
                NxBadge {
                    label: "0 B JS",
                    tone: NxTone::Ok,
                },
                NxBadge {
                    label: "0 B WASM",
                    tone: NxTone::Info,
                },
                NxBadge {
                    label: &gates_badge,
                    tone: NxTone::Accent,
                },
            ],
        })
    };

    format!(
        "<div class=\"reveal-card nx-section\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">STANDARDIZED RENDER PIPELINE</div><h2>Trace One Frame From .sn Layout to StranglerSeam</h2><p class=\"muted\">Shared Tantrh zero-JavaScript render stepper across sharbh.dev, prangri.dev, shulni.dev, and mandrh.dev.</p></div></div>\n\
{stepper}\n</div>\n\
<div class=\"reveal-card nx-section\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">HEAD-TO-HEAD COMPARISON</div><h2>Heavy WebView / Qt vs. Prangri Native</h2><p class=\"muted\">Toggle Split, Electron / Qt, or Prangri Target to inspect footprint, license, and defense trade-offs.</p></div></div>\n\
{compare}\n{gauges}\n</div>\n\
<div class=\"reveal-card nx-section\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">PLAIN-ENGLISH FAQ</div><h2>Key Toolkit Questions</h2></div></div>\n\
{faq}\n{island}\n</div>\n"
    )
}

fn find_proof<'a>(proofs: &'a ProofBundle, id: &str) -> Option<&'a ProofArtifact> {
    proofs.artifacts.iter().find(|p| p.id == id)
}

fn render_home(
    data: &SiteData,
    proofs: &ProofBundle,
    _target: SiteTarget,
    island_enabled: bool,
    resolver: &UrlResolver,
) -> String {
    let gates_passed = proofs.gate_report.gates.iter().filter(|g| g.passed).count();
    let gates_total = proofs.gate_report.gates.len();
    let zero_dep_crates = data.crates.iter().filter(|c| c.external_deps == 0).count();
    let wave2_count = data.wave2_modules.len();
    let wave3_count = data.wave3_packages.len();
    let total_sn_modules = wave2_count + wave3_count;
    let wave3_code_list = data
        .wave3_packages
        .iter()
        .map(|p| format!("<code>{}</code>", html_escape(p)))
        .collect::<Vec<_>>()
        .join(", ");
    let (hero_second_href, hero_second_label) = if island_enabled {
        (resolver.href("/play/studio/"), "Launch Live Studio")
    } else {
        (resolver.href("/showcase/"), "Open Morph Showcase")
    };
    let studio_card_body = if island_enabled {
        format!(
            "Inspect zero-JS adaptive tiers on <a href=\"{}\">/showcase/</a> or launch the SRI-pinned <code>pn-island</code> studio on <a href=\"{}\">/play/studio/</a> (&le; 120 KiB gzip WASM, 0 Hz idle).",
            html_escape(&resolver.href("/showcase/")),
            html_escape(&resolver.href("/play/studio/")),
        )
    } else {
        format!(
            "Inspect zero-JS adaptive tiers on <a href=\"{}\">/showcase/</a> or deterministic 0 B JS / 0 B WASM framebuffer PNG proofs on <a href=\"{}\">/proofs/</a>.",
            html_escape(&resolver.href("/showcase/")),
            html_escape(&resolver.href("/proofs/")),
        )
    };
    let active_docs = data.design_docs.iter().filter(|d| !d.is_superseded).count()
        + data.spec_docs.len()
        + data.adr_docs.len()
        + data.principle_docs.len()
        + data.feature_docs.len()
        + data.brand_docs.len()
        + data.dossier_docs.len()
        + data.research_docs.len()
        + data.learn_docs.len()
        + data.plan_docs.len()
        + data.guide_docs.len();

    let c8_dark = find_proof(proofs, "c8-dark");
    let c8_cvd = find_proof(proofs, "c8-cvd");
    let rgb565 = find_proof(proofs, "rgb565-dark");
    let wb_overlay = find_proof(proofs, "wb-overlay");

    let stage_proof_img = match c8_dark {
        Some(p) => format!(
            "<img class=\"proof-img\" src=\"{}\" alt=\"{}\" width=\"{}\" height=\"{}\">\
<div class=\"term-controls\"><span>{} &middot; {} bytes &middot; FNV-1a <code>{}</code></span><a href=\"{}\">All Proofs</a></div>",
            html_escape(&resolver.asset(&p.rel_asset)),
            html_escape(p.alt),
            p.width,
            p.height,
            html_escape(p.producer),
            p.bytes,
            html_escape(&p.fnv1a64),
            html_escape(&resolver.href("/proofs/")),
        ),
        None => String::new(),
    };

    let featured_panels = [
        ("pf-1", c8_dark, "C8 Dark"),
        ("pf-2", c8_cvd, "C8 CVD-Safe"),
        ("pf-3", rgb565, "RGB565 Fallback"),
        ("pf-4", wb_overlay, "SafetyModal Band 2"),
    ];
    let mut pf_radios = String::new();
    let mut pf_tabs = String::new();
    let mut pf_panes = String::new();
    for (idx, (id, art_opt, label)) in featured_panels.iter().enumerate() {
        let checked = if idx == 0 { " checked" } else { "" };
        pf_radios.push_str(&format!(
            "<input class=\"state-input\" type=\"radio\" name=\"pf\" id=\"{id}\"{checked}>"
        ));
        pf_tabs.push_str(&format!(
            "<label class=\"pn-tab\" for=\"{id}\">{label}</label>"
        ));
        if let Some(p) = art_opt {
            pf_panes.push_str(&format!(
                "<div class=\"pf-pane pf-pane-{}\">\
<div class=\"proof-frame\"><img class=\"proof-img\" src=\"{}\" alt=\"{}\" width=\"{}\" height=\"{}\" loading=\"lazy\"></div>\
<div class=\"proof-meta\"><span><strong>{}</strong> &middot; {}</span><span>{} &times; {} &middot; {} B &middot; <code>{}</code></span></div>\
<p class=\"muted\">{}</p></div>",
                idx + 1,
                html_escape(&resolver.asset(&p.rel_asset)),
                html_escape(p.alt),
                p.width,
                p.height,
                html_escape(p.title),
                html_escape(p.format_label),
                p.width,
                p.height,
                p.bytes,
                html_escape(&p.fnv1a64),
                html_escape(p.caption),
            ));
        }
    }

    let lockups_href_raw = format!("{}#lockups", resolver.href("/brand/"));

    format!(
        "<section class=\"home-band\" data-band=\"1\">\n\
<div class=\"hero-band\"><div class=\"hero-bg\" aria-hidden=\"true\"></div>\n\
<div class=\"apple-hero\">\n\
{}\
<div class=\"hero-badge\">PRANGRI &middot; SHULNI UI TOOLKIT &middot; <span class=\"hero-ver\">v{}</span> &middot; 6 SCREENS</div>\n\
<h1 class=\"clip-title\"><span class=\"gradient-text\">Render Shulni UI on desktop, web, mobile, tablet, TV, and SBC.</span></h1>\n\
<p class=\"lead\">Build fast, hostile-input-hardened Shulni interfaces for desktop, web, mobile, tablet, TV, and 512 MiB SBCs under Apache-2.0.</p>\n\
<div class=\"btn-row\">\
<a class=\"btn btn-primary\" href=\"{}\">{} Inspect Live Proofs {}</a>\
<a class=\"btn\" href=\"{}\">{} {hero_second_label}</a>\
</div>\n\
<div class=\"apple-hero-stage forge-beam\"><div class=\"stage-shell\">\
<input class=\"state-input\" type=\"radio\" name=\"wb\" id=\"wb-1\" checked>\
<input class=\"state-input\" type=\"radio\" name=\"wb\" id=\"wb-4\">\
<input class=\"state-input\" type=\"radio\" name=\"wb\" id=\"wb-2\">\
<input class=\"state-input\" type=\"radio\" name=\"wb\" id=\"wb-3\">\
<div class=\"stage-topbar\">\
<div class=\"stage-meta\"><div class=\"stage-dots\" aria-hidden=\"true\"><span class=\"stage-dot stage-dot--r\"></span><span class=\"stage-dot stage-dot--y\"></span><span class=\"stage-dot stage-dot--g\"></span></div><div class=\"cli-strip\" aria-label=\"Quick verification command\"><span class=\"cli-strip-label\">CLI</span><code class=\"cli-cmd\">cargo xtask gates check</code></div></div>\
<div class=\"stage-tabs\">\
<label class=\"stage-tab\" for=\"wb-1\">Live Proof Frame</label>\
<label class=\"stage-tab\" for=\"wb-4\">48-State CVD Lab</label>\
<label class=\"stage-tab\" for=\"wb-2\">StranglerSeam</label>\
<label class=\"stage-tab\" for=\"wb-3\">{gates_total}-Gate Verify</label>\
</div></div>\
<div class=\"stage-panes\">\
<div class=\"stage-pane stage-pane-1\">{stage_proof_img}</div>\
<div class=\"stage-pane stage-pane-4\"><div class=\"cvd-lab\">\
<input class=\"cvd-radio\" type=\"radio\" name=\"cvd-sim\" id=\"cvd-mode-norm\" checked>\
<input class=\"cvd-radio\" type=\"radio\" name=\"cvd-sim\" id=\"cvd-mode-protan\">\
<input class=\"cvd-radio\" type=\"radio\" name=\"cvd-sim\" id=\"cvd-mode-deutan\">\
<input class=\"cvd-radio\" type=\"radio\" name=\"cvd-sim\" id=\"cvd-mode-tritan\">\
<div class=\"cvd-bar\"><div class=\"cvd-pills\" role=\"group\" aria-label=\"Color vision deficiency simulator\">\
<label class=\"cvd-pill\" for=\"cvd-mode-norm\">Standard</label>\
<label class=\"cvd-pill\" for=\"cvd-mode-protan\">Protan</label>\
<label class=\"cvd-pill\" for=\"cvd-mode-deutan\">Deutan</label>\
<label class=\"cvd-pill\" for=\"cvd-mode-tritan\">Tritan</label>\
</div><button type=\"button\" class=\"btn btn-sm\" popovertarget=\"pop-g13-proof\">Contrast Proof</button></div>\
<div class=\"cvd-swatches\">\
<div class=\"cvd-chip cvd-chip--ok\"><span class=\"cvd-chip-tag\">[OK] SOLID</span><span class=\"cvd-chip-desc\">Checks pass</span></div>\
<div class=\"cvd-chip cvd-chip--warn\"><span class=\"cvd-chip-tag\">[WARN] DASHED</span><span class=\"cvd-chip-desc\">Review required</span></div>\
<div class=\"cvd-chip cvd-chip--fail\"><span class=\"cvd-chip-tag\">[BLOCK] THICK</span><span class=\"cvd-chip-desc\">Policy blocked</span></div>\
<div class=\"cvd-chip cvd-chip--cap\"><span class=\"cvd-chip-tag\">[LOCK] DOUBLE</span><span class=\"cvd-chip-desc\">Safety capsule</span></div>\
</div>\
<div class=\"cvd-note\">Build-time audit: {} states &middot; min fg {:.2}:1 &middot; min capsule {:.2}:1 (shape + text redundancy always on)</div>\
<div id=\"pop-g13-proof\" class=\"proof-popover\" popover>\
<div class=\"pop-head\"><strong>How 48-State Contrast Proof Works</strong><button type=\"button\" class=\"pop-close\" popovertarget=\"pop-g13-proof\" popovertargetaction=\"hide\">Esc</button></div>\
<p>Every theme is checked across light, dark, high-contrast, and color-blindness simulations at build time. Status states pair distinct border patterns and short text labels with hue so no cue relies on color alone.</p>\
</div></div></div>\
<div class=\"stage-pane stage-pane-2\">{}</div>\
<div class=\"stage-pane stage-pane-3\"><div class=\"term-cinema\">\
<span class=\"tc-line\"><span class=\"syn-fn\">$ cargo</span> run --bin srx-gui -- gates --json</span>\
<span class=\"tc-line tc-ok\">[PASS] all_passed=true &middot; {gates_passed}/{gates_total} gates verified during this site build</span>\
<span class=\"tc-line tc-info\">[G13] states_checked={} &middot; min_fg={:.2}:1 &middot; min_capsule={:.2}:1</span>\
<span class=\"tc-line tc-dim\">[G14] probes/sbc/main.c = {} LOC (cap &lt;= 300) &middot; ABI v{}</span>\
<span class=\"tc-line tc-warn\">[NOTE] Site executed pure-CPU oracle crates directly; zero mocked numbers.</span>\
</div><div class=\"term-controls\"><span>Build-time output from pn-shell::run_all_gates()</span><a href=\"{}\">Gate Ledger</a></div></div>\
</div></div></div>\n\
</div>\n\
<div class=\"hero-lanes\" aria-label=\"Target lanes and docs\">\
<a class=\"hero-lane-chip\" href=\"{}\">Read Docs ({active_docs})</a>\
<span class=\"hero-lane-chip\">Build-Verified &middot; v{ver} Pre-GA</span>\
<span class=\"hero-lane-chip\">0 B JS &middot; 0 B telemetry &middot; 0 B third-party JS</span>\
<span class=\"hero-lane-chip\">Source build: requires Rust toolchain</span>\
</div>\n\
<p class=\"muted hero-sublink\"><a href=\"{}\">Explore Shulni &amp; Crates &rarr;</a></p>\n\
</div>\n\
<div class=\"telemetry-rail\"><div class=\"rail-grid\">\
<div class=\"rail-cell\"><span class=\"rail-num\">6</span><span class=\"rail-lbl\">Target Screens</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{total_sn_modules}</span><span class=\"rail-lbl\">Shulni UI Modules</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{gates_passed}/{gates_total}</span><span class=\"rail-lbl\">Pure-CPU Oracle Verified; Hardware G14 Planned</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">CVD Contrast States</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">&le;32 MiB</span><span class=\"rail-lbl\">SBC Target RSS</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">Apache-2.0</span><span class=\"rail-lbl\">Zero Royalties</span></div>\
</div></div>\n\
<details class=\"proof-receipt\">\
<summary><span>Build-Verified Proof Receipt &middot; {gates_passed}/{gates_total} gates &middot; {cvd_states} CVD states</span><span class=\"status-pill status-pill--ok\">Pure-CPU Oracle</span></summary>\
<div class=\"proof-receipt-body\">\
<p>This site build runs the pure-CPU oracle crates directly and records every framebuffer PNG proof, gate result, and contrast ratio without mocks.</p>\
<div class=\"proof-receipt-links\"><a href=\"{proofs_href}\">Proofs &amp; Gate Ledger {arrow_r}</a><a href=\"{crates_href}\">Crate Matrix ({zero_dep_crates} zero-dep) {arrow_r}</a><a href=\"{docs_href}\">Architecture Docs ({active_docs}) {arrow_r}</a></div>\
</div>\
</details>\n\
</section>\n\
<section class=\"home-band\" data-band=\"2\">\n\
<div class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">WHY PRANGRI</div><h2>Built Without Bloat or Royalty Traps</h2><p class=\"muted\">Every number below marks <code>Target</code> vs. <code>Measured</code> per our honesty contract.</p></div><a class=\"btn\" href=\"{}\">GTM &amp; TCO {}</a></div>\n\
<div class=\"table-scroll\"><table><thead><tr><th>Toolkit</th><th>License / Embedded Trap</th><th>Idle Memory</th><th>Web Strategy</th><th>Hostile-Input Defense</th></tr></thead><tbody>\
<tr><td><strong>Prangri (<code>pn</code>)</strong></td><td><span class=\"status-pill status-pill--ok\">Apache-2.0</span> Zero royalties</td><td>&le;32 MiB SBC; &le;180 MiB Desktop (<code>Target</code>)</td><td>Zero-<code>wgpu</code> WGSL + Canvas2D (&le;2.0 MiB gzip, <code>Target</code>)</td><td>Clipboard quarantine &amp; unspoofable Safety Capsules</td></tr>\
<tr><td>Electron</td><td><code>MIT</code> (large dep tree)</td><td>741&ndash;2,397 MiB (<code>Measured</code>)</td><td>Native Chromium</td><td>Shared DOM/WebView CVE surface</td></tr>\
<tr><td>Slint</td><td>GPLv3 / mandatory embedded license</td><td>&lt;300 KiB MCU (<code>Measured</code> vendor)</td><td><code>wasm32</code> canvas</td><td>App-level responsibility</td></tr>\
<tr><td>Qt / QML</td><td>GPL / LGPL / commercial seats</td><td>Tens of MiB + C++/JS runtime</td><td>Heavy Qt WASM payload</td><td>App-level responsibility</td></tr>\
<tr><td>GPUI (Zed)</td><td><code>Apache-2.0</code></td><td>176&ndash;234 MiB Desktop (<code>Measured</code>)</td><td>~23 MB compressed WASM (reported)</td><td>App-level responsibility</td></tr>\
<tr><td>LVGL 9</td><td><code>MIT</code> (unsafe C memory)</td><td>64&ndash;512 KiB MCU (<code>Measured</code> vendor)</td><td>Emscripten demo only</td><td>Manual C bounds &amp; safety</td></tr>\
</tbody></table></div>\n\
</div>\n\
<div class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">SIX SCREENS, ONE CORE</div><h2>Six Screens, One Shulni Core</h2><p class=\"muted\">One arena-safe <code>.sn</code> UI core renders behind thin native OS, GPU, IME, and ARIA leaves.</p></div><a class=\"btn\" href=\"{}\">ADR-0004 {}</a></div>\n\
<div class=\"grid grid-3\">\
<div class=\"card\"><div class=\"eyebrow\">TARGET &le;32 MiB RSS</div><h3>512 MiB SBC</h3><p class=\"muted\">KMS/DRM blitter, C8 PLTE / RGB565 quantization, and clean-room 8&times;16 font ROM with zero GPU driver required.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">TARGET &le;180 MiB PSS</div><h3>120 Hz Desktop</h3><p class=\"muted\">3-band compositor, LRU vector tile cache, 0 Hz dormant idle, and keystroke isolation behind <code>StranglerSeam</code>.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">TARGET &le;2.0 MiB GZIP</div><h3>Thin Web</h3><p class=\"muted\">Zero-<code>wgpu</code> static WGSL GlyphGrid with Canvas2D failover, native DOM IME/ARIA, and strict CSP airlocks.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">TOUCH &ge;44 PT</div><h3>Mobile</h3><p class=\"muted\">Compact single-pane reflow, native system typography (0 B bundled fonts), and high-contrast focus targets.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">ADAPTIVE SPLIT</div><h3>Tablet</h3><p class=\"muted\">Integer Flex/Split trees, virtual viewports, and zero-reentrant <code>UiIntent</code> queues for touch and keyboard.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">10-FOOT &ge;64 PT</div><h3>TV Kiosk</h3><p class=\"muted\">Read-only <code>NormalizedTileGrid</code> with D-pad focus rings and WCAG 2.1.2 focus-trap escape.</p></div>\
</div>\n\
</div>\n\
</section>\n\
<section class=\"home-band\" data-band=\"3\">\n\
<div class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">VERIFIED TOOLKIT CAPABILITIES</div><h2>Four Pillars Shipping on main</h2><p class=\"muted\">Every claim links to tracked modules, automated gates, or pure-Rust xtask checks.</p></div><a class=\"btn\" href=\"{crates_href}\">Explore Crates {arrow_r}</a></div>\n\
<div class=\"grid grid-2\">\
<div class=\"card\"><div class=\"eyebrow\">WAVE 2 &amp; WAVE 3 &middot; .SN CORE</div><h3>{wave2_count} Wave 2 + {wave3_count} Wave 3 Packages</h3><p class=\"muted\">Compiled Shulni modules ({total_sn_modules} total) pair with the 120 Hz <code>pn-ffi</code> dual-run leaf and {gates_passed}/{gates_total} passing verification gates.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">ADR-0007 &middot; SAFETYMODAL</div><h3>Four Posture &amp; Quarantine Views</h3><p class=\"muted\">Ships <code>AirgapViewModel</code> with <code>AirgapReceiptPrompt</code>, <code>ProximityPairingSheet</code> with <code>DtnSpoolHudView</code>, optical <code>SyncFrontier</code> QR with <code>CameraGuard32</code>, and <code>LaneBQuarantineView</code>.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">SUPPLY CHAIN &middot; ABI LOCK</div><h3><code>ADR-0008</code>, Shadow Cutover &amp; 10 Fuzz Targets</h3><p class=\"muted\"><code>pn-ffi</code> drives <code>srx-sbc</code>/<code>srx-gui</code> shadow cutover behind <code>SRX_CORE_BACKEND</code>, ships 3-OS <code>OsLeafBridge</code>, and passes 10 adversarial fuzz-smoke boundaries plus <code>abi check</code> and <code>sbom --check</code>.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">HIT-TESTING &amp; ADAPTIVE FIDELITY</div><h3><code>ADR-0011</code> / <code>ADR-0012</code> &amp; Studio</h3><p class=\"muted\">Band 2 <code>OverlayDispatcher</code> hit-testing, allocation-free <code>F0</code>&ndash;<code>F4</code> adaptive fidelity with native VRR pacer (<code>G17</code>/<code>G18</code>), and <code>Apache-2.0</code> <code>srx-icons</code> IR. {studio_card_body}</p></div>\
</div>\n\
</div>\n\
<div class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">BUILD MATURITY LEDGER</div><h2>What Ships Today (v{}) vs. Roadmap</h2></div><a class=\"btn\" href=\"{}\">Crate Specs {}</a></div>\n\
<div class=\"table-scroll\"><table><thead><tr><th>Capability</th><th>Status</th><th>Details</th></tr></thead><tbody>\
<tr><td>Shulni Core (Wave 2 &amp; Wave 3)</td><td><span class=\"status-pill status-pill--ok\">Ships Today</span></td><td>{wave2_count} Wave 2 <code>.sn</code> modules (<code>sbc</code>..<code>slab</code>), {wave3_count} Wave 3 multi-module packages ({wave3_code_list}), and 120 Hz <code>pn-ffi</code> dual-run leaf</td></tr>\
<tr><td>Differential Verification Oracle</td><td><span class=\"status-pill status-pill--ok\">Ships Today</span></td><td>{zero_dep_crates} zero-dependency Rust crates (<code>#![forbid(unsafe_code)]</code>) enforcing {gates_passed}/{gates_total} automated gates and pixeldiff checks</td></tr>\
<tr><td>SBC Framebuffer &amp; G13 Contrast</td><td><span class=\"status-pill status-pill--ok\">Ships Today</span></td><td><code>wave2/sbc/sbc.sn</code> + <code>pn-sbc</code> blitter, Apache-2.0 8&times;16 font ROM, and 48-state <code>RGB565</code>/<code>C8</code> CVD contrast audit</td></tr>\
<tr><td>Zero-wgpu Web Adapter (<code>pn-web</code>)</td><td><span class=\"status-pill status-pill--ok\">Ships Today</span></td><td>Static WGSL <code>GlyphGrid</code> + <code>Canvas2D</code> failover, DOM IME/ARIA bridge, hostile-HTML sanitizer, and &le;2.0 MiB gzip target</td></tr>\
<tr><td>OS Leaf, Fuzz &amp; Hardening (<code>ADR-0006</code>/<code>0008</code>)</td><td><span class=\"status-pill status-pill--ok\">Ships Today</span></td><td>Unified 3-OS <code>OsLeafBridge</code>, <code>srx-sbc</code>/<code>srx-gui</code> shadow cutover, 10 adversarial fuzz-smoke boundaries (<code>display_list_compositor</code>, <code>replay_snapshot_json</code>), and BiDi/control stripping (<code>Pure-CPU Oracle Verified</code>)</td></tr>\
<tr><td>Hit-Testing &amp; Fidelity (<code>ADR-0011</code>/<code>0012</code>)</td><td><span class=\"status-pill status-pill--ok\">Ships Today</span></td><td>Band 2 <code>OverlayDispatcher</code> hit-testing, <code>.srx/shulni.lock</code>, <code>F0</code>&ndash;<code>F4</code> adaptive fidelity, <code>SealedSafety</code>, native VRR pacer (<code>G17</code>/<code>G18</code>, <code>PN-F-037</code>), and <code>Apache-2.0</code> <code>srx-icons</code> IR</td></tr>\n\
<tr><td>Physical Hardware &amp; Replay Hosts</td><td><span class=\"status-pill status-pill--info\">Roadmap (Target)</span></td><td>Physical Pi Zero 2 W <code>G14</code> harness, <code>PN-F-033</code> <code>dump-state</code>/<code>replay</code>, and <code>W1</code>&ndash;<code>W5</code> graduation behind <code>StranglerSeam</code></td></tr>\
</tbody></table></div>\n\
<details class=\"proof-receipt\">\
<summary><span>Verification Receipt &middot; Workspace Crates, ABI Lock, and SBOM Checks</span><span class=\"status-pill status-pill--info\">Pre-GA v{ver}</span></summary>\
<div class=\"proof-receipt-body\">\
<p>Inspect tracked crate counts, fuzz-smoke boundaries, and pure-Rust verification commands across canonical subpages. Physical Pi Zero 2 W hardware checks remain on the roadmap.</p>\
<div class=\"proof-receipt-links\"><a href=\"{crates_href}\">Explore Crates {arrow_r}</a><a href=\"{proofs_href}\">Inspect Proofs {arrow_r}</a><a href=\"{docs_href}\">Read Docs {arrow_r}</a></div>\
</div>\
</details>\n\
</div>\n\
</section>\n\
<section class=\"home-band\" data-band=\"4\">\n\
<div class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">TANTRH</div><h2>Four Repositories, Clear Boundaries</h2></div><div class=\"btn-row\"><a class=\"btn\" href=\"{}\">Wordmark Lockups</a><a class=\"btn\" href=\"{}\">Glossary {}</a></div></div>\n\
<div class=\"home-brand-showcase\">\
<figure class=\"media-frame\"><a href=\"{brand_href}\"><img src=\"{foundry_url}\" alt=\"Prangri Hybrid Wave 5 sapphire cobra foundry sculpture\" width=\"1344\" height=\"756\" loading=\"lazy\"></a><figcaption class=\"media-caption\"><span>Indranila Foundry &middot; Hybrid Wave 5 + Cobra</span><a href=\"{brand_href}\">Brand Studio &rarr;</a></figcaption></figure>\
<figure class=\"media-frame media-frame--lockup\"><a href=\"{lockups_href}\"><img class=\"svg-dark\" src=\"{lockup_dark_url}\" alt=\"Prangri horizontal wordmark lockup\" width=\"520\" height=\"128\" loading=\"lazy\"><img class=\"svg-light\" src=\"{lockup_light_url}\" alt=\"Prangri horizontal wordmark lockup\" width=\"520\" height=\"128\" loading=\"lazy\"></a><figcaption class=\"media-caption\"><span>Wordmark Lockup &middot; Light / Dark</span><a href=\"{lockups_href}\">Download SVG &rarr;</a></figcaption></figure>\
</div>\n\
<div class=\"grid grid-2\">\
<a class=\"card-link\" href=\"https://sharbh.dev/\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">HOST ADE &middot; sr / srx</div><h3>Sharbh</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">sharbh.dev {}</span></a>\
<div class=\"card card--active\"><div><div class=\"eyebrow\">UI TOOLKIT &middot; pn (You Are Here)</div><h3>Prangri</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">prangri.dev</span></div>\
<a class=\"card-link\" href=\"https://shulni.dev/\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">LANGUAGE &middot; sn / .sn</div><h3>Shulni</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">shulni.dev {}</span></a>\
<a class=\"card-link\" href=\"https://mandrh.dev/\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">OS SUBSTRATE &middot; mn</div><h3>Mandrh</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">mandrh.dev {}</span></a>\
</div>\n\
</div>\n\
<div class=\"stack-stage\">\n\
<input class=\"pn-plane-radio\" type=\"radio\" name=\"pn-plane\" id=\"pn-plane-1\">\
<input class=\"pn-plane-radio\" type=\"radio\" name=\"pn-plane\" id=\"pn-plane-2\">\
<input class=\"pn-plane-radio\" type=\"radio\" name=\"pn-plane\" id=\"pn-plane-3\" checked>\
<input class=\"pn-plane-radio\" type=\"radio\" name=\"pn-plane\" id=\"pn-plane-4\">\
<div class=\"stack-sticky\">\
<div>\
<div class=\"eyebrow\">LAYERED ARCHITECTURE</div>\
<h2>Shulni Core, Thin Native Leaves, One Seam</h2>\
<p class=\"lead\">Pure UI logic compiles from Shulni behind a flat-slab C11 ABI (<code>pn-ffi</code>). Scroll to expand the stack, or click any layer to inspect its contract.</p>\
<div class=\"game-meta\"><label class=\"status-pill status-pill--ok\" for=\"pn-plane-1\">Layer 1 &middot; Shulni Core</label><label class=\"status-pill status-pill--warn\" for=\"pn-plane-2\">Layer 2 &middot; Boundary</label><label class=\"status-pill status-pill--info\" for=\"pn-plane-3\">Layer 3 &middot; 3-Band Render</label><label class=\"status-pill status-pill--accent\" for=\"pn-plane-4\">Layer 4 &middot; Seam &amp; Gates</label></div>\
<div class=\"plane-inspector\">\
<div class=\"plane-detail plane-detail-1\"><strong>Layer 01 &middot; Shulni Core</strong><p>Holds widget layout, state transitions, and integer flex math compiled once with zero heap surprises.</p></div>\
<div class=\"plane-detail plane-detail-2\"><strong>Layer 02 &middot; Hostile-Input Boundary</strong><p>Quarantines clipboard pastes, sanitizes control characters, and locks Safety Capsules away from untrusted text.</p></div>\
<div class=\"plane-detail plane-detail-3\"><strong>Layer 03 &middot; 3-Band Compositor</strong><p>Draws dirty tiles only for 0 Hz idle on desktop and 512 MiB SBCs with quantized C8/RGB565 palettes.</p></div>\
<div class=\"plane-detail plane-detail-4\"><strong>Layer 04 &middot; Native Seam &amp; Verification</strong><p>Connects thin OS, GPU, IME, and screen-reader leaves verified by {zero_dep_crates} zero-dependency Rust oracle crates.</p></div>\
</div>\
</div>\
<div class=\"stack-scene\"><div class=\"stack-iso\">\
<label class=\"stack-layer stack-l1\" for=\"pn-plane-1\"><span class=\"stack-tag\">LAYER 01 &middot; SHULNI</span><span class=\"stack-title\">wave2 + wave3 .sn &middot; Flat-Slab ABI</span></label>\
<label class=\"stack-layer stack-l2\" for=\"pn-plane-2\"><span class=\"stack-tag\">LAYER 02 &middot; BOUNDARY</span><span class=\"stack-title\">pn-platform &middot; Quarantine &middot; SHM</span></label>\
<label class=\"stack-layer stack-l3\" for=\"pn-plane-3\"><span class=\"stack-tag\">LAYER 03 &middot; RENDER</span><span class=\"stack-title\">pn-core &middot; pn-render &middot; 3-Band</span></label>\
<label class=\"stack-layer stack-l4\" for=\"pn-plane-4\"><span class=\"stack-tag\">LAYER 04 &middot; SEAM</span><span class=\"stack-title\">pn-seam &middot; pn-ffi &middot; {gates_total} Gates</span></label>\
</div></div>\
</div>\n\
</div>\n\
<div id=\"featured-proofs\" class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">{} BUILD-TIME DOGFOODED OUTPUT</div><h2>Inspect Real Pixels (Zero JavaScript)</h2><p class=\"muted\">Toggle discrete witness frames generated by <code>pn-sbc</code>, <code>pn-diff</code>, and <code>pn-shell</code> during this build.</p></div><a class=\"btn\" href=\"{}\">All {} Specimens {}</a></div>\n\
<div class=\"micro-pg\">{pf_radios}<div class=\"pn-tabs\">{pf_tabs}</div><div class=\"pf-panels\">{pf_panes}</div></div>\n\
</div>\n\
{nx_sections}\
</section>\n\
<section class=\"home-band reveal-card\" data-band=\"5\">\n\
<div class=\"card\">\
<div class=\"section-head section-head--tight\"><div><div class=\"eyebrow\">VERIFY LOCALLY</div><h2>Reproduce Every Proof on Your Machine</h2><p class=\"muted\">Run the workspace tests, {gates_total}-gate runner, and static site generator with zero Node or npm tools.</p></div><a class=\"btn btn-primary\" href=\"{REPO_URL}\" rel=\"noopener noreferrer\">GitHub Source {}</a></div>\
<div class=\"code-frame cli-card\"><div class=\"code-head\"><span class=\"code-lang\">shell</span><span class=\"cli-hint\">Click command to select</span></div>\
<pre><code><span class=\"cli-line\"><span class=\"cli-cmd\">git clone https://github.com/Tantrh/prangri.git &amp;&amp; cd prangri</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">cargo test --workspace &amp;&amp; cargo run --bin srx-gui -- gates --json</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">cargo xtask abi check &amp;&amp; cargo xtask sbom --check &amp;&amp; cargo xtask site check</span></span></code></pre></div>\
</div>\n\
</section>\n",
        format_args!(
            "<img class=\"hero-mark\" src=\"{}\" alt=\"Prangri 3D Foundry emblem\" width=\"72\" height=\"72\">",
            html_escape(&resolver.asset("brand/icon.jpg")),
        ),
        html_escape(&data.version),
        html_escape(&resolver.href("/proofs/")),
        icon("eye"),
        icon("arrow-right"),
        html_escape(&hero_second_href),
        icon("zap"),
        proofs.g13_audit.states_checked,
        proofs.g13_audit.min_fg_canvas_ratio,
        proofs.g13_audit.min_capsule_ratio,
        render_strangler_seam_svg(),
        proofs.g13_audit.states_checked,
        proofs.g13_audit.min_fg_canvas_ratio,
        proofs.g13_audit.min_capsule_ratio,
        data.probe_c_loc,
        html_escape(&data.abi_version),
        html_escape(&resolver.href("/proofs/")),
        html_escape(&resolver.href("/docs/")),
        html_escape(&resolver.href("/crates/")),
        proofs.g13_audit.states_checked,
        html_escape(&resolver.href("/docs/design/gtm/")),
        icon("arrow-right"),
        html_escape(&resolver.href("/docs/adr/0004-shulni-evolution/")),
        icon("arrow-right"),
        html_escape(&data.version),
        html_escape(&resolver.href("/crates/")),
        icon("arrow-right"),
        html_escape(&resolver.href("/brand/#lockups")),
        html_escape(&resolver.href("/glossary/")),
        icon("arrow-right"),
        html_escape(&data.narrative.trinity_sharbh),
        icon("arrow-right"),
        html_escape(&data.narrative.trinity_prangri),
        html_escape(&data.narrative.trinity_shulni),
        icon("arrow-right"),
        html_escape(&data.narrative.trinity_mandrh),
        icon("arrow-right"),
        icon("sparkles"),
        html_escape(&resolver.href("/proofs/")),
        proofs.artifacts.len(),
        icon("arrow-right"),
        icon("arrow-right"),
        nx_sections = render_prangri_nx_sections(
            gates_passed,
            gates_total,
            proofs.g13_audit.states_checked,
            island_enabled,
            resolver,
        ),
        crates_href = html_escape(&resolver.href("/crates/")),
        proofs_href = html_escape(&resolver.href("/proofs/")),
        docs_href = html_escape(&resolver.href("/docs/")),
        ver = html_escape(&data.version),
        cvd_states = proofs.g13_audit.states_checked,
        brand_href = html_escape(&resolver.href("/brand/")),
        lockups_href = html_escape(&lockups_href_raw),
        foundry_url = html_escape(&resolver.asset("brand/foundry-hero.jpg")),
        lockup_dark_url = html_escape(&resolver.asset("brand/lockup-dark.svg")),
        lockup_light_url = html_escape(&resolver.asset("brand/lockup-light.svg")),
        arrow_r = icon("arrow-right"),
    )
}

fn render_proofs_page(proofs: &ProofBundle, resolver: &UrlResolver) -> String {
    let g13 = &proofs.g13_audit;
    let gates_passed = proofs.gate_report.gates.iter().filter(|g| g.passed).count();
    let gates_total = proofs.gate_report.gates.len();

    let mut cards = String::new();
    for p in &proofs.artifacts {
        cards.push_str(&format!(
            "<article class=\"card proof-card\">\
<div class=\"eyebrow\">{}</div>\
<h3>{}</h3>\
<div class=\"proof-frame\"><img class=\"proof-img\" src=\"{}\" alt=\"{}\" width=\"{}\" height=\"{}\" loading=\"lazy\"></div>\
<p class=\"muted\">{}</p>\
<div class=\"table-scroll\"><table class=\"mini-table\"><tbody>\
<tr><th>Producer</th><td><code>{}</code></td></tr>\
<tr><th>Dimensions</th><td>{} &times; {} px</td></tr>\
<tr><th>PNG Size</th><td>{} bytes</td></tr>\
<tr><th>FNV-1a Digest</th><td><code>{}</code></td></tr>\
</tbody></table></div>\
</article>\n",
            html_escape(p.format_label),
            html_escape(p.title),
            html_escape(&resolver.asset(&p.rel_asset)),
            html_escape(p.alt),
            p.width,
            p.height,
            html_escape(p.caption),
            html_escape(p.producer),
            p.width,
            p.height,
            p.bytes,
            html_escape(&p.fnv1a64),
        ));
    }

    let mut gate_rows = String::new();
    for g in &proofs.gate_report.gates {
        let pill = if g.passed {
            "<span class=\"status-pill status-pill--ok\">PASS</span>"
        } else {
            "<span class=\"status-pill status-pill--danger\">FAIL</span>"
        };
        gate_rows.push_str(&format!(
            "<tr><td><code>{}</code></td><td>{pill}</td><td>Measured In-Process Gate</td><td>{}</td></tr>\n",
            html_escape(g.id),
            html_escape(&g.detail),
        ));
    }

    let flow_svg = crate::core::nx::render_flow(&crate::core::nx::NxFlow {
        id: "proofs-flow",
        aria_label: "Prangri deterministic proof pipeline",
        nodes: &[
            crate::core::nx::NxFlowNode {
                id: "p-f1",
                eyebrow: "1 · TOKENS",
                title: "48-State Palette",
                sub: "Dark, Light, HC, CVD",
                tone: crate::core::nx::NxTone::Info,
            },
            crate::core::nx::NxFlowNode {
                id: "p-f2",
                eyebrow: "2 · AUDIT",
                title: "APCA + Delta-E",
                sub: "G13 contrast gate",
                tone: crate::core::nx::NxTone::Ok,
            },
            crate::core::nx::NxFlowNode {
                id: "p-f3",
                eyebrow: "3 · COMPOSE",
                title: "3-Band Renderer",
                sub: "C8 PLTE / RGB565",
                tone: crate::core::nx::NxTone::Accent,
            },
            crate::core::nx::NxFlowNode {
                id: "p-f4",
                eyebrow: "4 · VERIFY",
                title: "Pixeldiff Proof",
                sub: "0 Hz deterministic PNG",
                tone: crate::core::nx::NxTone::Ok,
            },
        ],
    });

    format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / Proofs</p>\n\
<div class=\"eyebrow\">{} BUILD-TIME VERIFICATION &amp; REAL FRAMEBUFFERS</div>\n\
<h1>Visual Proofs &amp; Live {gates_total}-Gate Ledger</h1>\n\
<p class=\"lead\">Every PNG below is encoded at build time directly from <code>pn-sbc</code>, <code>pn-diff</code>, <code>pn-render</code>, and <code>pn-shell</code> pixels. Hardware target budgets stay separate from measured in-process gates.</p>\n\
{flow_svg}\
<section class=\"telemetry-rail\"><div class=\"rail-grid\">\
<div class=\"rail-cell\"><span class=\"rail-num\">{gates_passed}/{gates_total}</span><span class=\"rail-lbl\">Gates Passed</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">G13 States</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{:.2}:1</span><span class=\"rail-lbl\">Min Fg Contrast</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{:.2}:1</span><span class=\"rail-lbl\">Min Capsule</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">HC AAA Pass</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">Proof PNGs</span></div>\
</div></section>\n\
<h2>Annotated Framebuffer Specimens</h2>\n\
<div class=\"grid grid-2\">\n{cards}</div>\n\
<h2>Live {gates_total}-Gate Verification Results</h2>\n\
<p class=\"muted\">Generated by <code>pn_shell::run_all_gates()</code> on CPU during this site build. Build fails immediately if any gate reports FAIL.</p>\n\
<div class=\"table-scroll\"><table><thead><tr><th>Gate ID</th><th>Result</th><th>Evidence Type</th><th>Detail</th></tr></thead><tbody>\n{gate_rows}</tbody></table></div>\n\
<h2>Hardware Target Budgets (Pre-Device Targets)</h2>\n\
<p class=\"muted\">Target budgets are separate from in-process CI gates above. Physical 512 MiB SBC timing and GPU frame pacing run outside static site builds.</p>\n\
<div class=\"table-scroll\"><table><thead><tr><th>Surface</th><th>Metric</th><th>Target</th><th>Hard Fail</th></tr></thead><tbody>\
<tr><td>512 MiB SBC (<code>G14</code>)</td><td>Idle VmRSS</td><td>&le; 32 MiB (&le; 24 MiB probe)</td><td>&gt; 32 MiB</td></tr>\
<tr><td>512 MiB SBC (<code>G14</code>)</td><td>Dormant CPU (60 s idle)</td><td>&le; 0.5%, 0 timers</td><td>&gt; 5.0% (stop-loss) or &gt; 0 timers</td></tr>\
<tr><td>512 MiB SBC (<code>G14</code>)</td><td>CPU at 30 Hz flood</td><td>&le; 5.0%</td><td>&gt; 5.0% (stop-loss)</td></tr>\
<tr><td>Native Screens &mdash; Desktop, Mobile, Tablet (<code>W1</code>)</td><td>Idle memory (1440p)</td><td>&le; 180 MiB PSS</td><td>&gt; 250 MiB VmRSS</td></tr>\
<tr><td>Native Screens &mdash; Desktop, Mobile, Tablet (<code>W3</code>)</td><td>Typing latency (120 Hz)</td><td>p50 &le; 8 ms, p99 &le; 12 ms</td><td>p99 &gt; 16.67 ms</td></tr>\
<tr><td>Web Browsers (<code>pn-web</code> / <code>W5</code>)</td><td>Single gzip bundle</td><td>&le; 1.5 MiB</td><td>&gt; 2.0 MiB</td></tr>\
<tr><td>TV Kiosk &amp; 10-Foot UI (<code>VER-SURF-50</code>)</td><td>D-pad focus reachability</td><td>100% SCC + OLED shift</td><td>Any unreachable tile</td></tr>\
</tbody></table></div>\n",
        html_escape(&resolver.href("/")),
        icon("shield"),
        g13.states_checked,
        g13.min_fg_canvas_ratio,
        g13.min_capsule_ratio,
        if g13.hc_aaa_passed { "YES" } else { "NO" },
        proofs.artifacts.len(),
    )
}

fn render_crates_page(data: &SiteData, resolver: &UrlResolver) -> String {
    let mut rows = String::new();
    for c in &data.crates {
        let unsafe_badge = if c.forbids_unsafe {
            "<span class=\"status-pill status-pill--ok\">forbid</span>"
        } else {
            "<span class=\"status-pill status-pill--warn\">review</span>"
        };
        rows.push_str(&format!(
            "<tr><td><a href=\"{REPO_TREE_BASE}/{}\" rel=\"noopener noreferrer\"><code>{}</code></a></td><td>{}</td><td>{}</td><td>{unsafe_badge}</td></tr>\n",
            html_escape(&c.path),
            html_escape(&c.name),
            html_escape(&c.description),
            c.external_deps,
        ));
    }

    let quickstart = "\
<div class=\"code-frame\"><div class=\"code-head\"><span class=\"code-lang\">rust</span><span class=\"code-title\">Minimal pn-sbc Example</span></div>\
<pre><code><span class=\"syn-kw\">use</span> pn_sbc::{PlaneCaps, RiskTier, SbcHost, SbcThemeId, SbcViewModel, WorkspaceKind};\n\
\n\
<span class=\"syn-kw\">fn</span> <span class=\"syn-fn\">main</span>() -&gt; <span class=\"syn-ty\">Result</span>&lt;(), <span class=\"syn-ty\">Box</span>&lt;<span class=\"syn-kw\">dyn</span> std::error::<span class=\"syn-ty\">Error</span>&gt;&gt; {\n\
    <span class=\"syn-kw\">let</span> caps = <span class=\"syn-ty\">PlaneCaps</span> { has_c8: <span class=\"syn-num\">1</span>, has_gamma_lut: <span class=\"syn-num\">1</span> };\n\
    <span class=\"syn-kw\">let mut</span> host = <span class=\"syn-ty\">SbcHost</span>::<span class=\"syn-fn\">new</span>(\n\
        <span class=\"syn-num\">640</span>, <span class=\"syn-num\">360</span>, caps, <span class=\"syn-ty\">SbcThemeId</span>::PrangriDark,\n\
        <span class=\"syn-ty\">WorkspaceKind</span>::IdeFull, <span class=\"syn-ty\">RiskTier</span>::High, <span class=\"syn-kw\">false</span>,\n\
    )?;\n\
    <span class=\"syn-kw\">let</span> vm = <span class=\"syn-ty\">SbcViewModel</span>::<span class=\"syn-fn\">sample_ide</span>(<span class=\"syn-ty\">SbcThemeId</span>::PrangriDark, <span class=\"syn-kw\">false</span>);\n\
    host.<span class=\"syn-fn\">apply_view_model</span>(&amp;vm)?;\n\
    host.<span class=\"syn-fn\">flush_to_idle</span>()?;\n\
    <span class=\"syn-ty\">Ok</span>(())\n\
}</code></pre></div>";

    format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / Crates</p>\n\
<div class=\"eyebrow\">{} PURE-RUST WORKSPACE &middot; ZERO EXTERNAL DEPS IN CORE</div>\n\
<h1>Workspace Crates &amp; SBC ABI</h1>\n\
<p class=\"lead\">All {} runtime crates compile with Edition 2024, resolver 3, and zero external dependencies. Eleven excluded crates (<code>pn-kit</code>, <code>pn-desktop</code>, <code>pn-ffi</code>, <code>pn-site</code>, <code>pn-arcade</code>, <code>pn-arcade-sys</code>, <code>pn-flagship</code>, <code>pn-flagship-sys</code>, <code>pn-island</code>, <code>pn-island-sys</code>, and <code>pn-xtask</code>) stay outside the core workspace.</p>\n\
<div class=\"table-scroll\"><table><thead><tr><th>Crate</th><th>Responsibility</th><th>External Deps</th><th>Unsafe</th></tr></thead><tbody>\n{rows}\
<tr><td><a href=\"{REPO_TREE_BASE}/crates/pn-kit\" rel=\"noopener noreferrer\"><code>pn-kit</code></a></td><td>Safe export facade for the 78-widget catalog, <code>DesignSystem</code>, <code>PnBackendDriver</code> SPI, and optional <code>--features window</code> <code>PnWindow</code>.</td><td>0 (default)</td><td><span class=\"status-pill status-pill--ok\">forbid</span></td></tr>\n\
<tr><td><a href=\"{REPO_TREE_BASE}/crates/pn-desktop\" rel=\"noopener noreferrer\"><code>pn-desktop</code></a></td><td>Desktop window leaf (<code>winit</code>, <code>softbuffer</code>, <code>parley</code>, <code>swash</code>, AccessKit), <code>FirstHourReceipt</code>, and packaged <code>pn-gui</code> binary.</td><td>6</td><td><span class=\"status-pill status-pill--ok\">forbid</span></td></tr>\n\
<tr><td><a href=\"{REPO_TREE_BASE}/crates/pn-ffi\" rel=\"noopener noreferrer\"><code>pn-ffi</code></a></td><td>C11 ABI dual-run leaf (<code>SRX_CORE_BACKEND</code>), 3-OS <code>OsLeafBridge</code>, and fuzz-verified <code>MacOsTextInputClient</code>.</td><td>0</td><td><span class=\"status-pill status-pill--ok\">deny</span></td></tr>\n\
<tr><td><a href=\"{REPO_TREE_BASE}/crates/pn-site\" rel=\"noopener noreferrer\"><code>pn-site</code></a></td><td>Isolated static site generator for prangri.dev (<code>pulldown-cmark</code> + <code>flate2</code> only).</td><td>2</td><td><span class=\"status-pill status-pill--ok\">forbid</span></td></tr>\\
</tbody></table></div>\n\
<h2>Standalone Quickstart</h2>\n\
{quickstart}\n\
<h2>Wave 0 Probe &amp; Wave 2 C11 ABI</h2>\n\
<p class=\"muted\">Source files in <a href=\"{REPO_TREE_BASE}/probes/sbc\" rel=\"noopener noreferrer\"><code>probes/sbc/</code></a> and <a href=\"{REPO_TREE_BASE}/wave2/sbc\" rel=\"noopener noreferrer\"><code>wave2/sbc/</code></a> compile with <code>srx-sn</code> from <a href=\"https://github.com/Tantrh/shulni\" rel=\"noopener noreferrer\">Tantrh/shulni</a>.</p>\n\
<div class=\"grid grid-3\">\
<div class=\"card\"><div class=\"eyebrow\">WAVE 0 PROBE</div><span class=\"mega-stat\">{}</span><p class=\"muted\">Lines in <code>probes/sbc/main.c</code> (strict budget: &le; 300 LOC).</p></div>\
<div class=\"card\"><div class=\"eyebrow\">MODULE SEAM ABI</div><span class=\"mega-stat\">{}</span><p class=\"muted\">Frozen <code>SRX_ABI_VERSION</code> in <code>wave2/sbc/abi/sbc.h</code>.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">STATIC ASSERTS</div><span class=\"mega-stat\">{}</span><p class=\"muted\"><code>typedef struct</code> POD layouts checked in Rust and C11.</p></div>\
</div>\n\
<p class=\"btn-row\"><a class=\"btn\" href=\"{}\">Read SBC Spec {}</a></p>\n",
        html_escape(&resolver.href("/")),
        icon("cpu"),
        data.crates.len(),
        data.probe_c_loc,
        html_escape(&data.abi_version),
        data.abi_struct_count,
        html_escape(&resolver.href("/docs/specs/sbc/")),
        icon("arrow-right"),
    )
}

fn render_docs_hub(data: &SiteData, resolver: &UrlResolver) -> String {
    let active_design: Vec<&DocPage> = data
        .design_docs
        .iter()
        .filter(|d| !d.is_superseded)
        .collect();
    let archived_design: Vec<&DocPage> = data
        .design_docs
        .iter()
        .filter(|d| d.is_superseded)
        .collect();
    let total = active_design.len()
        + data.spec_docs.len()
        + data.adr_docs.len()
        + data.guide_docs.len()
        + data.principle_docs.len()
        + data.feature_docs.len()
        + data.brand_docs.len()
        + data.dossier_docs.len()
        + data.research_docs.len()
        + data.learn_docs.len()
        + data.plan_docs.len();

    let mut cards = String::new();
    let emit_card = |out: &mut String, badge: &str, cat: &str, base: &str, d: &DocPage| {
        out.push_str(&format!(
            "<a class=\"card-link\" data-cat=\"{cat}\" href=\"{}\"><div><div class=\"eyebrow\">{badge} &middot; {}</div><h3>{}</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">Read Doc {}</span></a>\n",
            html_escape(&resolver.href(&format!("{base}/{}/", d.slug))),
            html_escape(&d.status),
            html_escape(&d.title),
            html_escape(&d.summary),
            icon("arrow-right"),
        ));
    };

    for d in &data.principle_docs {
        emit_card(&mut cards, "PRINCIPLE", "principles", "/docs/principles", d);
    }
    for d in &active_design {
        emit_card(&mut cards, "DESIGN", "design", "/docs/design", d);
    }
    for d in &data.spec_docs {
        emit_card(&mut cards, "SPEC", "specs", "/docs/specs", d);
    }
    for d in &data.adr_docs {
        emit_card(&mut cards, "ADR", "adr", "/docs/adr", d);
    }
    for d in &data.feature_docs {
        emit_card(&mut cards, "FEATURE", "features", "/docs/features", d);
    }
    for d in &data.brand_docs {
        emit_card(&mut cards, "BRAND", "brand", "/docs/brand", d);
    }
    for d in &data.dossier_docs {
        emit_card(&mut cards, "DOSSIER", "dossiers", "/docs/dossiers", d);
    }
    for d in &data.research_docs {
        emit_card(&mut cards, "RESEARCH", "research", "/docs/research", d);
    }
    for d in &data.learn_docs {
        emit_card(&mut cards, "LEARN", "learn", "/docs/learn", d);
    }
    for d in &data.plan_docs {
        emit_card(&mut cards, "PLAN", "plan", "/docs/plan", d);
    }
    for d in &data.guide_docs {
        emit_card(&mut cards, "GUIDE", "guides", "/docs/guides", d);
    }

    let mut archived_html = String::new();
    if !archived_design.is_empty() {
        archived_html
            .push_str("<h2>Archived / Superseded Documents</h2>\n<div class=\"grid grid-2\">\n");
        for d in archived_design {
            archived_html.push_str(&format!(
                "<a class=\"card-link\" href=\"{}\"><div><div class=\"eyebrow\">SUPERSEDED</div><h3>{}</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">View Archive {}</span></a>\n",
                html_escape(&resolver.href(&format!("/docs/design/{}/", d.slug))),
                html_escape(&d.title),
                html_escape(&d.status),
                icon("arrow-right"),
            ));
        }
        archived_html.push_str("</div>\n");
    }

    format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / Docs</p>\n\
<div class=\"eyebrow\">{} FULL IN-SITE DOCUMENTATION &middot; {total} ACTIVE PAGES</div>\n\
<h1>Prangri Documentation Hub</h1>\n\
<p class=\"lead\">Every guide, principle, design doc, specification, ADR, feature ledger, brand spec, toolkit dossier, and plan item renders in-site with compiled inline SVG flowcharts, syntax highlighting, and table-of-contents navigation. Links to <code>Tantrh/sharbh</code> and <code>Tantrh/shulni</code> open directly on GitHub.</p>\n\
<div class=\"btn-row docs-search-cta\"><a class=\"btn btn-primary\" href=\"{}\">Search All Corpora {}</a></div>\n\
<div class=\"docs-filter-wrap\">\
<input class=\"state-input\" type=\"radio\" name=\"dc\" id=\"dc-all\" checked>\
<input class=\"state-input\" type=\"radio\" name=\"dc\" id=\"dc-principles\">\
<input class=\"state-input\" type=\"radio\" name=\"dc\" id=\"dc-design\">\
<input class=\"state-input\" type=\"radio\" name=\"dc\" id=\"dc-specs\">\
<input class=\"state-input\" type=\"radio\" name=\"dc\" id=\"dc-adr\">\
<input class=\"state-input\" type=\"radio\" name=\"dc\" id=\"dc-features\">\
<input class=\"state-input\" type=\"radio\" name=\"dc\" id=\"dc-brand\">\
<input class=\"state-input\" type=\"radio\" name=\"dc\" id=\"dc-dossiers\">\
<input class=\"state-input\" type=\"radio\" name=\"dc\" id=\"dc-research\">\
<input class=\"state-input\" type=\"radio\" name=\"dc\" id=\"dc-learn\">\
<input class=\"state-input\" type=\"radio\" name=\"dc\" id=\"dc-plan\">\
<input class=\"state-input\" type=\"radio\" name=\"dc\" id=\"dc-guides\">\
<div class=\"filter-bar\">\
<label class=\"filter-pill\" for=\"dc-all\">All ({total})</label>\
<label class=\"filter-pill\" for=\"dc-principles\">Principles ({})</label>\
<label class=\"filter-pill\" for=\"dc-design\">Design ({})</label>\
<label class=\"filter-pill\" for=\"dc-specs\">Specs ({})</label>\
<label class=\"filter-pill\" for=\"dc-adr\">ADRs ({})</label>\
<label class=\"filter-pill\" for=\"dc-features\">Features ({})</label>\
<label class=\"filter-pill\" for=\"dc-brand\">Brand ({})</label>\
<label class=\"filter-pill\" for=\"dc-dossiers\">Dossiers ({})</label>\
<label class=\"filter-pill\" for=\"dc-research\">Research ({})</label>\
<label class=\"filter-pill\" for=\"dc-learn\">Learn ({})</label>\
<label class=\"filter-pill\" for=\"dc-plan\">Plan ({})</label>\
<label class=\"filter-pill\" for=\"dc-guides\">Guides ({})</label>\
</div>\n\
<div class=\"grid grid-3 docs-grid\">\n{cards}</div>\n\
</div>\n\
{archived_html}",
        html_escape(&resolver.href("/")),
        icon("book-open"),
        html_escape(&resolver.href("/docs/search/")),
        icon("arrow-right"),
        data.principle_docs.len(),
        active_design.len(),
        data.spec_docs.len(),
        data.adr_docs.len(),
        data.feature_docs.len(),
        data.brand_docs.len(),
        data.dossier_docs.len(),
        data.research_docs.len(),
        data.learn_docs.len(),
        data.plan_docs.len(),
        data.guide_docs.len(),
    )
}

fn truncate_chars(raw: &str, max: usize) -> String {
    let trimmed = raw.trim();
    if trimmed.chars().count() > max {
        let mut out: String = trimmed.chars().take(max).collect();
        out.push_str("...");
        out
    } else {
        trimmed.to_owned()
    }
}

struct SearchEntry {
    kind_code: &'static str,
    kind_label: &'static str,
    pill_class: &'static str,
    title: String,
    meta: String,
    href: String,
}

fn render_search_directory(data: &SiteData, resolver: &UrlResolver) -> String {
    let other_count = data.feature_docs.len()
        + data.brand_docs.len()
        + data.learn_docs.len()
        + data.plan_docs.len()
        + data.guide_docs.len();
    let mut entries = Vec::with_capacity(
        data.principle_docs.len()
            + data.design_docs.len()
            + data.spec_docs.len()
            + data.adr_docs.len()
            + data.dossier_docs.len()
            + data.research_docs.len()
            + other_count,
    );

    let groups: &[(&str, &str, &str, &str, &[DocPage])] = &[
        (
            "prin",
            "Principle",
            "status-pill--accent",
            "/docs/principles",
            &data.principle_docs,
        ),
        (
            "des",
            "Design",
            "status-pill--info",
            "/docs/design",
            &data.design_docs,
        ),
        (
            "spc",
            "Spec",
            "status-pill--ok",
            "/docs/specs",
            &data.spec_docs,
        ),
        (
            "adr",
            "ADR",
            "status-pill--info",
            "/docs/adr",
            &data.adr_docs,
        ),
        (
            "dos",
            "Dossier",
            "status-pill--accent",
            "/docs/dossiers",
            &data.dossier_docs,
        ),
        (
            "res",
            "Research",
            "status-pill--info",
            "/docs/research",
            &data.research_docs,
        ),
        (
            "oth",
            "Feature",
            "status-pill--ok",
            "/docs/features",
            &data.feature_docs,
        ),
        (
            "oth",
            "Brand",
            "status-pill--info",
            "/docs/brand",
            &data.brand_docs,
        ),
        (
            "oth",
            "Learn",
            "status-pill--info",
            "/docs/learn",
            &data.learn_docs,
        ),
        (
            "oth",
            "Plan",
            "status-pill--warn",
            "/docs/plan",
            &data.plan_docs,
        ),
        (
            "oth",
            "Guide",
            "status-pill--info",
            "/docs/guides",
            &data.guide_docs,
        ),
    ];

    for (code, label, pill_class, prefix, docs) in groups {
        for d in *docs {
            entries.push(SearchEntry {
                kind_code: code,
                kind_label: label,
                pill_class,
                title: d.title.clone(),
                meta: truncate_chars(&d.summary, 64),
                href: resolver.href(&format!("{prefix}/{}/", d.slug)),
            });
        }
    }

    entries.sort_by(|a, b| {
        a.title
            .to_ascii_lowercase()
            .cmp(&b.title.to_ascii_lowercase())
            .then_with(|| a.kind_code.cmp(b.kind_code))
            .then_with(|| a.href.cmp(&b.href))
    });

    let total = entries.len();
    let mut s = format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Docs</a> / Search</p>\n\
<h1>Prangri Corpus Search Directory ({total} Items)</h1>\n\
<p class=\"lead\">Filter across principles, design docs, specs, ADRs, toolkit dossiers, research, and guides with pure CSS and zero JavaScript. Use browser find (Ctrl+F or Cmd+F) for instant text search.</p>\n\
<div class=\"search-stage\">\n",
        html_escape(&resolver.href("/")),
        html_escape(&resolver.href("/docs/"))
    );

    let filters: [(&str, &str, usize); 8] = [
        ("all", "All", total),
        ("prin", "Principles", data.principle_docs.len()),
        ("des", "Design", data.design_docs.len()),
        ("spc", "Specs", data.spec_docs.len()),
        ("adr", "ADRs", data.adr_docs.len()),
        ("dos", "Dossiers", data.dossier_docs.len()),
        ("res", "Research", data.research_docs.len()),
        ("oth", "More", other_count),
    ];
    for (idx, (code, _, _)) in filters.iter().enumerate() {
        let checked = if idx == 0 { " checked" } else { "" };
        s.push_str(&format!(
            "<input class=\"state-input\" type=\"radio\" name=\"sk\" id=\"sk-{code}\"{checked}>"
        ));
    }
    s.push_str("<div class=\"filter-bar\">");
    for (code, label, count) in filters {
        s.push_str(&format!(
            "<label class=\"filter-pill\" for=\"sk-{code}\">{label} ({count})</label>"
        ));
    }
    s.push_str("</div>\n<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Kind</th><th>Title</th><th>Summary</th></tr></thead><tbody>\n");

    let mut seen_letters = std::collections::BTreeSet::new();
    for e in &entries {
        let row_id = e
            .title
            .chars()
            .find(|c| c.is_ascii_alphabetic())
            .map(|c| c.to_ascii_lowercase())
            .filter(|c| seen_letters.insert(*c))
            .map(|c| format!(" id=\"letter-{c}\""))
            .unwrap_or_default();
        s.push_str(&format!(
            "<tr{row_id} data-k=\"{}\"><td><span class=\"status-pill {}\">{}</span></td><td><a href=\"{}\">{}</a></td><td>{}</td></tr>\n",
            e.kind_code,
            e.pill_class,
            e.kind_label,
            html_escape(&e.href),
            html_escape(&e.title),
            html_escape(&e.meta)
        ));
    }
    s.push_str("</tbody></table></div>\n");
    s.push_str("<div class=\"search-match-bar\"><span>Showing <span class=\"search-match-val\"></span> items &middot; Press Ctrl+F or Cmd+F to filter</span><nav class=\"az-strip\" aria-label=\"Jump by letter\">");
    for ch in seen_letters {
        s.push_str(&format!(
            "<a class=\"az-link\" href=\"#letter-{ch}\">{}</a>",
            ch.to_ascii_uppercase()
        ));
    }
    s.push_str("</nav></div>\n</div>\n");
    if !data.ref_facts.cmds.is_empty()
        || !data.ref_facts.crates.is_empty()
        || !data.ref_facts.diags.is_empty()
        || !data.ref_facts.envs.is_empty()
    {
        s.push_str(
            "<!--email_off-->\n<h2>Reference Symbols (CLI, Crates, Gates, Environment)</h2>\n\
<p class=\"muted\">Flat uncollapsed table for native browser find (Ctrl+F or Cmd+F) with JavaScript off.</p>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Kind</th><th>Symbol</th><th>Details</th></tr></thead><tbody>\n",
        );
        let ref_href = html_escape(&resolver.href("/reference/"));
        for c in &data.ref_facts.cmds {
            s.push_str(&format!(
                "<tr id=\"cmd-{}\"><td>cmd</td><td><a href=\"{ref_href}#cmd-{}\"><code>{} {}</code></a></td><td>{}</td></tr>\n",
                html_escape(&c.anchor),
                html_escape(&c.anchor),
                html_escape(&c.binary),
                html_escape(&c.subcommand),
                html_escape(&c.summary),
            ));
        }
        for cr in &data.ref_facts.crates {
            s.push_str(&format!(
                "<tr id=\"crate-{}\"><td>crate</td><td><a href=\"{ref_href}#crate-{}\"><code>{}</code></a></td><td>{}</td></tr>\n",
                html_escape(&cr.name),
                html_escape(&cr.name),
                html_escape(&cr.name),
                html_escape(&cr.summary),
            ));
        }
        for d in &data.ref_facts.diags {
            s.push_str(&format!(
                "<tr id=\"diag-{}\"><td>gate</td><td><a href=\"{ref_href}#diag-{}\"><code>{}</code></a></td><td>{} &middot; {}</td></tr>\n",
                html_escape(&d.code),
                html_escape(&d.code),
                html_escape(&d.code),
                html_escape(&d.category),
                html_escape(&d.summary),
            ));
        }
        for e in &data.ref_facts.envs {
            s.push_str(&format!(
                "<tr id=\"env-{}\"><td>env</td><td><a href=\"{ref_href}#env-{}\"><code>{}</code></a></td><td>{}</td></tr>\n",
                html_escape(&e.name),
                html_escape(&e.name),
                html_escape(&e.name),
                html_escape(&e.summary),
            ));
        }
        let katas_href = html_escape(&resolver.href("/learn/katas/"));
        for k in &data.katas {
            s.push_str(&format!(
                "<tr id=\"kata-{}\"><td>kata</td><td><a href=\"{katas_href}#kata-{}\"><code>{}</code></a></td><td>{}</td></tr>\n",
                html_escape(&k.id),
                html_escape(&k.id),
                html_escape(&k.id),
                html_escape(&k.summary),
            ));
        }
        s.push_str("</tbody></table></div>\n<!--/email_off-->\n");
    }
    s.push_str(render_tantrh_cross_links());
    s
}

fn render_tantrh_cross_links() -> &'static str {
    "<section id=\"tantrh-portals\">\n\
<h2>Tantrh Reference and Search Portals</h2>\n\
<ul>\n\
<li><a href=\"https://sharbh.dev/reference/\" rel=\"noopener noreferrer\">Sharbh Reference</a> &middot; <a href=\"https://sharbh.dev/docs/search/\" rel=\"noopener noreferrer\">Sharbh Search</a></li>\n\
<li><a href=\"https://shulni.dev/reference/\" rel=\"noopener noreferrer\">Shulni Reference</a> &middot; <a href=\"https://shulni.dev/docs/search/\" rel=\"noopener noreferrer\">Shulni Search</a></li>\n\
<li><a href=\"https://mandrh.dev/reference/\" rel=\"noopener noreferrer\">Mandrh Reference</a> &middot; <a href=\"https://mandrh.dev/docs/search/\" rel=\"noopener noreferrer\">Mandrh Search</a></li>\n\
</ul>\n\
</section>\n"
}

fn render_reference_page(data: &SiteData, resolver: &UrlResolver) -> String {
    let home = html_escape(&resolver.href("/"));
    let abi_href = html_escape(&resolver.href("/reference/abi/"));
    let crates_href = html_escape(&resolver.href("/crates/"));
    let glossary_href = html_escape(&resolver.href("/glossary/"));
    let tb_href = html_escape(&resolver.href("/learn/troubleshooting/"));
    let mut s = format!(
        "<!--email_off-->\n<p class=\"breadcrumb\"><a href=\"{home}\">Home</a> / Reference</p>\n\
<h1>Prangri Reference</h1>\n\
<p class=\"lead\">Source-verified facts exported from <code>.srx/reference-facts.yaml</code>. Related pages: <a href=\"{abi_href}\">C11 ABI Golden Manifest</a> &middot; <a href=\"{crates_href}\">Crates &amp; SBC ABI</a> &middot; <a href=\"{glossary_href}\">Glossary</a> &middot; <a href=\"{tb_href}\">Troubleshooting</a>.</p>\n\
<h2>CLI Subcommands</h2>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Command</th><th>Flags</th><th>Summary</th></tr></thead><tbody>\n",
    );
    for c in &data.ref_facts.cmds {
        let flags = if c.flags.is_empty() {
            "none".to_owned()
        } else {
            c.flags.replace(',', " ")
        };
        s.push_str(&format!(
            "<tr id=\"cmd-{}\"><td><code>{} {}</code></td><td><code>{}</code></td><td>{}</td></tr>\n",
            html_escape(&c.anchor),
            html_escape(&c.binary),
            html_escape(&c.subcommand),
            html_escape(&flags),
            html_escape(&c.summary),
        ));
    }
    s.push_str(
        "</tbody></table></div>\n<h2>Crates</h2>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Crate</th><th>Zero-Dep</th><th>Summary</th></tr></thead><tbody>\n",
    );
    for cr in &data.ref_facts.crates {
        s.push_str(&format!(
            "<tr id=\"crate-{}\"><td><code>{}</code></td><td>{}</td><td>{}</td></tr>\n",
            html_escape(&cr.name),
            html_escape(&cr.name),
            if cr.zero_dep { "yes" } else { "no" },
            html_escape(&cr.summary),
        ));
    }
    s.push_str(
        "</tbody></table></div>\n<h2>Live Verification Gates (23)</h2>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Gate ID</th><th>Category</th><th>Summary</th></tr></thead><tbody>\n",
    );
    for d in &data.ref_facts.diags {
        s.push_str(&format!(
            "<tr id=\"diag-{}\"><td><code>{}</code></td><td>{}</td><td>{}</td></tr>\n",
            html_escape(&d.code),
            html_escape(&d.code),
            html_escape(&d.category),
            html_escape(&d.summary),
        ));
    }
    s.push_str(
        "</tbody></table></div>\n<h2>Environment Variables</h2>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Variable</th><th>Status</th><th>Summary</th></tr></thead><tbody>\n",
    );
    for e in &data.ref_facts.envs {
        s.push_str(&format!(
            "<tr id=\"env-{}\"><td><code>{}</code></td><td>{}</td><td>{}</td></tr>\n",
            html_escape(&e.name),
            html_escape(&e.name),
            html_escape(&e.maturity),
            html_escape(&e.summary),
        ));
    }
    s.push_str("</tbody></table></div>\n<!--/email_off-->\n");
    s.push_str(render_tantrh_cross_links());
    s
}

fn render_reference_abi_page(data: &SiteData, resolver: &UrlResolver) -> String {
    let home = html_escape(&resolver.href("/"));
    let ref_href = html_escape(&resolver.href("/reference/"));
    let mut s = format!(
        "<!--email_off-->\n<p class=\"breadcrumb\"><a href=\"{home}\">Home</a> / <a href=\"{ref_href}\">Reference</a> / ABI</p>\n\
<h1>C11 ABI Golden Manifest ({} Headers)</h1>\n\
<p class=\"lead\">Wave 2 and Wave 3 strict ISO C11 headers locked inside <code>.srx/abi-golden.yaml</code>. Verify offline with <code>cargo xtask abi check</code>.</p>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Header Path</th><th>Wave</th><th>Bytes</th><th>Static Asserts</th><th>Exports</th><th>SHA-256</th></tr></thead><tbody>\n",
        data.abi_headers.len(),
    );
    for h in &data.abi_headers {
        s.push_str(&format!(
            "<tr><td><code>{}</code></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td><code>{}</code></td></tr>\n",
            html_escape(&h.path),
            html_escape(&h.wave),
            html_escape(&h.bytes),
            html_escape(&h.static_asserts),
            html_escape(&h.exports),
            html_escape(&h.sha256),
        ));
    }
    s.push_str("</tbody></table></div>\n<!--/email_off-->\n");
    s
}

fn render_doc_index(title: &str, base: &str, docs: &[DocPage], resolver: &UrlResolver) -> String {
    let mut rows = String::new();
    for d in docs {
        let status_pill = if d.is_superseded {
            "<span class=\"status-pill status-pill--warn\">Superseded</span>"
        } else {
            "<span class=\"status-pill status-pill--ok\">Active</span>"
        };
        rows.push_str(&format!(
            "<tr><td><a href=\"{}\"><strong>{}</strong></a><br><code class=\"muted\">{}</code></td><td>{status_pill}</td><td>{}</td><td><a href=\"{REPO_BLOB_BASE}/{}\" rel=\"noopener noreferrer\">Source</a></td></tr>\n",
            html_escape(&resolver.href(&format!("{base}/{}/", d.slug))),
            html_escape(&d.title),
            html_escape(&d.rel_path),
            html_escape(&d.summary),
            html_escape(&d.rel_path),
        ));
    }
    format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Docs</a> / {}</p>\n\
<h1>{} ({})</h1>\n\
<div class=\"table-scroll\"><table><thead><tr><th>Document</th><th>Status</th><th>Summary</th><th>GitHub</th></tr></thead><tbody>\n{rows}</tbody></table></div>\n",
        html_escape(&resolver.href("/")),
        html_escape(&resolver.href("/docs/")),
        html_escape(title),
        html_escape(title),
        docs.len(),
    )
}

fn emit_doc_section(
    ctx: &ShellCtx<'_>,
    route_map: &BTreeMap<String, String>,
    group_label: &str,
    section_base: &str,
    docs: &[DocPage],
    pages: &mut BTreeMap<String, String>,
) {
    let brand_assets_dir = ctx.data.repo_root.join("brand/assets");
    for (idx, doc) in docs.iter().enumerate() {
        let route = format!("{section_base}/{}/", doc.slug);
        let md_ctx = MarkdownContext {
            repo_root: &ctx.data.repo_root,
            repo_blob_base: REPO_BLOB_BASE,
            repo_tree_base: REPO_TREE_BASE,
            source_dir: Some(&doc.source_dir),
            base_path: &ctx.resolver.base_path,
            route_map,
            asset_versions: &ctx.resolver.asset_versions,
            brand_assets_dir: &brand_assets_dir,
            icon_fn: &icon,
        };
        let rendered = render_markdown_doc(&doc.body_md, &md_ctx);
        let sidebar = render_doc_sidebar(ctx.data, ctx.resolver, &route);
        let mut toc_html = String::new();
        if !rendered.toc.is_empty() {
            toc_html.push_str(
                "<aside class=\"doc-toc\" aria-label=\"On this page\">\n\
<div class=\"sidebar-group-title\">On This Page</div>\n<ul>\n",
            );
            for item in &rendered.toc {
                let cls = if item.level == 3 {
                    " class=\"toc-h3\""
                } else {
                    ""
                };
                toc_html.push_str(&format!(
                    "<li><a{cls} href=\"#{}\">{}</a></li>\n",
                    html_escape(&item.slug),
                    html_escape(&item.text),
                ));
            }
            toc_html.push_str("</ul>\n</aside>\n");
        }
        let mut pager =
            String::from("<nav class=\"doc-pager\" aria-label=\"Document pagination\">");
        if idx > 0 {
            let prev = &docs[idx - 1];
            pager.push_str(&format!(
                "<a href=\"{}\"><span class=\"doc-pager-dir\">Previous</span><strong>{}</strong></a>",
                html_escape(&ctx.resolver.href(&format!("{section_base}/{}/", prev.slug))),
                html_escape(&prev.title),
            ));
        } else {
            pager.push_str("<span></span>");
        }
        if idx + 1 < docs.len() {
            let next = &docs[idx + 1];
            pager.push_str(&format!(
                "<a class=\"doc-pager-next\" href=\"{}\"><span class=\"doc-pager-dir\">Next</span><strong>{}</strong></a>",
                html_escape(&ctx.resolver.href(&format!("{section_base}/{}/", next.slug))),
                html_escape(&next.title),
            ));
        } else {
            pager.push_str("<span></span>");
        }
        pager.push_str("</nav>\n");

        let superseded_banner = if doc.is_superseded {
            format!(
                "<div class=\"superseded-banner\" role=\"note\"><strong>Superseded Document:</strong> This archive is replaced by <a href=\"{}\">renderer.md</a>.</div>\n",
                html_escape(&ctx.resolver.href("/docs/design/renderer/")),
            )
        } else {
            String::new()
        };

        let body = format!(
            "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Docs</a> / <a href=\"{}\">{group_label}</a> / {}</p>\n\
<div class=\"doc-layout\">\n{sidebar}\
<article class=\"doc-article\">\n{superseded_banner}\
<div class=\"doc-meta-bar\">\
<span class=\"status-pill status-pill--accent\">{group_label}</span>\
<span>{} min read</span>\
<span>Source: <a href=\"{REPO_BLOB_BASE}/{}\" rel=\"noopener noreferrer\"><code>{}</code></a></span>\
</div>\n{}\n{pager}</article>\n{toc_html}</div>\n",
            html_escape(&ctx.resolver.href("/")),
            html_escape(&ctx.resolver.href("/docs/")),
            html_escape(&ctx.resolver.href(&format!("{section_base}/"))),
            html_escape(&doc.title),
            rendered.read_minutes,
            html_escape(&doc.rel_path),
            html_escape(&doc.rel_path),
            rendered.html,
        );
        let canonical_route = match (section_base, doc.slug.as_str()) {
            ("/docs/learn", "quickstart") => Some("/learn/quickstart/"),
            ("/docs/learn", "troubleshooting") => Some("/learn/troubleshooting/"),
            ("/docs/learn", "cookbook-gates") => Some("/learn/cookbook-gates/"),
            ("/docs/learn", "cookbook-abi") => Some("/learn/cookbook-abi/"),
            ("/docs/learn", "cookbook-morph") => Some("/learn/cookbook-morph/"),
            ("/docs/learn", "cookbook-sbc") => Some("/learn/cookbook-sbc/"),
            ("/docs/learn", "cookbook-pr") => Some("/learn/cookbook-pr/"),
            ("/docs/learn", "cookbook-pn-kit") => Some("/learn/cookbook-pn-kit/"),
            ("/docs/learn", "first-hour") => Some("/learn/first-hour/"),
            _ => None,
        };
        pages.insert(
            route.clone(),
            page_shell_with_meta(
                ctx,
                &route,
                &doc.title,
                &doc.summary,
                &body,
                ShellMeta {
                    noindex: doc.is_superseded,
                    canonical_route,
                    ..ShellMeta::default()
                },
            ),
        );
    }
}

fn render_learn_katas(data: &SiteData, resolver: &UrlResolver) -> String {
    let home = html_escape(&resolver.href("/"));
    let learn = html_escape(&resolver.href("/learn/"));
    let mut s = format!(
        "<!--email_off-->\n<p class=\"breadcrumb\"><a href=\"{home}\">Home</a> / <a href=\"{learn}\">Learn</a> / Katas</p>\n\
<h1>Prangri Onboarding Katas</h1>\n\
<p class=\"lead\">Practice toolkit invariants locally with <code>cargo xtask learn</code>. Edits live in gitignored <code>.srx/learn-scratch/&lt;id&gt;/</code> to keep <code>git status</code> clean (not an OS security sandbox).</p>\n\
<pre><code>cargo xtask learn list\ncargo xtask learn next\ncargo xtask learn check --all</code></pre>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Kata</th><th>Track</th><th>Verifier</th><th>Expected Fail</th><th>Summary &amp; Hint</th><th>Commands</th></tr></thead><tbody>\n"
    );
    for k in &data.katas {
        s.push_str(&format!(
            "<tr id=\"kata-{}\"><td><code>{}</code><br>{}</td><td>{}<br><span class=\"muted\">{}</span></td><td><code>{}</code></td><td><code>{}</code></td><td>{}<br><span class=\"muted\">Hint: {}</span></td><td><code>cargo xtask learn start {}</code><br><code>cargo xtask learn check {}</code></td></tr>\n",
            html_escape(&k.id),
            html_escape(&k.id),
            html_escape(&k.title),
            html_escape(&k.track),
            html_escape(&k.difficulty),
            html_escape(&k.verifier),
            html_escape(&k.expected_fail_signature),
            html_escape(&k.summary),
            html_escape(&k.hint),
            html_escape(&k.id),
            html_escape(&k.id),
        ));
    }
    let play = html_escape(&resolver.href("/play/"));
    s.push_str(&format!(
        "</tbody></table></div>\n<p class=\"muted\">Practice concepts interactively in the <a href=\"{play}\">Prangri 3D Labs Hub</a>.</p>\n<!--/email_off-->\n"
    ));
    s
}

fn render_learn_hub(resolver: &UrlResolver) -> String {
    let qs = html_escape(&resolver.href("/learn/quickstart/"));
    let first_hour = html_escape(&resolver.href("/learn/first-hour/"));
    let katas = html_escape(&resolver.href("/learn/katas/"));
    let cb = html_escape(&resolver.href("/learn/cookbook-gates/"));
    let cb_abi = html_escape(&resolver.href("/learn/cookbook-abi/"));
    let cb_morph = html_escape(&resolver.href("/learn/cookbook-morph/"));
    let cb_sbc = html_escape(&resolver.href("/learn/cookbook-sbc/"));
    let cb_pr = html_escape(&resolver.href("/learn/cookbook-pr/"));
    let cb_pn_kit = html_escape(&resolver.href("/learn/cookbook-pn-kit/"));
    let tb = html_escape(&resolver.href("/learn/troubleshooting/"));
    let intern = html_escape(&resolver.href("/docs/learn/intern/"));
    let dev = html_escape(&resolver.href("/docs/learn/developer/"));
    let arch = html_escape(&resolver.href("/docs/learn/architect/"));
    let mgr = html_escape(&resolver.href("/docs/learn/manager/"));
    let contrib = format!("{REPO_BLOB_BASE}/CONTRIBUTING.md");
    let start_door = format!("{REPO_BLOB_BASE}/.agents/doors/start.md");
    let land_door = format!("{REPO_BLOB_BASE}/.agents/doors/land.md");
    let home = html_escape(&resolver.href("/"));
    format!(
        "<p class=\"breadcrumb\"><a href=\"{home}\">Home</a> / Learn</p>\n\
<h1>Learn Prangri</h1>\n\
<p class=\"lead\">Start with Prangri (<code>pn</code>) in five minutes. Every step runs locally with stable Rust 1.92.0+ and zero external tool downloads.</p>\n\
<h2>Three Entry Doors</h2>\n\
<div class=\"card-grid\">\n\
<a class=\"card-link\" href=\"{qs}\"><div><div class=\"eyebrow\">DOOR 1 &middot; FIRST RUN</div><h3>Five-Minute Quickstart</h3><p class=\"muted\">Run the 23-gate pure-Rust suite, SBC workloads, and probe harnesses with zero external tools.</p></div><span class=\"card-foot\">/learn/quickstart/</span></a>\n\
<a class=\"card-link\" href=\"{first_hour}\"><div><div class=\"eyebrow\">ALPHA &middot; FIRST HOUR</div><h3>Desktop Preview First Hour</h3><p class=\"muted\">Open a live window on macOS, Linux, or Windows, write ./pn-first-hour.json, and read the alpha limits.</p></div><span class=\"card-foot\">/learn/first-hour/</span></a>\n\
<a class=\"card-link\" href=\"{start_door}\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">DOOR 2 &middot; START WORK</div><h3>/start Front-Door</h3><p class=\"muted\">Open a detached worktree, install local hooks, and verify baseline checks.</p></div><span class=\"card-foot\">.agents/doors/start.md</span></a>\n\
<a class=\"card-link\" href=\"{land_door}\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">DOOR 3 &middot; LAND WORK</div><h3>/land Front-Door</h3><p class=\"muted\">Run path-scoped checks, add a DCO 1.1 trailer, rebase onto origin/main, and push cleanly.</p></div><span class=\"card-foot\">.agents/doors/land.md</span></a>\n\
<a class=\"card-link\" href=\"{katas}\"><div><div class=\"eyebrow\">KATAS</div><h3>Local Practice Katas</h3><p class=\"muted\">Twelve offline rustc_test exercises run in .srx/learn-scratch/ (not an OS sandbox).</p></div><span class=\"card-foot\">/learn/katas/</span></a>\n\
<a class=\"card-link\" href=\"{cb}\"><div><div class=\"eyebrow\">COOKBOOK</div><h3>Gates &amp; ABI Recipe</h3><p class=\"muted\">Metadata-checked workflow for 23 gates, SBC workloads, and C11 ABI checks.</p></div><span class=\"card-foot\">/learn/cookbook-gates/</span></a>\n\
<a class=\"card-link\" href=\"{cb_abi}\"><div><div class=\"eyebrow\">COOKBOOK</div><h3>C11 ABI &amp; Kata Recipe</h3><p class=\"muted\">Verify .srx/abi-golden.yaml, run pn-ffi tests, and check all twelve katas.</p></div><span class=\"card-foot\">/learn/cookbook-abi/</span></a>\n\
<a class=\"card-link\" href=\"{cb_morph}\"><div><div class=\"eyebrow\">COOKBOOK</div><h3>Morph &amp; Gates Recipe</h3><p class=\"muted\">Validate gates, emit morph probe JSON, and check all twelve katas.</p></div><span class=\"card-foot\">/learn/cookbook-morph/</span></a>\n\
<a class=\"card-link\" href=\"{cb_sbc}\"><div><div class=\"eyebrow\">COOKBOOK</div><h3>SBC &amp; SBOM Recipe</h3><p class=\"muted\">Verify golden ABI, SPDX SBOM, katas, and static portal outputs.</p></div><span class=\"card-foot\">/learn/cookbook-sbc/</span></a>\n\
<a class=\"card-link\" href=\"{cb_pr}\"><div><div class=\"eyebrow\">COOKBOOK</div><h3>First Signed PR Recipe</h3><p class=\"muted\">Install hooks, check ABI and twelve katas, and open a DCO PR in 15 minutes.</p></div><span class=\"card-foot\">/learn/cookbook-pr/</span></a>\n\
<a class=\"card-link\" href=\"{cb_pn_kit}\"><div><div class=\"eyebrow\">COOKBOOK</div><h3>Six-Surface pn-kit Export Recipe</h3><p class=\"muted\">Export themes, widgets, and custom PnBackendDriver hosts across six surfaces.</p></div><span class=\"card-foot\">/learn/cookbook-pn-kit/</span></a>\n\
<a class=\"card-link\" href=\"{tb}\"><div><div class=\"eyebrow\">TROUBLESHOOTING</div><h3>Error Recovery Cards</h3><p class=\"muted\">Four-part cards for ABI drift, REUSE.toml, DCO hooks, and SRX_SN_BIN.</p></div><span class=\"card-foot\">/learn/troubleshooting/</span></a>\n\
</div>\n\
<h2>Role-Based Guides</h2>\n\
<div class=\"card-grid\">\n\
<a class=\"card-link\" href=\"{intern}\"><div><div class=\"eyebrow\">INTERN</div><h3>New Contributors</h3><p class=\"muted\">Fork or worktree setup, hooks, first checks, and DCO-signed commits.</p></div><span class=\"card-foot\">/docs/learn/intern/</span></a>\n\
<a class=\"card-link\" href=\"{dev}\"><div><div class=\"eyebrow\">DEVELOPER</div><h3>Toolkit &amp; ABI Engineers</h3><p class=\"muted\">Ten pure-Rust oracle crates, StranglerSeam, Wave 2/3 .sn parity, and pn-site.</p></div><span class=\"card-foot\">/docs/learn/developer/</span></a>\n\
<a class=\"card-link\" href=\"{arch}\"><div><div class=\"eyebrow\">ARCHITECT</div><h3>Systems Architects</h3><p class=\"muted\">ADR-0001 to ADR-0011, P-01 to P-10 precedence, SRX_ABI_VERSION, and pn-ffi.</p></div><span class=\"card-foot\">/docs/learn/architect/</span></a>\n\
<a class=\"card-link\" href=\"{mgr}\"><div><div class=\"eyebrow\">MANAGER</div><h3>Engineering &amp; Product Leads</h3><p class=\"muted\">Plan DAG governance, DEFERRED.md, Target vs. Measured honesty, and Apache-2.0 licensing.</p></div><span class=\"card-foot\">/docs/learn/manager/</span></a>\n\
</div>\n\
<h2>Tantrh Learning Portals</h2>\n\
<div class=\"card-grid\">\n\
<a class=\"card-link\" href=\"https://sharbh.dev/learn/\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">SHARBH ADE &middot; sr / srx</div><h3>Sharbh Learn Hub</h3><p class=\"muted\">Pure-Rust ADE onboarding, quickstart, and architecture guides.</p></div><span class=\"card-foot\">sharbh.dev/learn/</span></a>\n\
<a class=\"card-link\" href=\"https://shulni.dev/learn/\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">SHULNI LANGUAGE &middot; sn / .sn</div><h3>Shulni Learn Hub</h3><p class=\"muted\">Compiler quickstart, drills, and systems language guides.</p></div><span class=\"card-foot\">shulni.dev/learn/</span></a>\n\
<a class=\"card-link\" href=\"https://mandrh.dev/learn/\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">MANDRH SUBSTRATE &middot; mn</div><h3>Mandrh Learn Hub</h3><p class=\"muted\">Agentic OS quickstart, katas, and capability isolation guides.</p></div><span class=\"card-foot\">mandrh.dev/learn/</span></a>\n\
<a class=\"card-link\" href=\"{contrib}\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">CONTRIBUTING</div><h3>Fork &amp; Signing Policy</h3><p class=\"muted\">DCO 1.1 trailers, optional fork SSH signing, and maintainer enforcement on main.</p></div><span class=\"card-foot\">CONTRIBUTING.md</span></a>\n\
</div>\n"
    )
}

fn render_learn_quickstart(
    ctx: &ShellCtx<'_>,
    route_map: &BTreeMap<String, String>,
    doc: &DocPage,
) -> String {
    render_learn_doc_page(ctx, route_map, doc, "Quickstart")
}

fn render_learn_doc_page(
    ctx: &ShellCtx<'_>,
    route_map: &BTreeMap<String, String>,
    doc: &DocPage,
    crumb: &str,
) -> String {
    let brand_assets_dir = ctx.data.repo_root.join("brand/assets");
    let md_ctx = MarkdownContext {
        repo_root: &ctx.data.repo_root,
        repo_blob_base: REPO_BLOB_BASE,
        repo_tree_base: REPO_TREE_BASE,
        source_dir: Some(&doc.source_dir),
        base_path: &ctx.resolver.base_path,
        route_map,
        asset_versions: &ctx.resolver.asset_versions,
        brand_assets_dir: &brand_assets_dir,
        icon_fn: &icon,
    };
    let rendered = render_markdown_doc(&doc.body_md, &md_ctx);
    let home = html_escape(&ctx.resolver.href("/"));
    let learn = html_escape(&ctx.resolver.href("/learn/"));
    format!(
        "<!--email_off-->\n<p class=\"breadcrumb\"><a href=\"{home}\">Home</a> / <a href=\"{learn}\">Learn</a> / {}</p>\n\
<article class=\"doc-article\">\n\
<div class=\"doc-meta-bar\">\
<span class=\"status-pill status-pill--accent\">Onboarding</span>\
<span>{} min read</span>\
<span>Source: <a href=\"{REPO_BLOB_BASE}/{}\" rel=\"noopener noreferrer\"><code>{}</code></a></span>\
</div>\n{}\n</article>\n<!--/email_off-->\n",
        html_escape(crumb),
        rendered.read_minutes,
        html_escape(&doc.rel_path),
        html_escape(&doc.rel_path),
        rendered.html,
    )
}

fn render_doc_sidebar(data: &SiteData, resolver: &UrlResolver, active_route: &str) -> String {
    let mut s = String::from("<aside class=\"doc-sidebar\" aria-label=\"Documentation\">\n");
    let groups: &[(&str, &str, &[DocPage])] = &[
        ("Principles", "/docs/principles", &data.principle_docs),
        ("Design", "/docs/design", &data.design_docs),
        ("Specs", "/docs/specs", &data.spec_docs),
        ("ADRs", "/docs/adr", &data.adr_docs),
        ("Features", "/docs/features", &data.feature_docs),
        ("Brand", "/docs/brand", &data.brand_docs),
        ("Dossiers", "/docs/dossiers", &data.dossier_docs),
        ("Research", "/docs/research", &data.research_docs),
        ("Learn", "/docs/learn", &data.learn_docs),
        ("Plan", "/docs/plan", &data.plan_docs),
        ("Guides", "/docs/guides", &data.guide_docs),
    ];
    for (heading, base, docs) in groups {
        if docs.is_empty() {
            continue;
        }
        let open = if active_route.starts_with(&format!("{base}/")) {
            " open"
        } else {
            ""
        };
        s.push_str(&format!(
            "<details class=\"nav-group\"{open}><summary><span>{heading}</span><span>{}</span></summary>\n<ul class=\"doc-nav-list\">\n",
            docs.len(),
        ));
        for d in *docs {
            let route = format!("{base}/{}/", d.slug);
            let current = if route == active_route {
                " aria-current=\"page\""
            } else {
                ""
            };
            let suffix = if d.is_superseded { " (archived)" } else { "" };
            s.push_str(&format!(
                "<li><a href=\"{}\"{current}>{}{suffix}</a></li>\n",
                html_escape(&resolver.href(&route)),
                html_escape(&d.title),
            ));
        }
        s.push_str("</ul></details>\n");
    }
    s.push_str("</aside>\n");
    s
}

fn render_brand_page(data: &SiteData, resolver: &UrlResolver, target: SiteTarget) -> String {
    let dark = data.themes.get("prangri-dark");
    let light = data.themes.get("prangri-light");

    let keys: &[(&str, &str, &str)] = &[
        ("bg_canvas", "sw-bg", "Primary canvas"),
        ("bg_recessed", "sw-band", "Recessed band"),
        ("bg_elevated", "sw-panel", "Elevated panel"),
        ("fg_primary", "sw-ink", "Primary text ink"),
        ("fg_muted", "sw-muted", "Muted caption ink"),
        ("accent_primary", "sw-accent", "Primary brand accent"),
        ("focus_ring", "sw-focus", "Keyboard focus ring"),
        ("status_pass", "sw-ok", "Pass / Interop signal"),
        ("status_warn", "sw-warn", "Warning / Caution signal"),
        ("status_fail", "sw-danger", "Fail / Blocked signal"),
        ("status_info", "sw-info", "Info / Foundation signal"),
    ];

    let dark_canvas = dark
        .and_then(|t| t.chrome.get("bg_canvas"))
        .map(String::as_str)
        .unwrap_or("#051925");
    let light_canvas = light
        .and_then(|t| t.chrome.get("bg_canvas"))
        .map(String::as_str)
        .unwrap_or("#E4F4FF");
    let dark_ink = dark
        .and_then(|t| t.chrome.get("fg_primary"))
        .map(String::as_str)
        .unwrap_or("#F8FAFC");
    let light_ink = light
        .and_then(|t| t.chrome.get("fg_primary"))
        .map(String::as_str)
        .unwrap_or("#0A1929");

    let mut swatches = String::new();
    for &(key, cls, role) in keys {
        let d_hex = dark
            .and_then(|t| t.chrome.get(key))
            .map(String::as_str)
            .unwrap_or("#000000");
        let l_hex = light
            .and_then(|t| t.chrome.get(key))
            .map(String::as_str)
            .unwrap_or("#FFFFFF");
        let (d_bg, l_bg) = if key.starts_with("bg_") {
            (dark_ink, light_ink)
        } else {
            (dark_canvas, light_canvas)
        };
        let d_ratio = contrast_ratio_hex(d_hex, d_bg).unwrap_or(1.0);
        let l_ratio = contrast_ratio_hex(l_hex, l_bg).unwrap_or(1.0);
        swatches.push_str(&format!(
            "<div class=\"card swatch-card\">\
<div class=\"swatch-chip {cls}\"></div>\
<strong><code>{key}</code></strong>\
<span class=\"muted\">{role}</span>\
<div class=\"swatch-meta\"><code>{d_hex}</code> ({d_ratio:.1}:1) / <code>{l_hex}</code> ({l_ratio:.1}:1)</div>\
</div>\n"
        ));
    }

    let brand_dir = data.repo_root.join("brand/assets");
    let wide_files: &[(&str, &str, &str, bool, bool)] = &[
        (
            "trinity-banner.jpg",
            "Tantrh Banner",
            "gallery-img--wide",
            true,
            false,
        ),
        (
            "foundry-hero.jpg",
            "Indranila Foundry — Hybrid Wave 5 + Cobra",
            "gallery-img--wide",
            false,
            false,
        ),
        (
            "social-preview.png",
            "GitHub Social Preview",
            "gallery-img--banner",
            false,
            true,
        ),
        (
            "hero.jpg",
            "Prangri Hero Artwork",
            "gallery-img--wide",
            false,
            false,
        ),
        (
            "social-banner.jpg",
            "Social Banner",
            "gallery-img--wide",
            false,
            false,
        ),
    ];
    let mut wide_entries = Vec::new();
    for &(file, label, img_cls, full_width, contain) in wide_files {
        let path = brand_dir.join(file);
        if path.is_file() {
            wide_entries.push((file, label, img_cls, full_width, contain, path));
        }
    }
    let wide_len = wide_entries.len();
    let mut wide_primary = String::new();
    let mut wide_clone = String::new();
    let mut wide_dots = String::new();
    for (idx, (file, label, img_cls, full_width, contain, path)) in wide_entries.iter().enumerate()
    {
        let prev = if wide_len == 0 {
            0
        } else {
            (idx + wide_len - 1) % wide_len
        };
        let next = if wide_len == 0 {
            0
        } else {
            (idx + 1) % wide_len
        };
        let (w, h) = probe_image_dimensions(path).unwrap_or((1280, 720));
        let asset_url = resolver.asset(&format!("brand/{file}"));
        let media_cls = if *contain {
            "carousel-media carousel-media--contain"
        } else {
            "carousel-media"
        };
        let badge = format!("{w}&times;{h}");
        let card_cls = if *full_width {
            "carousel-slide gallery-card gallery-card--full"
        } else {
            "carousel-slide gallery-card"
        };
        wide_primary.push_str(&format!(
            "<figure id=\"brand-art-{idx}\" class=\"{card_cls}\"><div class=\"{media_cls}\"><span class=\"carousel-badge\">{badge}</span><img class=\"{img_cls}\" src=\"{}\" alt=\"{}\" width=\"{w}\" height=\"{h}\" loading=\"lazy\"></div>\
<figcaption class=\"gallery-label\"><span>{}</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{}\">{file}</a><a class=\"carousel-btn\" href=\"#brand-art-{prev}\" aria-label=\"Previous slide\">&larr;</a><a class=\"carousel-btn\" href=\"#brand-art-{next}\" aria-label=\"Next slide\">&rarr;</a></span></figcaption></figure>\n",
            html_escape(&asset_url),
            html_escape(label),
            html_escape(label),
            html_escape(&asset_url),
        ));
        wide_clone.push_str(&format!(
            "<figure class=\"carousel-slide gallery-card\"><div class=\"{media_cls}\"><span class=\"carousel-badge\">{badge}</span><img class=\"{img_cls}\" src=\"{}\" alt=\"\" width=\"{w}\" height=\"{h}\" loading=\"lazy\"></div>\
<figcaption class=\"gallery-label\"><span>{}</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" tabindex=\"-1\" href=\"{}\">{file}</a></span></figcaption></figure>\n",
            html_escape(&asset_url),
            html_escape(label),
            html_escape(&asset_url),
        ));
        wide_dots.push_str(&format!(
            "<a class=\"carousel-dot\" href=\"#brand-art-{idx}\">{}</a>",
            html_escape(label),
        ));
    }
    let mark_files: &[(&str, &str, &str, &str)] = &[
        (
            "face.jpg",
            "Prangri Face Card Portrait",
            "gallery-img--portrait",
            "",
        ),
        ("emblem.jpg", "Crest Emblem", "gallery-img--square", ""),
        ("icon.jpg", "App Icon", "gallery-img--square", ""),
        (
            "mark.svg",
            "Vector App Mark",
            "gallery-img--mark",
            " carousel-media--contain",
        ),
        (
            "mono.svg",
            "Monochrome Mark",
            "gallery-img--mono",
            " carousel-media--contain carousel-media--mono",
        ),
    ];
    let mut mark_entries = Vec::new();
    for &(file, label, cls, extra_media) in mark_files {
        let path = brand_dir.join(file);
        if path.is_file() {
            mark_entries.push((file, label, cls, extra_media, path));
        }
    }
    let mark_len = mark_entries.len();
    let mut mark_primary = String::new();
    let mut mark_clone = String::new();
    let mut mark_dots = String::new();
    for (idx, (file, label, cls, extra_media, path)) in mark_entries.iter().enumerate() {
        let prev = if mark_len == 0 {
            0
        } else {
            (idx + mark_len - 1) % mark_len
        };
        let next = if mark_len == 0 {
            0
        } else {
            (idx + 1) % mark_len
        };
        let (w, h) = probe_image_dimensions(path).unwrap_or((1024, 1024));
        let asset_url = resolver.asset(&format!("brand/{file}"));
        let badge = format!("{w}&times;{h}");
        mark_primary.push_str(&format!(
            "<figure id=\"brand-mark-{idx}\" class=\"carousel-slide carousel-slide--compact gallery-card\"><div class=\"carousel-media carousel-media--square{extra_media}\"><span class=\"carousel-badge\">{badge}</span><img class=\"{cls}\" src=\"{}\" alt=\"{}\" width=\"{w}\" height=\"{h}\" loading=\"lazy\"></div>\
<figcaption class=\"gallery-label\"><span>{}</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{}\">{file}</a><a class=\"carousel-btn\" href=\"#brand-mark-{prev}\" aria-label=\"Previous slide\">&larr;</a><a class=\"carousel-btn\" href=\"#brand-mark-{next}\" aria-label=\"Next slide\">&rarr;</a></span></figcaption></figure>\n",
            html_escape(&asset_url),
            html_escape(label),
            html_escape(label),
            html_escape(&asset_url),
        ));
        mark_clone.push_str(&format!(
            "<figure class=\"carousel-slide carousel-slide--compact gallery-card\"><div class=\"carousel-media carousel-media--square{extra_media}\"><span class=\"carousel-badge\">{badge}</span><img class=\"{cls}\" src=\"{}\" alt=\"\" width=\"{w}\" height=\"{h}\" loading=\"lazy\"></div>\
<figcaption class=\"gallery-label\"><span>{}</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" tabindex=\"-1\" href=\"{}\">{file}</a></span></figcaption></figure>\n",
            html_escape(&asset_url),
            html_escape(label),
            html_escape(&asset_url),
        ));
        mark_dots.push_str(&format!(
            "<a class=\"carousel-dot\" href=\"#brand-mark-{idx}\">{}</a>",
            html_escape(label),
        ));
    }

    let wp_total = data.wallpapers.len();
    let wp_desktop = data
        .wallpapers
        .iter()
        .filter(|w| w.device_kind == "desktop")
        .count();
    let wp_ultrawide = data
        .wallpapers
        .iter()
        .filter(|w| w.device_kind == "ultrawide")
        .count();
    let wp_mobile = data
        .wallpapers
        .iter()
        .filter(|w| w.device_kind == "mobile")
        .count();
    let mut wp_primary = String::new();
    let mut wp_clone = String::new();
    let mut wallpaper_dots = String::new();
    let mut wallpaper_rows = String::new();
    for (idx, wp) in data.wallpapers.iter().enumerate() {
        let prev = if wp_total == 0 {
            0
        } else {
            (idx + wp_total - 1) % wp_total
        };
        let next = if wp_total == 0 {
            0
        } else {
            (idx + 1) % wp_total
        };
        let file = html_escape(&wp.filename);
        let label = html_escape(&wp.label);
        let device = html_escape(&wp.device_label);
        let res = html_escape(&wp.resolution);
        let kind = html_escape(&wp.device_kind);
        match target {
            SiteTarget::Website => {
                let url = html_escape(&resolver.asset(&format!("wallpapers/{}", wp.filename)));
                wp_primary.push_str(&format!(
                    "<figure id=\"wp-slide-{idx}\" data-wp=\"{kind}\" class=\"carousel-slide gallery-card\"><div class=\"carousel-media\"><span class=\"carousel-badge\">{device} &middot; {res}</span><img src=\"{url}\" alt=\"{label} — {device} ({res})\" width=\"{}\" height=\"{}\" loading=\"lazy\"></div><figcaption class=\"gallery-label\"><span>{label}</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{url}\" download=\"{file}\">Download</a><a class=\"carousel-btn\" href=\"#wp-slide-{prev}\" aria-label=\"Previous slide\">&larr;</a><a class=\"carousel-btn\" href=\"#wp-slide-{next}\" aria-label=\"Next slide\">&rarr;</a></span></figcaption></figure>\n",
                    wp.width, wp.height
                ));
                wp_clone.push_str(&format!(
                    "<figure data-wp=\"{kind}\" class=\"carousel-slide gallery-card\"><div class=\"carousel-media\"><span class=\"carousel-badge\">{device} &middot; {res}</span><img src=\"{url}\" alt=\"\" width=\"{}\" height=\"{}\" loading=\"lazy\"></div><figcaption class=\"gallery-label\"><span>{label}</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" tabindex=\"-1\" href=\"{url}\" download=\"{file}\">Download</a></span></figcaption></figure>\n",
                    wp.width, wp.height
                ));
                wallpaper_rows.push_str(&format!(
                    "<tr data-wp=\"{kind}\"><td>{device}</td><td class=\"nowrap\"><code>{res}</code></td><td>{label}</td><td><a href=\"{url}\" download=\"{file}\">{file}</a></td></tr>\n"
                ));
            }
            SiteTarget::GhPages => {
                let url = format!("https://prangri.dev/assets/wallpapers/{file}");
                wp_primary.push_str(&format!(
                    "<figure id=\"wp-slide-{idx}\" data-wp=\"{kind}\" class=\"carousel-slide gallery-card\"><div class=\"carousel-media carousel-media--gh\"><span class=\"status-pill status-pill--accent\">{device}</span><h3>{label}</h3><p class=\"muted\"><code>{res}</code></p></div><figcaption class=\"gallery-label\"><a href=\"{url}\" rel=\"noopener noreferrer\">{file}</a><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"#wp-slide-{prev}\" aria-label=\"Previous slide\">&larr;</a><a class=\"carousel-btn\" href=\"#wp-slide-{next}\" aria-label=\"Next slide\">&rarr;</a></span></figcaption></figure>\n"
                ));
                wp_clone.push_str(&format!(
                    "<figure data-wp=\"{kind}\" class=\"carousel-slide gallery-card\"><div class=\"carousel-media carousel-media--gh\"><span class=\"status-pill status-pill--accent\">{device}</span><h3>{label}</h3><p class=\"muted\"><code>{res}</code></p></div><figcaption class=\"gallery-label\"><a tabindex=\"-1\" href=\"{url}\" rel=\"noopener noreferrer\">{file}</a></figcaption></figure>\n"
                ));
                wallpaper_rows.push_str(&format!(
                    "<tr data-wp=\"{kind}\"><td>{device}</td><td class=\"nowrap\"><code>{res}</code></td><td>{label}</td><td><a href=\"{url}\" rel=\"noopener noreferrer\">{file}</a></td></tr>\n"
                ));
            }
        }
        wallpaper_dots.push_str(&format!(
            "<a class=\"carousel-dot\" data-wp=\"{kind}\" href=\"#wp-slide-{idx}\">{label}</a>"
        ));
    }

    format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / Brand</p>\n\
<div class=\"eyebrow\">{} BRAND &amp; THEME STUDIO</div>\n\
<h1>Prangri Indranila Tokens &amp; Identity</h1>\n\
<p class=\"lead\">Canonical dark and light palettes parsed directly from <code>brand/themes/prangri.toml</code> and reconciled with <code>pn-sbc/src/theme.rs</code>. Use the header mode and CVD toggles to preview tokens live.</p>\n\
<p class=\"muted\">Looking for the full 11-family Tantrh theme studio? Visit <a href=\"https://sharbh.dev/brand/\" rel=\"noopener noreferrer\">sharbh.dev/brand/</a> &middot; <a href=\"https://shulni.dev/brand/\" rel=\"noopener noreferrer\">shulni.dev/brand/</a> &middot; <a href=\"https://mandrh.dev/brand/\" rel=\"noopener noreferrer\">mandrh.dev/brand/</a>.</p>\n\
<h2>Chrome Token Swatches &amp; Computed Contrast</h2>\n\
<div class=\"grid grid-3\">\n{swatches}</div>\n\
<h2>Typography &amp; Sharbh Nerd Font Suite</h2>\n\
<p class=\"muted\"><code>prangri.dev</code> serves self-hosted, subsetted <code>Apache-2.0</code> WOFF 1.0 webfonts built automatically from <code>Tantrh/sharbh</code> (<code>0 B</code> font binaries in Git, <code>font-src 'self'</code>). Documentation prose promotes <code>&quot;Sharbh Nerd Font&quot;</code> via <code>--pn-font-sans</code>, while code blocks and proof tables promote <code>&quot;Sharbh Mono Nerd Font&quot;</code> and <code>&quot;Sharbh Symbols Nerd Font&quot;</code> via <code>--pn-font-mono</code>; <code>pn-sbc</code> retains its clean-room <code>Apache-2.0</code> <code>8x16</code> monochrome bitmap ROM.</p>\n\
<p><a class=\"btn btn-primary\" href=\"https://sharbh.dev/fonts/\" rel=\"noopener noreferrer\">Open Sharbh Live Font Specimen {arrow_r}</a></p>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Target / Token</th><th>Family Stack</th><th>License</th><th>Role</th></tr></thead><tbody>\n\
<tr><td><code>--pn-font-mono</code></td><td><code>&quot;Sharbh Mono Nerd Font&quot;, &quot;Sharbh Symbols Nerd Font&quot;, ui-monospace</code></td><td><code>Apache-2.0</code></td><td>Code blocks, proof logs, ABI signatures, and PUA icons</td></tr>\n\
<tr><td><code>--pn-font-sans</code></td><td><code>&quot;Sharbh Nerd Font&quot;, &quot;SF Pro Display&quot;, system-ui</code></td><td><code>Apache-2.0</code></td><td>Documentation prose and desktop/web UI</td></tr>\n\
<tr><td><code>pn-sbc</code> ROM</td><td><code>pn-sbc-8x16-ascii-box</code> (<code>95</code> ASCII + box-drawing glyphs)</td><td><code>Apache-2.0</code></td><td><code>512 MiB</code> SBC <code>RGB565</code> / <code>C8</code> framebuffer fallback</td></tr>\n\
</tbody></table></div>\n\
<div class=\"card prose\"><pre><code>// StranglerSeam + Safety Capsule contract\nif risk &gt;= Risk::High &amp;&amp; !capsule.is_sealed() {{\n    return GateDecision::Deny;\n}}</code></pre>\n\
<p class=\"muted\">Install the full 14-variant desktop suite locally by running <code>cargo xtask font install</code> inside <code>Tantrh/sharbh</code>.</p></div>\n\
<h2>Brand Asset Gallery</h2>\n\
<section class=\"brand-carousel\" aria-roledescription=\"carousel\" aria-label=\"Brand Asset Gallery\">\n\
<input class=\"carousel-radio\" type=\"checkbox\" id=\"art-manual\">\n\
<div class=\"carousel-toolbar\"><span class=\"carousel-hint\">Scroll-snap rail (0 Hz idle) &middot; Hover to zoom</span><label class=\"carousel-toggle\" for=\"art-manual\"><span class=\"carousel-dot-live\" aria-hidden=\"true\"></span> Auto-glide</label></div>\n\
<div class=\"carousel-viewport\" tabindex=\"0\">\n\
<div class=\"carousel-track\">\n\
<div class=\"carousel-group\">\n{wide_primary}</div>\n\
<div class=\"carousel-group carousel-group--clone\" aria-hidden=\"true\">\n{wide_clone}</div>\n\
</div>\n</div>\n\
<nav class=\"carousel-dots\" aria-label=\"Brand artwork slides\">{wide_dots}</nav>\n\
</section>\n\
<h3>Emblems &amp; Marks</h3>\n\
<section class=\"brand-carousel\" aria-roledescription=\"carousel\" aria-label=\"Emblems and Marks\">\n\
<input class=\"carousel-radio\" type=\"checkbox\" id=\"mark-manual\">\n\
<div class=\"carousel-toolbar\"><span class=\"carousel-hint\">Scroll-snap rail (0 Hz idle) &middot; Hover to zoom</span><label class=\"carousel-toggle\" for=\"mark-manual\"><span class=\"carousel-dot-live\" aria-hidden=\"true\"></span> Auto-glide</label></div>\n\
<div class=\"carousel-viewport\" tabindex=\"0\">\n\
<div class=\"carousel-track carousel-track--marks\">\n\
<div class=\"carousel-group\">\n{mark_primary}</div>\n\
<div class=\"carousel-group carousel-group--clone\" aria-hidden=\"true\">\n{mark_clone}</div>\n\
</div>\n</div>\n\
<nav class=\"carousel-dots\" aria-label=\"Emblems and marks slides\">{mark_dots}</nav>\n\
</section>\n\
<h3>Wallpapers</h3>\n\
<div class=\"wp-stage\">\n\
<input class=\"carousel-radio\" type=\"radio\" name=\"wp-filter\" id=\"wp-all\" checked>\
<input class=\"carousel-radio\" type=\"radio\" name=\"wp-filter\" id=\"wp-desktop\">\
<input class=\"carousel-radio\" type=\"radio\" name=\"wp-filter\" id=\"wp-ultrawide\">\
<input class=\"carousel-radio\" type=\"radio\" name=\"wp-filter\" id=\"wp-mobile\">\n\
<div class=\"wp-filter-bar\" role=\"group\" aria-label=\"Filter wallpapers by device\">\
<label class=\"wp-filter-pill\" for=\"wp-all\">All ({wp_total})</label>\
<label class=\"wp-filter-pill\" for=\"wp-desktop\">Desktop 16:9 ({wp_desktop})</label>\
<label class=\"wp-filter-pill\" for=\"wp-ultrawide\">Ultrawide 21:9 ({wp_ultrawide})</label>\
<label class=\"wp-filter-pill\" for=\"wp-mobile\">Mobile 9:19.5 ({wp_mobile})</label>\
</div>\n\
<section class=\"brand-carousel\" aria-roledescription=\"carousel\" aria-label=\"Wallpapers\">\n\
<input class=\"carousel-radio\" type=\"checkbox\" id=\"wp-manual\">\n\
<div class=\"carousel-toolbar\"><span class=\"carousel-hint\">Scroll-snap rail (0 Hz idle) &middot; Hover to zoom</span><label class=\"carousel-toggle\" for=\"wp-manual\"><span class=\"carousel-dot-live\" aria-hidden=\"true\"></span> Auto-glide</label></div>\n\
<div class=\"carousel-viewport\" tabindex=\"0\">\n\
<div class=\"carousel-track carousel-track--wallpapers\">\n\
<div class=\"carousel-group\">\n{wp_primary}</div>\n\
<div class=\"carousel-group carousel-group--clone\" aria-hidden=\"true\">\n{wp_clone}</div>\n\
</div>\n</div>\n\
<nav class=\"carousel-dots\" aria-label=\"Wallpaper slides\">{wallpaper_dots}</nav>\n\
</section>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Device</th><th>Resolution</th><th>Artwork</th><th>Download</th></tr></thead><tbody>\n{wallpaper_rows}\
</tbody></table></div>\n\
</div>\n\
<h3 id=\"print-pack\">Print &amp; Sticker Vector Pack</h3>\n\
<p class=\"muted\">Print-flattened Register A vector masters for personal laptop stickers and free non-profit meetup giveaways under <a href=\"https://github.com/Tantrh/prangri/blob/main/TRADEMARKS.md\" rel=\"noopener noreferrer\">TRADEMARKS.md</a>.</p>\n\
<div class=\"grid-3 print-pack-grid\">\n\
<figure class=\"gallery-card\"><div class=\"carousel-media carousel-media--square carousel-media--contain print-media--dark\"><span class=\"carousel-badge\">256&times;256 &middot; SVG</span><img src=\"{print_dark_url}\" alt=\"Prangri dark-substrate print mark\" width=\"256\" height=\"256\" loading=\"lazy\"></div><figcaption class=\"gallery-label\"><span>Dark Substrate Mark</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{print_dark_url}\" download=\"prangri-mark-dark.svg\">Download</a></span></figcaption></figure>\n\
<figure class=\"gallery-card\"><div class=\"carousel-media carousel-media--square carousel-media--contain print-media--light\"><span class=\"carousel-badge\">256&times;256 &middot; SVG</span><img src=\"{print_light_url}\" alt=\"Prangri light-substrate print mark\" width=\"256\" height=\"256\" loading=\"lazy\"></div><figcaption class=\"gallery-label\"><span>Light Substrate Mark</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{print_light_url}\" download=\"prangri-mark-light.svg\">Download</a></span></figcaption></figure>\n\
<figure class=\"gallery-card\"><div class=\"carousel-media carousel-media--square carousel-media--contain print-media--dark\"><span class=\"carousel-badge\">300&times;300 &middot; SVG</span><img src=\"{print_sticker_url}\" alt=\"Prangri die-cut sticker artwork with bleed and cut contour\" width=\"300\" height=\"300\" loading=\"lazy\"></div><figcaption class=\"gallery-label\"><span>Die-Cut Sticker</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{print_sticker_url}\" download=\"prangri-sticker-diecut.svg\">Download</a></span></figcaption></figure>\n\
</div>\n\
<h2 id=\"lockups\">Wordmark Lockups &amp; Guardrails</h2>\n\
<p class=\"muted\">Official horizontal SVG lockups pairing the geometric mark with the <code>PRAHN-gree</code> wordmark. Use on headers, slides, and docs with at least 20% clear space.</p>\n\
<div class=\"lockup-grid\">\n\
<figure class=\"gallery-card\"><div class=\"lockup-stage lockup-stage--dark\"><img src=\"{lockup_dark_url}\" alt=\"Prangri horizontal wordmark lockup for dark backgrounds\" width=\"520\" height=\"128\" loading=\"lazy\"></div><figcaption class=\"gallery-label\"><span>Dark Background Lockup</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{lockup_dark_url}\" download=\"prangri-lockup-dark.svg\">Download SVG</a></span></figcaption></figure>\n\
<figure class=\"gallery-card\"><div class=\"lockup-stage lockup-stage--light\"><img src=\"{lockup_light_url}\" alt=\"Prangri horizontal wordmark lockup for light backgrounds\" width=\"520\" height=\"128\" loading=\"lazy\"></div><figcaption class=\"gallery-label\"><span>Light Background Lockup</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{lockup_light_url}\" download=\"prangri-lockup-light.svg\">Download SVG</a></span></figcaption></figure>\n\
</div>\n\
<div class=\"guardrail-grid\">\n\
<div class=\"guardrail-card guardrail-card--do\"><h4>Do</h4><ul><li>Pronounce <strong>PRAHN-gree</strong> and use prefix <code>pn</code>.</li><li>State license as <code>Apache-2.0</code>.</li><li>Keep the silver crescent moon upright with horns pointing up.</li><li>Preserve at least 20% empty clear space around the outer tile.</li></ul></div>\n\
<div class=\"guardrail-card guardrail-card--dont\"><h4>Do Not</h4><ul><li>Do not use retired legacy two-letter or banned three-letter prefixes.</li><li>Do not rotate, stretch, or add drop shadows to SVG marks.</li><li>Do not place text or UI badges inside raster artwork.</li><li>Do not ship <code>brand/drafts/</code> or <code>brand/social/</code> in public sites.</li></ul></div>\n\
</div>\n\
<h2 id=\"origin\">Why the Name Prangri?</h2>\n\
<div class=\"card prose\">\
<p>In Tantrh, <strong>Prangri</strong> (<code>PRAHN-gree</code>) represents disciplined interface containment: isolating untrusted external inputs and keeping every rendered surface deterministic and bounded.</p>\
<p class=\"muted\">Brand kits: <a href=\"https://sharbh.dev/brand/\" rel=\"noopener noreferrer\">sharbh.dev/brand/</a> &middot; <a href=\"https://shulni.dev/brand/\" rel=\"noopener noreferrer\">shulni.dev/brand/</a> &middot; <a href=\"https://mandrh.dev/brand/\" rel=\"noopener noreferrer\">mandrh.dev/brand/</a>. Exploration drafts and social media packs are excluded from public site builds.</p>\
</div>\n",
        html_escape(&resolver.href("/")),
        icon("sparkles"),
        arrow_r = icon("arrow-right"),
        print_dark_url = html_escape(&resolver.asset("print/mark-dark.svg")),
        print_light_url = html_escape(&resolver.asset("print/mark-light.svg")),
        print_sticker_url = html_escape(&resolver.asset("print/sticker-diecut.svg")),
        lockup_dark_url = html_escape(&resolver.asset("brand/lockup-dark.svg")),
        lockup_light_url = html_escape(&resolver.asset("brand/lockup-light.svg")),
    )
}

fn render_glossary_page(resolver: &UrlResolver) -> String {
    let entries: &[(&str, &str, &str)] = &[
        (
            "StranglerSeam",
            "Boundary",
            "Trait boundary that lets hosts swap UI backends (gpui, pn-render, or pn-sbc) without coupling domain state.",
        ),
        (
            "Safety Capsules",
            "Accessibility",
            "High-contrast, colorblind-safe risk badges locked across all 24 themes and hardware C8 palette slots 0..32.",
        ),
        (
            "Misery Floor",
            "Hardware",
            "Worst-case hardware target: a 512 MiB RAM Linux SBC with no GPU driver (<= 32 MiB idle VmRSS).",
        ),
        (
            "W1 – W5",
            "Benchmarks",
            "W1 startup and 0 Hz idle; W2 500-keystroke isolation; W3 PTY flood and a11y throttle; W4 50-morph leak check; W5 WebGPU-to-Canvas2D failover.",
        ),
        (
            "G11 / G13 / G14 / G16",
            "Gates",
            "G11 intent non-reentrancy; G13 48-state quantized RGB565/C8 contrast audit; G14 SBC workloads budget; G16 byte-exact C11 sbc.h ABI match.",
        ),
        (
            "CUJ 1 – CUJ 4",
            "Journeys",
            "Critical User Journeys covering 120 Hz editing, GPU-less fallback, single-bundle Web boot, and 10-foot TV kiosk operation.",
        ),
        (
            "INV-GUI-02",
            "Security",
            "Clipboard quarantine rule rejecting oversized or hostile HTML/image paste bytes before editor insertion.",
        ),
        (
            "INV-GUI-08",
            "Security",
            "Fail-closed overlay occlusion rule so Band 2 SafetyModals occlude embedded views and trap focus.",
        ),
        (
            "K-INV-12",
            "Security",
            "Pre-write secret scrubbing applied to telemetry rings before logs hit disk.",
        ),
        (
            "Wave 0 / Wave 2",
            "Milestones",
            "Wave 0 is the <= 300 LOC KMS/DRM probe (probes/sbc/). Wave 2 is the ABI-frozen C11 core (wave2/sbc/).",
        ),
        (
            "Track A / Track B",
            "Tracks",
            "Track A is pure-Rust desktop/IDE code (sharbh). Track B holds Shulni and low-memory SBC display cores.",
        ),
        (
            "sr / srx / pn / sn",
            "Prefixes",
            "Sharbh uses sr/srx (sharbh.dev). Prangri uses pn (prangri.dev). Shulni uses sn/.sn (shulni.dev).",
        ),
    ];

    let mut rows = String::new();
    for (term, cat, def) in entries {
        rows.push_str(&format!(
            "<tr><td><strong><code>{}</code></strong></td><td><span class=\"badge-pill\">{cat}</span></td><td>{}</td></tr>\n",
            html_escape(term),
            html_escape(def),
        ));
    }

    format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / Glossary</p>\n\
<div class=\"eyebrow\">{} ZERO-JS TERMINOLOGY INDEX</div>\n\
<h1>Glossary &amp; Gate Index</h1>\n\
<p class=\"lead\">Plain-English definitions for internal gate IDs, invariants, hardware targets, and Tantrh naming prefixes.</p>\n\
<div class=\"table-scroll\"><table><thead><tr><th>Term / Code</th><th>Category</th><th>Meaning</th></tr></thead><tbody>\n{rows}</tbody></table></div>\n",
        html_escape(&resolver.href("/")),
        icon("book-open"),
    )
}

fn build_route_map(data: &SiteData) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for d in &data.design_docs {
        map.insert(d.rel_path.clone(), format!("/docs/design/{}/", d.slug));
    }
    for d in &data.spec_docs {
        map.insert(d.rel_path.clone(), format!("/docs/specs/{}/", d.slug));
    }
    for d in &data.adr_docs {
        map.insert(d.rel_path.clone(), format!("/docs/adr/{}/", d.slug));
    }
    for d in &data.guide_docs {
        map.insert(d.rel_path.clone(), format!("/docs/guides/{}/", d.slug));
    }
    for d in &data.principle_docs {
        map.insert(d.rel_path.clone(), format!("/docs/principles/{}/", d.slug));
    }
    for d in &data.feature_docs {
        map.insert(d.rel_path.clone(), format!("/docs/features/{}/", d.slug));
    }
    for d in &data.brand_docs {
        map.insert(d.rel_path.clone(), format!("/docs/brand/{}/", d.slug));
    }
    for d in &data.dossier_docs {
        map.insert(d.rel_path.clone(), format!("/docs/dossiers/{}/", d.slug));
    }
    for d in &data.research_docs {
        map.insert(d.rel_path.clone(), format!("/docs/research/{}/", d.slug));
    }
    for d in &data.learn_docs {
        map.insert(d.rel_path.clone(), format!("/docs/learn/{}/", d.slug));
    }
    for d in &data.plan_docs {
        map.insert(d.rel_path.clone(), format!("/docs/plan/{}/", d.slug));
    }
    map.insert("design/README.md".to_owned(), "/docs/design/".to_owned());
    map.insert("specs/README.md".to_owned(), "/docs/specs/".to_owned());
    map.insert("adr/README.md".to_owned(), "/docs/adr/".to_owned());
    map.insert(
        "principles/README.md".to_owned(),
        "/docs/principles/".to_owned(),
    );
    map.insert(
        "features/README.md".to_owned(),
        "/docs/features/".to_owned(),
    );
    map.insert(
        "dossiers/README.md".to_owned(),
        "/docs/dossiers/".to_owned(),
    );
    map.insert(
        "research/README.md".to_owned(),
        "/docs/research/".to_owned(),
    );
    map.insert("learn/README.md".to_owned(), "/learn/".to_owned());
    map.insert(
        "learn/quickstart.md".to_owned(),
        "/learn/quickstart/".to_owned(),
    );
    map.insert("learn/katas.yaml".to_owned(), "/learn/katas/".to_owned());
    map.insert("plan/README.md".to_owned(), "/docs/plan/".to_owned());
    map
}

fn build_llms_txt(data: &SiteData, proofs: &ProofBundle, resolver: &UrlResolver) -> String {
    let gates_passed = proofs.gate_report.gates.iter().filter(|g| g.passed).count();
    let gates_total = proofs.gate_report.gates.len();
    let mut out = format!(
        "# Prangri\n\n> Security-hardened Apache-2.0 UI toolkit in Shulni for every screen — across desktop, web (<= 2.0 MiB gzip), mobile, tablet, TV, and 512 MiB SBCs — with zero Electron bloat, zero embedded royalties, and unspoofable Safety Capsules. {} Wave 2 .sn modules, {} Wave 3 .sn packages, 120 Hz pn-ffi leaf, 6 Arcade games. Version: {}. Gates: {gates_passed}/{gates_total} passed.\n\n## Key Pages\n",
        data.wave2_modules.len(),
        data.wave3_packages.len(),
        data.version
    );
    for (route, label) in [
        ("/", "Overview"),
        ("/proofs/", "Visual Proofs & Live Verification Gates"),
        ("/crates/", "Workspace Crates & SBC ABI"),
        ("/reference/", "Source-Verified Prangri Reference"),
        ("/reference/abi/", "C11 ABI Golden Manifest"),
        ("/docs/", "Documentation Hub"),
        ("/docs/principles/", "Core Principles (P-01 to P-10)"),
        (
            "/docs/dossiers/",
            "Eighteen Contemporary GUI Toolkit Dossiers",
        ),
        ("/docs/research/", "Verified Research Corpus (T1-T5)"),
        ("/learn/", "Learn Prangri (5-Minute Onboarding Hub)"),
        ("/learn/quickstart/", "Five-Minute Standalone Quickstart"),
        ("/learn/katas/", "Onboarding Katas"),
        ("/learn/cookbook-gates/", "Cookbook: Gates and ABI"),
        ("/learn/cookbook-abi/", "Cookbook: Verify C11 ABI"),
        (
            "/learn/cookbook-morph/",
            "Cookbook: Verify Gates, Morph, and Katas",
        ),
        (
            "/learn/cookbook-sbc/",
            "Cookbook: Verify SBC Budgets, SBOM, and Site",
        ),
        (
            "/learn/cookbook-pr/",
            "Cookbook: Ship Your First Signed PR in 15 Minutes",
        ),
        (
            "/learn/cookbook-pn-kit/",
            "Cookbook: Export Prangri Widgets Across Six Surfaces with pn-kit",
        ),
        (
            "/learn/first-hour/",
            "First-Hour Desktop Preview Quickstart",
        ),
        ("/learn/troubleshooting/", "Troubleshooting Guide"),
        ("/docs/learn/", "Role-Based Learning Guides"),
        ("/docs/plan/", "Feature Backlog & Plan DAG"),
        ("/brand/", "Brand & Theme Studio"),
        ("/showcase/", "Morph Fidelity Showcase"),
        ("/play/studio/", "Live SBC Studio (WASM)"),
        ("/glossary/", "Glossary & Gate Index"),
    ] {
        out.push_str(&format!("- [{label}]({})\n", resolver.canonical(route)));
    }
    out.push_str(&format!(
        "\n## Tantrh\n\
- [Tantrh (company hub)](https://tantrh.com/llms.txt): Parent company and repository index.\n\
- [Sharbh](https://sharbh.dev/): {}\n\
- [Sharbh Hub (hub.sharbh.dev)](https://hub.sharbh.dev/)\n\
- [Sharbh Marketplace (market.sharbh.dev)](https://market.sharbh.dev/)\n\
- [Prangri](https://prangri.dev/): {}\n\
- [Prangri Hub (hub.prangri.dev)](https://hub.prangri.dev/)\n\
- [Prangri Marketplace (market.prangri.dev)](https://market.prangri.dev/)\n\
- [Shulni](https://shulni.dev/): {}\n\
- [Shulni Hub (hub.shulni.dev)](https://hub.shulni.dev/)\n\
- [Shulni Marketplace (market.shulni.dev)](https://market.shulni.dev/)\n\
- [Mandrh](https://mandrh.dev/): {}\n\
- [Investors (Tantrh)](https://tantrh.com/investors/)\n",
        data.narrative.trinity_sharbh,
        data.narrative.trinity_prangri,
        data.narrative.trinity_shulni,
        data.narrative.trinity_mandrh,
    ));
    out.push_str("\n## Design & Specifications\n");
    for d in data.design_docs.iter().filter(|d| !d.is_superseded) {
        out.push_str(&format!(
            "- [{}]({})\n",
            d.title,
            resolver.canonical(&format!("/docs/design/{}/", d.slug))
        ));
    }
    for d in &data.spec_docs {
        out.push_str(&format!(
            "- [{}]({})\n",
            d.title,
            resolver.canonical(&format!("/docs/specs/{}/", d.slug))
        ));
    }
    for d in &data.adr_docs {
        out.push_str(&format!(
            "- [{}]({})\n",
            d.title,
            resolver.canonical(&format!("/docs/adr/{}/", d.slug))
        ));
    }
    out
}

fn build_llms_full_txt(data: &SiteData) -> String {
    let mut out = format!(
        "# Prangri Normative Corpus (v{})\n\n> Active principles, design documents, normative specifications, and accepted ADRs.\n",
        data.version
    );
    for d in data
        .principle_docs
        .iter()
        .chain(data.design_docs.iter().filter(|d| !d.is_superseded))
        .chain(data.spec_docs.iter())
        .chain(data.adr_docs.iter())
    {
        out.push_str(&format!(
            "\n---\n\n<!-- source: {} -->\n{}\n",
            d.rel_path,
            protect_emails(d.body_md.trim())
        ));
    }
    out
}
