//! Zero-JS `/components/` gallery backed by `pn_widgets::WIDGET_CATALOG` and `pn_web::components`.

use crate::core::markdown::html_escape;
use crate::core::url::UrlResolver;
use pn_web::{
    NxAccordionItem, NxBadge, NxBentoCard, NxCompare, NxCompareRow, NxFlow, NxFlowNode, NxGauge,
    NxIslandCta, NxPopover, NxStep, NxStepper, NxTone, render_accordion, render_bento,
    render_compare, render_flow, render_gauges, render_island_cta, render_popover, render_stepper,
};
use pn_widgets::{ShulniTier, WIDGET_CATALOG, WidgetSpec};
use std::fmt::Write as _;

const fn tier_label(tier: ShulniTier) -> &'static str {
    match tier {
        ShulniTier::Host => "Host",
        ShulniTier::Wave3Parity => "Wave3Parity",
    }
}

fn push_layer_table(out: &mut String, heading: &str, layer: &str) {
    let mut rows = String::new();
    let mut count = 0usize;
    for spec in WIDGET_CATALOG {
        if spec.layer != layer {
            continue;
        }
        count += 1;
        push_spec_row(&mut rows, spec);
    }
    let _ = write!(
        out,
        "<h3>{heading} ({count})</h3>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr>\
<th>ID</th><th>Milestone</th><th>Shulni Tier</th><th>ARIA Role</th>\
<th>Desktop</th><th>Web Canvas</th><th>Web ARIA</th>\
<th>Mobile/Tablet</th><th>TV 10ft</th><th>SBC 512 MiB</th>\
</tr></thead><tbody>\n{rows}</tbody></table></div>\n",
        heading = html_escape(heading),
    );
}

fn push_spec_row(out: &mut String, spec: &WidgetSpec) {
    let role = format!("{:?}", spec.primary_role);
    let _ = writeln!(
        out,
        "<tr id=\"widget-{id}\"><td><code>{id}</code></td><td><code>{ms}</code></td>\
<td><code>{tier}</code></td><td><code>{role}</code></td><td>{desktop}</td>\
<td>{web_canvas}</td><td>{web_aria}</td><td>{mobile}</td><td>{tv}</td><td>{sbc}</td></tr>",
        id = html_escape(spec.id),
        ms = html_escape(spec.milestone),
        tier = html_escape(tier_label(spec.shulni_tier)),
        role = html_escape(&role),
        desktop = html_escape(spec.desktop),
        web_canvas = html_escape(spec.web_canvas),
        web_aria = html_escape(spec.web_aria),
        mobile = html_escape(spec.mobile_tablet),
        tv = html_escape(spec.tv_10ft),
        sbc = html_escape(spec.sbc_512mib),
    );
}

