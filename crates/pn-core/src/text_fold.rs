//! Zero-dependency, zero-allocation Unicode scalar folding for search and filtering.
//!
//! Static lookup tables (`LATIN1_FOLD` and `LATIN_EXT_A_FOLD`) occupy `192 B` of `.rodata`,
//! well below the `1.5 KiB` `Target` budget.

/// Latin-1 Supplement (`U+00C0..=U+00FF`) lowercase ASCII base-letter table (`64 B`).
///
/// Entries equal to `0` are either unmapped punctuation (`×`, `÷`) or multi-char ligatures
/// dispatched before this table (`Æ`, `æ`, `ß`, `Þ`, `þ`).
#[rustfmt::skip]
const LATIN1_FOLD: [u8; 64] = [
    // U+00C0..=U+00CF: À Á Â Ã Ä Å Æ Ç È É Ê Ë Ì Í Î Ï
    b'a', b'a', b'a', b'a', b'a', b'a', 0,    b'c',
    b'e', b'e', b'e', b'e', b'i', b'i', b'i', b'i',
    // U+00D0..=U+00DF: Ð Ñ Ò Ó Ô Õ Ö × Ø Ù Ú Û Ü Ý Þ ß
    b'd', b'n', b'o', b'o', b'o', b'o', b'o', 0,
    b'o', b'u', b'u', b'u', b'u', b'y', 0,    0,
    // U+00E0..=U+00EF: à á â ã ä å æ ç è é ê ë ì í î ï
    b'a', b'a', b'a', b'a', b'a', b'a', 0,    b'c',
    b'e', b'e', b'e', b'e', b'i', b'i', b'i', b'i',
    // U+00F0..=U+00FF: ð ñ ò ó ô õ ö ÷ ø ù ú û ü ý þ ÿ
    b'd', b'n', b'o', b'o', b'o', b'o', b'o', 0,
    b'o', b'u', b'u', b'u', b'u', b'y', 0,    b'y',
];

/// Latin Extended-A (`U+0100..=U+017F`) lowercase ASCII base-letter table (`128 B`).
///
/// Entries equal to `0` are multi-char ligatures dispatched before this table (`Ĳ`, `ĳ`, `Œ`, `œ`)
/// or non-letter marks. Includes Turkish `İ` (`U+0130 -> 'i'`) and `ı` (`U+0131 -> 'i'`).
#[rustfmt::skip]
const LATIN_EXT_A_FOLD: [u8; 128] = [
    // U+0100..=U+010F: Ā ā Ă ă Ą ą Ć ć Ĉ ĉ Ċ ċ Č č Ď ď
    b'a', b'a', b'a', b'a', b'a', b'a', b'c', b'c',
    b'c', b'c', b'c', b'c', b'c', b'c', b'd', b'd',
    // U+0110..=U+011F: Đ đ Ē ē Ĕ ĕ Ė ė Ę ę Ě ě Ĝ ĝ Ğ ğ
    b'd', b'd', b'e', b'e', b'e', b'e', b'e', b'e',
    b'e', b'e', b'e', b'e', b'g', b'g', b'g', b'g',
    // U+0120..=U+012F: Ġ ġ Ģ ģ Ĥ ĥ Ħ ħ Ĩ ĩ Ī ī Ĭ ĭ Į į
    b'g', b'g', b'g', b'g', b'h', b'h', b'h', b'h',
    b'i', b'i', b'i', b'i', b'i', b'i', b'i', b'i',
    // U+0130..=U+013F: İ ı Ĳ ĳ Ĵ ĵ Ķ ķ ĸ Ĺ ĺ Ļ ļ Ľ ľ Ŀ
    b'i', b'i', 0,    0,    b'j', b'j', b'k', b'k',
    b'k', b'l', b'l', b'l', b'l', b'l', b'l', b'l',
    // U+0140..=U+014F: ŀ Ł ł Ń ń Ņ ņ Ň ň ŉ Ŋ ŋ Ō ō Ŏ ŏ
    b'l', b'l', b'l', b'n', b'n', b'n', b'n', b'n',
    b'n', b'n', b'n', b'n', b'o', b'o', b'o', b'o',
    // U+0150..=U+015F: Ő ő Œ œ Ŕ ŕ Ŗ ŗ Ř ř Ś ś Ŝ ŝ Ş ş
    b'o', b'o', 0,    0,    b'r', b'r', b'r', b'r',
    b'r', b'r', b's', b's', b's', b's', b's', b's',
    // U+0160..=U+016F: Š š Ţ ţ Ť ť Ŧ ŧ Ũ ũ Ū ū Ŭ ŭ Ů ů
    b's', b's', b't', b't', b't', b't', b't', b't',
    b'u', b'u', b'u', b'u', b'u', b'u', b'u', b'u',
    // U+0170..=U+017F: Ű ű Ų ų Ŵ ŵ Ŷ ŷ Ÿ Ź ź Ż ż Ž ž ſ
    b'u', b'u', b'u', b'u', b'w', b'w', b'y', b'y',
    b'y', b'z', b'z', b'z', b'z', b'z', b'z', b's',
];

