//! Terminal escape stripping and K-INV-12 secret scrubbing for `sbc-kiosk`.

use crate::{MAX_CLI_ARG_BYTES, MAX_CLI_OUTPUT_BYTES, is_unsafe_cli_char};

const REDACTED_TAG: &str = "[REDACTED:K-INV-12]";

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
    "xoxb-",
    "xoxp-",
    "xoxa-",
    "xoxs-",
    "sk_live_",
    "rk_live_",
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
    let mut cleaned = String::with_capacity(raw.len());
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
            '\u{009B}' => {
                skip_csi_sequence_inner(&mut chars, preserve_bare_tail);
            }
            '\u{009D}' => {
                skip_st_sequence(&mut chars, true);
            }
            '\u{0090}' | '\u{0098}' | '\u{009E}' | '\u{009F}' => {
                skip_st_sequence(&mut chars, false);
            }
            '\r' => {}
            _ if is_unsafe_cli_char(c) && !matches!(c, '\n' | '\t') => {}
            _ => cleaned.push(c),
        }
    }
    cleaned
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

fn redact_url_userinfo(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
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

fn redact_secrets_impl(input: &str, strip_plain: bool) -> String {
    let mut redacted = String::with_capacity(input.len());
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
            } else {
                let end_rel = after_prefix
                    .find(|c: char| {
                        c.is_whitespace()
                            || matches!(
                                c,
                                ',' | ';' | ')' | ']' | '}' | '\'' | '"' | '\n' | '\r' | '\t'
                            )
                    })
                    .unwrap_or(after_prefix.len());
                matched_len + end_rel
            };
            redacted.push_str(REDACTED_TAG);
            cursor += skip;
        } else if let Some(ch) = rest.chars().next() {
            if strip_plain {
                let mut next_secret = rest.len();
                let mut pos = ch.len_utf8();
                while pos < rest.len() {
                    if match_secret_prefix(&rest[pos..], is_word_boundary(input, cursor + pos))
                        .is_some()
                    {
                        next_secret = pos;
                        break;
                    }
                    let Some(c) = rest[pos..].chars().next() else {
                        break;
                    };
                    pos += c.len_utf8();
                }
                redacted.push_str(&strip_terminal_escapes_inner(&rest[..next_secret], false));
                cursor += next_secret;
            } else {
                redacted.push(ch);
                cursor += ch.len_utf8();
            }
        } else {
            break;
        }
    }
    redacted
}

pub(crate) fn sanitize_cli_output(raw: &str) -> String {
    let slice = truncate_utf8(raw, MAX_CLI_ARG_BYTES);
    let url_clean = redact_url_userinfo(slice);
    let std_pre = redact_secrets_impl(
        &redact_url_userinfo(&strip_terminal_escapes_inner(&url_clean, false)),
        false,
    );
    let soft_pre = redact_secrets_impl(
        &redact_url_userinfo(&strip_terminal_escapes_inner(&url_clean, true)),
        false,
    );
    let raw_pass1 = redact_secrets_impl(&url_clean, true);
    let raw_scrubbed = redact_secrets_impl(&redact_url_userinfo(&raw_pass1), false);
    let mut redacted = std_pre;
    let mut best_count = redacted.matches(REDACTED_TAG).count();
    for candidate in [soft_pre, raw_scrubbed] {
        let count = candidate.matches(REDACTED_TAG).count();
        if count > best_count {
            best_count = count;
            redacted = candidate;
        }
    }
    truncate_utf8(&redacted, MAX_CLI_OUTPUT_BYTES).to_owned()
}
