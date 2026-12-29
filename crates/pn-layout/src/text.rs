//! Typed text offsets, complex-script line promotion, cell wrapping, and `O(log N)` [`HeightIndex`].

use core::ops::Range;

/// UTF-8 byte offset within a string slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteOffset(pub usize);

/// Unicode scalar value (`char`) offset within a string slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CharOffset(pub usize);

/// UTF-16 code-unit offset for `AccessKit` / platform IME bridges.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Utf16UnitOffset(pub usize);

/// Converts a UTF-8 byte boundary offset into a [`CharOffset`].
#[must_use]
pub fn byte_to_char_offset(text: &str, byte: ByteOffset) -> Option<CharOffset> {
    if !text.is_char_boundary(byte.0) {
        return None;
    }
    Some(CharOffset(text[..byte.0].chars().count()))
}

/// Converts a [`CharOffset`] into a UTF-8 [`ByteOffset`].
#[must_use]
pub fn char_to_byte_offset(text: &str, ch: CharOffset) -> Option<ByteOffset> {
    if ch.0 == 0 {
        return Some(ByteOffset(0));
    }
    let mut count = 0usize;
    for (idx, _) in text.char_indices() {
        if count == ch.0 {
            return Some(ByteOffset(idx));
        }
        count += 1;
    }
    if count == ch.0 {
        Some(ByteOffset(text.len()))
    } else {
        None
    }
}

/// Converts a UTF-8 byte boundary offset into a [`Utf16UnitOffset`].
#[must_use]
pub fn byte_to_utf16_offset(text: &str, byte: ByteOffset) -> Option<Utf16UnitOffset> {
    if !text.is_char_boundary(byte.0) {
        return None;
    }
    let units = text[..byte.0].chars().map(char::len_utf16).sum();
    Some(Utf16UnitOffset(units))
}

/// Converts a [`Utf16UnitOffset`] into a [`ByteOffset`], rejecting mid-surrogate positions.
#[must_use]
pub fn utf16_to_byte_offset(text: &str, u16_off: Utf16UnitOffset) -> Option<ByteOffset> {
    let mut units = 0usize;
    for (idx, ch) in text.char_indices() {
        if units == u16_off.0 {
            return Some(ByteOffset(idx));
        }
        units = units.saturating_add(ch.len_utf16());
        if units > u16_off.0 {
            return None;
        }
    }
    if units == u16_off.0 {
        Some(ByteOffset(text.len()))
    } else {
        None
    }
}

/// Rendering path chosen per line (`design/renderer.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineRenderPath {
    /// Fast instanced monospace `GlyphGrid`.
    MonospaceGlyphGrid,
    /// Memoized complex shaping path for BiDi, CJK, combining marks, or ZWJ emoji.
    ShapedComplex,
}

const fn is_zero_width_format(code: u32) -> bool {
    matches!(
        code,
        0x00AD // Soft hyphen
        | 0x0300..=0x036F // Combining diacritical marks
        | 0x0600..=0x0605 // Arabic number/format marks
        | 0x061C // Arabic letter mark
        | 0x06DD // Arabic end of ayah
        | 0x070F // Syriac abbreviation mark
        | 0x0890..=0x0891 // Arabic pound/piastre format marks
        | 0x08E2 // Arabic disputed end of ayah
        | 0x115F..=0x1160 // Hangul fillers
        | 0x17B4..=0x17B5 // Khmer vowel inherent aq/aa
        | 0x180B..=0x180E // Mongolian free variation selectors & vowel separator
        | 0x1AB0..=0x1AFF // Combining diacritical marks extended
        | 0x1DC0..=0x1DFF // Combining diacritical marks supplement
        | 0x200B..=0x200F // ZWSP, ZWNJ, ZWJ, LRM, RLM
        | 0x2028..=0x202E // Line/paragraph separators and BiDi embedding/override
        | 0x2060..=0x206F // Word joiner, invisible ops, BiDi isolates, deprecated format controls
        | 0x20D0..=0x20FF // Combining diacritical marks for symbols
        | 0x3164 // Hangul filler
        | 0xFE00..=0xFE0F // Variation selectors
        | 0xFE20..=0xFE2F // Combining half marks
        | 0xFEFF // Zero-width no-break space / BOM
        | 0xFFA0 // Halfwidth Hangul filler
        | 0xFFF9..=0xFFFB // Interlinear annotation anchors
        | 0x1BCA0..=0x1BCA3 // Shorthand format controls
        | 0x1D173..=0x1D17A // Musical symbol scoping controls
        | 0xE0000..=0xE01EF // Unicode tags & variation selectors supplement
    )
}

