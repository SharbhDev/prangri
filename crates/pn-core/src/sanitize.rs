//! Shared `INV-GUI-02` UI text sanitization predicates.

/// Maximum byte length of a validated taint-origin label (`PN-ASSURE-03`).
pub const MAX_TAINT_ORIGIN_LABEL_BYTES: usize = 128;

/// Text context for Prangri Unicode screening (`PN-ASSURE-03`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnicodeTextMode {
    /// Window chrome, safety banners, labels, and control captions: rejects VS and ZWJ.
    TrustedChrome,
    /// User/document content buffers: permits `ZWJ` (`U+200D`) and `VS16` (`U+FE0F`).
    ContentBuffer,
}

/// Reports whether `c` is a disallowed control, BiDi override, invisible format,
/// interlinear annotation, Variation Selector, or Unicode Tag char.
///
/// The invisible format range `U+2060..=U+206F` includes the deprecated controls `U+206A..=U+206F`.
#[must_use]
pub const fn is_unsafe_ui_char(c: char) -> bool {
    matches!(
        c,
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

/// Reports whether `c` is disallowed under `mode`.
#[must_use]
pub const fn is_unsafe_ui_char_for_mode(c: char, mode: UnicodeTextMode) -> bool {
    if matches!(mode, UnicodeTextMode::ContentBuffer) && matches!(c, '\u{200D}' | '\u{FE0F}') {
        return false;
    }
    is_unsafe_ui_char(c)
}

/// Removes characters disallowed under `mode` and returns `(cleaned, dropped_count)`.
#[must_use]
pub fn sanitize_ui_text_for_mode(input: &str, mode: UnicodeTextMode) -> (String, usize) {
    let mut out = String::with_capacity(input.len());
    let mut stripped = 0usize;
    for ch in input.chars() {
        if is_unsafe_ui_char_for_mode(ch, mode) {
            stripped = stripped.saturating_add(1);
        } else {
            out.push(ch);
        }
    }
    (out, stripped)
}

/// Validates a taint-origin label as non-empty printable ASCII (`0x20..=0x7E`, `1..=128` bytes).
pub fn validate_taint_origin_label(label: &str) -> Result<&str, &'static str> {
    if label.is_empty() {
        return Err("taint origin label must not be empty");
    }
    if label.len() > MAX_TAINT_ORIGIN_LABEL_BYTES {
        return Err("taint origin label exceeds 128 bytes");
    }
    if !label.bytes().all(|b| (0x20..=0x7E).contains(&b)) {
        return Err("taint origin label must contain printable ASCII only");
    }
    Ok(label)
}

/// Removes every character matched by [`is_unsafe_ui_char`] from `input`.
#[must_use]
pub fn strip_unsafe_ui_chars(input: &str) -> String {
    strip_unsafe_ui_chars_with_count(input).0
}

/// Removes every character matched by [`is_unsafe_ui_char`] and returns the dropped count.
#[must_use]
pub fn strip_unsafe_ui_chars_with_count(input: &str) -> (String, usize) {
    let mut out = String::with_capacity(input.len());
    let mut stripped = 0usize;
    for ch in input.chars() {
        if is_unsafe_ui_char(ch) {
            stripped = stripped.saturating_add(1);
        } else {
            out.push(ch);
        }
    }
    (out, stripped)
}

fn truncate_utf8_prefix(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn skip_csi_sequence_inner(
    chars: &mut core::iter::Peekable<core::str::Chars<'_>>,
    preserve_bare_tail: bool,
) -> usize {
    let mut dropped = 0usize;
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
            dropped = dropped.saturating_add(1);
        } else {
            break;
        }
    }
    if !preserve_bare_tail {
        while let Some(&c) = chars.peek() {
            if ('!'..='/').contains(&c) {
                saw_param_or_inter = true;
                let _ = chars.next();
                dropped = dropped.saturating_add(1);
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
        dropped = dropped.saturating_add(1);
    }
    dropped
}

fn skip_optional_osc_param_header(chars: &mut core::iter::Peekable<core::str::Chars<'_>>) -> usize {
    let mut probe = chars.clone();
    let mut count = 0usize;
    while let Some(&c) = probe.peek() {
        if c.is_ascii_digit() {
            let _ = probe.next();
            count = count.saturating_add(1);
        } else if c == ';' {
            for _ in 0..=count {
                let _ = chars.next();
            }
            return count.saturating_add(1);
        } else {
            return 0;
        }
    }
    0
}

/// Maximum byte capacity preallocated before stripping unsafe UI chars or escapes.
const MAX_SANITIZE_PREALLOC_BYTES: usize = 16_384;

fn strip_unsafe_ui_chars_and_escapes(
    input: &str,
    keep_nl_tab: bool,
    preserve_bare_tail: bool,
) -> (String, usize) {
    let mut out = String::with_capacity(input.len().min(MAX_SANITIZE_PREALLOC_BYTES));
    let mut dropped = 0usize;
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\x1b' => {
                dropped = dropped.saturating_add(1);
                match chars.peek().copied() {
                    Some('[') => {
                        let _ = chars.next();
                        dropped =
                            dropped
                                .saturating_add(1)
                                .saturating_add(skip_csi_sequence_inner(
                                    &mut chars,
                                    preserve_bare_tail,
                                ));
                    }
                    Some(']') => {
                        let _ = chars.next();
                        dropped = dropped
                            .saturating_add(1)
                            .saturating_add(skip_optional_osc_param_header(&mut chars));
                    }
                    Some('P' | 'X' | '^' | '_' | '\\') => {
                        let _ = chars.next();
                        dropped = dropped.saturating_add(1);
                    }
                    Some('(' | ')' | '*' | '+' | '#' | '%') => {
                        while let Some(&c) = chars.peek() {
                            if ('!'..='/').contains(&c) {
                                let _ = chars.next();
                                dropped = dropped.saturating_add(1);
                            } else {
                                break;
                            }
                        }
                        if let Some(&c) = chars.peek()
                            && ('0'..='~').contains(&c)
                        {
                            let _ = chars.next();
                            dropped = dropped.saturating_add(1);
                        }
                    }
                    _ => {}
                }
            }
            '\u{009B}' => {
                dropped = dropped
                    .saturating_add(1)
                    .saturating_add(skip_csi_sequence_inner(&mut chars, preserve_bare_tail));
            }
            '\u{009D}' => {
                dropped = dropped
                    .saturating_add(1)
                    .saturating_add(skip_optional_osc_param_header(&mut chars));
            }
            '\u{0090}' | '\u{0098}' | '\u{009C}' | '\u{009E}' | '\u{009F}' => {
                dropped = dropped.saturating_add(1);
            }
            _ if keep_nl_tab && matches!(ch, '\n' | '\t') => out.push(ch),
            _ if is_unsafe_ui_char(ch) => {
                dropped = dropped.saturating_add(1);
            }
            _ => out.push(ch),
        }
    }
    (out, dropped)
}

