//! Page content, plan DAG, and document header checks.

use super::*;

pub(super) const PRE_GA_BLOCKED_ORIGINS: &[&str] = &["https://app.", "https://sharbh.shop"];

pub(super) const ZONE1_BANNED_TERMS: &[&str] = &[
    "sharabheshwara",
    "mundamala",
    "shulini",
    "pratyangira",
    "ugra-shulini",
    "dakshinacara",
    "maha-pratyangira",
    "vamacara",
    "aghora",
];

pub(super) fn check_pre_ga_html_links(rel_out: &str, html: &str) -> Result<(), SiteError> {
    let mut rest = html;
    while let Some(pos) = rest.find("href=\"") {
        let after = &rest[pos + 6..];
        let Some(end) = after.find('"') else { break };
        let val = after[..end].to_ascii_lowercase();
        for prefix in PRE_GA_BLOCKED_ORIGINS {
            if val.starts_with(prefix) {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: clickable pre-GA staged link '{val}' is forbidden at 0.0.1."
                )));
            }
        }
        rest = &after[end + 1..];
    }
    Ok(())
}

pub(super) fn check_pre_ga_markdown_links(rel_out: &str, md: &str) -> Result<(), SiteError> {
    let mut rest = md;
    while let Some(pos) = rest.find("](") {
        let after = &rest[pos + 2..];
        let Some(end) = after.find(')') else { break };
        let val = after[..end].trim().to_ascii_lowercase();
        for prefix in PRE_GA_BLOCKED_ORIGINS {
            if val.starts_with(prefix) {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: clickable pre-GA staged link '{val}' is forbidden at 0.0.1."
                )));
            }
        }
        rest = &after[end + 1..];
    }
    Ok(())
}

pub(super) fn check_zone1_terms(rel_out: &str, lower_visible: &str) -> Result<(), SiteError> {
    for term in ZONE1_BANNED_TERMS {
        if contains_word_token(lower_visible, term) {
            return Err(SiteError::SecurityViolation(format!(
                "{rel_out}: forbidden Zone-1 term '{term}' detected on front door."
            )));
        }
    }
    Ok(())
}

pub(super) fn check_img_dimensions(
    rel_out: &str,
    out_dir: &Path,
    html: &str,
    base_path: &str,
) -> Result<(), SiteError> {
    let bp = base_path.trim_end_matches('/');
    let mut rest = html;
    while let Some(pos) = rest.find("<img ") {
        let after = &rest[pos + 5..];
        let Some(gt) = find_html_tag_end(after) else {
            break;
        };
        let attrs = &after[..gt];
        let tag = &rest[pos..pos + 5 + gt + 1];
        let Some(w) = parse_integer_attr(tag, "width") else {
            return Err(SiteError::InvalidInput(format!(
                "{rel_out}: <img> missing integer width: <img {attrs}>"
            )));
        };
        let Some(h) = parse_integer_attr(tag, "height") else {
            return Err(SiteError::InvalidInput(format!(
                "{rel_out}: <img> missing integer height: <img {attrs}>"
            )));
        };
        if let Some(src) = extract_tag_attr(tag, "src") {
            let path_part = src.split(['#', '?']).next().unwrap_or(src.as_str());
            let stripped = if !bp.is_empty() {
                path_part.strip_prefix(bp).unwrap_or(path_part)
            } else {
                path_part
            };
            if let Some(target) =
                resolve_contained_real_file(out_dir, stripped.trim_start_matches('/'))
                && let Some((iw, ih)) = probe_image_dimensions(&target)
            {
                let expected_ratio = iw as f64 / ih as f64;
                let actual_ratio = w as f64 / h as f64;
                if (expected_ratio - actual_ratio).abs() > 0.05 {
                    return Err(SiteError::InvalidInput(format!(
                        "{rel_out}: <img> '{src}' ratio {w}x{h} mismatches intrinsic {iw}x{ih}."
                    )));
                }
            }
        }
        rest = &after[gt + 1..];
    }
    Ok(())
}