/// Classifies a line into fast monospace grid or complex shaped layout.
#[must_use]
pub fn classify_line(line: &str) -> LineRenderPath {
    for ch in line.chars() {
        let code = ch as u32;
        let is_complex = is_zero_width_format(code)
            || matches!(
                code,
                0x0590..=0x08FF // Hebrew, Arabic, Syriac, Thaana, etc. (BiDi RTL)
                | 0x0900..=0x109F // Indic, Thai, Lao, Tibetan, Myanmar
                | 0x1780..=0x17FF // Khmer
                | 0x2E80..=0x9FFF // CJK radicals, Kana, Han
                | 0xAC00..=0xD7AF // Hangul syllables
                | 0xF900..=0xFAFF // CJK compatibility ideographs
                | 0xFB1D..=0xFEFF // Presentation forms / RTL
                | 0xFF01..=0xFF60 // Fullwidth forms
                | 0x1F000..=0x3FFFD // Supplementary emoji, symbols, and CJK Ext B-I
            );
        if is_complex {
            return LineRenderPath::ShapedComplex;
        }
    }
    LineRenderPath::MonospaceGlyphGrid
}

/// Computes terminal cell advance width (`0`, `1`, or `2`) for one Unicode scalar value.
#[must_use]
pub fn display_cell_width(ch: char) -> u32 {
    let code = ch as u32;
    if ch.is_control() || is_zero_width_format(code) {
        0
    } else if matches!(
        code,
        0x1100..=0x115E
            | 0x2329..=0x232A
            | 0x2E80..=0x9FFF
            | 0xAC00..=0xD7AF
            | 0xF900..=0xFAFF
            | 0xFF01..=0xFF60
            | 0x1F000..=0x3FFFD
    ) {
        2
    } else {
        1
    }
}

/// Wraps `line` into non-overlapping UTF-8 `(start_byte, end_byte)` spans within `max_cols`.
#[must_use]
pub fn wrap_line_cells(line: &str, max_cols: u32) -> Vec<(usize, usize)> {
    if line.is_empty() {
        return vec![(0, 0)];
    }
    let cap = max_cols.max(1);
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut col = 0u32;

    for (idx, ch) in line.char_indices() {
        let w = display_cell_width(ch);
        if w > 0 && col > 0 && col.saturating_add(w) > cap {
            out.push((start, idx));
            start = idx;
            col = 0;
        }
        col = col.saturating_add(w);
    }
    out.push((start, line.len()));
    out
}

/// Hard upper bound on lines indexed by [`HeightIndex::from_line_heights`].
pub const MAX_HEIGHT_INDEX_LINES: usize = 1_000_000;

/// Prefix-sum line height index supporting `O(log N)` scroll-to-line lookup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeightIndex {
    prefix: Vec<u32>,
}

impl HeightIndex {
    /// Builds a prefix-sum index from per-line pixel heights (capped at [`MAX_HEIGHT_INDEX_LINES`]).
    #[must_use]
    pub fn from_line_heights(heights: &[u32]) -> Self {
        let len = heights.len().min(MAX_HEIGHT_INDEX_LINES);
        let mut prefix = Vec::with_capacity(len.saturating_add(1));
        prefix.push(0);
        let mut sum = 0u32;
        for &h in &heights[..len] {
            sum = sum.saturating_add(h);
            prefix.push(sum);
        }
        Self { prefix }
    }

    /// Returns total indexed line count.
    #[must_use]
    pub fn line_count(&self) -> usize {
        self.prefix.len().saturating_sub(1)
    }

    /// Returns total virtual document height in pixels.
    #[must_use]
    pub fn total_height_px(&self) -> u32 {
        self.prefix.last().copied().unwrap_or(0)
    }

    /// Returns the starting pixel `y` offset of `line`.
    #[must_use]
    pub fn y_of_line(&self, line: usize) -> Option<u32> {
        if line >= self.line_count() {
            return None;
        }
        self.prefix.get(line).copied()
    }

