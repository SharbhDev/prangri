use crate::core::highlight::{highlight_code, parse_info_string};
use crate::core::mermaid::render_mermaid_flowchart_svg;
use crate::core::png::probe_image_dimensions;
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::collections::BTreeMap;
use std::path::Path;

mod sanitize;

pub use sanitize::sanitize_href;
#[cfg(test)]
use sanitize::{
    extract_attr, rewrite_brand_asset, sanitize_inline_hero_line, sanitize_raw_html_line,
};
use sanitize::{
    parse_gfm_alert, push_target, render_image, render_inline_code_or_chip, sanitize_raw_html,
};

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

#[cfg(test)]
mod href_hardening_tests;
