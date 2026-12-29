use crate::core::highlight::{highlight_code, parse_info_string};
use crate::core::mermaid::render_mermaid_flowchart_svg;
use crate::core::png::probe_image_dimensions;
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct TocItem {
    pub level: u8,
    pub slug: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct RenderedDoc {
    pub html: String,
    pub toc: Vec<TocItem>,
    pub read_minutes: usize,
}

pub struct MarkdownContext<'a> {
    pub repo_root: &'a Path,
    pub repo_blob_base: &'a str,
    pub repo_tree_base: &'a str,
    pub source_dir: Option<&'a str>,
    pub base_path: &'a str,
    pub route_map: &'a BTreeMap<String, String>,
    pub asset_versions: &'a BTreeMap<String, String>,
    pub brand_assets_dir: &'a Path,
    pub icon_fn: &'a dyn Fn(&str) -> &'static str,
}

pub fn html_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Wraps any string containing `@` in Cloudflare `<!--email_off-->` markers so
/// Scrape Shield never injects `email-decode.min.js` under `script-src 'none'`.
pub fn protect_emails(escaped: &str) -> String {
    if !escaped.contains('@') {
        return escaped.to_owned();
    }
    format!("<!--email_off-->{escaped}<!--/email_off-->")
}

pub fn slugify(text: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if (ch.is_whitespace() || ch == '-' || ch == '_') && !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_end_matches('-').to_owned()
}

pub fn strip_leading_metadata(md: &str) -> String {
    let mut rest = md;
    // Strip leading <!-- srx:plan:meta --> followed by a fenced ```toml ... ``` block.
    if let Some(after_marker) = rest.trim_start().strip_prefix("<!-- srx:plan:meta -->") {
        let after_ws = after_marker.trim_start();
        if let Some(after_fence) = after_ws.strip_prefix("```toml")
            && let Some(end_idx) = after_fence.find("\n```")
        {
            rest = after_fence[end_idx + 4..].trim_start_matches(['\r', '\n']);
        }
    }
    // Strip leading YAML frontmatter delimited by --- lines.
    if let Some(after_open) = rest.strip_prefix("---\n")
        && let Some(end_idx) = after_open.find("\n---\n")
    {
        rest = after_open[end_idx + 5..].trim_start_matches(['\r', '\n']);
    }
    rest.to_owned()
}

pub fn strip_internal_review_sections(md: &str) -> String {
    let body = strip_leading_metadata(md);
    let mut out = String::with_capacity(body.len());
    let mut skip_section = false;
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed == "## Reviewer Status" {
            skip_section = true;
            continue;
        }
        if skip_section {
            if trimmed.starts_with("## ") || trimmed == "---" {
                skip_section = false;
                if trimmed == "---" {
                    continue;
                }
            } else {
                continue;
            }
        }
        if trimmed.contains("Reviewed via EGM") {
            let cleaned = trimmed
                .replace(" (Reviewed via EGM Stages 5–9)", "")
                .replace(" (Reviewed via EGM Stages 5-9)", "");
            out.push_str(&cleaned);
            out.push('\n');
            continue;
        }
        // Normalize internal review labels before dropping reviewer ledger bullets.
        let sanitized_line = line
            .replace(" and Goldfish Synthesis", " and Review Synthesis")
            .replace("`/egm-draft`", "`ADR-0001`")
            .replace("/egm-draft", "ADR-0001");
        let lower = sanitized_line.trim().to_ascii_lowercase();
        if lower.contains("goldfish")
            || lower.contains("egm-zoom-out")
            || lower.contains("egm-synthesizer")
        {
            continue;
        }
        out.push_str(&sanitized_line);
        out.push('\n');
    }
    out
}