    /// Finds `(line_idx, offset_within_line)` at pixel `y_px` in `O(log N)` time.
    #[must_use]
    pub fn line_at_y(&self, y_px: u32) -> Option<(usize, u32)> {
        let n = self.line_count();
        if n == 0 || y_px >= self.total_height_px() {
            return None;
        }
        let mut lo = 0usize;
        let mut hi = n;
        while lo + 1 < hi {
            let mid = lo + (hi - lo) / 2;
            if self.prefix[mid] <= y_px {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        while lo < n && self.prefix[lo + 1] <= y_px {
            lo += 1;
        }
        Some((lo, y_px.saturating_sub(self.prefix[lo])))
    }

    /// Computes the half-open range of lines overlapping `[scroll_y_px, scroll_y_px + viewport_h_px)`.
    #[must_use]
    pub fn visible_range(&self, scroll_y_px: u32, viewport_h_px: u32) -> Range<usize> {
        let n = self.line_count();
        let total = self.total_height_px();
        if n == 0 || viewport_h_px == 0 || scroll_y_px >= total {
            return 0..0;
        }
        let start = self.line_at_y(scroll_y_px).map_or(n, |(idx, _)| idx);
        let end_excl = u64::from(scroll_y_px) + u64::from(viewport_h_px);
        let end = if end_excl >= u64::from(total) {
            n
        } else {
            let end_y = (end_excl - 1) as u32;
            self.line_at_y(end_y)
                .map_or(n, |(idx, _)| idx.saturating_add(1).min(n))
        };
        start..end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_width_bidi_invisibles_and_tags_have_zero_width_and_promote_shaping() {
        for ch in [
            '\u{061C}',
            '\u{200B}',
            '\u{200E}',
            '\u{202E}',
            '\u{2060}',
            '\u{2066}',
            '\u{FE0F}',
            '\u{FEFF}',
            '\u{E0001}',
        ] {
            assert_eq!(display_cell_width(ch), 0, "char U+{:04X}", ch as u32);
            let s = format!("a{ch}b");
            assert_eq!(classify_line(&s), LineRenderPath::ShapedComplex);
        }
        assert_eq!(display_cell_width('😀'), 2);
        assert_eq!(
            classify_line("plain ascii"),
            LineRenderPath::MonospaceGlyphGrid
        );
    }

    #[test]
    fn height_index_visible_range_handles_u32_max_viewport_and_saturated_heights() {
        let idx = HeightIndex::from_line_heights(&[u32::MAX / 2, u32::MAX / 2, 100]);
        assert_eq!(idx.visible_range(0, u32::MAX), 0..3);
        assert_eq!(idx.visible_range(u32::MAX, 10), 0..0);
    }

    #[test]
    fn wrap_keeps_combining_marks_and_variation_selectors_with_wide_base() {
        let cjk_comb = "漢\u{0301}a";
        let spans = wrap_line_cells(cjk_comb, 1);
        let parts: Vec<&str> = spans.into_iter().map(|(s, e)| &cjk_comb[s..e]).collect();
        assert_eq!(parts, vec!["漢\u{0301}", "a"]);

        let emoji_vs = "😀\u{FE0F}b";
        let vs_spans = wrap_line_cells(emoji_vs, 1);
        let vs_parts: Vec<&str> = vs_spans.into_iter().map(|(s, e)| &emoji_vs[s..e]).collect();
        assert_eq!(vs_parts, vec!["😀\u{FE0F}", "b"]);
    }

    #[test]
    fn extended_zero_width_indic_scripts_and_supplementary_widths() {
        for zw in [
            '\u{00AD}', '\u{115F}', '\u{17B4}', '\u{180E}', '\u{1AB0}', '\u{1DC0}', '\u{2028}',
            '\u{2029}', '\u{2064}', '\u{206A}', '\u{20D0}', '\u{3164}', '\u{FE20}', '\u{FFA0}',
        ] {
            assert_eq!(display_cell_width(zw), 0, "char U+{:04X}", zw as u32);
            let s = format!("a{zw}b");
            assert_eq!(classify_line(&s), LineRenderPath::ShapedComplex);
        }

        for complex in ["शर्भ", "สวัสดี", "ខ្មែរ"] {
            assert_eq!(classify_line(complex), LineRenderPath::ShapedComplex);
        }

        assert_eq!(display_cell_width('\u{1100}'), 2);
        assert_eq!(display_cell_width('\u{20000}'), 2);
        assert_eq!(display_cell_width('\u{F0000}'), 1);
    }

    #[test]
    fn height_index_caps_input_slice_at_max_lines() {
        let oversized = vec![16u32; MAX_HEIGHT_INDEX_LINES + 32];
        let idx = HeightIndex::from_line_heights(&oversized);
        assert_eq!(idx.line_count(), MAX_HEIGHT_INDEX_LINES);
        assert_eq!(idx.total_height_px(), (MAX_HEIGHT_INDEX_LINES as u32) * 16);
    }

    #[test]
    fn m26_pn_assure_03_invisible_formats_are_zero_width_and_complex() {
        for ch in [
            '\u{0600}',
            '\u{06DD}',
            '\u{070F}',
            '\u{0890}',
            '\u{08E2}',
            '\u{180B}',
            '\u{FFF9}',
            '\u{1BCA0}',
            '\u{1D173}',
        ] {
            assert_eq!(display_cell_width(ch), 0, "char U+{:04X}", ch as u32);
            let s = format!("a{ch}b");
            assert_eq!(
                classify_line(&s),
                LineRenderPath::ShapedComplex,
                "char U+{:04X}",
                ch as u32
            );
        }
    }
}
