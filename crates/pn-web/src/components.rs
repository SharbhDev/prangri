//! Canonical Prangri UI zero-JS HTML5 website component kit (`pn-web::components`).
//!
//! Single authoritative implementation shared across all five ecosystem websites
//! (`sharbh.dev`, `prangri.dev`, `shulni.dev`, `mandrh.dev`, and `tantrh.com`).
//! Emits semantic HTML5 with zero JS, zero inline `style=""`, and zero `on*=` attributes.

#![forbid(unsafe_code)]

use std::fmt::Write as _;

use pn_core::{UnicodeTextMode, is_unsafe_ui_char, is_unsafe_ui_char_for_mode};

/// Maximum UTF-8 byte length accepted by `safe_href`.
const MAX_SAFE_HREF_BYTES: usize = 2_048;

/// Maximum ASCII byte length retained by `safe_id`.
const MAX_SAFE_ID_BYTES: usize = 128;

/// Canonical zero-JS CSS stylesheet matching every renderer in this module.
pub const NX_COMPONENTS_CSS: &str = include_str!("components.css");

/// Semantic status tone mapped to `--nx-*` CSS custom properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NxTone {
    Ok,
    Info,
    Warn,
    Danger,
    Accent,
}

impl NxTone {
    const fn suffix(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Danger => "danger",
            Self::Accent => "accent",
        }
    }
}

/// Compact pill badge inside steppers, comparisons, and island cards.
#[derive(Debug, Clone, Copy)]
pub struct NxBadge<'a> {
    pub label: &'a str,
    pub tone: NxTone,
}

/// One discrete step inside [`NxStepper`].
#[derive(Debug, Clone, Copy)]
pub struct NxStep<'a> {
    pub label: &'a str,
    pub eyebrow: &'a str,
    pub title: &'a str,
    pub body: &'a str,
    pub code: Option<&'a str>,
    pub badges: &'a [NxBadge<'a>],
}

/// 3- or 4-step zero-JS interactive architectural stepper.
#[derive(Debug, Clone, Copy)]
pub struct NxStepper<'a> {
    pub id: &'a str,
    pub aria_label: &'a str,
    pub steps: &'a [NxStep<'a>],
}

/// One metric row inside [`NxCompare`].
#[derive(Debug, Clone, Copy)]
pub struct NxCompareRow<'a> {
    pub metric: &'a str,
    pub baseline_label: &'a str,
    pub baseline_pct: u8,
    pub native_label: &'a str,
    pub native_pct: u8,
    pub delta: &'a str,
    pub tone: NxTone,
}

/// 3-way interactive comparator (`Split` / `Baseline` / `Native`).
#[derive(Debug, Clone, Copy)]
pub struct NxCompare<'a> {
    pub id: &'a str,
    pub baseline_name: &'a str,
    pub native_name: &'a str,
    pub rows: &'a [NxCompareRow<'a>],
    pub evidence_summary: Option<&'a str>,
    pub evidence_body: Option<&'a str>,
}

/// One card inside a 12-column container-query [`render_bento`] grid.
#[derive(Debug, Clone, Copy)]
pub struct NxBentoCard<'a> {
    pub span: u8,
    pub eyebrow: &'a str,
    pub title: &'a str,
    pub body: &'a str,
    pub foot: Option<&'a str>,
    pub href: Option<&'a str>,
    pub tone: Option<NxTone>,
}

/// One radial SVG gauge inside [`render_gauges`].
#[derive(Debug, Clone, Copy)]
pub struct NxGauge<'a> {
    pub value: &'a str,
    pub label: &'a str,
    pub status: &'a str,
    pub pct: u8,
    pub tone: NxTone,
    pub aria_label: &'a str,
}

/// One item inside a native exclusive [`render_accordion`] group.
#[derive(Debug, Clone, Copy)]
pub struct NxAccordionItem<'a> {
    pub question: &'a str,
    pub answer: &'a str,
    pub open: bool,
}

/// Native `popovertarget` / `popover="auto"` proof dialog.
#[derive(Debug, Clone, Copy)]
pub struct NxPopover<'a> {
    pub id: &'a str,
    pub trigger_label: &'a str,
    pub title: &'a str,
    pub body: &'a str,
    pub code: Option<&'a str>,
    pub link_href: Option<&'a str>,
    pub link_label: Option<&'a str>,
}