pub fn render_markdown_doc(md: &str, ctx: &MarkdownContext<'_>) -> RenderedDoc {
    let cleaned_md = strip_internal_review_sections(md);
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(&cleaned_md, opts);
    let mut out = String::with_capacity(cleaned_md.len().saturating_mul(2));
    let mut slug_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut toc: Vec<TocItem> = Vec::new();
    let mut word_count = 0usize;

    let mut in_heading: Option<HeadingLevel> = None;
    let mut heading_text = String::new();
    let mut heading_html = String::new();
    let mut in_table_head = false;
    let mut in_image = false;
    let mut img_url = String::new();
    let mut img_alt = String::new();
    let mut pending_blockquote = false;
    let mut blockquote_open = false;
    let mut in_link = false;
    let mut in_code_block = false;
    let mut code_info = String::new();
    let mut code_buf = String::new();

    for event in parser {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                in_heading = Some(level);
                heading_text.clear();
                heading_html.clear();
            }
            Event::End(TagEnd::Heading(level)) => {
                let tag = match level {
                    HeadingLevel::H1 => "h1",
                    HeadingLevel::H2 => "h2",
                    HeadingLevel::H3 => "h3",
                    HeadingLevel::H4 => "h4",
                    HeadingLevel::H5 => "h5",
                    HeadingLevel::H6 => "h6",
                };
                let base_slug = slugify(&heading_text);
                let count = slug_counts.entry(base_slug.clone()).or_insert(0);
                let final_slug = if *count == 0 {
                    base_slug
                } else {
                    format!("{base_slug}-{}", *count)
                };
                *count += 1;
                if matches!(level, HeadingLevel::H2 | HeadingLevel::H3) && !heading_text.is_empty()
                {
                    toc.push(TocItem {
                        level: if level == HeadingLevel::H2 { 2 } else { 3 },
                        slug: final_slug.clone(),
                        text: heading_text.trim().to_owned(),
                    });
                }
                let anchor_link = if matches!(
                    level,
                    HeadingLevel::H2 | HeadingLevel::H3 | HeadingLevel::H4
                ) {
                    format!(
                        " <a class=\"h-anchor\" href=\"#{}\" aria-label=\"Permalink\">#</a>",
                        html_escape(&final_slug)
                    )
                } else {
                    String::new()
                };
                out.push_str(&format!(
                    "<{tag} id=\"{}\">{}{anchor_link}</{tag}>\n",
                    html_escape(&final_slug),
                    heading_html
                ));
                in_heading = None;
            }
            Event::Start(Tag::Table(_)) => {
                out.push_str("<div class=\"table-scroll\" tabindex=\"0\"><table>\n");
            }
            Event::End(TagEnd::Table) => out.push_str("</table></div>\n"),
            Event::Start(Tag::TableHead) => {
                in_table_head = true;
                out.push_str("<thead><tr>");
            }
            Event::End(TagEnd::TableHead) => {
                in_table_head = false;
                out.push_str("</tr></thead>\n");
            }
            Event::Start(Tag::TableRow) => out.push_str("<tr>"),
            Event::End(TagEnd::TableRow) => out.push_str("</tr>\n"),
            Event::Start(Tag::TableCell) => {
                out.push_str(if in_table_head { "<th>" } else { "<td>" })
            }
            Event::End(TagEnd::TableCell) => {
                out.push_str(if in_table_head { "</th>" } else { "</td>" })
            }
            Event::Start(Tag::BlockQuote(_)) => {
                pending_blockquote = true;
                blockquote_open = false;
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                if pending_blockquote {
                    out.push_str("<blockquote></blockquote>\n");
                    pending_blockquote = false;
                } else if blockquote_open {
                    out.push_str("</div>\n");
                    blockquote_open = false;
                } else {
                    out.push_str("</blockquote>\n");
                }
            }
            Event::Start(Tag::Paragraph) => {
                if !pending_blockquote {
                    out.push_str("<p>");
                }
            }
            Event::End(TagEnd::Paragraph) => {
                if pending_blockquote {
                    pending_blockquote = false;
                    out.push_str("<blockquote><p></p>");
                } else {
                    out.push_str("</p>\n");
                }
            }
            Event::Start(Tag::List(Some(start))) => {
                out.push_str(&format!("<ol start=\"{start}\">\n"))
            }
            Event::Start(Tag::List(None)) => out.push_str("<ul>\n"),
            Event::End(TagEnd::List(true)) => out.push_str("</ol>\n"),
            Event::End(TagEnd::List(false)) => out.push_str("</ul>\n"),
            Event::Start(Tag::Item) => out.push_str("<li>"),
            Event::End(TagEnd::Item) => out.push_str("</li>\n"),
            Event::Start(Tag::Strong) => {
                push_target(&mut out, &mut heading_html, in_heading, "<strong>")
            }
            Event::End(TagEnd::Strong) => {
                push_target(&mut out, &mut heading_html, in_heading, "</strong>")
            }
            Event::Start(Tag::Emphasis) => {
                push_target(&mut out, &mut heading_html, in_heading, "<em>")
            }
            Event::End(TagEnd::Emphasis) => {
                push_target(&mut out, &mut heading_html, in_heading, "</em>")
            }
            Event::Start(Tag::Strikethrough) => {
                push_target(&mut out, &mut heading_html, in_heading, "<del>")
            }
            Event::End(TagEnd::Strikethrough) => {
                push_target(&mut out, &mut heading_html, in_heading, "</del>")
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                in_code_block = true;
                code_buf.clear();
                code_info = match kind {
                    CodeBlockKind::Fenced(info) => info.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code_block = false;
                let (lang, _) = parse_info_string(&code_info);
                if lang.eq_ignore_ascii_case("mermaid") {
                    if let Some(svg) = render_mermaid_flowchart_svg(&code_buf) {
                        out.push_str(&format!(
                            "<div class=\"diagram-wrap mermaid-svg\">{svg}</div>\n"
                        ));
                    } else {
                        out.push_str(&format!(
                            "<details class=\"mermaid-block\"><summary>{} Diagram Source</summary><pre><code>{}</code></pre></details>\n",
                            (ctx.icon_fn)("layers"),
                            protect_emails(&html_escape(&code_buf))
                        ));
                    }
                } else {
                    out.push_str(&highlight_code(&code_info, &code_buf));
                }
                code_info.clear();
                code_buf.clear();
            }
            Event::Start(Tag::Link { dest_url, .. }) => {
                in_link = true;
                let safe = sanitize_href(&dest_url, ctx);
                let is_ext = safe.starts_with("http://") || safe.starts_with("https://");
                let rel_attr = if is_ext {
                    " rel=\"noopener noreferrer\""
                } else {
                    ""
                };
                let cls_attr = if safe.contains("github.com/Tantrh/sharbh")
                    || safe.contains("github.com/SharbhDev/sharbh")
                {
                    " class=\"ext-repo-link ext-repo--sharbh\""
                } else if safe.contains("github.com/Tantrh/shulni")
                    || safe.contains("github.com/SharbhDev/shulni")
                {
                    " class=\"ext-repo-link ext-repo--shulni\""
                } else {
                    ""
                };
                let chunk = format!("<a{cls_attr} href=\"{}\"{rel_attr}>", html_escape(&safe));
                push_target(&mut out, &mut heading_html, in_heading, &chunk);
            }
            Event::End(TagEnd::Link) => {
                in_link = false;
                push_target(&mut out, &mut heading_html, in_heading, "</a>")
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                in_image = true;
                img_url = dest_url.to_string();
                img_alt.clear();
            }
            Event::End(TagEnd::Image) => {
                in_image = false;
                let rendered = render_image(&img_url, &img_alt, ctx);
                push_target(&mut out, &mut heading_html, in_heading, &rendered);
            }
            Event::Code(code) => {
                if in_image {
                    img_alt.push_str(&code);
                } else {
                    if in_heading.is_some() {
                        heading_text.push_str(&code);
                    }
                    let chunk = if in_heading.is_none() && !in_link {
                        render_inline_code_or_chip(&code)
                    } else {
                        format!("<code>{}</code>", protect_emails(&html_escape(&code)))
                    };
                    push_target(&mut out, &mut heading_html, in_heading, &chunk);
                }
            }
            Event::Text(text) => {
                if in_code_block {
                    code_buf.push_str(&text);
                    continue;
                }
                if in_image {
                    img_alt.push_str(&text);
                    continue;
                }
                if pending_blockquote {
                    pending_blockquote = false;
                    if let Some((cls, label, ic_name, rest)) = parse_gfm_alert(&text) {
                        blockquote_open = true;
                        out.push_str(&format!(
                            "<div class=\"alert alert-{cls}\"><span class=\"alert-head\">{} <strong>{label}:</strong></span> {}",
                            (ctx.icon_fn)(ic_name),
                            protect_emails(&html_escape(rest))
                        ));
                        continue;
                    }
                    out.push_str("<blockquote><p>");
                }
                if in_heading.is_some() {
                    heading_text.push_str(&text);
                }
                word_count += text.split_whitespace().count();
                let esc = protect_emails(&html_escape(&text));
                push_target(&mut out, &mut heading_html, in_heading, &esc);
            }
            Event::Html(raw) | Event::InlineHtml(raw) => {
                let sanitized = sanitize_raw_html(&raw, ctx);
                push_target(&mut out, &mut heading_html, in_heading, &sanitized);
            }
            Event::SoftBreak => push_target(&mut out, &mut heading_html, in_heading, "\n"),
            Event::HardBreak => push_target(&mut out, &mut heading_html, in_heading, "<br>"),
            Event::Rule => out.push_str("<hr>\n"),
            Event::TaskListMarker(checked) => {
                out.push_str(if checked { "[x] " } else { "[ ] " });
            }
            _ => {}
        }
    }

    RenderedDoc {
        html: out,
        toc,
        read_minutes: (word_count / 220).max(1),
    }
}

