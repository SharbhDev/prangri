//! Link, image, and raw HTML sanitizers.

use super::*;

pub(super) fn push_target(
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

pub(super) fn render_inline_code_or_chip(code: &str) -> String {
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

pub(super) fn parse_gfm_alert(
    text: &str,
) -> Option<(&'static str, &'static str, &'static str, &str)> {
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

pub(super) fn is_bidi_override(c: char) -> bool {
    matches!(
        c,
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}'
    )
}

pub(super) fn is_control_or_invisible(c: char) -> bool {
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
                | '\u{2060}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FE00}'..='\u{FE0F}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{1D173}'..='\u{1D17A}'
                | '\u{E0000}'..='\u{E007F}'
                | '\u{E0100}'..='\u{E01EF}'
        )
}

pub(super) fn is_url_ignorable(c: char) -> bool {
    c.is_whitespace() || is_control_or_invisible(c)
}

fn is_valid_http_port(port_str: &str) -> bool {
    if port_str.is_empty()
        || (port_str.len() > 1 && port_str.starts_with('0'))
        || !port_str.bytes().all(|b| b.is_ascii_digit())
    {
        return false;
    }
    port_str.parse::<u16>().is_ok_and(|port| port > 0)
}

fn is_valid_http_hostname(host: &str) -> bool {
    let trimmed = host.strip_suffix('.').unwrap_or(host);
    if trimmed.is_empty() || trimmed.len() > 253 {
        return false;
    }
    trimmed.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    })
}

pub(super) fn has_non_empty_http_host(url_lower: &str) -> bool {
    let rest = url_lower
        .strip_prefix("https://")
        .or_else(|| url_lower.strip_prefix("http://"));
    let Some(after_scheme) = rest else {
        return false;
    };
    let authority = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    if let Some(after_open) = authority.strip_prefix('[') {
        let Some((ipv6, tail)) = after_open.split_once(']') else {
            return false;
        };
        if ipv6.is_empty() || ipv6.parse::<std::net::Ipv6Addr>().is_err() {
            return false;
        }
        return if tail.is_empty() {
            true
        } else if let Some(port_str) = tail.strip_prefix(':') {
            is_valid_http_port(port_str)
        } else {
            false
        };
    }
    let (host, port_opt) = match authority.split_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (authority, None),
    };
    if !is_valid_http_hostname(host) {
        return false;
    }
    port_opt.is_none_or(is_valid_http_port)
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

pub(super) fn rewrite_brand_asset(
    raw: &str,
    ctx: &MarkdownContext<'_>,
) -> Option<(String, String)> {
    let mut clean = raw.trim();
    loop {
        if let Some(rest) = clean.strip_prefix("./") {
            clean = rest;
        } else if let Some(rest) = clean.strip_prefix("../") {
            clean = rest;
        } else {
            break;
        }
    }
    let file = clean
        .strip_prefix("brand/assets/")
        .or_else(|| clean.strip_prefix("assets/"))?;
    if file.is_empty()
        || file.contains("..")
        || file.contains('/')
        || file.contains('\\')
        || file.contains('?')
        || file.contains('#')
        || file.chars().any(is_url_ignorable)
    {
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

pub(super) fn render_image(url: &str, alt: &str, ctx: &MarkdownContext<'_>) -> String {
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

pub(super) fn sanitize_raw_html(raw: &str, ctx: &MarkdownContext<'_>) -> String {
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

pub(super) fn find_tag_end(bytes: &[u8], start: usize) -> Option<usize> {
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

pub(super) fn sanitize_raw_html_line(raw: &str, ctx: &MarkdownContext<'_>) -> String {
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

pub(super) fn escape_hero_text(text: &str) -> String {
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

pub(super) fn sanitize_inline_hero_line(
    trimmed: &str,
    ctx: &MarkdownContext<'_>,
) -> Option<String> {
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

pub(super) fn extract_attr(tag: &str, attr: &str) -> Option<String> {
    let bytes = tag.as_bytes();
    if bytes.first() != Some(&b'<') {
        return None;
    }
    let mut i = 1usize;
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' && bytes[i] != b'/'
    {
        i += 1;
    }
    let mut need_ws = true;
    while i < bytes.len() {
        let mut saw_ws = !need_ws;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            saw_ws = true;
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b'>' || bytes[i] == b'/' {
            break;
        }
        if !saw_ws {
            return None;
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
        let ws_after_name = i;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            need_ws = i == ws_after_name;
            continue;
        }
        need_ws = true;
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
