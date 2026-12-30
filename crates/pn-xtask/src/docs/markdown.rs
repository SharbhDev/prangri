//! Per-document Markdown, prose, Mermaid, and link checks.

use super::*;

pub fn validate_markdown_doc(
    repo_root: &Path,
    path: &Path,
    rel: &str,
    content: &str,
    version: &str,
    errors: &mut Vec<String>,
) {
    let skip_header = rel == "README.md"
        || rel.starts_with("plan/epics/")
        || rel.starts_with("plan/tasks/")
        || rel == ".agents/README.md";
    if !skip_header {
        let head = strip_front_matter(content);
        let header_window: String = head.lines().take(24).collect::<Vec<_>>().join("\n");
        let expected_ver = format!("`{version}`");
        if !header_window.contains("Author:") {
            errors.push(format!("{rel}: missing 'Author:' header field."));
        }
        if !header_window.contains("Version:") || !header_window.contains(&expected_ver) {
            errors.push(format!(
                "{rel}: missing 'Version:' header matching {expected_ver}."
            ));
        }
        if !header_window.contains("Status:") {
            errors.push(format!("{rel}: missing 'Status:' header field."));
        }
        if !header_window.contains("ASD-STE100 Issue 9") {
            errors.push(format!(
                "{rel}: missing 'Standard: ASD-STE100 Issue 9' header field."
            ));
        }
    }

    let mut in_fence = false;
    let mut in_mermaid = false;
    for (idx, line) in content.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            if !in_fence {
                in_fence = true;
                in_mermaid = trimmed.starts_with("```mermaid");
            } else {
                in_fence = false;
                in_mermaid = false;
            }
            continue;
        }
        if in_fence {
            if in_mermaid {
                check_mermaid_line(rel, line_no, line, errors);
            }
            continue;
        }

        let prose = strip_inline_code(line);
        check_ste_prose(rel, line_no, &prose, errors);
        if rel != "design/gui.md" {
            let token_prose = prose
                .replace(" (Reviewed via EGM Stages 5–9)", "")
                .replace(" (Reviewed via EGM Stages 5-9)", "");
            check_banned_tokens(rel, line_no, &token_prose, errors);
        }
        check_bare_arxiv(rel, line_no, &prose, errors);
        check_relative_links(repo_root, path, rel, line_no, &prose, errors);
    }

    if rel.starts_with("dossiers/") && rel != "dossiers/README.md" && rel.ends_with("/README.md") {
        check_dossier_frameworks(rel, content, errors);
    }
}

pub fn check_dossier_frameworks(rel: &str, content: &str, errors: &mut Vec<String>) {
    for heading in [
        "## How Prangri Surpasses or Uses This",
        "## SWOT Analysis",
        "## STRIDE Threat Model",
        "## Competitive Positioning and TCO",
        "## Jobs-to-be-Done, Personas, and Switching Costs",
        "## Failure-Mode and Effects Analysis (FMEA)",
        "## Go-to-Market (GTM) Strategy",
    ] {
        if !content.contains(heading) {
            errors.push(format!("{rel}: missing required section '{heading}'."));
        }
    }
}

pub(super) fn strip_front_matter(content: &str) -> &str {
    if let Some(rest) = content.strip_prefix("---\n")
        && let Some(end) = rest.find("\n---\n")
    {
        return &rest[end + 5..];
    }
    content
}

pub(super) fn strip_inline_code(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
            out.push(' ');
        } else if !in_code {
            out.push(ch);
        }
    }
    out
}

pub(super) fn check_mermaid_line(rel: &str, line_no: usize, line: &str, errors: &mut Vec<String>) {
    let lower = line.to_ascii_lowercase();
    for bad_tag in [
        "<br>", "<br/>", "<br />", "<b>", "</b>", "<i>", "</i>", "<span>", "</div>",
    ] {
        if lower.contains(bad_tag) {
            errors.push(format!(
                "{rel}:{line_no}: HTML tag '{bad_tag}' is forbidden inside Mermaid diagram."
            ));
        }
    }
    for directive in ["%%{", "classdef ", "style "] {
        if lower.trim_start().starts_with(directive) {
            errors.push(format!(
                "{rel}:{line_no}: directive '{directive}' is forbidden inside Mermaid diagram."
            ));
        }
    }
}