/// One stage node inside a 4-stage inline SVG [`NxFlow`] pipeline.
#[derive(Debug, Clone, Copy)]
pub struct NxFlowNode<'a> {
    pub id: &'a str,
    pub eyebrow: &'a str,
    pub title: &'a str,
    pub sub: &'a str,
    pub tone: NxTone,
}

/// Standardized 4-stage inline SVG flow diagram (`0 B` JS, live `data-state` hooks).
#[derive(Debug, Clone, Copy)]
pub struct NxFlow<'a> {
    pub id: &'a str,
    pub aria_label: &'a str,
    pub nodes: &'a [NxFlowNode<'a>],
}

/// Standardized airlocked interactive studio / lab launch card.
#[derive(Debug, Clone, Copy)]
pub struct NxIslandCta<'a> {
    pub eyebrow: &'a str,
    pub title: &'a str,
    pub body: &'a str,
    pub primary_href: &'a str,
    pub primary_label: &'a str,
    pub secondary_href: Option<&'a str>,
    pub secondary_label: Option<&'a str>,
    pub badges: &'a [NxBadge<'a>],
}

fn esc_char(out: &mut String, ch: char) {
    match ch {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        '\'' => out.push_str("&#39;"),
        _ => out.push(ch),
    }
}

fn esc(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if is_unsafe_ui_char_for_mode(ch, UnicodeTextMode::ContentBuffer) {
            continue;
        }
        esc_char(&mut out, ch);
    }
    out
}

fn esc_code(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch != '\n' && is_unsafe_ui_char_for_mode(ch, UnicodeTextMode::ContentBuffer) {
            continue;
        }
        esc_char(&mut out, ch);
    }
    out
}

fn safe_id(raw: &str) -> String {
    let filtered: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(MAX_SAFE_ID_BYTES)
        .collect();
    if filtered.is_empty() {
        "nx-id".to_owned()
    } else {
        filtered
    }
}

fn is_valid_http_port(port: &str) -> bool {
    !port.is_empty()
        && !port.starts_with('0')
        && port.len() <= 5
        && port.bytes().all(|b| b.is_ascii_digit())
        && port.parse::<u16>().is_ok_and(|p| p >= 1)
}

fn is_valid_http_hostname(host: &str) -> bool {
    if host.is_empty() || host.len() > 253 {
        return false;
    }
    if host.parse::<core::net::Ipv4Addr>().is_ok() {
        return true;
    }
    let mut last_label = "";
    for label in host.split('.') {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return false;
        }
        last_label = label;
    }
    let last_bytes = last_label.as_bytes();
    let is_numeric_or_hex = last_bytes.iter().all(u8::is_ascii_digit)
        || (last_bytes.len() >= 2
            && last_bytes[0] == b'0'
            && matches!(last_bytes[1], b'x' | b'X')
            && last_bytes[2..].iter().all(u8::is_ascii_hexdigit));
    !is_numeric_or_hex
}

fn has_valid_http_authority(rest: &str) -> bool {
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') || authority.contains('\\') {
        return false;
    }
    let (is_ipv6, host, port_opt) = if let Some(after_open) = authority.strip_prefix('[') {
        let Some((ipv6, tail)) = after_open.split_once(']') else {
            return false;
        };
        if ipv6.parse::<core::net::Ipv6Addr>().is_err() {
            return false;
        }
        let port_opt = if tail.is_empty() {
            None
        } else if let Some(port) = tail.strip_prefix(':') {
            Some(port)
        } else {
            return false;
        };
        (true, ipv6, port_opt)
    } else if let Some((host, port)) = authority.split_once(':') {
        if port.contains(':') {
            return false;
        }
        (false, host, Some(port))
    } else {
        (false, authority, None)
    };
    if !is_ipv6 && !is_valid_http_hostname(host) {
        return false;
    }
    port_opt.is_none_or(is_valid_http_port)
}

fn safe_href(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > MAX_SAFE_HREF_BYTES
        || trimmed.contains('\\')
        || trimmed
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || is_unsafe_ui_char(c))
    {
        return "#".to_owned();
    }
    let lower = trimmed.to_ascii_lowercase();
    let is_safe_relative = trimmed.starts_with('/') && !trimmed.starts_with("//");
    let has_safe_http_host = if lower.starts_with("https://") {
        has_valid_http_authority(&trimmed[8..])
    } else if lower.starts_with("http://") {
        has_valid_http_authority(&trimmed[7..])
    } else {
        false
    };
    if is_safe_relative || trimmed.starts_with('#') || has_safe_http_host {
        esc(trimmed)
    } else {
        "#".to_owned()
    }
}