fn push_target(
    out: &mut String,
    heading_html: &mut String,
    in_heading: Option<HeadingLevel>,
    s: &str,
) {
    if in_heading.is_some() {
        heading_html.push_str(s);
    } else {
        out.push_str(s);
    }
}

fn render_inline_code_or_chip(code: &str) -> String {
    let trimmed = code.trim();
    // Do NOT auto-link bare ADR-NNNN because design/gui.md and renderer.md reference Sharbh ADRs.
    if let Some(rest) = trimmed.strip_prefix("ADR-")
        && rest.len() == 4
        && rest.chars().all(|c| c.is_ascii_digit())
    {
        return format!(
            "<span class=\"sem-chip chip--adr\">{}</span>",
            html_escape(trimmed)
        );
    }
    if trimmed.starts_with("INV-")
        && (8..=20).contains(&trimmed.len())
        && trimmed
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')
    {
        return format!(
            "<span class=\"sem-chip chip--inv\">{}</span>",
            html_escape(trimmed)
        );
    }
    if trimmed.starts_with("VER-")
        && (8..=20).contains(&trimmed.len())
        && trimmed
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')
    {
        return format!(
            "<span class=\"sem-chip chip--ver\">{}</span>",
            html_escape(trimmed)
        );
    }
    if matches!(trimmed, "G4" | "G11" | "G13" | "G14" | "G16") {
        return format!(
            "<span class=\"sem-chip chip--gate\">{}</span>",
            html_escape(trimmed)
        );
    }
    format!("<code>{}</code>", protect_emails(&html_escape(code)))
}