#[allow(clippy::too_many_arguments)]
fn render_live_demos(
    total: usize,
    primitives: usize,
    controls: usize,
    composites: usize,
    wave3: usize,
    showcase_href: &str,
    studio_href: &str,
    docs_href: &str,
    crates_href: &str,
) -> String {
    let total_str = total.to_string();
    let prim_str = primitives.to_string();
    let ctrl_str = controls.to_string();
    let comp_str = composites.to_string();
    let wave3_str = wave3.to_string();

    let gauges = [
        NxGauge {
            value: &total_str,
            label: "Catalog Widgets",
            status: "6 surfaces",
            pct: 100,
            tone: NxTone::Ok,
            aria_label: "Catalog widgets covered across six surfaces",
        },
        NxGauge {
            value: &wave3_str,
            label: "Wave 3 Parity",
            status: "Shulni tier",
            pct: ((wave3.saturating_mul(100)) / total.max(1)) as u8,
            tone: NxTone::Accent,
            aria_label: "Widgets tagged Wave3Parity",
        },
        NxGauge {
            value: "0 B",
            label: "Tier-1 JavaScript",
            status: "script-src 'none'",
            pct: 100,
            tone: NxTone::Ok,
            aria_label: "Zero bytes of JavaScript on Tier-1 routes",
        },
        NxGauge {
            value: "6",
            label: "Target Surfaces",
            status: "Desktop to SBC",
            pct: 100,
            tone: NxTone::Info,
            aria_label: "Six target surfaces verified per widget",
        },
    ];

    let bento = [
        NxBentoCard {
            span: 4,
            eyebrow: "LAYER 0",
            title: "Primitives",
            body: "Context, input, focus, virtual list, and layout anchors for every view.",
            foot: Some(&prim_str),
            href: Some("#layer-primitives"),
            tone: Some(NxTone::Info),
        },
        NxBentoCard {
            span: 4,
            eyebrow: "LAYER 1",
            title: "Controls",
            body: "Accessible interactive controls with CVD-safe non-color markers.",
            foot: Some(&ctrl_str),
            href: Some("#layer-controls"),
            tone: Some(NxTone::Accent),
        },
        NxBentoCard {
            span: 4,
            eyebrow: "LAYER 2",
            title: "Composites",
            body: "Bounded editors, inspectors, charts, drawers, and multi-surface chrome.",
            foot: Some(&comp_str),
            href: Some("#layer-composites"),
            tone: Some(NxTone::Ok),
        },
    ];

    let step_badges = [
        NxBadge {
            label: "0 B JS",
            tone: NxTone::Ok,
        },
        NxBadge {
            label: "Apache-2.0",
            tone: NxTone::Info,
        },
    ];
    let steps = [
        NxStep {
            label: "1. Model",
            eyebrow: "pn-widgets",
            title: "Headless Rust State",
            body: "Each widget keeps bounded, ANSI-scrubbed state with zero OS or DOM imports.",
            code: Some("pub const WIDGET_CATALOG: &[WidgetSpec]"),
            badges: &step_badges,
        },
        NxStep {
            label: "2. Project",
            eyebrow: "pn-web",
            title: "Semantic HTML5 Output",
            body: "Shared zero-JS presenters emit accessible HTML with zero inline styles.",
            code: Some("render_gauges(&gauges)"),
            badges: &step_badges,
        },
        NxStep {
            label: "3. Verify",
            eyebrow: "Six Surfaces",
            title: "Contract Parity Matrix",
            body: "Unit tests check unique IDs, ARIA roles, and all six surface contracts.",
            code: Some("cargo test -p pn-widgets"),
            badges: &step_badges,
        },
    ];
    let stepper = NxStepper {
        id: "comp-pipeline-stepper",
        aria_label: "Prangri widget pipeline steps",
        steps: &steps,
    };

    let compare_rows = [
        NxCompareRow {
            metric: "Tier-1 Runtime JS",
            baseline_label: "Client Bundle",
            baseline_pct: 90,
            native_label: "0 B JS",
            native_pct: 5,
            delta: "-100%",
            tone: NxTone::Ok,
        },
        NxCompareRow {
            metric: "Inline Style Attributes",
            baseline_label: "Runtime CSSOM",
            baseline_pct: 75,
            native_label: "0 inline styles",
            native_pct: 5,
            delta: "-100%",
            tone: NxTone::Ok,
        },
        NxCompareRow {
            metric: "Surface Verification",
            baseline_label: "Desktop Only",
            baseline_pct: 25,
            native_label: "6 Surfaces",
            native_pct: 100,
            delta: "6x",
            tone: NxTone::Accent,
        },
    ];
    let compare = NxCompare {
        id: "comp-surface-compare",
        baseline_name: "Typical Web Kit",
        native_name: "Prangri UI",
        rows: &compare_rows,
        evidence_summary: Some("Measured via pn-site and pn-web tests"),
        evidence_body: Some(
            "All five Tantrh sites lock nx.css v2 via SHA-256 and enforce script-src 'none' on Tier-1 routes.",
        ),
    };

    let flow_nodes = [
        NxFlowNode {
            id: "state",
            eyebrow: "STAGE 1",
            title: "pn-widgets",
            sub: "Pure state",
            tone: NxTone::Info,
        },
        NxFlowNode {
            id: "html",
            eyebrow: "STAGE 2",
            title: "pn-web",
            sub: "Zero-JS HTML",
            tone: NxTone::Accent,
        },
        NxFlowNode {
            id: "site",
            eyebrow: "STAGE 3",
            title: "pn-site",
            sub: "Static verify",
            tone: NxTone::Ok,
        },
        NxFlowNode {
            id: "live",
            eyebrow: "STAGE 4",
            title: "5 Sites",
            sub: "Parity CI",
            tone: NxTone::Ok,
        },
    ];
    let flow = NxFlow {
        id: "comp-flow-diagram",
        aria_label: "Prangri widget delivery pipeline",
        nodes: &flow_nodes,
    };

    let faq = [
        NxAccordionItem {
            question: "Why does this page use zero JavaScript?",
            answer: "Native HTML radio buttons, details elements, and Popover API controls run under script-src 'none'.",
            open: true,
        },
        NxAccordionItem {
            question: "Where does the widget list come from?",
            answer: "This page reads pn_widgets::WIDGET_CATALOG directly at build time so docs never drift.",
            open: false,
        },
        NxAccordionItem {
            question: "Are interactive styles loaded on the homepage?",
            answer: "No. interactive.css loads only on route-scoped demo pages such as /components/ and /play/studio/.",
            open: false,
        },
    ];

    let popover = NxPopover {
        id: "comp-csp-proof",
        trigger_label: "Inspect CSP Contract",
        title: "Tier-1 Content-Security-Policy",
        body: "All Tier-1 routes serve zero executable scripts and zero inline style attributes.",
        code: Some("default-src 'none'; script-src 'none'; style-src 'self'"),
        link_href: Some(crates_href),
        link_label: Some("Open Crates & ABI"),
    };

    let cta_badges = [
        NxBadge {
            label: "F0-F5 Morph",
            tone: NxTone::Accent,
        },
        NxBadge {
            label: "Zero JS",
            tone: NxTone::Ok,
        },
    ];
    let cta = NxIslandCta {
        eyebrow: "NEXT STEPS",
        title: "Explore Morph Fidelity and Design Specs",
        body: "Test F0-F5 fidelity modes in the showcase, run the WASM studio, or read the design docs.",
        primary_href: showcase_href,
        primary_label: "Open Morph Showcase",
        secondary_href: Some(studio_href),
        secondary_label: Some("Launch SBC Studio"),
        badges: &cta_badges,
    };

    format!(
        "<h2>Live Zero-JS Component Kit</h2>\n\
<p>Every interactive control below comes from <code>pn_web::components</code> with zero JavaScript and zero inline styles.</p>\n\
{gauges_html}\n{bento_html}\n{stepper_html}\n{compare_html}\n{flow_html}\n{accordion_html}\n{popover_html}\n{cta_html}\n\
<p class=\"muted\">Read architecture details in <a href=\"{docs}\">Design Docs</a>.</p>\n",
        gauges_html = render_gauges(&gauges),
        bento_html = render_bento(&bento),
        stepper_html = render_stepper(&stepper),
        compare_html = render_compare(&compare),
        flow_html = render_flow(&flow),
        accordion_html = render_accordion("comp-faq", &faq),
        popover_html = render_popover(&popover),
        cta_html = render_island_cta(&cta),
        docs = html_escape(docs_href),
    )
}

