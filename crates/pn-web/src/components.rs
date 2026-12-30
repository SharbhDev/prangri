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

/// Canonical zero-JS editorial CSS stylesheet (`nx.css` v2) loaded on Tier-1 routes.
pub const NX_COMPONENTS_CSS: &str = include_str!("components.css");

/// Route-scoped interactive demo widget CSS (`interactive.css`, never loaded on `/`).
pub const NX_INTERACTIVE_CSS: &str = include_str!("interactive.css");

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
<rect class=\"nx-flow-box\" x=\"{x}\" y=\"14\" width=\"{box_w}\" height=\"92\" rx=\"4\"/>\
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

/// One tab inside a zero-JS 4-tab Editorial Interactive Stage (`.ed-stage`).
#[derive(Debug, Clone, Copy)]
pub struct EdStageTab<'a> {
    pub tab_label: &'a str,
    pub title: &'a str,
    pub body: &'a str,
    pub code: &'a str,
    pub links: &'a [(&'a str, &'a str)],
}

/// Emits unified zero-JS hidden state inputs (`theme`, `vision`, `morph`, `density`, `pal`).
#[must_use]
pub const fn render_editorial_state_inputs() -> &'static str {
    "<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-theme\" id=\"theme-light\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-theme\" id=\"theme-auto\" checked>\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-theme\" id=\"theme-dark\">\
<input class=\"nx-sr-in\" type=\"checkbox\" id=\"vision\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-morph\" id=\"morph-auto\" checked>\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-morph\" id=\"morph-f0\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-morph\" id=\"morph-f1\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-morph\" id=\"morph-f2\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-morph\" id=\"morph-f3\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-morph\" id=\"morph-f4\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-morph\" id=\"morph-f5\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-density\" id=\"density-compact\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-density\" id=\"density-normal\" checked>\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-density\" id=\"density-comfortable\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-pal\" id=\"pal-default\" checked>\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-pal\" id=\"pal-catppuccin\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-pal\" id=\"pal-nord\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-pal\" id=\"pal-ayu\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-pal\" id=\"pal-rosepine\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-pal\" id=\"pal-tokyonight\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-pal\" id=\"pal-gruvbox\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-pal\" id=\"pal-everforest\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-pal\" id=\"pal-kanagawa\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-pal\" id=\"pal-dracula\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-pal\" id=\"pal-solarized\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-pal\" id=\"pal-github\">\
<input class=\"nx-sr-in\" type=\"radio\" name=\"nx-pal\" id=\"pal-onedark\">\n"
}

/// Emits compact `Light / System / Dark` switch, icon-only Appearance button, and GitHub link.
#[must_use]
pub fn render_editorial_header_controls(github_url: &str, github_label: &str) -> String {
    format!(
        "<div class=\"mode-switch\" role=\"group\" aria-label=\"Color mode\">\
<label class=\"mode-opt\" for=\"theme-light\" title=\"Light theme\"><svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.75\" stroke-linecap=\"round\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"12\" r=\"4\"/><path d=\"M12 3V5M12 19V21M3 12H5M19 12H21M5.6 5.6L7 7M17 17L18.4 18.4M5.6 18.4L7 17M17 7L18.4 5.6\"/></svg><span class=\"nx-sr-in\">Light</span></label>\
<label class=\"mode-opt\" for=\"theme-auto\" title=\"Follow system theme\"><svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.75\" stroke-linecap=\"round\" aria-hidden=\"true\"><rect x=\"3\" y=\"4\" width=\"18\" height=\"12\" rx=\"2\"/><path d=\"M8 20H16M12 16V20\"/></svg><span class=\"nx-sr-in\">System</span></label>\
<label class=\"mode-opt\" for=\"theme-dark\" title=\"Dark theme\"><svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.75\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M20 14.5A8 8 0 1 1 9.5 4A6.5 6.5 0 0 0 20 14.5Z\"/></svg><span class=\"nx-sr-in\">Dark</span></label>\
</div>\
<button type=\"button\" class=\"appearance-trigger\" popovertarget=\"appearance-popover\" title=\"Appearance &amp; Hardware Morph\" aria-label=\"Appearance settings\"><svg width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.75\" stroke-linecap=\"round\" aria-hidden=\"true\"><path d=\"M4 6H20M4 12H20M4 18H20\"/><circle cx=\"9\" cy=\"6\" r=\"2\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"15\" cy=\"12\" r=\"2\" fill=\"currentColor\" stroke=\"none\"/><circle cx=\"11\" cy=\"18\" r=\"2\" fill=\"currentColor\" stroke=\"none\"/></svg><span class=\"appearance-dot\" aria-hidden=\"true\"></span></button>\
<a class=\"nav-icon-btn\" href=\"{}\" rel=\"noopener noreferrer\" title=\"GitHub\" aria-label=\"{}\"><svg class=\"icon\" width=\"16\" height=\"16\" viewBox=\"0 0 24 24\" fill=\"currentColor\" aria-hidden=\"true\"><path d=\"M12 .5a12 12 0 0 0-3.79 23.4c.6.11.82-.26.82-.58v-2.03c-3.34.73-4.04-1.61-4.04-1.61-.55-1.39-1.33-1.76-1.33-1.76-1.09-.74.08-.73.08-.73 1.2.09 1.84 1.24 1.84 1.24 1.07 1.84 2.81 1.31 3.5 1 .11-.78.42-1.31.76-1.61-2.66-.3-5.47-1.33-5.47-5.93 0-1.31.47-2.38 1.24-3.22-.12-.3-.54-1.52.12-3.18 0 0 1.01-.32 3.3 1.23a11.5 11.5 0 0 1 6 0c2.29-1.55 3.3-1.23 3.3-1.23.66 1.66.24 2.88.12 3.18.77.84 1.24 1.91 1.24 3.22 0 4.61-2.81 5.63-5.48 5.92.43.37.81 1.1.81 2.22v3.29c0 .32.22.7.83.58A12 12 0 0 0 12 .5Z\"/></svg></a>",
        safe_href(github_url),
        esc(github_label),
    )
}