fn parse_gfm_alert(text: &str) -> Option<(&'static str, &'static str, &'static str, &str)> {
    let trimmed = text.trim_start();
    for (marker, cls, label, ic) in [
        ("[!NOTE]", "note", "Note", "sparkles"),
        ("[!TIP]", "tip", "Tip", "check"),
        ("[!IMPORTANT]", "important", "Important", "zap"),
        ("[!WARNING]", "warning", "Warning", "shield-alert"),
        ("[!CAUTION]", "caution", "Caution", "shield-alert"),
    ] {
        if let Some(rest) = trimmed.strip_prefix(marker) {
            return Some((cls, label, ic, rest.trim_start()));
        }
    }
    None
}

fn is_bidi_override(c: char) -> bool {
    matches!(
        c,
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}'
    )
}

fn is_control_or_invisible(c: char) -> bool {
    c.is_control()
        || is_bidi_override(c)
        || matches!(
            c,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{0600}'..='\u{0605}'
                | '\u{06DD}'
                | '\u{070F}'
                | '\u{0890}'..='\u{0891}'
                | '\u{08E2}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180B}'..='\u{180E}'
                | '\u{200B}'..='\u{200D}'
                | '\u{2028}'..='\u{2029}'
                | '\u{2060}'..='\u{2065}'
                | '\u{3164}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{1D173}'..='\u{1D17A}'
                | '\u{E0000}'..='\u{E007F}'
        )
}

fn is_url_ignorable(c: char) -> bool {
    c.is_whitespace() || is_control_or_invisible(c)
}

fn has_non_empty_http_host(url_lower: &str) -> bool {
    let rest = url_lower
        .strip_prefix("https://")
        .or_else(|| url_lower.strip_prefix("http://"));
    let Some(after_scheme) = rest else {
        return false;
    };
    let authority = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    !authority.is_empty()
}