fn quantize_width(pct: u8) -> u8 {
    let clamped = pct.min(100);
    let rounded = ((clamped + 2) / 5) * 5;
    rounded.clamp(5, 100)
}

fn quantize_arc(pct: u8) -> u8 {
    let clamped = pct.min(100);
    (((clamped + 2) / 5) * 5).min(100)
}

fn push_badge(out: &mut String, badge: &NxBadge<'_>) {
    let _ = write!(
        out,
        "<span class=\"nx-badge nx-badge--{}\">{}</span>",
        badge.tone.suffix(),
        esc(badge.label)
    );
}

/// Renders a 3- or 4-step zero-JS interactive architectural stepper.
#[must_use]
pub fn render_stepper(stepper: &NxStepper<'_>) -> String {
    let id = safe_id(stepper.id);
    let count = stepper.steps.len().clamp(3, 4);
    let mut out = format!(
        "<div class=\"nx-stepper nx-stepper--{count}\" role=\"region\" aria-label=\"{}\">\n",
        esc(stepper.aria_label)
    );
    for (idx, _step) in stepper.steps.iter().take(4).enumerate() {
        let n = idx + 1;
        let checked = if idx == 0 { " checked" } else { "" };
        let _ = write!(
            out,
            "<input class=\"nx-sr-in nx-step-in-{n}\" type=\"radio\" name=\"{id}\" id=\"{id}-{n}\"{checked}>"
        );
    }
    out.push_str("<div class=\"nx-step-rail\"><div class=\"nx-step-track\" aria-hidden=\"true\"><div class=\"nx-step-fill\"></div></div><div class=\"nx-step-tabs\">");
    for (idx, step) in stepper.steps.iter().take(4).enumerate() {
        let n = idx + 1;
        let _ = write!(
            out,
            "<label class=\"nx-step-btn nx-step-lbl-{n}\" for=\"{id}-{n}\"><span class=\"nx-step-num\">0{n}</span><span>{}</span></label>",
            esc(step.label)
        );
    }
    out.push_str("</div></div>\n");
    for (idx, step) in stepper.steps.iter().take(4).enumerate() {
        let n = idx + 1;
        let _ = write!(
            out,
            "<div class=\"nx-step-pane nx-step-pane-{n}\"><span class=\"nx-step-eye\">{}</span><h3>{}</h3><p>{}</p>",
            esc(step.eyebrow),
            esc(step.title),
            esc(step.body)
        );
        if let Some(code) = step.code {
            let _ = write!(
                out,
                "<pre class=\"nx-step-code\"><code>{}</code></pre>",
                esc_code(code)
            );
        }
        if !step.badges.is_empty() {
            out.push_str("<div class=\"nx-badge-row\">");
            for badge in step.badges {
                push_badge(&mut out, badge);
            }
            out.push_str("</div>");
        }
        out.push_str("</div>\n");
    }
    out.push_str("</div>\n");
    out
}

