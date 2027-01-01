//! Zero-dependency ANSI escape stripping and `K-INV-12` secret scrubbing for rollback errors.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

/// Maximum sanitized characters retained in `BackendConfigError`.
const MAX_ERROR_VALUE_CHARS: usize = 64;

/// Maximum raw UTF-8 bytes scanned from an untrusted backend environment value.
const MAX_RAW_ERROR_VALUE_BYTES: usize = 4_096;

/// Canonical redaction marker matching `pn_core::telemetry::scrub_k_inv_12`.
const REDACTED_TAG: &str = "[REDACTED:secret]";

const SECRET_PREFIXES: &[&str] = &[
    "SRX-PQC-SK1:",
    "SRX-PQC-",
    "SRX-SECRET:",
    "SRX-TOKEN:",
    "SRX-API-KEY:",
    "SRX-KEY:",
    "sk-ant-",
    "sk-proj-",
    "sk-live-",
    "sk-test-",
    "sk-",
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "glpat-",
    "xoxb-",
    "xoxp-",
    "xoxa-",
    "xoxr-",
    "xoxs-",
    "AKIA",
    "ASIA",
    "AIza",
    "ya29.",
    "eyJ",
    "npm_",
    "pypi-",
    "hf_",
    "Bearer ",
    "Basic ",
    "Authorization:",
    "-----BEGIN ",
];

const KV_SECRET_KEYS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "access_key",
    "private_key",
    "auth",
];

fn truncate_utf8(raw: &str, max_bytes: usize) -> &str {
    if raw.len() <= max_bytes {
        return raw;
    }
    let mut end = max_bytes;
    while !raw.is_char_boundary(end) {
        end -= 1;
    }
    &raw[..end]
}

/// Matches `pn_core::sanitize::is_unsafe_ui_char` without adding a mandatory `pn-core` dep.
const fn is_unsafe_display_char(ch: char) -> bool {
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

fn is_word_boundary(raw: &str, cursor: usize) -> bool {
    cursor == 0
        || !matches!(
            raw.as_bytes()[cursor - 1],
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_'
        )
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

fn strip_terminal_escapes_inner(
    raw: &str,
    preserve_bare_tail: bool,
    map_ws_to_space: bool,
    drop_spaces: bool,
) -> String {
    let mut cleaned = String::with_capacity(raw.len().min(MAX_RAW_ERROR_VALUE_BYTES));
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
                    if let Some(&next) = chars.peek()
                        && !is_unsafe_display_char(next)
                    {
                        let _ = chars.next();
                    }
                }
                _ => {}
            },
            '\u{009B}' => skip_csi_sequence_inner(&mut chars, preserve_bare_tail),
            '\u{009D}' => skip_st_sequence(&mut chars, true),
            '\u{0090}' | '\u{0098}' | '\u{009E}' | '\u{009F}' => {
                skip_st_sequence(&mut chars, false);
            }
            '\t' | '\r' | '\n' if map_ws_to_space => cleaned.push(' '),
            c if drop_spaces && c.is_whitespace() => {}
            c if is_unsafe_display_char(c) => {}
            c => cleaned.push(c),
        }
    }
    cleaned
}

fn strip_around_redacted_markers(
    input: &str,
    preserve_bare_tail: bool,
    map_ws_to_space: bool,
    drop_spaces: bool,
) -> String {
    let mut out = String::with_capacity(input.len().min(MAX_RAW_ERROR_VALUE_BYTES));
    let mut rest = input;
    while let Some(idx) = rest.find(REDACTED_TAG) {
        out.push_str(&strip_terminal_escapes_inner(
            &rest[..idx],
            preserve_bare_tail,
            map_ws_to_space,
            drop_spaces,
        ));
        out.push_str(REDACTED_TAG);
        rest = &rest[idx + REDACTED_TAG.len()..];
    }
    out.push_str(&strip_terminal_escapes_inner(
        rest,
        preserve_bare_tail,
        map_ws_to_space,
        drop_spaces,
    ));
    out
}

fn match_kv_secret_prefix(rest: &str) -> Option<usize> {
    for key in KV_SECRET_KEYS {
        if starts_with_ignore_ascii_case(rest, key) {
            let after = &rest[key.len()..];
            if after.starts_with('=') || after.starts_with(':') {
                let mut len = key.len() + 1;
                for b in after[1..].bytes() {
                    if b == b' ' || b == b'\t' {
                        len += 1;
                    } else {
                        break;
                    }
                }
                return Some(len);
            }
        }
    }
    None
}

fn match_ws_prefix(rest: &str, keyword: &str) -> Option<usize> {
    if !starts_with_ignore_ascii_case(rest, keyword) {
        return None;
    }
    let after = &rest[keyword.len()..];
    let ws_len = after
        .bytes()
        .take_while(|b| *b == b' ' || *b == b'\t')
        .count();
    if ws_len > 0 {
        Some(keyword.len() + ws_len)
    } else {
        None
    }
}

