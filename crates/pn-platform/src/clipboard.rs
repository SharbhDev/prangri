//! Hostile-boundary clipboard quarantine (`INV-GUI-02`).

use core::fmt;

/// Maximum text clipboard payload (`1 MiB`).
pub const MAX_CLIPBOARD_TEXT_BYTES: usize = 1_048_576;

/// Maximum binary image clipboard payload (`16 MiB`).
pub const MAX_CLIPBOARD_IMAGE_BYTES: usize = 16 * 1024 * 1024;

/// Untrusted clipboard payload supplied by the host OS.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClipboardPayload {
    PlainText(Vec<u8>),
    Html(Vec<u8>),
    Image { mime: String, bytes: Vec<u8> },
}

/// Sanitized clipboard payload cleared for editor or UI consumption.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SanitizedClipboard {
    Text(String),
    Image { mime: String, bytes: Vec<u8> },
}

/// Fail-closed validation errors returned by [`quarantine_clipboard`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuarantineError {
    /// Payload exceeds the configured byte limit or is empty.
    OversizedPayload { len: usize, max: usize },
    /// Text payload is not valid UTF-8.
    InvalidUtf8,
    /// Text payload holds bracketed-paste delimiters (`ESC[200~` or `ESC[201~`).
    BracketedPasteEscape,
    /// Text payload holds disallowed escape, DEL, or C0 control bytes.
    ControlInjection,
    /// Image MIME type is not on the strict raster allowlist.
    BlockedMime,
    /// Image header magic bytes do not match the declared MIME type.
    MagicBytesMismatch,
}

impl fmt::Display for QuarantineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OversizedPayload { len, max } => {
                write!(f, "clipboard payload length {len} exceeds limit {max}")
            }
            Self::InvalidUtf8 => f.write_str("clipboard payload is not valid UTF-8"),
            Self::BracketedPasteEscape => {
                f.write_str("clipboard payload contains bracketed-paste escape delimiters")
            }
            Self::ControlInjection => {
                f.write_str("clipboard payload contains disallowed control or escape bytes")
            }
            Self::BlockedMime => f.write_str("clipboard image MIME type is blocked"),
            Self::MagicBytesMismatch => {
                f.write_str("clipboard image magic bytes do not match declared MIME type")
            }
        }
    }
}

impl core::error::Error for QuarantineError {}

/// Sanitizes untrusted clipboard text, HTML, or raster image payloads fail-closed.
pub fn quarantine_clipboard(
    payload: ClipboardPayload,
) -> Result<SanitizedClipboard, QuarantineError> {
    match payload {
        ClipboardPayload::PlainText(raw) => {
            Ok(SanitizedClipboard::Text(sanitize_text_bytes(&raw)?))
        }
        ClipboardPayload::Html(raw) => {
            let checked = sanitize_text_bytes(&raw)?;
            let stripped = strip_html_to_text(&checked);
            let decoded = decode_basic_entities(&stripped);
            Ok(SanitizedClipboard::Text(sanitize_text_bytes(
                decoded.as_bytes(),
            )?))
        }
        ClipboardPayload::Image { mime, bytes } => {
            if bytes.is_empty() || bytes.len() > MAX_CLIPBOARD_IMAGE_BYTES {
                return Err(QuarantineError::OversizedPayload {
                    len: bytes.len(),
                    max: MAX_CLIPBOARD_IMAGE_BYTES,
                });
            }
            if mime
                .chars()
                .any(|c| c.is_control() || is_disallowed_format_or_bidi(c))
            {
                return Err(QuarantineError::BlockedMime);
            }
            let normalized = mime.trim_matches(' ').to_ascii_lowercase();
            let valid_magic = match normalized.as_str() {
                "image/png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
                "image/jpeg" => bytes.starts_with(&[0xFF, 0xD8, 0xFF]),
                "image/webp" => {
                    bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP"
                }
                _ => return Err(QuarantineError::BlockedMime),
            };
            if !valid_magic {
                return Err(QuarantineError::MagicBytesMismatch);
            }
            Ok(SanitizedClipboard::Image {
                mime: normalized,
                bytes,
            })
        }
    }
}

