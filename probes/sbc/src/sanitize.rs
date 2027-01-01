//! Zero-dependency `PN-ASSURE-03` escape stripping and 4-candidate `K-INV-12` CLI scrubber.

#![forbid(unsafe_code)]

use crate::MAX_CLI_ARG_BYTES;

pub(crate) const REDACTED_TAG: &str = "[REDACTED]";

const SECRET_PREFIXES: &[&str] = &[
    "SRX-PQC-SK1:",
    "SRX-PQC-WRAP1:",
    "SRX-SECRET:",
    "AKIA",
    "ASIA",
    "ghp_",
    "gho_",
    "ghs_",
    "ghu_",
    "ghr_",
    "github_pat_",
    "sk-ant-",
    "sk-proj-",
    "sk-",
    "sk_live_",
    "rk_live_",
    "xoxb-",
    "xoxp-",
    "xoxa-",
    "xoxs-",
    "Bearer ",
    "-----BEGIN ",
];

const KV_SECRET_KEYS: &[&str] = &[
    "authorization",
    "password",
    "api_key",
    "apikey",
    "passwd",
    "secret",
    "token",
];

fn truncate_utf8(raw: &str, max_bytes: usize) -> &str {
    if raw.len() <= max_bytes {
        return raw;
    }
    let mut end = max_bytes;
    while end > 0 && !raw.is_char_boundary(end) {
        end -= 1;
    }
    &raw[..end]
}

/// Full `PN-ASSURE-03` unsafe character set matching `pn_core::is_unsafe_ui_char`.
pub(crate) const fn is_unsafe_cli_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{0000}'..='\u{001F}'
            | '\u{007F}'..='\u{009F}'
            | '\u{00AD}'
            | '\u{034F}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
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

fn starts_with_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
    haystack
        .get(..needle.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(needle))
}

fn find_ignore_ascii_case(haystack: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return None;
    }
    for (idx, _) in haystack.char_indices() {
        if starts_with_ignore_ascii_case(&haystack[idx..], needle) {
            return Some(idx);
        }
    }
    None
}

fn skip_csi_sequence_inner(
    chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    preserve_bare_tail: bool,
) {
    let mut saw_param_or_inter = false;
    while let Some(&c) = chars.peek() {
        let is_param = if preserve_bare_tail {
            matches!(c, '0'..='9' | ';' | '?')
        } else {
            ('0'..='?').contains(&c)
        };
        if is_param {
            saw_param_or_inter = true;
            let _ = chars.next();
        } else {
            break;
        }
    }
    if !preserve_bare_tail {
        while let Some(&c) = chars.peek() {
            if ('!'..='/').contains(&c) {
                saw_param_or_inter = true;
                let _ = chars.next();
            } else {
                break;
            }
        }
    }
    if (!preserve_bare_tail || saw_param_or_inter)
        && let Some(&c) = chars.peek()
        && ('@'..='~').contains(&c)
    {
        let _ = chars.next();
    }
}

fn skip_st_sequence(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, allow_bel: bool) {
    while let Some(next) = chars.next() {
        if (allow_bel && next == '\x07') || next == '\u{009C}' {
            break;
        }
        if next == '\x1b' && chars.peek().copied() == Some('\\') {
            let _ = chars.next();
            break;
        }
    }
}

fn strip_terminal_escapes_inner(raw: &str, preserve_bare_tail: bool) -> String {
    let mut cleaned = String::with_capacity(raw.len().min(MAX_CLI_ARG_BYTES));
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    skip_csi_sequence_inner(&mut chars, preserve_bare_tail);
                }
                Some(']') => {
                    let _ = chars.next();
                    skip_st_sequence(&mut chars, true);
                }
                Some('P' | 'X' | '^' | '_') => {
                    let _ = chars.next();
                    skip_st_sequence(&mut chars, false);
                }
                Some('(' | ')' | '*' | '+' | '#' | '%') => {
                    while let Some(&next) = chars.peek() {
                        if ('!'..='/').contains(&next) {
                            let _ = chars.next();
                        } else {
                            break;
                        }
                    }
                    if let Some(&next) = chars.peek()
                        && ('0'..='~').contains(&next)
                    {
                        let _ = chars.next();
                    }
                }
                Some('0'..='~') if !preserve_bare_tail => {
                    let _ = chars.next();
                }
                _ => {}
            },
            '\u{009B}' => skip_csi_sequence_inner(&mut chars, preserve_bare_tail),
            '\u{009D}' => skip_st_sequence(&mut chars, true),
            '\u{0090}' | '\u{0098}' | '\u{009E}' | '\u{009F}' => {
                skip_st_sequence(&mut chars, false);
            }
            c if is_unsafe_cli_char(c) => {}
            c => cleaned.push(c),
        }
    }
    cleaned
}