pub(super) fn check_ste_prose(rel: &str, line_no: usize, prose: &str, errors: &mut Vec<String>) {
    let stripped = strip_link_urls(prose);
    let lower = stripped.to_ascii_lowercase();
    for word in BANNED_FILLER_VERBS {
        if contains_word(&lower, word) {
            errors.push(format!(
                "{rel}:{line_no}: banned ASD-STE100 filler verb '{word}'."
            ));
        }
    }
    let normalized = lower.replace('\u{2019}', "'");
    for contraction in BANNED_CONTRACTIONS {
        if contains_word(&normalized, contraction) {
            errors.push(format!(
                "{rel}:{line_no}: banned ASD-STE100 contraction '{contraction}'."
            ));
        }
    }
}

pub(super) fn check_banned_tokens(
    rel: &str,
    line_no: usize,
    prose: &str,
    errors: &mut Vec<String>,
) {
    let stripped = strip_link_urls(prose).to_ascii_lowercase();
    if contains_word(&stripped, "prx") {
        errors.push(format!(
            "{rel}:{line_no}: forbidden legacy prefix 'prx' detected."
        ));
    }
    for token in BANNED_WORKFLOW_TOKENS {
        if stripped.contains(token) {
            errors.push(format!(
                "{rel}:{line_no}: forbidden internal workflow token '{token}' detected."
            ));
        }
    }
}

pub(super) fn strip_link_urls(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b']' && i + 1 < bytes.len() && bytes[i + 1] == b'(' {
            out.push(']');
            i += 2;
            let mut depth = 1usize;
            while i < bytes.len() && depth > 0 {
                if bytes[i] == b'(' {
                    depth += 1;
                } else if bytes[i] == b')' {
                    depth -= 1;
                }
                i += 1;
            }
            out.push(' ');
            continue;
        }
        if let Some(ch) = s[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

pub(super) fn contains_word(haystack: &str, needle: &str) -> bool {
    let bytes = haystack.as_bytes();
    let mut start = 0usize;
    while let Some(pos) = haystack[start..].find(needle) {
        let abs = start + pos;
        let end = abs + needle.len();
        let left_ok =
            abs == 0 || (!bytes[abs - 1].is_ascii_alphanumeric() && bytes[abs - 1] != b'_');
        let right_ok =
            end >= bytes.len() || (!bytes[end].is_ascii_alphanumeric() && bytes[end] != b'_');
        if left_ok && right_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

pub(super) fn check_bare_arxiv(rel: &str, line_no: usize, prose: &str, errors: &mut Vec<String>) {
    let lower = prose.to_ascii_lowercase();
    let mut start = 0usize;
    while let Some(pos) = lower[start..].find("arxiv:") {
        let abs = start + pos;
        let after = &lower[abs + 6..];
        let digits: String = after
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        if digits.len() >= 9 && digits.contains('.') {
            let line_prefix = &prose[..abs];
            if !line_prefix.ends_with('[') && !line_prefix.contains("https://arxiv.org/abs/") {
                errors.push(format!(
                    "{rel}:{line_no}: bare 'arXiv:{digits}' must be a clickable https://arxiv.org/abs/{digits} link."
                ));
            }
        }
        start = abs + 6;
    }
}

pub(super) fn check_relative_links(
    repo_root: &Path,
    path: &Path,
    rel: &str,
    line_no: usize,
    prose: &str,
    errors: &mut Vec<String>,
) {
    let Some(parent) = path.parent() else {
        return;
    };
    let mut rest = prose;
    while let Some(open) = rest.find("](") {
        let after = &rest[open + 2..];
        let Some(close) = after.find(')') else {
            break;
        };
        let target = after[..close].trim();
        rest = &after[close + 1..];
        if target.is_empty()
            || target.starts_with('#')
            || target.starts_with("http://")
            || target.starts_with("https://")
            || target.starts_with("mailto:")
        {
            continue;
        }
        let target_no_frag = target.split('#').next().unwrap_or(target);
        if target_no_frag.is_empty() {
            continue;
        }
        let posix_target = target_no_frag.replace('\\', "/");
        let joined = if let Some(abs) = posix_target.strip_prefix('/') {
            repo_root.join(abs)
        } else {
            parent.join(&posix_target)
        };
        let normalized = normalize_path(&joined);
        if !normalized.exists() {
            errors.push(format!("{rel}:{line_no}: broken relative link '{target}'."));
        }
    }
}