const fn is_disallowed_format_or_bidi(c: char) -> bool {
    matches!(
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
            | '\u{FE00}'..='\u{FE0E}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E007F}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

const ACTIVE_HTML_BLOCK_TAGS: &[&str] = &[
    "script", "style", "iframe", "object", "svg", "math", "noscript", "template", "textarea",
    "title",
];

/// Maximum byte capacity preallocated before clipboard text normalization or HTML stripping.
const MAX_CLIPBOARD_PREALLOC_BYTES: usize = 16_384;

fn sanitize_text_bytes(raw: &[u8]) -> Result<String, QuarantineError> {
    if raw.len() > MAX_CLIPBOARD_TEXT_BYTES {
        return Err(QuarantineError::OversizedPayload {
            len: raw.len(),
            max: MAX_CLIPBOARD_TEXT_BYTES,
        });
    }
    let text = core::str::from_utf8(raw).map_err(|_| QuarantineError::InvalidUtf8)?;
    if text.contains("\x1b[200~")
        || text.contains("\x1b[201~")
        || text.contains("\u{009B}200~")
        || text.contains("\u{009B}201~")
    {
        return Err(QuarantineError::BracketedPasteEscape);
    }
    let mut out = String::with_capacity(text.len().min(MAX_CLIPBOARD_PREALLOC_BYTES));
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\x1b' | '\x7f' => return Err(QuarantineError::ControlInjection),
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    let _ = chars.next();
                }
                out.push('\n');
            }
            '\n' | '\t' => out.push(ch),
            c if c.is_control() || is_disallowed_format_or_bidi(c) => {
                return Err(QuarantineError::ControlInjection);
            }
            c => out.push(c),
        }
    }
    Ok(out)
}

fn match_active_open_tag(lower: &str) -> Option<&str> {
    let bytes = lower.as_bytes();
    if bytes.first() != Some(&b'<') {
        return None;
    }
    let mut end = 1usize;
    while end < bytes.len()
        && (bytes[end].is_ascii_alphanumeric() || matches!(bytes[end], b'-' | b'_' | b':'))
    {
        end += 1;
    }
    if end == 1 {
        return None;
    }
    let is_delim = matches!(
        bytes.get(end).copied(),
        None | Some(b'>' | b'/' | b' ' | b'\t' | b'\n' | b'\r' | b'\x0c')
    );
    if !is_delim {
        return None;
    }
    let tag_name = &lower[1..end];
    let local = tag_name.rsplit_once(':').map_or(tag_name, |(_, l)| l);
    if ACTIVE_HTML_BLOCK_TAGS.contains(&local) {
        Some(tag_name)
    } else {
        None
    }
}

fn find_tag_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut i = start;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        match quote {
            Some(q) => {
                if b == q {
                    quote = None;
                }
            }
            None => match b {
                b'"' | b'\'' => quote = Some(b),
                b'>' => return Some(i),
                _ => {}
            },
        }
        i += 1;
    }
    None
}

fn find_html_comment_end(bytes: &[u8], start: usize) -> Option<usize> {
    if bytes.get(start + 4) == Some(&b'>') {
        return Some(start + 5);
    }
    if bytes.get(start + 4..start + 6) == Some(b"->") {
        return Some(start + 6);
    }
    let mut c = start + 4;
    while c < bytes.len() {
        if bytes.get(c..c + 3) == Some(b"-->") {
            return Some(c + 3);
        }
        if bytes.get(c..c + 4) == Some(b"--!>") {
            return Some(c + 4);
        }
        c += 1;
    }
    None
}