fn strip_around_redacted_markers(input: &str, preserve_bare_tail: bool) -> String {
    let mut out = String::with_capacity(input.len().min(MAX_CLI_ARG_BYTES));
    let mut rest = input;
    while let Some(idx) = rest.find(REDACTED_TAG) {
        out.push_str(&strip_terminal_escapes_inner(
            &rest[..idx],
            preserve_bare_tail,
        ));
        out.push_str(REDACTED_TAG);
        rest = &rest[idx + REDACTED_TAG.len()..];
    }
    out.push_str(&strip_terminal_escapes_inner(rest, preserve_bare_tail));
    out
}

fn is_word_boundary(raw: &str, cursor: usize) -> bool {
    cursor == 0
        || !matches!(
            raw.as_bytes()[cursor - 1],
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_'
        )
}

fn match_kv_secret_prefix(rest: &str) -> Option<usize> {
    for key in KV_SECRET_KEYS {
        if starts_with_ignore_ascii_case(rest, key) {
            let after = &rest[key.len()..];
            let mut offset = 0usize;
            while offset < after.len() && matches!(after.as_bytes()[offset], b' ' | b'\t') {
                offset += 1;
            }
            if offset < after.len() && matches!(after.as_bytes()[offset], b'=' | b':') {
                offset += 1;
                while offset < after.len() && matches!(after.as_bytes()[offset], b' ' | b'\t') {
                    offset += 1;
                }
                if offset < after.len() {
                    return Some(key.len() + offset);
                }
            }
        }
    }
    None
}

fn match_secret_prefix(rest: &str, allow_word_start: bool) -> Option<(&'static str, usize)> {
    if allow_word_start && starts_with_ignore_ascii_case(rest, "Bearer") {
        let after = &rest["Bearer".len()..];
        let ws_len = after
            .bytes()
            .take_while(|b| matches!(*b, b' ' | b'\t'))
            .count();
        if ws_len > 0 {
            return Some(("Bearer ", "Bearer".len() + ws_len));
        }
    }
    if allow_word_start && let Some(len) = match_kv_secret_prefix(rest) {
        return Some(("kv=", len));
    }
    SECRET_PREFIXES
        .iter()
        .copied()
        .filter(|prefix| *prefix != "Bearer ")
        .find(|prefix| starts_with_ignore_ascii_case(rest, prefix))
        .map(|prefix| (prefix, prefix.len()))
}

fn find_token_end(after_prefix: &str) -> usize {
    let mut in_csi = false;
    let mut chars = after_prefix.char_indices().peekable();
    while let Some((idx, c)) = chars.next() {
        if c == '\x1b' && chars.peek().is_some_and(|&(_, next)| next == '[') {
            let _ = chars.next();
            in_csi = true;
            continue;
        }
        if c == '\u{009B}' {
            in_csi = true;
            continue;
        }
        if in_csi {
            if ('@'..='~').contains(&c) {
                in_csi = false;
            } else if c.is_whitespace() {
                return idx;
            }
            continue;
        }
        if c.is_whitespace()
            || matches!(
                c,
                ',' | ';' | ')' | ']' | '}' | '\'' | '"' | '\n' | '\r' | '\t'
            )
        {
            return idx;
        }
    }
    after_prefix.len()
}

fn find_quoted_end(after_quote: &str, quote: char) -> usize {
    let mut escaped = false;
    for (idx, c) in after_quote.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if c == '\\' {
            escaped = true;
            continue;
        }
        if c == quote {
            return idx + c.len_utf8();
        }
    }
    after_quote.len()
}