pub fn sanitize_href(raw: &str, ctx: &MarkdownContext<'_>) -> String {
    // Reject ASCII/C1 control chars, whitespace, zero-width, and BiDi overrides inside URLs.
    let stripped: String = raw.chars().filter(|&c| !is_url_ignorable(c)).collect();
    let lower = stripped.to_ascii_lowercase();
    if stripped.contains('\\')
        || stripped.starts_with("//")
        || lower.starts_with("javascript:")
        || lower.starts_with("data:")
        || lower.starts_with("vbscript:")
        || lower.starts_with("file:")
        || lower.starts_with("blob:")
        || lower.starts_with("about:")
    {
        return "#".to_owned();
    }
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return if has_non_empty_http_host(&lower) {
            stripped
        } else {
            "#".to_owned()
        };
    }
    if lower.starts_with("mailto:") || stripped.starts_with('#') {
        return stripped;
    }
    let before_delim = stripped.split(['/', '?', '#']).next().unwrap_or("");
    if before_delim.contains(':') {
        return "#".to_owned();
    }
    if let Some(dir) = ctx.source_dir {
        let (path_part, frag) = match stripped.split_once('#') {
            Some((p, f)) => (p, Some(f)),
            None => (stripped.as_str(), None),
        };
        let mut segments: Vec<&str> = dir
            .split('/')
            .filter(|s| !s.is_empty() && *s != ".")
            .collect();
        for seg in path_part.split('/') {
            match seg {
                "" | "." => {}
                ".." => {
                    if segments.pop().is_none() {
                        return "#".to_owned();
                    }
                }
                other => segments.push(other),
            }
        }
        let resolved = segments.join("/");
        if let Some(local_route) = ctx.route_map.get(&resolved) {
            let bp = ctx.base_path.trim_end_matches('/');
            let mut url = if bp.is_empty() {
                local_route.clone()
            } else {
                format!("{bp}{local_route}")
            };
            if let Some(f) = frag {
                url.push('#');
                url.push_str(f);
            }
            return url;
        }
        let fs_path = ctx.repo_root.join(&resolved);
        let base = if fs_path.is_dir() {
            ctx.repo_tree_base
        } else {
            ctx.repo_blob_base
        };
        let mut url = format!("{}/{}", base.trim_end_matches('/'), resolved);
        if let Some(f) = frag {
            url.push('#');
            url.push_str(f);
        }
        return url;
    }
    if stripped.contains(':') {
        return "#".to_owned();
    }
    stripped
}

fn rewrite_brand_asset(raw: &str, ctx: &MarkdownContext<'_>) -> Option<(String, String)> {
    let clean = raw
        .trim()
        .trim_start_matches("./")
        .trim_start_matches("../");
    let file = clean
        .strip_prefix("brand/assets/")
        .or_else(|| clean.strip_prefix("assets/"))?;
    if file.contains("..") || file.contains('\\') || file.starts_with('/') || file.is_empty() {
        return None;
    }
    let ext_ok = [".svg", ".png", ".jpg", ".jpeg", ".webp", ".gif"]
        .iter()
        .any(|ext| file.to_ascii_lowercase().ends_with(ext));
    if !ext_ok {
        return None;
    }
    let bp = ctx.base_path.trim_end_matches('/');
    let mut url = if bp.is_empty() {
        format!("/assets/brand/{file}")
    } else {
        format!("{bp}/assets/brand/{file}")
    };
    let key = format!("brand/{file}");
    if let Some(ver) = ctx.asset_versions.get(&key) {
        url.push_str("?v=");
        url.push_str(ver);
    }
    Some((file.to_owned(), url))
}

fn render_image(url: &str, alt: &str, ctx: &MarkdownContext<'_>) -> String {
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return format!("<span class=\"badge-pill\">{}</span>", html_escape(alt));
    }
    if let Some((file, local)) = rewrite_brand_asset(url, ctx) {
        let src_path = ctx.brand_assets_dir.join(&file);
        let (w, h) = probe_image_dimensions(&src_path).unwrap_or((1280, 720));
        return format!(
            "<img src=\"{}\" alt=\"{}\" width=\"{w}\" height=\"{h}\" loading=\"lazy\">",
            html_escape(&local),
            html_escape(alt)
        );
    }
    format!("<span class=\"muted\">{}</span>", html_escape(alt))
}

fn sanitize_raw_html(raw: &str, ctx: &MarkdownContext<'_>) -> String {
    let trimmed = raw.trim();
    if trimmed.contains('\n') {
        return trimmed
            .lines()
            .map(|line| sanitize_raw_html_line(line, ctx))
            .collect::<Vec<_>>()
            .join("\n");
    }
    sanitize_raw_html_line(raw, ctx)
}

