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

pub(super) fn sanitize_err_token(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_ERR_TOKEN_RAW_BYTES);
    let mut out = String::new();
    let mut count = 0usize;
    for ch in bounded.chars() {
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
