//! Bounded JSON encoding and field extraction.

use super::*;

pub(super) fn json_escape_string(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub(super) fn encode_hashes_json(hashes: impl IntoIterator<Item = String>) -> String {
    let mut out = String::from("{\"hashes\":[");
    for (i, h) in hashes.into_iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(&json_escape_string(&h));
        out.push('"');
    }
    out.push_str("]}");
    out
}

pub(super) fn encode_manifest_json(manifest: &BTreeMap<String, String>) -> String {
    let mut out = String::from("{");
    for (i, (k, v)) in manifest.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(&json_escape_string(k));
        out.push_str("\":\"");
        out.push_str(&json_escape_string(v));
        out.push('"');
    }
    out.push('}');
    out
}

pub(super) fn encode_upload_batch_json(batch: &[&AssetPayload]) -> String {
    let mut out = String::from("[");
    for (i, item) in batch.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"key\":\"");
        out.push_str(&json_escape_string(&item.key));
        out.push_str("\",\"value\":\"");
        out.push_str(&item.value_base64);
        out.push_str("\",\"metadata\":{\"contentType\":\"");
        out.push_str(item.content_type);
        out.push_str("\"},\"base64\":true}");
    }
    out.push(']');
    out
}

pub(super) fn parse_json_string_at(bytes: &[u8], start_quote: usize) -> Option<(String, usize)> {
    if bytes.get(start_quote) != Some(&b'"') {
        return None;
    }
    let mut i = start_quote + 1;
    let mut out = String::new();
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            return Some((out, i + 1));
        }
        if b == b'\\' {
            i += 1;
            let esc = *bytes.get(i)?;
            match esc {
                b'"' => out.push('"'),
                b'\\' => out.push('\\'),
                b'/' => out.push('/'),
                b'n' => out.push('\n'),
                b'r' => out.push('\r'),
                b't' => out.push('\t'),
                b'b' => out.push('\u{0008}'),
                b'f' => out.push('\u{000c}'),
                b'u' => {
                    if i + 4 >= bytes.len() {
                        return None;
                    }
                    let hex = std::str::from_utf8(&bytes[i + 1..i + 5]).ok()?;
                    let code = u32::from_str_radix(hex, 16).ok()?;
                    out.push(char::from_u32(code)?);
                    i += 4;
                }
                _ => out.push(esc as char),
            }
            i += 1;
        } else {
            let s = std::str::from_utf8(&bytes[i..]).ok()?;
            let ch = s.chars().next()?;
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    None
}

pub(super) fn find_json_field_value_start(body: &str, key: &str) -> Option<usize> {
    let needle = format!("\"{key}\"");
    let mut search_from = 0usize;
    let bytes = body.as_bytes();
    while let Some(rel) = body[search_from..].find(&needle) {
        let pos = search_from + rel;
        let mut idx = pos + needle.len();
        while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        if bytes.get(idx) == Some(&b':') {
            idx += 1;
            while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
                idx += 1;
            }
            return Some(idx);
        }
        search_from = pos + needle.len();
    }
    None
}

pub(super) fn json_check_success(body: &str, context: &str) -> Result<(), SiteError> {
    if let Some(start) = find_json_field_value_start(body, "success")
        && body[start..].starts_with("true")
    {
        return Ok(());
    }
    let snippet: String = body.chars().take(MAX_ERROR_BODY_CHARS).collect();
    Err(SiteError::DeployFailure(format!(
        "{context} returned error response: {snippet}"
    )))
}

pub(super) fn json_extract_string_field(body: &str, key: &str) -> Option<String> {
    let start = find_json_field_value_start(body, key)?;
    let (val, _) = parse_json_string_at(body.as_bytes(), start)?;
    Some(val)
}

pub(super) fn json_extract_string_array(body: &str, key: &str) -> Result<Vec<String>, SiteError> {
    let Some(start) = find_json_field_value_start(body, key) else {
        return Err(SiteError::DeployFailure(format!(
            "Cloudflare response missing '{key}' array."
        )));
    };
    let bytes = body.as_bytes();
    if bytes.get(start) != Some(&b'[') {
        return Err(SiteError::DeployFailure(format!(
            "Cloudflare response field '{key}' is not an array."
        )));
    }
    let mut out = Vec::new();
    let mut i = start + 1;
    loop {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        match bytes.get(i) {
            Some(b']') => return Ok(out),
            Some(b'"') => {
                let Some((val, next_i)) = parse_json_string_at(bytes, i) else {
                    return Err(SiteError::DeployFailure(format!(
                        "Unterminated string in '{key}' array."
                    )));
                };
                out.push(val);
                i = next_i;
            }
            _ => {
                return Err(SiteError::DeployFailure(format!(
                    "Unexpected token in '{key}' array."
                )));
            }
        }
    }
}