fn find_tag_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut i = start;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        match quote {
            Some(q) => {
                if b == q {
                    quote = None;
                }
            }
            None => match b {
                b'"' | b'\'' => quote = Some(b),
                b'>' => return Some(i),
                _ => {}
            },
        }
        i += 1;
    }
    None
}

fn sanitize_raw_html_line(raw: &str, ctx: &MarkdownContext<'_>) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with("<!--") && trimmed.ends_with("-->") {
        return String::new();
    }
    let lower = trimmed.to_ascii_lowercase();
    let is_single_tag =
        trimmed.starts_with('<') && find_tag_end(trimmed.as_bytes(), 1) == Some(trimmed.len() - 1);
    if lower == "<p align=\"center\">" || lower == "<p align=\"left\">" {
        return "<div class=\"md-figure\">".to_owned();
    }
    for prefix in ["<p align=\"center\">", "<p align=\"left\">"] {
        if lower.starts_with(prefix)
            && lower.ends_with("</p>")
            && trimmed.len() >= prefix.len() + "</p>".len()
        {
            let inner = trimmed[prefix.len()..trimmed.len() - "</p>".len()].trim();
            if inner.contains('<') {
                if let Some(safe) = sanitize_inline_hero_line(inner, ctx) {
                    return protect_emails(&format!("<div class=\"md-figure\">{safe}</div>"));
                }
            } else {
                let escaped = escape_hero_text(inner);
                return protect_emails(&format!("<div class=\"md-figure\">{escaped}</div>"));
            }
        }
    }
    if lower == "</p>" {
        return "</div>".to_owned();
    }
    if let Some(inner) = trimmed
        .strip_prefix("<h1 align=\"center\">")
        .and_then(|s| s.strip_suffix("</h1>"))
    {
        return format!("<h1 class=\"md-figure\">{}</h1>", html_escape(inner.trim()));
    }
    match lower.as_str() {
        "<picture>" | "</picture>" | "<details>" | "</details>" | "<summary>" | "</summary>"
        | "<sub>" | "</sub>" => return lower,
        "<br>" | "<br/>" | "<br />" => return "<br>".to_owned(),
        _ => {}
    }
    if is_single_tag && lower.starts_with("<source ") {
        if let Some(srcset) = extract_attr(trimmed, "srcset")
            && let Some((_, local)) = rewrite_brand_asset(&srcset, ctx)
        {
            let media = extract_attr(trimmed, "media")
                .filter(|m| !m.chars().any(is_control_or_invisible))
                .map(|m| format!(" media=\"{}\"", html_escape(&m)))
                .unwrap_or_default();
            return format!("<source{media} srcset=\"{}\">", html_escape(&local));
        }
        return String::new();
    }
    if is_single_tag && lower.starts_with("<img ") {
        if let Some(src) = extract_attr(trimmed, "src") {
            let alt = extract_attr(trimmed, "alt").unwrap_or_default();
            return render_image(&src, &alt, ctx);
        }
        return String::new();
    }
    if let Some(safe) = sanitize_inline_hero_line(trimmed, ctx) {
        return protect_emails(&safe);
    }
    protect_emails(&html_escape(raw))
}

fn escape_hero_text(text: &str) -> String {
    let mut decoded = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        let mut matched = false;
        for (entity, replacement) in [
            ("&nbsp;", "\u{00a0}"),
            ("&mdash;", "\u{2014}"),
            ("&ndash;", "\u{2013}"),
            ("&middot;", "\u{00b7}"),
            ("&amp;", "&"),
            ("&lt;", "<"),
            ("&gt;", ">"),
            ("&quot;", "\""),
            ("&#39;", "'"),
        ] {
            if let Some(tail) = rest.strip_prefix(entity) {
                decoded.push_str(replacement);
                rest = tail;
                matched = true;
                break;
            }
        }
        if !matched && let Some(ch) = rest.chars().next() {
            decoded.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
    }
    html_escape(&decoded)
}