pub(super) fn check_internal_links(
    out_dir: &Path,
    rel_out: &str,
    html: &str,
    base_path: &str,
    broken: &mut usize,
) -> Result<(), SiteError> {
    let bp = base_path.trim_end_matches('/');
    let mut checked: BTreeSet<String> = BTreeSet::new();
    for attr in ["href=\"", "src=\""] {
        let mut rest = html;
        while let Some(pos) = rest.find(attr) {
            let after = &rest[pos + attr.len()..];
            let Some(end) = after.find('"') else { break };
            let raw = &after[..end];
            rest = &after[end + 1..];
            if raw.is_empty()
                || raw.starts_with('#')
                || raw.starts_with("http://")
                || raw.starts_with("https://")
                || raw.starts_with("mailto:")
            {
                continue;
            }
            let path_part = raw.split(['#', '?']).next().unwrap_or(raw);
            if !checked.insert(path_part.to_owned()) {
                continue;
            }
            if path_part.starts_with("//") || path_part.contains('\\') || path_part.contains("..") {
                eprintln!("BROKEN LINK in {rel_out}: '{raw}'");
                *broken += 1;
                continue;
            }
            let stripped = if !bp.is_empty() {
                path_part.strip_prefix(bp).unwrap_or(path_part)
            } else {
                path_part
            };
            let rel = stripped.trim_start_matches('/');
            let exists = if rel.is_empty() {
                is_real_file(&out_dir.join("index.html"))
            } else if rel == "build-manifest.json" {
                // Emitted immediately after verify_site completes.
                true
            } else if rel.ends_with('/') {
                resolve_contained_real_file(out_dir, &format!("{rel}index.html")).is_some()
            } else {
                resolve_contained_real_file(out_dir, rel).is_some()
                    || resolve_contained_real_file(out_dir, &format!("{rel}/index.html")).is_some()
            };
            if !exists {
                eprintln!("BROKEN LINK in {rel_out}: '{raw}'");
                *broken += 1;
            }
        }
    }
    Ok(())
}

pub(super) fn check_m4_selectors_and_hero(rel_out: &str, html: &str) -> Result<(), SiteError> {
    for legacy in [
        "class=\"ade-stage",
        "class=\"ade-topbar",
        "class=\"ade-tab",
        "class=\"ade-pane",
        "class=\"stage-frame",
        "btn--primary",
        "cli-strip-lbl",
        "cli-label",
        "id=\"main\"",
        "href=\"#main\"",
    ] {
        if html.contains(legacy) {
            return Err(SiteError::InvalidInput(format!(
                "{rel_out}: dangling legacy selector token '{legacy}' detected."
            )));
        }
    }
    let is_dense = [
        "docs/",
        "tools/",
        "crates/",
        "waves/",
        "gates/",
        "reference/",
        "matrix/",
    ]
    .iter()
    .any(|p| rel_out.starts_with(p));
    if is_dense && html.contains("class=\"page-backdrop\"") {
        return Err(SiteError::InvalidInput(format!(
            "{rel_out}: dense subpage must omit .page-backdrop."
        )));
    }
    if rel_out == "index.html" {
        for req in [
            "class=\"stage-shell\"",
            "class=\"stage-topbar\"",
            "class=\"stage-tabs\"",
            "class=\"stage-panes\"",
            "class=\"hero-lanes\"",
            "id=\"appearance-popover\"",
            "popovertarget=\"appearance-popover\"",
            "This page only.",
        ] {
            if !html.contains(req) {
                return Err(SiteError::InvalidInput(format!(
                    "index.html: missing required M4 token '{req}'."
                )));
            }
        }
        if let Some(hero_start) = html.find("<div class=\"apple-hero\">") {
            let hero_tail = &html[hero_start..];
            if let Some(btn_start) = hero_tail.find("<div class=\"btn-row\">")
                && let Some(btn_end) = hero_tail[btn_start..].find("</div>")
            {
                let btn_slice = &hero_tail[btn_start..btn_start + btn_end];
                let cta_count = btn_slice.matches("<a ").count();
                if cta_count > 2 {
                    return Err(SiteError::InvalidInput(format!(
                        "index.html: hero .btn-row has {cta_count} CTAs (max 2)."
                    )));
                }
                let primary_label = btn_slice
                    .find("btn-primary")
                    .and_then(|i| btn_slice[i..].find('>').map(|j| &btn_slice[i + j + 1..]))
                    .and_then(|s| s.find("</a>").map(|e| strip_tags(&s[..e])))
                    .map(|s| s.trim().to_owned())
                    .unwrap_or_default();
                let first_tab_label = hero_tail
                    .find("class=\"stage-tab\"")
                    .and_then(|i| hero_tail[i..].find('>').map(|j| &hero_tail[i + j + 1..]))
                    .and_then(|s| s.find("</label>").map(|e| strip_tags(&s[..e])))
                    .map(|s| s.trim().to_owned())
                    .unwrap_or_default();
                if !primary_label.is_empty() && primary_label == first_tab_label {
                    return Err(SiteError::InvalidInput(format!(
                        "index.html: primary CTA '{primary_label}' must differ from first .stage-tab."
                    )));
                }
            }
            if let Some(lead_start) = hero_tail.find("<p class=\"lead\">")
                && let Some(lead_end) = hero_tail[lead_start..].find("</p>")
            {
                let lead_text = strip_tags(&hero_tail[lead_start..lead_start + lead_end]);
                let words = lead_text.split_whitespace().count();
                if words > 22 {
                    return Err(SiteError::InvalidInput(format!(
                        "index.html: hero lead has {words} words (max 22)."
                    )));
                }
            }
            if let Some(lanes_pos) = html.find("class=\"hero-lanes\"")
                && let Some(stage_pos) = html.find("class=\"stage-shell\"")
                && lanes_pos < stage_pos
            {
                return Err(SiteError::InvalidInput(
                    "index.html: .hero-lanes must appear after .stage-shell.".to_owned(),
                ));
            }
        }
        if let Some(pop_start) = html.find("id=\"appearance-popover\"")
            && let Some(pop_end) = html[pop_start..].find("<main ")
        {
            let pop_slice = &html[pop_start..pop_start + pop_end];
            for banned_id in ["SEAM-04", ">F0<", ">F1<", ">F2<", ">F3<", ">F4<", ">F5<"] {
                if pop_slice.contains(banned_id) {
                    return Err(SiteError::InvalidInput(format!(
                        "index.html: #appearance-popover contains internal ID '{banned_id}'."
                    )));
                }
            }
        }
    }
    Ok(())
}