fn strip_around_redacted_markers(
    input: &str,
    keep_nl_tab: bool,
    preserve_bare_tail: bool,
) -> String {
    let marker = crate::telemetry::REDACTED_MARKER;
    let mut out = String::with_capacity(input.len().min(MAX_SANITIZE_PREALLOC_BYTES));
    for (idx, part) in input.split(marker).enumerate() {
        if idx > 0 {
            out.push_str(marker);
        }
        let (cleaned, _) = strip_unsafe_ui_chars_and_escapes(part, keep_nl_tab, preserve_bare_tail);
        out.push_str(&cleaned);
    }
    out
}

pub(crate) fn sanitize_bounded_ui_text_impl(
    raw: &str,
    max_bytes: usize,
    keep_nl_tab: bool,
) -> String {
    if max_bytes == 0 {
        return String::new();
    }
    let raw_cap = max_bytes.saturating_mul(4).max(512);
    let bounded = truncate_utf8_prefix(raw, raw_cap);
    let mut final_text = if bounded.contains('\x1b') || bounded.contains('\u{009B}') {
        let marker = crate::telemetry::REDACTED_MARKER;
        let std_pre = crate::telemetry::scrub_k_inv_12(
            &strip_unsafe_ui_chars_and_escapes(bounded, keep_nl_tab, false).0,
        );
        let soft_pre = crate::telemetry::scrub_k_inv_12(
            &strip_unsafe_ui_chars_and_escapes(bounded, keep_nl_tab, true).0,
        );
        let pre = crate::telemetry::scrub_k_inv_12(bounded);
        let raw_std = crate::telemetry::scrub_k_inv_12(&strip_around_redacted_markers(
            &pre,
            keep_nl_tab,
            false,
        ));
        let raw_soft = crate::telemetry::scrub_k_inv_12(&strip_around_redacted_markers(
            &pre,
            keep_nl_tab,
            true,
        ));
        let mut best = std_pre;
        let mut best_count = best.matches(marker).count();
        for candidate in [soft_pre, raw_std, raw_soft] {
            let count = candidate.matches(marker).count();
            if count > best_count || (count == best_count && candidate.len() < best.len()) {
                best_count = count;
                best = candidate;
            }
        }
        best
    } else {
        let (cleaned, dropped) = strip_unsafe_ui_chars_and_escapes(bounded, keep_nl_tab, false);
        let std_pre = crate::telemetry::scrub_k_inv_12(&cleaned);
        if dropped == 0 {
            std_pre
        } else {
            let marker = crate::telemetry::REDACTED_MARKER;
            let raw_scrubbed = crate::telemetry::scrub_k_inv_12(bounded);
            let raw_first = crate::telemetry::scrub_k_inv_12(&strip_around_redacted_markers(
                &raw_scrubbed,
                keep_nl_tab,
                false,
            ));
            if raw_first.matches(marker).count() > std_pre.matches(marker).count() {
                raw_first
            } else {
                std_pre
            }
        }
    };
    if final_text.len() > max_bytes {
        let end = truncate_utf8_prefix(&final_text, max_bytes).len();
        final_text.truncate(end);
    }
    final_text
}