fn sanitize_inline_hero_line(trimmed: &str, ctx: &MarkdownContext<'_>) -> Option<String> {
    if !trimmed.contains('<') {
        return None;
    }
    let mut out = String::with_capacity(trimmed.len());
    let mut rest = trimmed;
    while let Some(lt) = rest.find('<') {
        let before = &rest[..lt];
        if !before.is_empty() {
            out.push_str(&escape_hero_text(before));
        }
        let after_lt = &rest[lt..];
        let gt = find_tag_end(after_lt.as_bytes(), 1)?;
        let tag = &after_lt[..=gt];
        let tag_lower = tag.to_ascii_lowercase();
        match tag_lower.as_str() {
            "<strong>" | "</strong>" | "<em>" | "</em>" | "<code>" | "</code>" | "</a>"
            | "<sub>" | "</sub>" => {
                out.push_str(&tag_lower);
            }
            "<br>" | "<br/>" | "<br />" => {
                out.push_str("<br>");
            }
            _ if tag_lower.starts_with("<a ") => {
                let href = extract_attr(tag, "href")?;
                let safe_href = sanitize_href(&href, ctx);
                let rel = if safe_href.starts_with("http://") || safe_href.starts_with("https://") {
                    " rel=\"noopener noreferrer\""
                } else {
                    ""
                };
                out.push_str(&format!("<a href=\"{}\"{rel}>", html_escape(&safe_href)));
            }
            _ if tag_lower.starts_with("<img ") => {
                let src = extract_attr(tag, "src")?;
                let alt = extract_attr(tag, "alt").unwrap_or_default();
                out.push_str(&render_image(&src, &alt, ctx));
            }
            _ => return None,
        }
        rest = &after_lt[gt + 1..];
    }
    if !rest.is_empty() {
        out.push_str(&escape_hero_text(rest));
    }
    Some(out)
}

fn extract_attr(tag: &str, attr: &str) -> Option<String> {
    let bytes = tag.as_bytes();
    if bytes.first() != Some(&b'<') {
        return None;
    }
    let mut i = 1usize;
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' && bytes[i] != b'/'
    {
        i += 1;
    }
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b'>' || bytes[i] == b'/' {
            break;
        }
        let name_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'>'
            && bytes[i] != b'/'
        {
            i += 1;
        }
        let name = &tag[name_start..i];
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let val = if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            i += 1;
            let val_start = i;
            while i < bytes.len() && bytes[i] != quote {
                i += 1;
            }
            if i >= bytes.len() {
                return None;
            }
            let slice = &tag[val_start..i];
            i += 1;
            slice
        } else {
            let val_start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                i += 1;
            }
            &tag[val_start..i]
        };
        if name.eq_ignore_ascii_case(attr) {
            return Some(val.to_owned());
        }
    }
    None
}

#[cfg(test)]
mod href_hardening_tests {
    use super::{
        MarkdownContext, extract_attr, sanitize_href, sanitize_inline_hero_line,
        sanitize_raw_html_line,
    };
    use std::collections::BTreeMap;
    use std::path::Path;

    #[test]
    fn sanitize_href_blocks_backslash_bidi_unknown_schemes_and_empty_http_hosts() {
        let routes = BTreeMap::new();
        let versions = BTreeMap::new();
        let icon_fn = |_: &str| "";
        let ctx_with_dir = MarkdownContext {
            repo_root: Path::new("."),
            repo_blob_base: "https://github.com/Tantrh/prangri/blob/main",
            repo_tree_base: "https://github.com/Tantrh/prangri/tree/main",
            source_dir: Some("docs"),
            base_path: "",
            route_map: &routes,
            asset_versions: &versions,
            brand_assets_dir: Path::new("."),
            icon_fn: &icon_fn,
        };
        let ctx_no_dir = MarkdownContext {
            source_dir: None,
            ..ctx_with_dir
        };
        for bad in [
            "//evil.example/phish",
            "/\\evil.example/phish",
            "\\\\evil.example/phish",
            "about:blank",
            "custom-scheme:payload",
            "https://",
            "http:///path",
            "java\u{200b}script:alert(1)",
            "java\u{00ad}script:alert(1)",
            "java\u{3164}script:alert(1)",
            "java\u{e0041}script:alert(1)",
            "\u{202e}javascript:alert(1)",
        ] {
            assert_eq!(sanitize_href(bad, &ctx_with_dir), "#", "{bad}");
            assert_eq!(sanitize_href(bad, &ctx_no_dir), "#", "{bad}");
        }
        assert_eq!(
            sanitize_href("https://prangri.dev/docs/", &ctx_no_dir),
            "https://prangri.dev/docs/"
        );
        assert_eq!(sanitize_href("#intro", &ctx_no_dir), "#intro");
    }

