//! Bounded, sanitized schema error messages.

use super::ReplayError;

const MAX_ERR_TOKEN_RAW_BYTES: usize = 4_096;
const MAX_ERR_TOKEN_CHARS: usize = 64;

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

fn skip_csi_sequence(chars: &mut core::iter::Peekable<core::str::Chars<'_>>) {
    while let Some(&c) = chars.peek() {
        if ('0'..='?').contains(&c) {
            let _ = chars.next();
        } else {
            break;
        }
    }
    while let Some(&c) = chars.peek() {
        if ('!'..='/').contains(&c) {
            let _ = chars.next();
        } else {
            break;
        }
    }
    if let Some(&c) = chars.peek()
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

fn strip_terminal_escapes(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\x1b' => match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    skip_csi_sequence(&mut chars);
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
                Some('0'..='~') => {
                    let _ = chars.next();
                }
                _ => {}
            },
            '\u{009B}' => skip_csi_sequence(&mut chars),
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

pub(super) fn sanitize_err_token(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_ERR_TOKEN_RAW_BYTES);
    let direct_redacted = pn_core::scrub_k_inv_12(bounded);
    let stripped = strip_terminal_escapes(&direct_redacted);
    let redacted = pn_core::scrub_k_inv_12(&stripped);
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