#[inline]
const fn is_combining_mark(code: u32) -> bool {
    matches!(
        code,
        0x0300..=0x036F
            | 0x1AB0..=0x1AFF
            | 0x1DC0..=0x1DFF
            | 0x20D0..=0x20FF
            | 0xFE20..=0xFE2F
    )
}

/// Folds one Unicode scalar into up to three lowercase base scalars with zero allocations.
///
/// Combining diacritical marks return count `0`. Dispatches all `15` Latin ligatures
/// (`11` lowercase and `4` uppercase) plus Icelandic thorn (`Þ`/`þ`) before byte-table lookup.
#[must_use]
pub const fn fold_char(ch: char) -> ([char; 3], u8) {
    if ch.is_ascii() {
        return ([ch.to_ascii_lowercase(), '\0', '\0'], 1);
    }
    let code = ch as u32;
    if is_combining_mark(code) {
        return (['\0', '\0', '\0'], 0);
    }
    match ch {
        'ß' | 'ẞ' => return (['s', 's', '\0'], 2),
        'æ' | 'Æ' => return (['a', 'e', '\0'], 2),
        'ĳ' | 'Ĳ' => return (['i', 'j', '\0'], 2),
        'œ' | 'Œ' => return (['o', 'e', '\0'], 2),
        'ﬀ' => return (['f', 'f', '\0'], 2),
        'ﬁ' => return (['f', 'i', '\0'], 2),
        'ﬂ' => return (['f', 'l', '\0'], 2),
        'ﬃ' => return (['f', 'f', 'i'], 3),
        'ﬄ' => return (['f', 'f', 'l'], 3),
        'ﬅ' | 'ﬆ' => return (['s', 't', '\0'], 2),
        'Þ' | 'þ' => return (['t', 'h', '\0'], 2),
        _ => {}
    }
    if code >= 0x00C0 && code <= 0x00FF {
        let mapped = LATIN1_FOLD[(code - 0x00C0) as usize];
        if mapped != 0 {
            return ([mapped as char, '\0', '\0'], 1);
        }
    } else if code >= 0x0100 && code <= 0x017F {
        let mapped = LATIN_EXT_A_FOLD[(code - 0x0100) as usize];
        if mapped != 0 {
            return ([mapped as char, '\0', '\0'], 1);
        }
    }
    ([ch, '\0', '\0'], 1)
}

#[inline]
fn next_folded(
    chars: &mut core::str::Chars<'_>,
    pending: &mut [char; 3],
    pos: &mut u8,
    len: &mut u8,
) -> Option<char> {
    loop {
        if *pos < *len {
            let ch = pending[*pos as usize];
            *pos += 1;
            return Some(ch);
        }
        let raw = chars.next()?;
        let (buf, count) = fold_char(raw);
        if count == 0 {
            continue;
        }
        *pending = buf;
        *pos = 1;
        *len = count;
        return Some(buf[0]);
    }
}