/// Renders the `/components/` gallery directly from `pn_widgets::WIDGET_CATALOG`.
pub fn render_components_page(resolver: &UrlResolver) -> String {
    let home = html_escape(&resolver.href("/"));
    let showcase = resolver.href("/showcase/");
    let studio = resolver.href("/play/studio/");
    let docs = resolver.href("/docs/design/");
    let crates = resolver.href("/crates/");

    let total = WIDGET_CATALOG.len();
    let primitives = WIDGET_CATALOG
        .iter()
        .filter(|w| w.layer == "primitives")
        .count();
    let controls = WIDGET_CATALOG
        .iter()
        .filter(|w| w.layer == "controls")
        .count();
    let composites = WIDGET_CATALOG
        .iter()
        .filter(|w| w.layer == "composites")
        .count();
    let wave3 = WIDGET_CATALOG
        .iter()
        .filter(|w| w.shulni_tier == ShulniTier::Wave3Parity)
        .count();

    let mut out = format!(
        "<!--email_off-->\n\
<p class=\"breadcrumb\"><a href=\"{home}\">Home</a> / Component Gallery</p>\n\
<h1>Prangri Component Gallery</h1>\n\
<p class=\"lead\">Live zero-JS demonstrations of <code>pn-web::components</code> and the complete six-surface matrix generated from <code>pn_widgets::WIDGET_CATALOG</code> ({total} widgets).</p>\n",
    );
    out.push_str(&render_live_demos(
        total, primitives, controls, composites, wave3, &showcase, &studio, &docs, &crates,
    ));
    out.push_str("<h2>Six-Surface Widget Catalog</h2>\n");
    out.push_str("<div id=\"layer-primitives\">\n");
    push_layer_table(&mut out, "Primitives", "primitives");
    out.push_str("</div>\n<div id=\"layer-controls\">\n");
    push_layer_table(&mut out, "Controls", "controls");
    out.push_str("</div>\n<div id=\"layer-composites\">\n");
    push_layer_table(&mut out, "Composites", "composites");
    out.push_str("</div>\n<!--/email_off-->\n");
    out
}

#[cfg(test)]
mod tests {
    use super::render_components_page;
    use crate::core::url::UrlResolver;
    use pn_widgets::WIDGET_CATALOG;

    #[test]
    fn components_gallery_lists_all_catalog_widgets_and_is_zero_js() {
        let resolver = UrlResolver::new("https://prangri.dev", "");
        let html = render_components_page(&resolver);
        assert!(WIDGET_CATALOG.len() >= 78);
        for spec in WIDGET_CATALOG {
            assert!(
                html.contains(spec.id),
                "components gallery missing widget id {}",
                spec.id
            );
        }
        for wrapper in [
            "nx-gauges",
            "nx-bento",
            "nx-stepper",
            "nx-compare",
            "nx-flow",
            "nx-accordion",
            "nx-popover",
            "nx-island",
        ] {
            assert!(
                html.contains(wrapper),
                "components gallery missing pn-web wrapper {wrapper}"
            );
        }
        assert!(!html.contains("<script"));
        assert!(!html.contains("style="));
        assert!(!html.contains("onclick="));
    }
}