pub(super) fn check_unguarded_emails(rel_out: &str, html: &str) -> Result<(), SiteError> {
    let Some(body_idx) = html.find("<body") else {
        return Ok(());
    };
    let mut rest = &html[body_idx..];
    while !rest.is_empty() {
        if let Some(off_start) = rest.find("<!--email_off-->") {
            let before = strip_tags(&rest[..off_start]);
            if before.contains('@') || before.to_ascii_lowercase().contains("&#64;") {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: unguarded '@' or '&#64;' found outside <!--email_off-->."
                )));
            }
            let after_start = &rest[off_start + 16..];
            if let Some(off_end) = after_start.find("<!--/email_off-->") {
                rest = &after_start[off_end + 17..];
            } else {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: unclosed <!--email_off--> marker."
                )));
            }
        } else {
            let tail = strip_tags(rest);
            if tail.contains('@') || tail.to_ascii_lowercase().contains("&#64;") {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: unguarded '@' or '&#64;' found outside <!--email_off-->."
                )));
            }
            break;
        }
    }
    Ok(())
}

pub(super) fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        if ch == '<' {
            in_tag = true;
        } else if ch == '>' {
            in_tag = false;
        } else if !in_tag {
            out.push(ch);
        }
    }
    out
}

pub(super) fn strip_style_and_svg(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while !rest.is_empty() {
        let next_style = rest.find("<style");
        let next_svg = rest.find("<svg");
        let cut = match (next_style, next_svg) {
            (Some(a), Some(b)) => Some((a.min(b), if a <= b { "</style>" } else { "</svg>" })),
            (Some(a), None) => Some((a, "</style>")),
            (None, Some(b)) => Some((b, "</svg>")),
            (None, None) => None,
        };
        if let Some((start, end_tag)) = cut {
            out.push_str(&rest[..start]);
            if let Some(end_pos) = rest[start..].find(end_tag) {
                rest = &rest[start + end_pos + end_tag.len()..];
            } else {
                break;
            }
        } else {
            out.push_str(rest);
            break;
        }
    }
    out
}