    #[test]
    fn extract_attr_and_inline_hero_sanitize_decoys_entities_and_external_rel() {
        assert_eq!(
            extract_attr(
                "<a data-href=\"javascript:evil\" title=\"href='x'\" href=\"https://prangri.dev/\">",
                "href"
            ),
            Some("https://prangri.dev/".to_owned())
        );
        assert_eq!(
            extract_attr(
                "<img data-src=\"evil.svg\" src='brand/assets/demo.png' alt=\"Demo\">",
                "src"
            ),
            Some("brand/assets/demo.png".to_owned())
        );

        let routes = BTreeMap::new();
        let versions = BTreeMap::new();
        let icon_fn = |_: &str| "";
        let ctx = MarkdownContext {
            repo_root: Path::new("."),
            repo_blob_base: "https://github.com/Tantrh/prangri/blob/main",
            repo_tree_base: "https://github.com/Tantrh/prangri/tree/main",
            source_dir: None,
            base_path: "",
            route_map: &routes,
            asset_versions: &versions,
            brand_assets_dir: Path::new("."),
            icon_fn: &icon_fn,
        };
        let hero = concat!(
            "A &lt;= B &mdash; C &amp; D &nbsp;",
            "\"raw\" > ",
            "<a data-href=\"javascript:x\" href=\"https://prangri.dev/\">Site</a>"
        );
        let rendered = sanitize_inline_hero_line(hero, &ctx).unwrap_or_default();
        assert!(rendered.contains("A &lt;= B \u{2014} C &amp; D \u{00a0}&quot;raw&quot; &gt; "));
        assert!(
            rendered
                .contains("<a href=\"https://prangri.dev/\" rel=\"noopener noreferrer\">Site</a>")
        );
        assert!(!rendered.contains("javascript:"));
    }

    #[test]
    fn sanitize_raw_html_enforces_single_tag_bounds_quote_aware_gt_and_media_hygiene() {
        let routes = BTreeMap::new();
        let versions = BTreeMap::new();
        let icon_fn = |_: &str| "";
        let ctx = MarkdownContext {
            repo_root: Path::new("."),
            repo_blob_base: "https://github.com/Tantrh/prangri/blob/main",
            repo_tree_base: "https://github.com/Tantrh/prangri/tree/main",
            source_dir: None,
            base_path: "",
            route_map: &routes,
            asset_versions: &versions,
            brand_assets_dir: Path::new("."),
            icon_fn: &icon_fn,
        };

        for smuggled in [
            r#"<p align="center"><script>alert(1)</script></p>"#,
            r#"<source srcset="brand/assets/mark.svg"><script>alert(1)</script>"#,
            r#"<img src="brand/assets/mark.svg" alt="ok"><script>alert(1)</script>"#,
        ] {
            let out = sanitize_raw_html_line(smuggled, &ctx);
            assert!(
                !out.contains("<script>"),
                "unquoted script leaked for {smuggled:?}: {out:?}"
            );
            assert!(
                out.contains("&lt;script&gt;"),
                "expected escaped script for {smuggled:?}: {out:?}"
            );
        }

        let single_p = sanitize_raw_html_line(
            r#"<p align="center"><sub>Verified: <strong><code>23/23</code></strong> · <a href="https://prangri.dev/">docs</a></sub></p>"#,
            &ctx,
        );
        assert_eq!(
            single_p,
            "<div class=\"md-figure\"><sub>Verified: <strong><code>23/23</code></strong> · <a href=\"https://prangri.dev/\" rel=\"noopener noreferrer\">docs</a></sub></div>"
        );

        let bad_media = sanitize_raw_html_line(
            "<source srcset=\"brand/assets/mark.svg\" media=\"(prefers-color-scheme: dark)\u{202E}\">",
            &ctx,
        );
        assert_eq!(bad_media, r#"<source srcset="/assets/brand/mark.svg">"#);

        let cf_media = sanitize_raw_html_line(
            "<source srcset=\"brand/assets/mark.svg\" media=\"(prefers-color-scheme: dark)\u{1BCA0}\">",
            &ctx,
        );
        assert_eq!(cf_media, r#"<source srcset="/assets/brand/mark.svg">"#);

        let quoted = sanitize_inline_hero_line(
            r#"<a title="1 > 2" href="https://prangri.dev/">ok</a>"#,
            &ctx,
        );
        assert_eq!(
            quoted.as_deref(),
            Some(r#"<a href="https://prangri.dev/" rel="noopener noreferrer">ok</a>"#)
        );
    }
}