/// Renders a 3-way interactive comparator (`Split` / `Baseline` / `Native`).
#[must_use]
pub fn render_compare(cmp: &NxCompare<'_>) -> String {
    let id = safe_id(cmp.id);
    let mut out = format!("<div class=\"nx-compare\" id=\"{id}\">\n");
    let _ = write!(
        out,
        "<input class=\"nx-sr-in nx-cmp-in-1\" type=\"radio\" name=\"{id}-mode\" id=\"{id}-m1\" checked>\
<input class=\"nx-sr-in nx-cmp-in-2\" type=\"radio\" name=\"{id}-mode\" id=\"{id}-m2\">\
<input class=\"nx-sr-in nx-cmp-in-3\" type=\"radio\" name=\"{id}-mode\" id=\"{id}-m3\">\
<div class=\"nx-cmp-head\">\
<div class=\"nx-cmp-legend\">\
<span><span class=\"nx-cmp-dot nx-cmp-dot--base\" aria-hidden=\"true\"></span>{}</span>\
<span><span class=\"nx-cmp-dot nx-cmp-dot--nat\" aria-hidden=\"true\"></span>{}</span>\
</div>\
<div class=\"nx-cmp-tabs\" role=\"group\" aria-label=\"Comparison view\">\
<label class=\"nx-cmp-btn nx-cmp-lbl-1\" for=\"{id}-m1\">Split</label>\
<label class=\"nx-cmp-btn nx-cmp-lbl-2\" for=\"{id}-m2\">{}</label>\
<label class=\"nx-cmp-btn nx-cmp-lbl-3\" for=\"{id}-m3\">{}</label>\
</div></div>\n<div class=\"nx-cmp-rows\">\n",
        esc(cmp.baseline_name),
        esc(cmp.native_name),
        esc(cmp.baseline_name),
        esc(cmp.native_name),
    );
    for row in cmp.rows {
        let bw = quantize_width(row.baseline_pct);
        let nw = quantize_width(row.native_pct);
        let _ = writeln!(
            out,
            "<div class=\"nx-cmp-row\">\
<div class=\"nx-cmp-top\"><span class=\"nx-cmp-metric\">{}</span><span class=\"nx-badge nx-badge--{}\">{}</span></div>\
<div class=\"nx-cmp-bars\">\
<div class=\"nx-cmp-line nx-cmp-line--base\"><span>{}</span><div class=\"nx-cmp-track\"><div class=\"nx-cmp-fill nx-cmp-fill--base nx-w-{bw}\"></div></div><span class=\"nx-cmp-val\">{}</span></div>\
<div class=\"nx-cmp-line nx-cmp-line--nat\"><span>{}</span><div class=\"nx-cmp-track\"><div class=\"nx-cmp-fill nx-cmp-fill--nat nx-w-{nw}\"></div></div><span class=\"nx-cmp-val\">{}</span></div>\
</div></div>",
            esc(row.metric),
            row.tone.suffix(),
            esc(row.delta),
            esc(cmp.baseline_name),
            esc(row.baseline_label),
            esc(cmp.native_name),
            esc(row.native_label),
        );
    }
    out.push_str("</div>\n");
    if let (Some(summary), Some(body)) = (cmp.evidence_summary, cmp.evidence_body) {
        let _ = writeln!(
            out,
            "<details class=\"nx-cmp-evidence\"><summary>{}</summary><p>{}</p></details>",
            esc(summary),
            esc(body)
        );
    }
    out.push_str("</div>\n");
    out
}