fn redact_url_userinfo(input: &str) -> String {
    let mut out = String::with_capacity(input.len().min(MAX_CLI_ARG_BYTES));
    let mut rest = input;
    while let Some(scheme_end) = rest.find("://") {
        let after_scheme = scheme_end + 3;
        out.push_str(&rest[..after_scheme]);
        let tail = &rest[after_scheme..];
        let authority_end = tail
            .find(|c: char| matches!(c, '/' | '?' | '#') || c.is_whitespace())
            .unwrap_or(tail.len());
        let authority = &tail[..authority_end];
        if let Some(at_pos) = authority.rfind('@') {
            out.push_str(REDACTED_TAG);
            out.push_str(&authority[at_pos..]);
        } else {
            out.push_str(authority);
        }
        rest = &tail[authority_end..];
    }
    out.push_str(rest);
    out
}

fn redact_secrets_impl(input: &str) -> String {
    let mut redacted = String::with_capacity(input.len().min(MAX_CLI_ARG_BYTES));
    let mut cursor = 0usize;
    while cursor < input.len() {
        let rest = &input[cursor..];
        if let Some((prefix, matched_len)) =
            match_secret_prefix(rest, is_word_boundary(input, cursor))
        {
            let after_prefix = &rest[matched_len..];
            let skip = if prefix == "-----BEGIN " {
                if let Some(end_idx) = find_ignore_ascii_case(after_prefix, "-----END ") {
                    let tail = &after_prefix[end_idx + "-----END ".len()..];
                    if let Some(close_dashes) = tail.find("-----") {
                        matched_len + end_idx + "-----END ".len() + close_dashes + 5
                    } else {
                        rest.len()
                    }
                } else {
                    rest.len()
                }
            } else if matches!(prefix, "Bearer " | "kv=")
                && matches!(
                    match_secret_prefix(after_prefix, true),
                    Some(("Bearer " | "-----BEGIN ", _))
                )
            {
                matched_len
            } else if prefix == "kv="
                && let Some(quote @ ('"' | '\'')) = after_prefix.chars().next()
            {
                matched_len + 1 + find_quoted_end(&after_prefix[1..], quote)
            } else {
                matched_len + find_token_end(after_prefix)
            };
            redacted.push_str(REDACTED_TAG);
            cursor += skip;
        } else if let Some(ch) = rest.chars().next() {
            redacted.push(ch);
            cursor += ch.len_utf8();
        } else {
            break;
        }
    }
    redacted
}

fn scrub_k_inv_12_local(input: &str) -> String {
    let url_clean = redact_url_userinfo(input);
    redact_secrets_impl(&url_clean)
}

/// Bounds scan, runs 4-candidate CSI/`K-INV-12` scrubbing, strips unsafe chars, and caps bytes.
pub(crate) fn sanitize_cli_bounded(raw: &str, max_out_bytes: usize) -> String {
    let bounded = truncate_utf8(raw, MAX_CLI_ARG_BYTES);
    let std_pre = scrub_k_inv_12_local(&strip_terminal_escapes_inner(bounded, false));
    let soft_pre = scrub_k_inv_12_local(&strip_terminal_escapes_inner(bounded, true));
    let pre = scrub_k_inv_12_local(bounded);
    let raw_std = scrub_k_inv_12_local(&strip_around_redacted_markers(&pre, false));
    let raw_soft = scrub_k_inv_12_local(&strip_around_redacted_markers(&pre, true));
    let mut best = std_pre;
    let mut best_count = best.matches(REDACTED_TAG).count();
    for candidate in [soft_pre, raw_std, raw_soft] {
        let count = candidate.matches(REDACTED_TAG).count();
        if count > best_count {
            best_count = count;
            best = candidate;
        }
    }
    let mut out = String::with_capacity(best.len().min(max_out_bytes));
    for ch in best.chars() {
        if is_unsafe_cli_char(ch) {
            continue;
        }
        if out.len().saturating_add(ch.len_utf8()) > max_out_bytes {
            break;
        }
        out.push(ch);
    }
    out
}