/// Checks whether `haystack` contains `needle` under [`fold_char`] with zero heap allocations.
#[must_use]
pub fn folded_contains(haystack: &str, needle: &str) -> bool {
    let mut probe_chars = needle.chars();
    let mut probe_buf = ['\0'; 3];
    let (mut probe_pos, mut probe_len) = (0u8, 0u8);
    let Some(first_needle) = next_folded(
        &mut probe_chars,
        &mut probe_buf,
        &mut probe_pos,
        &mut probe_len,
    ) else {
        return true;
    };

    let mut hay_chars = haystack.chars();
    let mut hay_buf = ['\0'; 3];
    let (mut hay_pos, mut hay_len) = (0u8, 0u8);
    while let Some(hc) = next_folded(&mut hay_chars, &mut hay_buf, &mut hay_pos, &mut hay_len) {
        if hc != first_needle {
            continue;
        }
        let mut h_sub = hay_chars.clone();
        let (mut h_buf, mut h_pos, mut h_len) = (hay_buf, hay_pos, hay_len);
        let mut n_sub = probe_chars.clone();
        let (mut n_buf, mut n_pos, mut n_len) = (probe_buf, probe_pos, probe_len);
        let mut matched = true;
        while let Some(nc) = next_folded(&mut n_sub, &mut n_buf, &mut n_pos, &mut n_len) {
            match next_folded(&mut h_sub, &mut h_buf, &mut h_pos, &mut h_len) {
                Some(h_next) if h_next == nc => {}
                _ => {
                    matched = false;
                    break;
                }
            }
        }
        if matched {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fold_to_string(input: &str) -> String {
        let mut out = String::new();
        for ch in input.chars() {
            let (buf, count) = fold_char(ch);
            for &c in &buf[..usize::from(count)] {
                out.push(c);
            }
        }
        out
    }

    #[test]
    fn static_tables_stay_well_under_1536_bytes() {
        let bytes =
            core::mem::size_of_val(&LATIN1_FOLD) + core::mem::size_of_val(&LATIN_EXT_A_FOLD);
        assert_eq!(bytes, 192);
        assert!(bytes < 1_536);
    }

    #[test]
    fn ascii_and_combining_marks_fold_deterministically() {
        for b in 0u8..=127u8 {
            let ch = b as char;
            let (buf, len) = fold_char(ch);
            assert_eq!(len, 1);
            assert_eq!(buf[0], ch.to_ascii_lowercase());
        }
        assert_eq!(fold_to_string("e\u{0301}"), "e");
        assert_eq!(fold_to_string("A\u{1AB0}\u{1DC0}\u{20D0}\u{FE20}"), "a");
    }

    #[test]
    fn all_15_ligatures_thorn_turkish_and_special_letters_fold() {
        let cases = [
            ("ß", "ss"),
            ("ẞ", "ss"),
            ("æ", "ae"),
            ("Æ", "ae"),
            ("ĳ", "ij"),
            ("Ĳ", "ij"),
            ("œ", "oe"),
            ("Œ", "oe"),
            ("ﬀ", "ff"),
            ("ﬁ", "fi"),
            ("ﬂ", "fl"),
            ("ﬃ", "ffi"),
            ("ﬄ", "ffl"),
            ("ﬅ", "st"),
            ("ﬆ", "st"),
            ("Þ", "th"),
            ("þ", "th"),
            ("İ", "i"),
            ("ı", "i"),
            ("Øø", "oo"),
            ("Ðð", "dd"),
            ("Łł", "ll"),
            ("Đđ", "dd"),
            ("Café", "cafe"),
            ("Straße", "strasse"),
            ("ﬁle", "file"),
            ("İstanbul", "istanbul"),
        ];
        for (input, expected) in cases {
            assert_eq!(fold_to_string(input), expected, "input={input}");
        }
        assert_eq!(fold_char('×'), (['×', '\0', '\0'], 1));
        assert_eq!(fold_char('÷'), (['÷', '\0', '\0'], 1));
    }

    #[test]
    fn folded_contains_matches_diacritics_and_ligatures() {
        assert!(folded_contains("Café Menu", "cafe"));
        assert!(folded_contains("Straße", "STRASSE"));
        assert!(folded_contains("open ﬁle", "file"));
        assert!(folded_contains("İstanbul", "istanbul"));
        assert!(folded_contains("anything", "\u{0301}"));
        assert!(folded_contains("abc", ""));
        assert!(!folded_contains("abc", "abcd"));
        assert!(!folded_contains("Straße", "strase"));
        assert!(folded_contains("ﬃ", "fi"));
    }
}