/// Renders a 12-column container-query spotlight bento grid.
#[must_use]
pub fn render_bento(cards: &[NxBentoCard<'_>]) -> String {
    let mut out = String::from("<div class=\"nx-bento-wrap\"><div class=\"nx-bento\">\n");
    for card in cards {
        let span = match card.span {
            4 => 4,
            8 => 8,
            12 => 12,
            _ => 6,
        };
        let badge_cls = card.tone.map_or("accent", NxTone::suffix);
        let inner = format!(
            "<div><span class=\"nx-badge nx-badge--{badge_cls}\">{}</span><h3>{}</h3><p>{}</p></div>{}",
            esc(card.eyebrow),
            esc(card.title),
            esc(card.body),
            card.foot
                .map(|f| format!("<span class=\"nx-bento-foot\">{}</span>", esc(f)))
                .unwrap_or_default()
        );
        if let Some(href) = card.href {
            let _ = writeln!(
                out,
                "<a class=\"nx-bento-card nx-span-{span}\" href=\"{}\">{inner}</a>",
                safe_href(href)
            );
        } else {
            let _ = writeln!(
                out,
                "<article class=\"nx-bento-card nx-span-{span}\">{inner}</article>"
            );
        }
    }
    out.push_str("</div></div>\n");
    out
}

/// Renders a responsive strip of scroll-driven SVG radial arc gauges.
#[must_use]
pub fn render_gauges(gauges: &[NxGauge<'_>]) -> String {
    let mut out = String::from("<div class=\"nx-gauges\">\n");
    for g in gauges {
        let arc = quantize_arc(g.pct);
        let tone = g.tone.suffix();
        let _ = writeln!(
            out,
            "<div class=\"nx-gauge-card\">\
<svg class=\"nx-gauge-svg\" viewBox=\"0 0 100 100\" role=\"img\" aria-label=\"{}\">\
<circle class=\"nx-gauge-track\" cx=\"50\" cy=\"50\" r=\"40\"/>\
<circle class=\"nx-gauge-arc nx-gauge-arc--{tone} nx-arc-{arc}\" cx=\"50\" cy=\"50\" r=\"40\"/>\
<text class=\"nx-gauge-val\" x=\"50\" y=\"56\" text-anchor=\"middle\">{}</text>\
</svg>\
<span class=\"nx-gauge-lbl\">{}</span>\
<span class=\"nx-badge nx-badge--{tone}\">{}</span>\
</div>",
            esc(g.aria_label),
            esc(g.value),
            esc(g.label),
            esc(g.status),
        );
    }
    out.push_str("</div>\n");
    out
}

/// Renders a native HTML5 exclusive `<details name="...">` accordion.
#[must_use]
pub fn render_accordion(group_name: &str, items: &[NxAccordionItem<'_>]) -> String {
    let group = safe_id(group_name);
    let mut out = String::from("<div class=\"nx-accordion\">\n");
    for item in items {
        let open_attr = if item.open { " open" } else { "" };
        let _ = writeln!(
            out,
            "<details class=\"nx-acc-item\" name=\"{group}\"{open_attr}>\
<summary class=\"nx-acc-sum\"><span>{}</span><span class=\"nx-acc-icon\" aria-hidden=\"true\">+</span></summary>\
<div class=\"nx-acc-body\"><p>{}</p></div>\
</details>",
            esc(item.question),
            esc(item.answer),
        );
    }
    out.push_str("</div>\n");
    out
}

/// Renders a standardized native `popovertarget` / `popover="auto"` proof dialog.
#[must_use]
pub fn render_popover(pop: &NxPopover<'_>) -> String {
    let id = safe_id(pop.id);
    let mut out = format!(
        "<span class=\"nx-pop-wrap\">\
<button type=\"button\" class=\"nx-pop-btn\" popovertarget=\"{id}\">{}</button>\
<div id=\"{id}\" class=\"nx-popover\" popover=\"auto\">\
<div class=\"nx-pop-head\"><strong>{}</strong><button type=\"button\" class=\"nx-pop-btn\" popovertarget=\"{id}\" popovertargetaction=\"hide\">Esc</button></div>\
<p>{}</p>",
        esc(pop.trigger_label),
        esc(pop.title),
        esc(pop.body),
    );
    if let Some(code) = pop.code {
        let _ = write!(
            out,
            "<pre class=\"nx-step-code\"><code>{}</code></pre>",
            esc_code(code)
        );
    }
    if let (Some(href), Some(label)) = (pop.link_href, pop.link_label) {
        let _ = write!(
            out,
            "<a class=\"nx-pop-link\" href=\"{}\">{}</a>",
            safe_href(href),
            esc(label)
        );
    }
    out.push_str("</div></span>");
    out
}

/// Renders an airlocked interactive lab / WASM studio CTA card.
#[must_use]
pub fn render_island_cta(cta: &NxIslandCta<'_>) -> String {
    let mut out = format!(
        "<section class=\"nx-island-cta\">\n\
<div><span class=\"nx-badge nx-badge--accent\">{}</span></div>\n\
<h2>{}</h2>\n<p>{}</p>\n",
        esc(cta.eyebrow),
        esc(cta.title),
        esc(cta.body),
    );
    if !cta.badges.is_empty() {
        out.push_str("<div class=\"nx-badge-row\">");
        for badge in cta.badges {
            push_badge(&mut out, badge);
        }
        out.push_str("</div>\n");
    }
    let _ = write!(
        out,
        "<div class=\"nx-island-actions\"><a class=\"btn btn-primary\" href=\"{}\">{}</a>",
        safe_href(cta.primary_href),
        esc(cta.primary_label),
    );
    if let (Some(href), Some(label)) = (cta.secondary_href, cta.secondary_label) {
        let _ = write!(
            out,
            "<a class=\"btn\" href=\"{}\">{}</a>",
            safe_href(href),
            esc(label)
        );
    }
    out.push_str("</div>\n</section>\n");
    out
}

/// Renders a 4-stage inline SVG pipeline schematic with semantic `data-state` attributes.
#[must_use]
pub fn render_flow(flow: &NxFlow<'_>) -> String {
    let fid = safe_id(flow.id);
    let mut out = format!(
        "<div class=\"nx-flow-wrap\"><svg class=\"nx-flow-svg\" id=\"{fid}\" viewBox=\"0 0 800 120\" role=\"img\" aria-label=\"{}\">\n",
        esc(flow.aria_label),
    );
    let box_w = 180i32;
    let gap = 22i32;
    for (idx, node) in flow.nodes.iter().take(4).enumerate() {
        let x = 7 + (idx as i32) * (box_w + gap);
        let nid = safe_id(node.id);
        let tone = node.tone.suffix();
        let _ = writeln!(
            out,
            "<g class=\"nx-flow-node\" id=\"{nid}\" data-state=\"{tone}\">\
<rect class=\"nx-flow-box\" x=\"{x}\" y=\"14\" width=\"{box_w}\" height=\"92\" rx=\"12\"/>\
<circle class=\"nx-flow-dot\" cx=\"{}\" cy=\"34\" r=\"5\"/>\
<text class=\"nx-flow-eye\" x=\"{}\" y=\"38\">{}</text>\
<text class=\"nx-flow-title\" x=\"{}\" y=\"65\">{}</text>\
<text class=\"nx-flow-sub\" id=\"{nid}-sub\" x=\"{}\" y=\"88\">{}</text>\
</g>",
            x + 18,
            x + 30,
            esc(node.eyebrow),
            x + 14,
            esc(node.title),
            x + 14,
            esc(node.sub),
        );
        if idx < flow.nodes.len().min(4) - 1 {
            let ex0 = x + box_w;
            let ex1 = ex0 + gap - 4;
            let ax = ex0 + gap;
            let _ = writeln!(
                out,
                "<path class=\"nx-flow-edge\" d=\"M{ex0} 60H{ex1}\"/>\
<path class=\"nx-flow-arrow\" d=\"M{ex1} 55L{ax} 60L{ex1} 65Z\"/>"
            );
        }
    }
    out.push_str("</svg></div>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::security::validate_no_inline_style_attr;

    fn assert_clean_html(html: &str) {
        let lower = html.to_ascii_lowercase();
        assert!(!lower.contains("<script"), "forbidden <script in {html}");
        assert!(
            validate_no_inline_style_attr(html),
            "forbidden style= in {html}"
        );
        assert!(!lower.contains("onclick="), "forbidden onclick= in {html}");
        assert!(!lower.contains("javascript:"), "forbidden js url in {html}");
    }

    #[test]
    fn stepper_and_css_are_clean() {
        assert!(NX_COMPONENTS_CSS.contains("--nx-accent"));
        assert!(NX_COMPONENTS_CSS.contains("nx-step-enter"));
        let badges = [NxBadge {
            label: "Fail-Closed",
            tone: NxTone::Ok,
        }];
        let steps = [
            NxStep {
                label: "Intent",
                eyebrow: "01",
                title: "User <script>x</script>",
                body: "Parse safely \"quoted\".",
                code: Some("let x = 1;"),
                badges: &badges,
            },
            NxStep {
                label: "Gate",
                eyebrow: "02",
                title: "Policy",
                body: "Check rules.",
                code: None,
                badges: &[],
            },
            NxStep {
                label: "Sandbox",
                eyebrow: "03",
                title: "Contain",
                body: "Isolate writes.",
                code: None,
                badges: &[],
            },
            NxStep {
                label: "Undo",
                eyebrow: "04",
                title: "Restore",
                body: "Revert atomically.",
                code: None,
                badges: &[],
            },
        ];
        let html = render_stepper(&NxStepper {
            id: "test-step\"bad",
            aria_label: "Test stepper",
            steps: &steps,
        });
        assert_clean_html(&html);
        assert!(html.contains("nx-stepper--4"));
        assert!(html.contains("&lt;script&gt;x&lt;/script&gt;"));
        assert!(html.contains("id=\"test-stepbad-1\""));
    }

    #[test]
    fn compare_bento_gauges_accordion_popover_island_are_clean() {
        let rows = [NxCompareRow {
            metric: "Memory",
            baseline_label: "900 MiB",
            baseline_pct: 92,
            native_label: "180 MiB",
            native_pct: 18,
            delta: "5x smaller",
            tone: NxTone::Ok,
        }];
        let cmp = render_compare(&NxCompare {
            id: "cmp-1",
            baseline_name: "Baseline",
            native_name: "Native",
            rows: &rows,
            evidence_summary: Some("Method"),
            evidence_body: Some("Measured vs Target."),
        });
        assert_clean_html(&cmp);
        assert!(cmp.contains("nx-w-90") && cmp.contains("nx-w-20"));

        let bento = render_bento(&[NxBentoCard {
            span: 6,
            eyebrow: "Core",
            title: "Card",
            body: "Body",
            foot: Some("Foot"),
            href: Some("javascript:alert(1)"),
            tone: Some(NxTone::Info),
        }]);
        assert_clean_html(&bento);
        assert!(bento.contains("href=\"#\""));

        let gauges = render_gauges(&[NxGauge {
            value: "100%",
            label: "Gate",
            status: "Measured",
            pct: 100,
            tone: NxTone::Ok,
            aria_label: "100 percent pass",
        }]);
        assert_clean_html(&gauges);
        assert!(gauges.contains("nx-arc-100"));

        let acc = render_accordion(
            "faq",
            &[NxAccordionItem {
                question: "Why?",
                answer: "Safety.",
                open: true,
            }],
        );
        assert_clean_html(&acc);
        assert!(acc.contains("name=\"faq\"") && acc.contains(" open"));

        let pop = render_popover(&NxPopover {
            id: "pop-1",
            trigger_label: "Proof",
            title: "Title",
            body: "Body",
            code: Some("allow()"),
            link_href: Some("/docs/"),
            link_label: Some("Docs"),
        });
        assert_clean_html(&pop);
        assert!(pop.contains("popovertarget=\"pop-1\""));

        let island = render_island_cta(&NxIslandCta {
            eyebrow: "Airlocked Lab",
            title: "Launch",
            body: "Try live.",
            primary_href: "/play/",
            primary_label: "Open",
            secondary_href: Some("/docs/"),
            secondary_label: Some("Docs"),
            badges: &[NxBadge {
                label: "SRI Pinned",
                tone: NxTone::Info,
            }],
        });
        assert_clean_html(&island);
        assert!(island.contains("nx-island-cta"));
    }

    #[test]
    fn flow_diagram_and_safe_href_reject_unsafe_chars() {
        let nodes = [
            NxFlowNode {
                id: "n1\"bad",
                eyebrow: "01",
                title: "Input <x>",
                sub: "sub-1",
                tone: NxTone::Info,
            },
            NxFlowNode {
                id: "n2",
                eyebrow: "02",
                title: "Gate",
                sub: "inv-2",
                tone: NxTone::Danger,
            },
            NxFlowNode {
                id: "n3",
                eyebrow: "03",
                title: "Tier",
                sub: "Tier2",
                tone: NxTone::Warn,
            },
            NxFlowNode {
                id: "n4",
                eyebrow: "04",
                title: "Result",
                sub: "DENY",
                tone: NxTone::Ok,
            },
        ];
        let svg = render_flow(&NxFlow {
            id: "test-flow",
            aria_label: "Pipeline",
            nodes: &nodes,
        });
        assert_clean_html(&svg);
        assert!(svg.contains("id=\"n1bad\" data-state=\"info\""));
        assert!(svg.contains("Input &lt;x&gt;"));
        assert_eq!(svg.matches("nx-flow-edge").count(), 3);

        for bad in [
            "//evil.example/phish",
            "/\\evil.example/phish",
            "https://ok.example/\r\nInjected",
            "/docs/\u{202E}spoof",
            "/docs/\u{206A}fmt",
            "/docs/\u{E0041}tag",
        ] {
            assert_eq!(safe_href(bad), "#", "expected '#' for {bad:?}");
        }
        assert_eq!(safe_href("/docs/"), "/docs/");
        assert_eq!(safe_href("#section"), "#section");
        assert_eq!(safe_href("https://prangri.dev/"), "https://prangri.dev/");
    }

    #[test]
    fn m21_components_strip_unsafe_unicode_guard_empty_ids_and_reject_malformed_hrefs() {
        let evil = "ok\x1b\u{202E}\u{200B}\u{206A}\u{FFF9}\u{FE0E}\u{E0041}⚠\u{FE0F}";
        let escaped = esc(evil);
        for forbidden in [
            '\x1b',
            '\u{202E}',
            '\u{200B}',
            '\u{206A}',
            '\u{FFF9}',
            '\u{FE0E}',
            '\u{E0041}',
        ] {
            assert!(!escaped.contains(forbidden), "esc leaked {forbidden:?}");
        }
        assert!(escaped.contains("ok") && escaped.contains("⚠\u{FE0F}"));

        let code = esc_code("line1\nline2\x1b\u{202E}<tag>");
        assert_eq!(code, "line1\nline2&lt;tag&gt;");

        let empty_id = "\"<> ";
        assert_eq!(safe_id(empty_id), "nx-id");

        let steps = [
            NxStep {
                label: evil,
                eyebrow: "01",
                title: "A",
                body: "B",
                code: Some("a\nb\x1b"),
                badges: &[],
            },
            NxStep {
                label: "2",
                eyebrow: "02",
                title: "C",
                body: "D",
                code: None,
                badges: &[],
            },
            NxStep {
                label: "3",
                eyebrow: "03",
                title: "E",
                body: "F",
                code: None,
                badges: &[],
            },
        ];
        let stepper = render_stepper(&NxStepper {
            id: empty_id,
            aria_label: evil,
            steps: &steps,
        });
        assert_clean_html(&stepper);
        assert!(stepper.contains("id=\"nx-id-1\""));
        assert!(stepper.contains("<code>a\nb</code>"));

        let cmp = render_compare(&NxCompare {
            id: empty_id,
            baseline_name: "A",
            native_name: "B",
            rows: &[],
            evidence_summary: None,
            evidence_body: None,
        });
        assert!(cmp.contains("id=\"nx-id\""));

        let acc = render_accordion(
            empty_id,
            &[NxAccordionItem {
                question: "Q",
                answer: "A",
                open: false,
            }],
        );
        assert!(acc.contains("name=\"nx-id\""));

        let pop = render_popover(&NxPopover {
            id: empty_id,
            trigger_label: "T",
            title: "Title",
            body: "Body",
            code: Some("x\ny\u{202E}"),
            link_href: Some("https:///evil"),
            link_label: Some("Link"),
        });
        assert!(pop.contains("popovertarget=\"nx-id\""));
        assert!(pop.contains("<code>x\ny</code>"));
        assert!(pop.contains("href=\"#\""));

        let flow = render_flow(&NxFlow {
            id: empty_id,
            aria_label: "Flow",
            nodes: &[NxFlowNode {
                id: empty_id,
                eyebrow: "01",
                title: "T",
                sub: "S",
                tone: NxTone::Ok,
            }],
        });
        assert!(flow.contains("id=\"nx-id\""));
        assert!(!flow.contains("id=\"\""));

        let too_long = format!("https://prangri.dev/{}", "a".repeat(MAX_SAFE_HREF_BYTES));
        for bad in [
            "https://",
            "http://",
            "https:///evil",
            "http://\\evil",
            "https://ok.dev/a b",
            "/docs/a\u{00A0}b",
            too_long.as_str(),
        ] {
            assert_eq!(safe_href(bad), "#", "expected '#' for {bad:?}");
        }
        assert_eq!(safe_href("/docs/"), "/docs/");
        assert_eq!(safe_href("#section"), "#section");
        assert_eq!(safe_href("https://prangri.dev/"), "https://prangri.dev/");
        assert_eq!(
            safe_href("http://localhost:8080/play"),
            "http://localhost:8080/play"
        );
    }

    #[test]
    fn safe_href_rejects_userinfo_backslashes_and_invalid_ports_and_safe_id_caps_length() {
        for bad in [
            "https://prangri.dev@evil.example/login",
            "http://user:pass@evil.example/",
            "https://evil.example\\@prangri.dev",
            "https://prangri.dev/docs\\evil",
            "/docs\\evil",
            "https://:443/x",
            "https://prangri.dev:/x",
            "https://prangri.dev:0/x",
            "https://prangri.dev:0443/x",
            "https://prangri.dev:99999/x",
            "https://prangri.dev:abc/x",
            "https://[::1/x",
            "https://[not-ipv6]:443/x",
            "https://../x",
            "https://a..b/x",
            "https://-bad.dev/x",
            "https://bad-.dev/x",
            "https://a]b/x",
            "https://foo!bar/x",
            "https://bad%2fhost/x",
            "https://2852039166/x",
            "https://0x7f000001/x",
        ] {
            assert_eq!(safe_href(bad), "#", "expected '#' for {bad:?}");
        }
        assert_eq!(
            safe_href("https://[::1]:8443/docs"),
            "https://[::1]:8443/docs"
        );
        assert_eq!(
            safe_href("https://198.51.100.1/docs"),
            "https://198.51.100.1/docs"
        );

        let huge_id = "a".repeat(MAX_SAFE_ID_BYTES + 64);
        assert_eq!(safe_id(&huge_id).len(), MAX_SAFE_ID_BYTES);
    }
}