/// Bounds raw input scan, scrubs `K-INV-12` secrets before and after stripping `PN-ASSURE-03`
/// unsafe characters and ANSI/C1 escape sequences (without swallowing OSC/DCS/APC bodies),
/// and truncates to `max_bytes` on a UTF-8 char boundary.
#[must_use]
pub fn sanitize_bounded_ui_text(raw: &str, max_bytes: usize) -> String {
    sanitize_bounded_ui_text_impl(raw, max_bytes, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_controls_bidi_zero_width_and_unicode_tags() {
        for bad in [
            '\0',
            '\n',
            '\r',
            '\t',
            '\x1b',
            '\x7f',
            '\u{0085}',
            '\u{00AD}',
            '\u{034F}',
            '\u{061C}',
            '\u{115F}',
            '\u{1160}',
            '\u{17B4}',
            '\u{17B5}',
            '\u{180E}',
            '\u{200B}',
            '\u{200F}',
            '\u{2028}',
            '\u{2029}',
            '\u{202E}',
            '\u{2060}',
            '\u{2066}',
            '\u{2069}',
            '\u{3164}',
            '\u{FEFF}',
            '\u{FFA0}',
            '\u{E0000}',
            '\u{E0001}',
            '\u{E0041}',
            '\u{E007F}',
        ] {
            assert!(
                is_unsafe_ui_char(bad),
                "expected unsafe: U+{:04X}",
                bad as u32
            );
        }
        for ok in [' ', 'A', 'z', '0', '\u{00e9}', '\u{2014}', '\u{4e2d}'] {
            assert!(!is_unsafe_ui_char(ok), "expected safe: {ok:?}");
        }
    }

    #[test]
    fn strip_with_count_preserves_safe_utf8() {
        let raw = "caf\u{00e9}\u{202E}\u{200B}\u{E0041}\n!";
        let (cleaned, dropped) = strip_unsafe_ui_chars_with_count(raw);
        assert_eq!(cleaned, "caf\u{00e9}!");
        assert_eq!(dropped, 4);
        assert_eq!(strip_unsafe_ui_chars(raw), cleaned);
    }

    #[test]
    fn rejects_deprecated_format_controls_and_keeps_neighbors() {
        // `U+206A..=U+206F` are deprecated Unicode format controls with zero visible width.
        for bad in [
            '\u{206A}', '\u{206B}', '\u{206C}', '\u{206D}', '\u{206E}', '\u{206F}',
        ] {
            assert!(
                is_unsafe_ui_char(bad),
                "expected unsafe: U+{:04X}",
                bad as u32
            );
        }
        for ok in ['\u{205F}', '\u{2070}'] {
            assert!(!is_unsafe_ui_char(ok), "expected safe: U+{:04X}", ok as u32);
        }
        let raw = "A\u{206A}B\u{206B}\u{206C}\u{206D}\u{206E}\u{206F}C";
        let (cleaned, dropped) = strip_unsafe_ui_chars_with_count(raw);
        assert_eq!(cleaned, "ABC");
        assert_eq!(dropped, 6);
    }

    #[test]
    fn pn_assure_03_variation_selectors_content_mode_and_taint_label() {
        for bad in [
            '\u{FE00}',
            '\u{FE0F}',
            '\u{FFF9}',
            '\u{FFFB}',
            '\u{E0100}',
            '\u{E01EF}',
        ] {
            assert!(
                is_unsafe_ui_char(bad),
                "expected unsafe: U+{:04X}",
                bad as u32
            );
            assert!(is_unsafe_ui_char_for_mode(
                bad,
                UnicodeTextMode::TrustedChrome
            ));
        }
        let sample = "ok\u{200D}\u{FE0F}\u{FE00}\u{202E}\u{E0100}";
        let (chrome, chrome_dropped) =
            sanitize_ui_text_for_mode(sample, UnicodeTextMode::TrustedChrome);
        assert_eq!(chrome, "ok");
        assert_eq!(chrome_dropped, 5);

        let (content, content_dropped) =
            sanitize_ui_text_for_mode(sample, UnicodeTextMode::ContentBuffer);
        assert_eq!(content, "ok\u{200D}\u{FE0F}");
        assert_eq!(content_dropped, 3);

        assert_eq!(
            validate_taint_origin_label("untrusted:mcp/github"),
            Ok("untrusted:mcp/github")
        );
        assert!(validate_taint_origin_label("").is_err());
        assert!(
            validate_taint_origin_label(&"a".repeat(MAX_TAINT_ORIGIN_LABEL_BYTES + 1)).is_err()
        );
        assert!(validate_taint_origin_label("bad\nlabel").is_err());
        assert!(validate_taint_origin_label("bad\u{202E}").is_err());
    }

    #[test]
    fn rejects_all_eight_cf_invisible_format_ranges() {
        for bad in [
            '\u{0600}',
            '\u{0605}',
            '\u{06DD}',
            '\u{070F}',
            '\u{0890}',
            '\u{0891}',
            '\u{08E2}',
            '\u{180B}',
            '\u{180D}',
            '\u{180E}',
            '\u{1BCA0}',
            '\u{1BCA3}',
            '\u{1D173}',
            '\u{1D17A}',
        ] {
            assert!(
                is_unsafe_ui_char(bad),
                "expected unsafe: U+{:04X}",
                bad as u32
            );
        }
        let raw = "a\u{0600}b\u{0605}c\u{06DD}d\u{070F}e\u{0890}f\u{08E2}g\u{180B}h\u{1BCA0}i\u{1D173}j\u{00E9}";
        let (cleaned, dropped) = strip_unsafe_ui_chars_with_count(raw);
        assert_eq!(cleaned, "abcdefghij\u{00E9}");
        assert_eq!(dropped, 9);
    }

    #[test]
    fn sanitize_bounded_ui_text_bounds_scan_and_redacts_split_secrets() {
        assert_eq!(sanitize_bounded_ui_text("hello", 0), "");

        let mut huge = "a".repeat(512 * 1024);
        huge.push_str(" sk-tailsecret12345");
        let bounded = sanitize_bounded_ui_text(&huge, 64);
        assert!(bounded.len() <= 64);
        assert!(!bounded.contains("tailsecret12345"));

        let smuggled =
            "sk-\u{200B}secret123456 pass\u{200C}word=hunter2 Bea\u{202E}rer tok_abc_123";
        let out = sanitize_bounded_ui_text(smuggled, 256);
        assert!(!out.chars().any(is_unsafe_ui_char));
        for leak in ["secret123456", "hunter2", "tok_abc_123"] {
            assert!(!out.contains(leak), "leaked {leak} in: {out}");
        }

        let auth_ml = sanitize_bounded_ui_text("Authorization: topsecret99\nok", 256);
        assert_eq!(auth_ml, "Authorization: [REDACTED:secret]");

        let pem_ml = sanitize_bounded_ui_text("ok -----BEGIN PRIVATE KEY-----\nMIIE_BODY", 256);
        assert_eq!(pem_ml, "ok [REDACTED:secret]");

        let nl_smuggled = sanitize_bounded_ui_text("sk-\nsecret123456", 256);
        assert!(!nl_smuggled.chars().any(is_unsafe_ui_char));
        assert!(!nl_smuggled.contains("secret123456"));
        assert!(nl_smuggled.contains("[REDACTED:secret]"));

        for (sample, leak) in [
            ("sk-\x1b[31msecret123456", "secret123456"),
            ("Bea\x1b[31mrer tok_ansi_123", "tok_ansi_123"),
            ("pass\x1b[0mword=hunter_ansi", "hunter_ansi"),
            ("SRX-PQC-\x1b(BSK1:nf_canary", "nf_canary"),
            ("SRX-PQC-\x1b]0;SK1:osc_canary", "osc_canary"),
            ("\x1b]0;sk_\u{200B}live_osc_canary\x07", "osc_canary"),
            ("\x1b_SRX-PQC-\u{009B}31mSK1:apc_canary\x1b\\", "apc_canary"),
            ("\x1bSRX-PQC-\u{200B}SK1:esc_canary", "esc_canary"),
        ] {
            let clean = sanitize_bounded_ui_text(sample, 256);
            assert!(!clean.chars().any(is_unsafe_ui_char));
            assert!(!clean.contains("[31m"), "CSI params leaked in: {clean:?}");
            assert!(!clean.contains(leak), "leaked {leak:?} in: {clean:?}");
            assert!(
                clean.contains("[REDACTED:secret]"),
                "missing redaction for {sample:?}: {clean:?}"
            );
        }
    }

    #[test]
    fn sanitize_bounded_ui_text_blocks_bare_csi_hyphen_colon_pem_and_semicolon_bypasses() {
        for (label, raw, leak) in [
            ("bare CSI split ghp", "gh\x1b[p_barecsi456", "barecsi456"),
            ("C1 CSI split ghp", "gh\u{009B}p_c1split789", "c1split789"),
            ("CSI hyphen sk-ant", "sk\x1b[-ant-secret789", "secret789"),
            (
                "C1 CSI hyphen sk-ant",
                "sk\u{009B}-ant-secret789",
                "secret789",
            ),
            ("CSI hyphen sk-proj", "sk\x1b[-proj-secret789", "secret789"),
            (
                "CSI hyphen SRX-SECRET",
                "SRX\x1b[-SECRET:topsecret",
                "topsecret",
            ),
            (
                "CSI colon SRX-SECRET",
                "SRX-SECRET\x1b[:topsecret",
                "topsecret",
            ),
            (
                "CSI before PEM header",
                "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_secret_body\n-----END PRIVATE KEY-----",
                "MIIE_secret_body",
            ),
            (
                "inner CSI semicolon ghp",
                "ghp_abc\x1b[31;1mdef999",
                "def999",
            ),
            (
                "inner CSI semicolon Bearer",
                "Bearer \x1b[31;1mtok_xyz888",
                "tok_xyz888",
            ),
            (
                "unterminated CSI prefix before secret",
                "\x1b[31;ghp_csi_tail777",
                "csi_tail777",
            ),
        ] {
            let clean = sanitize_bounded_ui_text(raw, 256);
            assert!(!clean.chars().any(is_unsafe_ui_char), "{label}: {clean:?}");
            assert!(!clean.contains(leak), "{label}: leaked {leak} in {clean:?}");
            assert!(!clean.contains("1m"), "{label}: leaked 1m in {clean:?}");
            assert!(
                !clean.contains("PRIVATE KEY"),
                "{label}: leaked PEM header in {clean:?}"
            );
            assert!(
                clean.contains("[REDACTED:secret]"),
                "{label}: missing redaction in {clean:?}"
            );
        }

        assert_eq!(
            sanitize_bounded_ui_text(
                "\x1b[31merr: ghp_plain111 and gh\x1b[p_split222\x1b[0m",
                256
            ),
            "err: [REDACTED:secret] and [REDACTED:secret]"
        );
        assert_eq!(
            sanitize_bounded_ui_text("\x1b[H\x1b[2J\x1b[31mhello\x1b[0m", 256),
            "hello"
        );
        assert_eq!(
            sanitize_bounded_ui_text("\x1b[?25lready\x1b[?25h", 256),
            "ready"
        );
        assert_eq!(
            sanitize_bounded_ui_text("plain \x1b(Btext\x1b[31m ok\x1b[0m", 256),
            "plain text ok"
        );
    }

    #[test]
    fn sanitize_bounded_ui_text_closes_invisible_and_c1_osc_truncation_bypasses() {
        for (label, raw, leak) in [
            (
                "ZWSP inside ghp token tail",
                "err: ghp_abcd\u{200B}ef999",
                "ef999",
            ),
            (
                "BiDi inside sk- token tail",
                "err: sk-proj-abcd\u{202E}ef999",
                "ef999",
            ),
            (
                "C1 OSC inside Bearer token",
                "err: Bearer \u{009D}0;tok_c1osc888",
                "tok_c1osc888",
            ),
            (
                "C1 OSC inside SRX secret",
                "err: SRX-SECRET:abc\u{009D}0;def999",
                "def999",
            ),
            (
                "ZWSP inside JWT signature tail",
                "err: eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0.sig\u{200B}tail999",
                "tail999",
            ),
        ] {
            let clean = sanitize_bounded_ui_text(raw, 256);
            assert!(!clean.chars().any(is_unsafe_ui_char), "{label}: {clean:?}");
            assert!(!clean.contains(leak), "{label}: leaked {leak} in {clean:?}");
            assert!(
                clean.contains("[REDACTED:secret]"),
                "{label}: missing redaction in {clean:?}"
            );
        }

        let multi_line = "Bearer tok_line1\nAuthorization: hdr_line2";
        let clean_ml = sanitize_bounded_ui_text(multi_line, 256);
        assert!(!clean_ml.contains("tok_line1"));
        assert!(!clean_ml.contains("hdr_line2"));
        assert_eq!(clean_ml.matches("[REDACTED:secret]").count(), 2);
    }

    #[test]
    fn sanitize_bounded_ui_text_blocks_combined_csi_semicolon_and_unterminated_tail() {
        for (label, raw, leaks) in [
            (
                "ghp inner semicolon CSI + CSI tail",
                "ghp_abc\x1b[31;1mm41semi \x1b[31;ghp_m41tail",
                &["m41semi", "m41tail"][..],
            ),
            (
                "SRX-SECRET inner semicolon CSI + CSI tail",
                "SRX-SECRET:abc\x1b[31;1mm41srx \x1b[31;ghp_m41tail2",
                &["m41srx", "m41tail2"][..],
            ),
            (
                "Bearer inner semicolon CSI + CSI tail",
                "Bearer abc\x1b[31;1mm41b \x1b[31;ghp_m41tail3",
                &["m41b", "m41tail3"][..],
            ),
            (
                "password= inner semicolon CSI + CSI tail",
                "password=abc\x1b[31;1mm41pw \x1b[31;ghp_m41tail4",
                &["m41pw", "m41tail4"][..],
            ),
            (
                "Authorization inner semicolon CSI + CSI tail",
                "Authorization: tok\x1b[31;1mm41auth \x1b[31;ghp_m41tail5",
                &["m41auth", "m41tail5"][..],
            ),
        ] {
            let clean = sanitize_bounded_ui_text(raw, 256);
            assert!(
                !clean.chars().any(is_unsafe_ui_char),
                "{label}: unsafe char in {clean:?}"
            );
            assert!(
                !clean.contains("[31"),
                "{label}: leaked CSI fragment in {clean:?}"
            );
            for leak in leaks {
                assert!(!clean.contains(leak), "{label}: leaked {leak} in {clean:?}");
            }
            assert!(
                clean.contains("[REDACTED:secret]"),
                "{label}: missing redaction marker in {clean:?}"
            );
        }
    }
}
