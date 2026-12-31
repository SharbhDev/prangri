//! Shared Architectural Editorial page shell, metadata, and JSON-LD.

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

fn needs_studio_css(route: &str) -> bool {
    route == "/brand/"
        || route.starts_with("/brand/")
        || route == "/showcase/"
        || route.starts_with("/showcase/")
        || route == "/play/studio/"
        || route.starts_with("/play/studio/")
        || route == "/fonts/"
        || route.starts_with("/fonts/")
}

fn needs_interactive_css(route: &str) -> bool {
    route == "/play/studio/"
        || route.starts_with("/play/studio/")
        || route == "/components/"
        || route.starts_with("/components/")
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
    let footer_mode_lbl = footer_mode.unwrap_or("0 B JS &middot; script-src &#39;none&#39;");
    let ShellCtx {
        data,
        proofs,
        target,
        resolver,
        git_sha,
    } = *ctx;

    let nav_items: &[(&str, &str)] = &[
        ("/docs/", "Docs"),
        ("/crates/", "Crates"),
        ("/docs/specs/", "Specs"),
        ("/brand/", "Brand"),
        ("/learn/", "Learn"),
    ];
    let mut nav_links = String::new();
    let mut mobile_links = String::new();
    for &(path, label) in nav_items {
        let active = if path == "/docs/" {
            route == "/docs/" || (route.starts_with("/docs/") && !route.starts_with("/docs/specs/"))
        } else {
            route == path || (path != "/" && route.starts_with(path))
        };
        let current = if active { " aria-current=\"page\"" } else { "" };
        let url = html_escape(&resolver.href(path));
        nav_links.push_str(&format!("<a href=\"{url}\"{current}>{label}</a>"));
        mobile_links.push_str(&format!("<a href=\"{url}\"{current}>{label}</a>"));
    }
    mobile_links.push_str("<hr class=\"mobile-nav-sep\">");
    mobile_links.push_str(
        "<a href=\"https://tantrh.com/\" rel=\"noopener noreferrer\">Tantrh</a>\
<a href=\"https://sharbh.dev/\" rel=\"noopener noreferrer\">Sharbh</a>\
<a href=\"https://shulni.dev/\" rel=\"noopener noreferrer\">Shulni</a>\
<a href=\"https://mandrh.dev/\" rel=\"noopener noreferrer\">Mandrh</a>\
<a href=\"https://tantrh.com/investors/\" rel=\"noopener noreferrer\">Investors</a>",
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

    let footer_html = format!(
        "<footer class=\"site-footer\">\
<div class=\"footer-cols\">\
<div class=\"footer-col\"><h4>Toolkit</h4><ul>\
<li><a href=\"{}\">Overview</a></li>\
<li><a href=\"{}\">Visual Proofs</a></li>\
<li><a href=\"{}\">Crates &amp; ABI</a></li>\
<li><a href=\"{}\">Components</a></li>\
<li><a href=\"{}\">Interactive Demos</a></li>\
<li><a href=\"{}\">Glossary</a></li>\
</ul></div>\
<div class=\"footer-col\"><h4>Documentation</h4><ul>\
<li><a href=\"{}\">Learn Hub</a></li>\
<li><a href=\"{}\">Docs Hub</a></li>\
<li><a href=\"{}\">Design Docs</a></li>\
<li><a href=\"{}\">Normative Specs</a></li>\
<li><a href=\"{}\">Accepted ADRs</a></li>\
</ul></div>\
<div class=\"footer-col\"><h4>Repository</h4><ul>\
<li><a href=\"{REPO_URL}\" rel=\"noopener noreferrer\">GitHub Source</a></li>\
<li><a href=\"{}\">Brand &amp; Tokens</a></li>\
<li><a href=\"{}\">llms.txt</a></li>\
<li><a href=\"{}\">rss.xml</a></li>\
<li><a href=\"{}\">build-manifest.json</a></li>\
</ul></div>\
<div class=\"footer-col\"><h4>Tantrh Suite</h4><ul>\
<li><a href=\"https://tantrh.com/\" rel=\"noopener noreferrer\">tantrh.com</a></li>\
<li><a href=\"https://sharbh.dev/\" rel=\"noopener noreferrer\">sharbh.dev</a></li>\
<li><a href=\"{}\">prangri.dev</a></li>\
<li><a href=\"https://shulni.dev/\" rel=\"noopener noreferrer\">shulni.dev</a></li>\
<li><a href=\"https://mandrh.dev/\" rel=\"noopener noreferrer\">mandrh.dev</a></li>\
<li><a href=\"https://tantrh.com/investors/\" rel=\"noopener noreferrer\">Investors</a></li>\
<li><a href=\"https://tantrh.com/security/\" rel=\"noopener noreferrer\">Security</a></li>\
</ul></div>\
</div>\
<div class=\"footer-bottom\">\
<span>Prangri v{} &middot; Apache-2.0 &middot; {gates_passed}/{gates_total} CPU checks passing</span>\
<span class=\"nowrap\">{footer_mode_lbl} &middot; <code>{}</code></span>\
</div></footer>\n",
        html_escape(&resolver.href("/")),
        html_escape(&resolver.href("/proofs/")),
        html_escape(&resolver.href("/crates/")),
        html_escape(&resolver.href("/components/")),
        html_escape(&resolver.href("/play/")),
        html_escape(&resolver.href("/glossary/")),
        html_escape(&resolver.href("/learn/")),
        html_escape(&resolver.href("/docs/")),
        html_escape(&resolver.href("/docs/design/")),
        html_escape(&resolver.href("/docs/specs/")),
        html_escape(&resolver.href("/docs/adr/")),
        html_escape(&resolver.href("/brand/")),
        html_escape(&resolver.href("/llms.txt")),
        html_escape(&resolver.href("/rss.xml")),
        html_escape(&resolver.href("/build-manifest.json")),
        html_escape(&resolver.href("/")),
        html_escape(&data.version),
        html_escape(&short_sha),
    );

    let mobile_nav = format!(
        "<nav id=\"mobile-nav\" class=\"mobile-nav\" popover=\"auto\" aria-label=\"Mobile\">\
<div class=\"pop-head\"><strong>Navigation</strong><button type=\"button\" class=\"pop-close\" popovertarget=\"mobile-nav\" popovertargetaction=\"hide\">Close</button></div>\
<div class=\"mobile-nav-list\">{mobile_links}</div>\
<div class=\"mobile-ctl-group\">{}</div>\
</nav>\n",
        pn_web::render_mobile_appearance_controls(),
    );
    let appearance_pop = pn_web::render_appearance_popover();
    let state_inputs = pn_web::render_editorial_state_inputs();
    let header_controls = pn_web::render_editorial_header_controls(REPO_URL, "GitHub Repository");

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
    let studio_link = if needs_studio_css(route) {
        format!(
            "<link rel=\"stylesheet\" href=\"{}\">\n",
            html_escape(&resolver.asset("studio.css"))
        )
    } else {
        String::new()
    };
    let interactive_link = if needs_interactive_css(route) {
        format!(
            "<link rel=\"stylesheet\" href=\"{}\">\n",
            html_escape(&resolver.asset("interactive.css"))
        )
    } else {
        String::new()
    };

    format!(
        "<!doctype html>\n\
<html lang=\"en\">\n\
<head>\n\
<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<meta name=\"color-scheme\" content=\"light dark\">\n\
<meta name=\"theme-color\" media=\"(prefers-color-scheme: dark)\" content=\"#0A0B0D\">\n\
<meta name=\"theme-color\" media=\"(prefers-color-scheme: light)\" content=\"#FFFFFF\">\n\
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
{studio_link}{interactive_link}{extra_head}</head>\n\
<body>\n\
<a class=\"skip-link\" href=\"#content\">Skip to content</a>\n\
{state_inputs}<header class=\"site-header\"><div class=\"header-inner\">\n\
<div class=\"brand-cluster\">\
<a class=\"brand-org\" href=\"https://tantrh.com/\" rel=\"noopener noreferrer\">TANTRH</a>\
<span class=\"brand-sep\" aria-hidden=\"true\">/</span>\
<a class=\"brand-link\" href=\"{}\">\
<img class=\"svg-dark\" src=\"{}\" alt=\"\" width=\"24\" height=\"24\">\
<img class=\"svg-light\" src=\"{}\" alt=\"\" width=\"24\" height=\"24\">\
<span>Prangri</span></a>\
</div>\n\
<nav class=\"nav-primary\" aria-label=\"Primary\">{nav_links}</nav>\n\
<div class=\"nav-actions\">\
{header_controls}\
<button type=\"button\" class=\"mobile-menu-btn\" popovertarget=\"mobile-nav\" title=\"Menu\" aria-label=\"Open menu\"><svg class=\"icon\" width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.75\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path d=\"M4 7h16M4 12h16M4 17h16\"/></svg><span class=\"sr-only\">Menu</span></button>\
</div></div></header>\n\
{mobile_nav}{appearance_pop}\
<main id=\"content\"><div class=\"container\">\n\
{body_html}\n\
</div></main>\n\
{footer_html}\
{extra_script}</body>\n\
</html>\n",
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
        html_escape(&resolver.asset("nx.css")),
        html_escape(&resolver.href("/")),
        html_escape(&resolver.asset("print/mark-dark.svg")),
        html_escape(&resolver.asset("print/mark-light.svg")),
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
    let description = "Prangri builds security-hardened Apache-2.0 UI for desktop, web, mobile, tablet, TV, and 512 MiB SBCs.";
    let app_id = format!("{canonical_home}#app");
    format!(
        "<script type=\"application/ld+json\">{{\"@context\":\"https://schema.org\",\"@graph\":[{{\"@type\":\"SoftwareApplication\",\"@id\":\"{}\",\"name\":\"Prangri\",\"applicationCategory\":\"DeveloperApplication\",\"softwareVersion\":\"{}\",\"license\":\"https://www.apache.org/licenses/LICENSE-2.0\",\"url\":\"{}\",\"codeRepository\":\"https://github.com/Tantrh/prangri\",\"publisher\":{{\"@type\":\"Organization\",\"@id\":\"https://tantrh.com/#org\",\"name\":\"Tantrh\",\"url\":\"https://tantrh.com/\"}},\"author\":{{\"@type\":\"Person\",\"name\":\"Sarvex Jatasra\"}},\"description\":\"{}\"}}]}}</script>\n",
        json_ld_escape(&app_id),
        json_ld_escape(version),
        json_ld_escape(canonical_home),
        json_ld_escape(description),
    )
}