pub(super) fn check_duplicate_keyframes_into(
    path: &Path,
    css: &str,
    seen: &mut BTreeSet<String>,
) -> Result<(), SiteError> {
    let mut rest = css;
    while let Some(pos) = rest.find("@keyframes ") {
        let after = &rest[pos + 11..];
        let name: String = after
            .trim_start()
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if !name.is_empty() && !seen.insert(name.clone()) {
            return Err(SiteError::InvalidInput(format!(
                "{}: duplicate @keyframes '{name}'.",
                path.display()
            )));
        }
        rest = after;
    }
    Ok(())
}

pub(super) fn parse_integer_attr(tag: &str, attr: &str) -> Option<u32> {
    let val = extract_tag_attr(tag, attr)?;
    if !val.is_empty() && val.bytes().all(|b| b.is_ascii_digit()) {
        val.parse::<u32>().ok().filter(|&n| n > 0)
    } else {
        None
    }
}

pub(super) fn extract_title(html: &str) -> Option<String> {
    let start = html.find("<title>")? + 7;
    let end = html[start..].find("</title>")?;
    Some(html[start..start + end].trim().to_owned())
}

pub(super) fn contains_word_token(haystack: &str, token: &str) -> bool {
    let bytes = haystack.as_bytes();
    let mut i = 0usize;
    while let Some(pos) = haystack[i..].find(token) {
        let abs = i + pos;
        let prev_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric();
        let next = abs + token.len();
        let next_ok = next >= bytes.len() || !bytes[next].is_ascii_alphanumeric();
        if prev_ok && next_ok {
            return true;
        }
        i = abs + token.len();
    }
    false
}

pub fn verify_plan_dag(nodes: &[crate::prangri::ingest::PlanMeta]) -> Result<(), SiteError> {
    use std::collections::{BTreeMap, VecDeque};

    let mut epics = BTreeSet::new();
    let mut keys = BTreeSet::new();
    for node in nodes {
        if !keys.insert(node.key.as_str()) {
            return Err(SiteError::InvalidInput(format!(
                "Duplicate plan key '{}' in {}.",
                node.key, node.rel_path
            )));
        }
        if node.kind == "epic" {
            epics.insert(node.key.as_str());
        }
    }

    let mut indegree: BTreeMap<&str, usize> = BTreeMap::new();
    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for node in nodes {
        indegree.entry(node.key.as_str()).or_insert(0);
        if node.kind == "task"
            && let Some(epic) = node.epic.as_deref()
            && !epics.contains(epic)
        {
            return Err(SiteError::InvalidInput(format!(
                "Plan task '{}' references unknown epic '{epic}'.",
                node.key
            )));
        }
        for dep in &node.depends_on {
            if !keys.contains(dep.as_str()) {
                return Err(SiteError::InvalidInput(format!(
                    "Plan node '{}' depends on unknown key '{dep}'.",
                    node.key
                )));
            }
            adj.entry(dep.as_str()).or_default().push(node.key.as_str());
            *indegree.entry(node.key.as_str()).or_insert(0) += 1;
        }
    }

    let mut queue: VecDeque<&str> = indegree
        .iter()
        .filter_map(|(&k, &deg)| if deg == 0 { Some(k) } else { None })
        .collect();
    let mut visited = 0usize;
    while let Some(cur) = queue.pop_front() {
        visited += 1;
        if let Some(nexts) = adj.get(cur) {
            for &nxt in nexts {
                if let Some(deg) = indegree.get_mut(nxt) {
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push_back(nxt);
                    }
                }
            }
        }
    }

    if visited != indegree.len() {
        return Err(SiteError::InvalidInput(
            "Cycle detected in plan/ dependency DAG.".to_owned(),
        ));
    }
    Ok(())
}

pub fn verify_doc_headers(docs: &[crate::prangri::ingest::DocPage]) -> Result<(), SiteError> {
    for doc in docs {
        let stripped = crate::core::markdown::strip_leading_metadata(&doc.body_md);
        let head: String = stripped.lines().take(28).collect::<Vec<_>>().join("\n");
        for required in [
            "* **Author:**",
            "* **Version:**",
            "* **Status:**",
            "* **Standard:** ASD-STE100",
        ] {
            if !head.contains(required) {
                return Err(SiteError::InvalidInput(format!(
                    "{}: missing required ASD-STE100 header '{required}'.",
                    doc.rel_path
                )));
            }
        }
    }
    Ok(())
}
