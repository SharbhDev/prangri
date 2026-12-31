//! Bounded, sanitized schema error messages.

use super::ReplayError;

const MAX_ERR_TOKEN_RAW_BYTES: usize = 4_096;
const MAX_ERR_TOKEN_CHARS: usize = 64;
const REDACTED_MARKER: &str = "[REDACTED:secret]";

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

fn skip_csi_sequence_inner(
    chars: &mut core::iter::Peekable<core::str::Chars<'_>>,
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

fn skip_st_sequence_if_terminated(
    chars: &mut core::iter::Peekable<core::str::Chars<'_>>,
    allow_bel: bool,
) {
    let mut probe = chars.clone();
    let mut steps = 0usize;
    let mut terminated = false;
    while let Some(next) = probe.next() {
        steps += 1;
        if (allow_bel && next == '\x07') || next == '\u{009C}' {
            terminated = true;
            break;
        }
        if next == '\x1b' && probe.peek().copied() == Some('\\') {
            steps += 1;
            terminated = true;
            break;
        }
    }
    if terminated {
        for _ in 0..steps {
            let _ = chars.next();
        }
    }
}

fn strip_terminal_escapes_inner(raw: &str, preserve_bare_tail: bool) -> String {
    let mut out = String::with_capacity(raw.len().min(MAX_ERR_TOKEN_RAW_BYTES));
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\x1b' => match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    skip_csi_sequence_inner(&mut chars, preserve_bare_tail);
                }
                Some(']') => {
                    let _ = chars.next();
                    skip_st_sequence_if_terminated(&mut chars, true);
                }
                Some('P' | 'X' | '^' | '_') => {
                    let _ = chars.next();
                    skip_st_sequence_if_terminated(&mut chars, false);
                }
                Some('(' | ')' | '*' | '+' | '#' | '%') => {
                    while let Some(&c) = chars.peek() {
                        if ('!'..='/').contains(&c) {
                            let _ = chars.next();
                        } else {
                            break;
                        }
                    }
                    if let Some(&c) = chars.peek()
                        && ('0'..='~').contains(&c)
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
            '\u{009D}' => skip_st_sequence_if_terminated(&mut chars, true),
            '\u{0090}' | '\u{0098}' | '\u{009E}' | '\u{009F}' => {
                skip_st_sequence_if_terminated(&mut chars, false);
            }
            _ if ch.is_control() || pn_core::is_unsafe_ui_char(ch) => {}
            _ => out.push(ch),
        }
    }
    out
}

fn strip_around_redacted_markers(input: &str, preserve_bare_tail: bool) -> String {
    let mut out = String::with_capacity(input.len().min(MAX_ERR_TOKEN_RAW_BYTES));
    let mut rest = input;
    while let Some(idx) = rest.find(REDACTED_MARKER) {
        out.push_str(&strip_terminal_escapes_inner(
            &rest[..idx],
            preserve_bare_tail,
        ));
        out.push_str(REDACTED_MARKER);
        rest = &rest[idx + REDACTED_MARKER.len()..];
    }
    out.push_str(&strip_terminal_escapes_inner(rest, preserve_bare_tail));
    out
}

pub(super) fn sanitize_err_token(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_ERR_TOKEN_RAW_BYTES);
    let redacted = if !bounded.contains('\x1b') && !bounded.contains('\u{009B}') {
        let direct = pn_core::scrub_k_inv_12(bounded);
        let stripped = strip_terminal_escapes_inner(&direct, false);
        pn_core::scrub_k_inv_12(&stripped)
    } else {
        let std_pre = pn_core::scrub_k_inv_12(&strip_terminal_escapes_inner(bounded, false));
        let soft_pre = pn_core::scrub_k_inv_12(&strip_terminal_escapes_inner(bounded, true));
        let pre = pn_core::scrub_k_inv_12(bounded);
        let raw_std = pn_core::scrub_k_inv_12(&strip_around_redacted_markers(&pre, false));
        let raw_soft = pn_core::scrub_k_inv_12(&strip_around_redacted_markers(&pre, true));
        let mut best = std_pre;
        let mut best_count = best.matches(REDACTED_MARKER).count();
        for candidate in [soft_pre, raw_std, raw_soft] {
            let count = candidate.matches(REDACTED_MARKER).count();
            if count > best_count {
                best_count = count;
                best = candidate;
            }
        }
        best
    };
    let mut out = String::new();
    let mut count = 0usize;
    for ch in redacted.chars() {
        if ch.is_control() || pn_core::is_unsafe_ui_char(ch) {
            continue;
        }
        if count >= MAX_ERR_TOKEN_CHARS {
            out.push_str("...");
            break;
        }
        out.push(ch);
        count += 1;
    }
    out
}

pub(super) fn schema_err(msg: impl Into<String>) -> ReplayError {
    ReplayError::Schema(msg.into())
}
