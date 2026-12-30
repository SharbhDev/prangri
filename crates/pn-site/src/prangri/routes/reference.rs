//! Reference, learn, and doc section pages.

use super::*;

pub(super) fn render_reference_page(data: &SiteData, resolver: &UrlResolver) -> String {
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

pub(super) fn render_reference_abi_page(data: &SiteData, resolver: &UrlResolver) -> String {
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

pub(super) fn render_doc_index(
    title: &str,
    base: &str,
    docs: &[DocPage],
    resolver: &UrlResolver,
) -> String {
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

pub(super) fn emit_doc_section(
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

pub(super) fn render_learn_katas(data: &SiteData, resolver: &UrlResolver) -> String {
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

pub(super) fn render_learn_hub(resolver: &UrlResolver) -> String {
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

pub(super) fn render_learn_quickstart(
    ctx: &ShellCtx<'_>,
    route_map: &BTreeMap<String, String>,
    doc: &DocPage,
) -> String {
    render_learn_doc_page(ctx, route_map, doc, "Quickstart")
}

pub(super) fn render_learn_doc_page(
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

pub(super) fn render_doc_sidebar(
    data: &SiteData,
    resolver: &UrlResolver,
    active_route: &str,
) -> String {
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
