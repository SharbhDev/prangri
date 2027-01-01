//! Shared bounded `args_os`, terminal escape stripping, and K-INV-12 scrubbing helpers
//! for `pn-ffi` binary CLIs.

use std::ffi::OsString;

pub(crate) const MAX_CLI_ARG_BYTES: usize = 4_096;
const MAX_STDERR_SANITIZE_BYTES: usize = 8 * 1024;
const MAX_STDERR_SCAN_BYTES: usize = MAX_STDERR_SANITIZE_BYTES * 8;
const MAX_TOKEN_SCAN_BYTES: usize = 1_024;
const MAX_REDACT_PRESERVE_BYTES: usize = 4_096;
pub(crate) const REDACTED_TAG: &str = "[REDACTED:K-INV-12]";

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

pub(crate) fn collect_cli_args_os<I>(
    raw: I,
    max_args: usize,
    max_arg_bytes: usize,
) -> Result<Vec<String>, String>
where
    I: IntoIterator<Item = OsString>,
{
    let mut args = Vec::new();
    for item in raw {
        if args.len() >= max_args {
            return Err(format!("too many CLI arguments (max {max_args})"));
        }
        if item.len() > max_arg_bytes {
            return Err(format!("CLI argument exceeds {max_arg_bytes} byte limit"));
        }
        let s = item
            .into_string()
            .map_err(|_| "CLI arguments must be valid UTF-8".to_owned())?;
        args.push(s);
    }
    Ok(args)
}

pub(crate) fn is_unsafe_cli_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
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
    let mut cleaned = String::with_capacity(raw.len().min(MAX_STDERR_SANITIZE_BYTES));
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

fn strip_around_redacted_markers(input: &str, preserve_bare_tail: bool) -> String {
    let mut out = String::with_capacity(input.len().min(MAX_STDERR_SANITIZE_BYTES));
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

fn redact_url_userinfo(input: &str) -> String {
    let mut out = String::with_capacity(input.len().min(MAX_STDERR_SANITIZE_BYTES));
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
    let mut redacted = String::with_capacity(input.len().min(MAX_STDERR_SANITIZE_BYTES));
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

pub(crate) fn sanitize_terminal_text(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_STDERR_SCAN_BYTES);
    let mut truncated = raw.len() > bounded.len();
    let std_pre = scrub_k_inv_12_local(&strip_terminal_escapes_inner(bounded, false));
    let soft_pre = scrub_k_inv_12_local(&strip_terminal_escapes_inner(bounded, true));
    let pre = scrub_k_inv_12_local(bounded);
    let raw_std = scrub_k_inv_12_local(&strip_around_redacted_markers(&pre, false));
    let raw_soft = scrub_k_inv_12_local(&strip_around_redacted_markers(&pre, true));
    let mut redacted = std_pre;
    let mut best_count = redacted.matches(REDACTED_TAG).count();
    for candidate in [soft_pre, raw_std, raw_soft] {
        let count = candidate.matches(REDACTED_TAG).count();
        if count > best_count {
            best_count = count;
            redacted = candidate;
        }
    }
    let mut out = if redacted.len() > MAX_STDERR_SANITIZE_BYTES {
        truncated = true;
        truncate_utf8(&redacted, MAX_STDERR_SANITIZE_BYTES).to_owned()
    } else {
        redacted
    };
    if truncated {
        out.push_str(" ... [truncated]");
    }
    out
}

#[allow(dead_code)]
pub(crate) fn redact_k_inv_12_preserve_escapes(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_REDACT_PRESERVE_BYTES);
    let url_clean = redact_url_userinfo(bounded);
    redact_secrets_impl(&url_clean)
}

#[allow(dead_code)]
pub(crate) fn sanitize_cli_token(raw: &str, max_chars: usize) -> String {
    let bounded = truncate_utf8(raw, MAX_TOKEN_SCAN_BYTES);
    let cleaned = sanitize_terminal_text(bounded);
    let mut out = String::new();
    for (idx, ch) in cleaned.chars().enumerate() {
        if idx >= max_chars {
            out.push_str("...");
            break;
        }
        out.push(ch);
    }
    out
}