fn match_secret_prefix(rest: &str, allow_word_start: bool) -> Option<(&'static str, usize)> {
    if allow_word_start {
        if let Some(len) = match_ws_prefix(rest, "Bearer") {
            return Some(("Bearer ", len));
        }
        if let Some(len) = match_ws_prefix(rest, "Basic") {
            return Some(("Basic ", len));
        }
        if starts_with_ignore_ascii_case(rest, "Authorization:") {
            let after = &rest["Authorization:".len()..];
            let ws_len = after
                .bytes()
                .take_while(|b| *b == b' ' || *b == b'\t')
                .count();
            return Some(("Authorization:", "Authorization:".len() + ws_len));
        }
        if let Some(len) = match_kv_secret_prefix(rest) {
            return Some(("kv=", len));
        }
    }
    SECRET_PREFIXES
        .iter()
        .copied()
        .filter(|prefix| !matches!(*prefix, "Bearer " | "Basic " | "Authorization:"))
        .find(|prefix| starts_with_ignore_ascii_case(rest, prefix))
        .map(|prefix| (prefix, prefix.len()))
}

fn redact_url_userinfo(input: &str) -> String {
    let mut out = String::with_capacity(input.len().min(MAX_RAW_ERROR_VALUE_BYTES));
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

fn is_token_delimiter(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            ',' | ';' | ')' | ']' | '}' | '\'' | '"' | '\n' | '\r' | '\t'
        )
}

fn find_delim_end_csi_aware(after: &str, is_delim: impl Fn(char) -> bool) -> usize {
    let mut in_csi = false;
    let mut chars = after.char_indices().peekable();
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
        if is_delim(c) {
            return idx;
        }
    }
    after.len()
}

fn redact_secrets_impl(input: &str) -> String {
    let mut out = String::with_capacity(input.len().min(MAX_RAW_ERROR_VALUE_BYTES));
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
            } else if matches!(prefix, "Bearer " | "Basic " | "Authorization:" | "kv=")
                && matches!(
                    match_secret_prefix(after_prefix, true),
                    Some(("Bearer " | "Basic " | "-----BEGIN ", _))
                )
            {
                matched_len
            } else if prefix == "Authorization:" {
                let end_rel = find_delim_end_csi_aware(after_prefix, |c| {
                    matches!(c, '\n' | '\r' | ',' | ';' | ')' | ']' | '}')
                });
                matched_len + end_rel
            } else {
                let end_rel = find_delim_end_csi_aware(after_prefix, is_token_delimiter);
                matched_len + end_rel
            };
            out.push_str(REDACTED_TAG);
            cursor += skip;
        } else if let Some(ch) = rest.chars().next() {
            out.push(ch);
            cursor += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn scrub_k_inv_12_local(input: &str) -> String {
    let url_clean = redact_url_userinfo(input);
    redact_secrets_impl(&url_clean)
}

fn sanitize_best_candidate(bounded: &str, map_ws_to_space: bool, drop_spaces: bool) -> String {
    let std_pre = scrub_k_inv_12_local(&strip_terminal_escapes_inner(
        bounded,
        false,
        map_ws_to_space,
        drop_spaces,
    ));
    let soft_pre = scrub_k_inv_12_local(&strip_terminal_escapes_inner(
        bounded,
        true,
        map_ws_to_space,
        drop_spaces,
    ));
    let pre = scrub_k_inv_12_local(bounded);
    let raw_std = scrub_k_inv_12_local(&strip_around_redacted_markers(
        &pre,
        false,
        map_ws_to_space,
        drop_spaces,
    ));
    let raw_soft = scrub_k_inv_12_local(&strip_around_redacted_markers(
        &pre,
        true,
        map_ws_to_space,
        drop_spaces,
    ));
    let mut best = std_pre;
    let mut best_count = best.matches(REDACTED_TAG).count();
    for candidate in [soft_pre, raw_std, raw_soft] {
        let count = candidate.matches(REDACTED_TAG).count();
        if count > best_count {
            best_count = count;
            best = candidate;
        }
    }
    best
}

/// Strips unsafe display chars and ANSI escapes, redacts `K-INV-12` secrets, and caps output bytes.
pub(crate) fn sanitize_bounded_bytes(
    raw: &str,
    max_raw_bytes: usize,
    max_out_bytes: usize,
    map_ws_to_space: bool,
    drop_spaces: bool,
) -> String {
    if max_out_bytes == 0 {
        return String::new();
    }
    let bounded = truncate_utf8(raw, max_raw_bytes);
    let best = sanitize_best_candidate(bounded, map_ws_to_space, drop_spaces);
    let mut out = String::with_capacity(best.len().min(max_out_bytes));
    for ch in best.chars() {
        let mapped = match ch {
            '\t' | '\r' | '\n' if map_ws_to_space => ' ',
            c if drop_spaces && c.is_whitespace() => continue,
            c if is_unsafe_display_char(c) => continue,
            c => c,
        };
        if out.len().saturating_add(mapped.len_utf8()) > max_out_bytes {
            break;
        }
        out.push(mapped);
    }
    out
}

/// Strips unsafe display chars and ANSI escapes and redacts `K-INV-12` secrets.
pub(crate) fn sanitize_backend_value(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_RAW_ERROR_VALUE_BYTES);
    let best = sanitize_best_candidate(bounded, false, false);
    let mut out = String::new();
    let mut count = 0usize;
    for ch in best.chars() {
        if is_unsafe_display_char(ch) {
            continue;
        }
        if count >= MAX_ERROR_VALUE_CHARS {
            out.push_str("...");
            break;
        }
        out.push(ch);
        count += 1;
    }
    out
}