fn strip_html_to_text(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let bytes = html.as_bytes();
    let lower_bytes = lower.as_bytes();
    let mut out = String::with_capacity(html.len().min(MAX_CLIPBOARD_PREALLOC_BYTES));
    let mut i = 0usize;

    while i < bytes.len() {
        if lower_bytes[i..].starts_with(b"<!--") {
            if let Some(end) = find_html_comment_end(lower_bytes, i) {
                i = end;
            } else {
                break;
            }
            continue;
        }
        if let Some(tag) = match_active_open_tag(&lower[i..]) {
            i = skip_block_element(&lower, i, tag);
            continue;
        }
        if bytes[i] == b'<' {
            if let Some(gt) = find_tag_end(bytes, i + 1) {
                i = gt + 1;
            } else {
                break;
            }
            continue;
        }
        if let Some(ch) = html[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn is_nestable_active_tag(tag: &str) -> bool {
    let local = tag.rsplit_once(':').map_or(tag, |(_, l)| l);
    matches!(local, "svg" | "math" | "template" | "noscript" | "object")
}

fn is_self_closable_foreign_tag(tag: &str) -> bool {
    let local = tag.rsplit_once(':').map_or(tag, |(_, l)| l);
    matches!(local, "svg" | "math")
}

fn is_tag_name_delim(b: Option<u8>) -> bool {
    matches!(
        b,
        None | Some(b'>' | b'/' | b' ' | b'\t' | b'\n' | b'\r' | b'\x0c')
    )
}

fn skip_block_element(lower: &str, start: usize, tag: &str) -> usize {
    let close_needle = format!("</{tag}");
    let open_needle = format!("<{tag}");
    let bytes = lower.as_bytes();
    let Some(open_end) = find_tag_end(bytes, start + 1) else {
        return lower.len();
    };
    if is_self_closable_foreign_tag(tag) && open_end > start && bytes[open_end - 1] == b'/' {
        return open_end + 1;
    }
    if !is_nestable_active_tag(tag) {
        let mut search = open_end + 1;
        while let Some(rel) = lower[search..].find(&close_needle) {
            let mut cursor = search + rel + close_needle.len();
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
            if cursor < bytes.len() && bytes[cursor] == b'>' {
                return cursor + 1;
            }
            search = cursor;
        }
        return lower.len();
    }

    let mut depth = 1usize;
    let mut pos = open_end + 1;
    while pos < bytes.len() {
        let Some(rel_lt) = lower[pos..].find('<') else {
            return lower.len();
        };
        let lt = pos + rel_lt;
        let rest = &lower[lt..];
        if rest.starts_with("<!--") {
            let Some(comment_end) = find_html_comment_end(bytes, lt) else {
                return lower.len();
            };
            pos = comment_end;
            continue;
        }
        if rest.starts_with(&close_needle) {
            let mut cursor = lt + close_needle.len();
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
            if cursor < bytes.len() && bytes[cursor] == b'>' {
                depth = depth.saturating_sub(1);
                pos = cursor + 1;
                if depth == 0 {
                    return pos;
                }
                continue;
            }
        } else if rest.starts_with(&open_needle)
            && is_tag_name_delim(bytes.get(lt + open_needle.len()).copied())
        {
            let Some(nested_end) = find_tag_end(bytes, lt + 1) else {
                return lower.len();
            };
            let self_closing = is_self_closable_foreign_tag(tag)
                && nested_end > lt
                && bytes[nested_end - 1] == b'/';
            if !self_closing {
                depth = depth.saturating_add(1);
            }
            pos = nested_end + 1;
            continue;
        } else if bytes
            .get(lt + 1)
            .is_some_and(|b| b.is_ascii_alphabetic() || matches!(b, b'/' | b'!' | b'?'))
        {
            let Some(child_end) = find_tag_end(bytes, lt + 1) else {
                return lower.len();
            };
            pos = child_end + 1;
            continue;
        }
        pos = lt + 1;
    }
    lower.len()
}

fn decode_basic_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len().min(MAX_CLIPBOARD_PREALLOC_BYTES));
    let mut i = 0usize;
    while i < text.len() {
        let rest = &text[i..];
        if let Some(tail) = rest.strip_prefix("&amp;") {
            out.push('&');
            i = text.len() - tail.len();
        } else if let Some(tail) = rest.strip_prefix("&lt;") {
            out.push('<');
            i = text.len() - tail.len();
        } else if let Some(tail) = rest.strip_prefix("&gt;") {
            out.push('>');
            i = text.len() - tail.len();
        } else if let Some(tail) = rest.strip_prefix("&quot;") {
            out.push('"');
            i = text.len() - tail.len();
        } else if let Some(tail) = rest.strip_prefix("&#39;") {
            out.push('\'');
            i = text.len() - tail.len();
        } else if let Some(ch) = rest.chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarantine_blocks_bidi_c1_paste_and_active_html_blocks() {
        assert_eq!(
            quarantine_clipboard(ClipboardPayload::PlainText(
                "safe\u{202E}evil".as_bytes().to_vec()
            )),
            Err(QuarantineError::ControlInjection)
        );
        assert_eq!(
            quarantine_clipboard(ClipboardPayload::PlainText(
                "x\u{009B}200~y".as_bytes().to_vec()
            )),
            Err(QuarantineError::BracketedPasteEscape)
        );

        let html = concat!(
            "<p>ok</p>",
            "<script>alert(1)</script >",
            "<iframe>hidden-frame</iframe>",
            "<svg><text>hidden-svg</text></svg>",
            "<math><mi>hidden-math</mi></math>",
            "<noscript>hidden-noscript</noscript>",
            "<template>hidden-template</template>",
            "<textarea>hidden-textarea</textarea>",
            "<title>hidden-title</title>",
            "<p>end</p>"
        );
        assert_eq!(
            quarantine_clipboard(ClipboardPayload::Html(html.as_bytes().to_vec())),
            Ok(SanitizedClipboard::Text("okend".to_owned()))
        );
    }

    #[test]
    fn quarantine_blocks_unicode_tags_invisible_format_and_line_separators() {
        for hostile in [
            "ok\u{E0001}hidden",
            "ok\u{200B}zwsp",
            "ok\u{FEFF}bom",
            "ok\u{2028}line",
            "ok\u{2029}para",
            "ok\u{3164}filler",
        ] {
            assert_eq!(
                quarantine_clipboard(ClipboardPayload::PlainText(hostile.as_bytes().to_vec())),
                Err(QuarantineError::ControlInjection)
            );
        }
    }

    #[test]
    fn quarantine_blocks_quoted_gt_and_attribute_embedded_closing_tags() {
        let cases = [
            ("<div title=\"1 > 2\">ok</div>", "ok"),
            ("<script data-x=\"</script>\">alert(1)</script>safe", "safe"),
            ("<style title=\"</style>\">body{}</style>ok", "ok"),
            ("<svg data-x=\"</svg>\"><text>hidden</text></svg>end", "end"),
            ("<script data-x=\"unclosed>alert(1)", ""),
        ];
        for (html, expected) in cases {
            assert_eq!(
                quarantine_clipboard(ClipboardPayload::Html(html.as_bytes().to_vec())),
                Ok(SanitizedClipboard::Text(expected.to_owned())),
                "failed case: {html}"
            );
        }
    }

    #[test]
    fn quarantine_blocks_namespaced_active_html_extended_invisibles_and_mime_controls() {
        let html = concat!(
            "<p>ok</p>",
            "<svg:script>alert(1)</svg:script>",
            "<X:STYLE type=\"text/css\">body{display:none}</X:STYLE>",
            "<xhtml:iframe>hidden</xhtml:iframe>",
            "<p>done</p>"
        );
        assert_eq!(
            quarantine_clipboard(ClipboardPayload::Html(html.as_bytes().to_vec())),
            Ok(SanitizedClipboard::Text("okdone".to_owned()))
        );

        for hostile in [
            "ok\u{206A}fmt",
            "ok\u{206F}fmt",
            "ok\u{FFF9}ann",
            "ok\u{FFFB}ann",
        ] {
            assert_eq!(
                quarantine_clipboard(ClipboardPayload::PlainText(hostile.as_bytes().to_vec())),
                Err(QuarantineError::ControlInjection)
            );
        }

        for bad_mime in ["image/png\r\n", "\timage/png\n", "image/png\u{202E}"] {
            assert_eq!(
                quarantine_clipboard(ClipboardPayload::Image {
                    mime: bad_mime.to_owned(),
                    bytes: b"\x89PNG\r\n\x1a\n1234".to_vec(),
                }),
                Err(QuarantineError::BlockedMime)
            );
        }
    }

    #[test]
    fn quarantine_clipboard_rejects_non_vs16_variation_selectors_and_allows_vs16() {
        for hostile in ["a\u{FE00}b", "a\u{FE0E}b", "a\u{E0100}b", "a\u{E01EF}b"] {
            assert_eq!(
                quarantine_clipboard(ClipboardPayload::PlainText(hostile.as_bytes().to_vec())),
                Err(QuarantineError::ControlInjection)
            );
        }
        assert_eq!(
            quarantine_clipboard(ClipboardPayload::PlainText(
                "a\u{FE0F}b".as_bytes().to_vec()
            )),
            Ok(SanitizedClipboard::Text("a\u{FE0F}b".to_owned()))
        );
    }

    #[test]
    fn quarantine_clipboard_rejects_m26_pn_assure_03_ranges_and_keeps_vs16() {
        let hostile_chars = [
            '\u{0600}',
            '\u{06DD}',
            '\u{070F}',
            '\u{0890}',
            '\u{08E2}',
            '\u{180B}',
            '\u{1BCA0}',
            '\u{1D173}',
        ];
        for ch in hostile_chars {
            let text = format!("a{ch}b");
            assert_eq!(
                quarantine_clipboard(ClipboardPayload::PlainText(text.as_bytes().to_vec())),
                Err(QuarantineError::ControlInjection),
                "expected U+{:04X} rejected in PlainText",
                ch as u32
            );
            let mime = format!("image/png{ch}");
            assert_eq!(
                quarantine_clipboard(ClipboardPayload::Image {
                    mime,
                    bytes: b"\x89PNG\r\n\x1a\n1234".to_vec(),
                }),
                Err(QuarantineError::BlockedMime),
                "expected U+{:04X} rejected in Image MIME",
                ch as u32
            );
        }
        assert_eq!(
            quarantine_clipboard(ClipboardPayload::PlainText(
                "a\u{FE0F}b".as_bytes().to_vec()
            )),
            Ok(SanitizedClipboard::Text("a\u{FE0F}b".to_owned()))
        );
    }

    #[test]
    fn quarantine_blocks_nested_active_html_blocks_and_handles_self_closing_foreign_tags() {
        for (html, expected) in [
            (
                "<p>ok</p><svg><svg><text>in</text></svg>LEAK</svg><p>end</p>",
                "okend",
            ),
            (
                "<template><template>a</template>LEAK</template>safe",
                "safe",
            ),
            ("<math><math><mi>x</mi></math>LEAK</math>ok", "ok"),
            ("<noscript><noscript>a</noscript>LEAK</noscript>ok", "ok"),
            ("<object><object>a</object>LEAK</object>ok", "ok"),
            ("<svg/>visible<math/>done", "visibledone"),
            ("<svg><svg/>LEAK</svg>after", "after"),
        ] {
            assert_eq!(
                quarantine_clipboard(ClipboardPayload::Html(html.as_bytes().to_vec())),
                Ok(SanitizedClipboard::Text(expected.to_owned())),
                "failed nested active HTML case: {html}"
            );
        }
    }

    #[test]
    fn quarantine_blocks_comment_and_child_attribute_smuggling_in_active_blocks() {
        for (html, expected) in [
            ("<svg><!-- </svg> --><text>LEAK</text></svg>ok", "ok"),
            (
                "<template><!-- </template> --!><p>LEAK</p></template>safe",
                "safe",
            ),
            (
                "<svg><g data-x=\"</svg>\"><text>LEAK</text></g></svg>end",
                "end",
            ),
            (
                "<template><div title='</template>'>LEAK</div></template>done",
                "done",
            ),
            ("<svg><text>1 < 2</text></svg>ok", "ok"),
            ("<svg><!-- </svg>LEAK", ""),
            ("<svg><g data-x=\"unclosed</svg>LEAK", ""),
            ("<!-->visible<!-- c --!>tail", "visibletail"),
        ] {
            assert_eq!(
                quarantine_clipboard(ClipboardPayload::Html(html.as_bytes().to_vec())),
                Ok(SanitizedClipboard::Text(expected.to_owned())),
                "failed active block smuggling case: {html}"
            );
        }
    }
}