const SHARED_APPEARANCE_BODY: &str = "\
<div class=\"ctl-lbl\"><span>Spacing Density</span></div>\
<div class=\"seg-row\" role=\"group\" aria-label=\"Spacing density\">\
<label class=\"seg-opt\" for=\"density-compact\">Compact</label>\
<label class=\"seg-opt\" for=\"density-normal\">Normal</label>\
<label class=\"seg-opt\" for=\"density-comfortable\">Roomy</label>\
</div>\
<div class=\"ctl-lbl\"><span>Hardware Morph</span><strong class=\"morph-val\"></strong></div>\
<div class=\"seg-row seg-row--4\" role=\"group\" aria-label=\"Hardware fidelity tier\">\
<label class=\"seg-opt\" for=\"morph-auto\">Auto</label>\
<label class=\"seg-opt\" for=\"morph-f0\">F0</label>\
<label class=\"seg-opt\" for=\"morph-f1\">F1</label>\
<label class=\"seg-opt\" for=\"morph-f2\">F2</label>\
<label class=\"seg-opt\" for=\"morph-f3\">F3</label>\
<label class=\"seg-opt\" for=\"morph-f4\">F4</label>\
<label class=\"seg-opt\" for=\"morph-f5\">F5</label>\
</div>\
<div class=\"hw-chips\" aria-label=\"Detected hardware capabilities\">\
<span class=\"hw-chip hw-chip--ok hw-chip--p3\">P3 Gamut</span>\
<span class=\"hw-chip hw-chip--ok hw-chip--hdr\">HDR</span>\
<span class=\"hw-chip hw-chip--ok hw-chip--blur\">Blur OK</span>\
<span class=\"hw-chip hw-chip--touch\">Touch 44px</span>\
<span class=\"hw-chip hw-chip--motion\">Reduced Motion</span>\
<span class=\"hw-chip hw-chip--contrast\">High Contrast</span>\
<span class=\"hw-chip hw-chip--opaque\">Opaque</span>\
<span class=\"hw-chip hw-chip--slow\">Slow Display</span>\
</div>\
<div class=\"ctl-lbl\"><span>Themes</span><strong class=\"pal-val\"></strong></div>\
<label class=\"seg-opt seg-opt--block\" for=\"pal-default\">Default (Pillar Accent)</label>\
<div class=\"pal-grid\" role=\"group\" aria-label=\"Community themes\">\
<label class=\"pal-opt\" for=\"pal-catppuccin\"><span class=\"pal-dot pal-dot--catppuccin\" aria-hidden=\"true\"></span>Catppuccin</label>\
<label class=\"pal-opt\" for=\"pal-nord\"><span class=\"pal-dot pal-dot--nord\" aria-hidden=\"true\"></span>Nord</label>\
<label class=\"pal-opt\" for=\"pal-ayu\"><span class=\"pal-dot pal-dot--ayu\" aria-hidden=\"true\"></span>Ayu</label>\
<label class=\"pal-opt\" for=\"pal-rosepine\"><span class=\"pal-dot pal-dot--rosepine\" aria-hidden=\"true\"></span>Rosé Pine</label>\
<label class=\"pal-opt\" for=\"pal-tokyonight\"><span class=\"pal-dot pal-dot--tokyonight\" aria-hidden=\"true\"></span>Tokyo Night</label>\
<label class=\"pal-opt\" for=\"pal-gruvbox\"><span class=\"pal-dot pal-dot--gruvbox\" aria-hidden=\"true\"></span>Gruvbox</label>\
<label class=\"pal-opt\" for=\"pal-everforest\"><span class=\"pal-dot pal-dot--everforest\" aria-hidden=\"true\"></span>Everforest</label>\
<label class=\"pal-opt\" for=\"pal-kanagawa\"><span class=\"pal-dot pal-dot--kanagawa\" aria-hidden=\"true\"></span>Kanagawa</label>\
<label class=\"pal-opt\" for=\"pal-dracula\"><span class=\"pal-dot pal-dot--dracula\" aria-hidden=\"true\"></span>Dracula</label>\
<label class=\"pal-opt\" for=\"pal-solarized\"><span class=\"pal-dot pal-dot--solarized\" aria-hidden=\"true\"></span>Solarized</label>\
<label class=\"pal-opt\" for=\"pal-github\"><span class=\"pal-dot pal-dot--github\" aria-hidden=\"true\"></span>GitHub</label>\
<label class=\"pal-opt\" for=\"pal-onedark\"><span class=\"pal-dot pal-dot--onedark\" aria-hidden=\"true\"></span>One Dark</label>\
</div>\
<div class=\"ctl-lbl\"><span>Accessibility</span></div>\
<label class=\"seg-opt seg-opt--block\" for=\"vision\">Color Vision Palette (Okabe-Ito)</label>";

