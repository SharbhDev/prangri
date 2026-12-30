//! Shared page shell, metadata, and JSON-LD.

use super::*;

pub(super) struct ShellCtx<'a> {
    pub(super) data: &'a SiteData,
    pub(super) proofs: &'a ProofBundle,
    pub(super) target: SiteTarget,
    pub(super) resolver: &'a UrlResolver,
    pub(super) git_sha: &'a str,
}

#[derive(Default, Clone, Copy)]
pub(super) struct ShellMeta<'a> {
    pub(super) noindex: bool,
    pub(super) og_image: Option<&'a str>,
    pub(super) extra_head: &'a str,
    pub(super) extra_script: &'a str,
    pub(super) footer_mode: Option<&'a str>,
    pub(super) canonical_route: Option<&'a str>,
}

pub(super) fn page_shell(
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

pub(super) fn is_dense_subpage(route: &str) -> bool {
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

pub(super) fn page_shell_with_meta(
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

pub(super) fn json_ld_escape(input: &str) -> String {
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

pub(super) fn render_home_json_ld(version: &str, canonical_home: &str) -> String {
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
