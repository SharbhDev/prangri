//! Shared `INV-GUI-02` UI text sanitization predicates.

/// Reports whether `c` is a disallowed control, BiDi override, invisible format, or Unicode Tag char.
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
            | '\u{061C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{E0000}'..='\u{E007F}'
    )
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
}