/// Emits the native `#appearance-popover` dialog (`0 B` JS, Popover API).
#[must_use]
pub fn render_appearance_popover() -> String {
    format!(
        "<div id=\"appearance-popover\" class=\"appearance-pop\" popover=\"auto\" aria-label=\"Appearance settings\">\
<div class=\"pop-head\"><strong>Appearance</strong><button type=\"button\" class=\"pop-close\" popovertarget=\"appearance-popover\" popovertargetaction=\"hide\">Close</button></div>\
{SHARED_APPEARANCE_BODY}\
<p class=\"pop-note\">0 B JS &middot; adapts live via CSS media queries.</p>\
</div>\n"
    )
}

/// Emits Color Mode, Density, Hardware Morph, Themes, and Vision controls for `#mobile-nav`.
#[must_use]
pub fn render_mobile_appearance_controls() -> String {
    format!(
        "<div class=\"ctl-lbl\"><span>Color Mode</span></div>\
<div class=\"seg-row\" role=\"group\" aria-label=\"Mobile color mode\">\
<label class=\"seg-opt\" for=\"theme-light\">Light</label>\
<label class=\"seg-opt\" for=\"theme-auto\">System</label>\
<label class=\"seg-opt\" for=\"theme-dark\">Dark</label>\
</div>\
{SHARED_APPEARANCE_BODY}"
    )
}

/// Emits a zero-JS 4-tab Editorial Interactive Stage (`.ed-stage`).
#[must_use]
pub fn render_ed_stage(aria_label: &str, tag: &str, tabs: &[EdStageTab<'_>]) -> String {
    let mut out = format!(
        "<div class=\"ed-stage\" role=\"region\" aria-label=\"{}\">\n",
        esc(aria_label)
    );
    for (idx, _) in tabs.iter().take(4).enumerate() {
        let n = idx + 1;
        let chk = if idx == 0 { " checked" } else { "" };
        let _ = write!(
            out,
            "<input class=\"nx-sr-in ed-st-{n}\" type=\"radio\" name=\"ed-stage\" id=\"ed-st-{n}\"{chk}>"
        );
    }
    out.push_str("\n<div class=\"ed-stage-bar\"><div class=\"ed-stage-tabs\" role=\"group\">");
    for (idx, t) in tabs.iter().take(4).enumerate() {
        let n = idx + 1;
        let _ = write!(
            out,
            "<label class=\"ed-stage-tab ed-st-l{n}\" for=\"ed-st-{n}\">{}</label>",
            esc(t.tab_label)
        );
    }
    let _ = writeln!(
        out,
        "</div><span class=\"ed-stage-tag\">{}</span></div>",
        esc(tag)
    );
    for (idx, t) in tabs.iter().take(4).enumerate() {
        let n = idx + 1;
        let _ = write!(
            out,
            "<div class=\"ed-stage-pane ed-st-p{n}\"><div class=\"ed-stage-copy\"><h3>{}</h3><p>{}</p><div class=\"ed-stage-links\">",
            esc(t.title),
            esc(t.body)
        );
        for &(href, label) in t.links {
            let _ = write!(out, "<a href=\"{}\">{}</a>", safe_href(href), esc(label));
        }
        let _ = writeln!(
            out,
            "</div></div><pre class=\"ed-stage-code\"><code>{}</code></pre></div>",
            esc_code(t.code)
        );
    }
    out.push_str("</div>\n");
    out
}

#[cfg(test)]
mod tests;
