//! Documentation hub and category index routes.

use super::*;

pub(super) fn insert_docs_routes(
    ctx: &ShellCtx<'_>,
    data: &SiteData,
    resolver: &UrlResolver,
    route_map: &BTreeMap<String, String>,
    pages: &mut BTreeMap<String, String>,
) {
    // Docs Hub & Category Indexes
    pages.insert(
        "/docs/".to_owned(),
        page_shell(
            ctx,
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
            ctx,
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
            ctx,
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
            ctx,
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
            ctx,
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
            ctx,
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
            ctx,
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
            ctx,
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
            ctx,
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
            ctx,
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
            ctx,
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
            ctx,
            "/learn/",
            "Learn Prangri",
            "Start with Prangri in five minutes: three entry doors, role guides, and Tantrh portals.",
            false,
            &render_learn_hub(resolver),
        ),
    );
    if let Some(qs_doc) = data.learn_docs.iter().find(|d| d.slug == "quickstart") {
        let qs_body = render_learn_quickstart(ctx, route_map, qs_doc);
        pages.insert(
            "/learn/quickstart/".to_owned(),
            page_shell(
                ctx,
                "/learn/quickstart/",
                "Five-Minute Quickstart",
                "Run the 23-gate pure-Rust Prangri suite locally with zero external tools.",
                false,
                &qs_body,
            ),
        );
    }
    if let Some(tb_doc) = data.learn_docs.iter().find(|d| d.slug == "troubleshooting") {
        let tb_body = render_learn_doc_page(ctx, route_map, tb_doc, "Troubleshooting");
        pages.insert(
            "/learn/troubleshooting/".to_owned(),
            page_shell(
                ctx,
                "/learn/troubleshooting/",
                "Troubleshooting Guide",
                "Four-part cards for ABI drift, REUSE.toml, DCO hooks, and optional SRX_SN_BIN parity.",
                false,
                &tb_body,
            ),
        );
    }
    if let Some(cb_doc) = data.learn_docs.iter().find(|d| d.slug == "cookbook-gates") {
        let cb_body = render_learn_doc_page(ctx, route_map, cb_doc, "Cookbook: Gates");
        pages.insert(
            "/learn/cookbook-gates/".to_owned(),
            page_shell(
                ctx,
                "/learn/cookbook-gates/",
                "Cookbook: Gates and ABI",
                "Run the 23 live gates, SBC workloads, C11 ABI check, and docs check offline.",
                false,
                &cb_body,
            ),
        );
    }
    if let Some(cb_doc) = data.learn_docs.iter().find(|d| d.slug == "cookbook-abi") {
        let cb_body = render_learn_doc_page(ctx, route_map, cb_doc, "Cookbook: ABI");
        pages.insert(
            "/learn/cookbook-abi/".to_owned(),
            page_shell(
                ctx,
                "/learn/cookbook-abi/",
                "Cookbook: Verify C11 ABI",
                "Verify .srx/abi-golden.yaml, run pn-ffi tests, and check all ten katas offline.",
                false,
                &cb_body,
            ),
        );
    }
    if let Some(cb_doc) = data.learn_docs.iter().find(|d| d.slug == "cookbook-morph") {
        let cb_body = render_learn_doc_page(ctx, route_map, cb_doc, "Cookbook: Morph");
        pages.insert(
            "/learn/cookbook-morph/".to_owned(),
            page_shell(
                ctx,
                "/learn/cookbook-morph/",
                "Cookbook: Morph Probe and Katas",
                "Validate gates, emit morph probe JSON, check docs, and verify all ten katas offline.",
                false,
                &cb_body,
            ),
        );
    }
    if let Some(cb_doc) = data.learn_docs.iter().find(|d| d.slug == "cookbook-sbc") {
        let cb_body = render_learn_doc_page(ctx, route_map, cb_doc, "Cookbook: SBC");
        pages.insert(
            "/learn/cookbook-sbc/".to_owned(),
            page_shell(
                ctx,
                "/learn/cookbook-sbc/",
                "Cookbook: SBC, SBOM, and Site",
                "Verify golden C11 ABI, SPDX SBOM, katas, and static portal outputs offline.",
                false,
                &cb_body,
            ),
        );
    }
    if let Some(cb_doc) = data.learn_docs.iter().find(|d| d.slug == "cookbook-pr") {
        let cb_body = render_learn_doc_page(ctx, route_map, cb_doc, "Cookbook: First PR");
        pages.insert(
            "/learn/cookbook-pr/".to_owned(),
            page_shell(
                ctx,
                "/learn/cookbook-pr/",
                "Cookbook: First Signed DCO PR",
                "Install hooks, verify ABI and twelve katas, and open a signed DCO PR in 15 minutes.",
                false,
                &cb_body,
            ),
        );
    }
    if let Some(fh_doc) = data.learn_docs.iter().find(|d| d.slug == "first-hour") {
        let fh_body = render_learn_doc_page(ctx, route_map, fh_doc, "First Hour");
        pages.insert(
            "/learn/first-hour/".to_owned(),
            page_shell(
                ctx,
                "/learn/first-hour/",
                "First-Hour Desktop Preview Quickstart",
                "Open a live Prangri window on macOS, Linux, or Windows, write the pn.first-hour.v1 receipt, and read the alpha limits.",
                false,
                &fh_body,
            ),
        );
    }
    if let Some(cb_doc) = data.learn_docs.iter().find(|d| d.slug == "cookbook-pn-kit") {
        let cb_body = render_learn_doc_page(ctx, route_map, cb_doc, "Cookbook: pn-kit");
        pages.insert(
            "/learn/cookbook-pn-kit/".to_owned(),
            page_shell(
                ctx,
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
                ctx,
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
            ctx,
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
            ctx,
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
        ctx,
        route_map,
        "Design",
        "/docs/design",
        &data.design_docs,
        pages,
    );
    emit_doc_section(
        ctx,
        route_map,
        "Specs",
        "/docs/specs",
        &data.spec_docs,
        pages,
    );
    emit_doc_section(ctx, route_map, "ADRs", "/docs/adr", &data.adr_docs, pages);
    emit_doc_section(
        ctx,
        route_map,
        "Guides",
        "/docs/guides",
        &data.guide_docs,
        pages,
    );
    emit_doc_section(
        ctx,
        route_map,
        "Principles",
        "/docs/principles",
        &data.principle_docs,
        pages,
    );
    emit_doc_section(
        ctx,
        route_map,
        "Features",
        "/docs/features",
        &data.feature_docs,
        pages,
    );
    emit_doc_section(
        ctx,
        route_map,
        "Brand",
        "/docs/brand",
        &data.brand_docs,
        pages,
    );
    emit_doc_section(
        ctx,
        route_map,
        "Dossiers",
        "/docs/dossiers",
        &data.dossier_docs,
        pages,
    );
    emit_doc_section(
        ctx,
        route_map,
        "Research",
        "/docs/research",
        &data.research_docs,
        pages,
    );
    emit_doc_section(
        ctx,
        route_map,
        "Learn",
        "/docs/learn",
        &data.learn_docs,
        pages,
    );
    emit_doc_section(ctx, route_map, "Plan", "/docs/plan", &data.plan_docs, pages);
}
