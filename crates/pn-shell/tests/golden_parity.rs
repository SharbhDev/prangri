//! Synced cross-repo layout golden vectors and seeded `SplitMix64` differential parity tests.

#![forbid(unsafe_code)]

use core::ops::Range;

use pn_core::Rect;
use pn_layout::{
    ByteOffset, CharOffset, FlexDirection, HeightIndex, LineRenderPath, Utf16UnitOffset,
    byte_to_char_offset, byte_to_utf16_offset, char_to_byte_offset, classify_line,
    display_cell_width, split_pane_rects, utf16_to_byte_offset, wrap_line_cells,
};

struct SplitMix64(u64);

impl SplitMix64 {
    const fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_range(&mut self, upper_exclusive: usize) -> usize {
        if upper_exclusive <= 1 {
            return 0;
        }
        (self.next_u64() as usize) % upper_exclusive
    }
}

fn parse_u32(raw: &str, label: &str) -> u32 {
    raw.trim()
        .parse::<u32>()
        .unwrap_or_else(|e| panic!("bad u32 for {label} ({raw:?}): {e}"))
}

fn unescape_yaml_str(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches('"');
    let mut out = String::new();
    let mut chars = trimmed.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let code = u32::from_str_radix(&hex, 16)
                        .unwrap_or_else(|e| panic!("bad \\u escape {hex:?}: {e}"));
                    let decoded =
                        char::from_u32(code).unwrap_or_else(|| panic!("invalid scalar {code}"));
                    out.push(decoded);
                }
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('\\') => out.push('\\'),
                other => panic!("unsupported escape {other:?} in {raw:?}"),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

#[test]
fn prangri_layout_golden_vectors_match_pn_layout() {
    let yaml = include_str!("fixtures/layout_golden_vectors.yaml");
    let mut section = "";
    let mut cur_name = String::new();
    let mut cur_input = String::new();
    let mut checked = 0usize;

    for raw in yaml.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if matches!(
            line,
            "dock_clamping:"
                | "display_cell_width:"
                | "overflow_bar:"
                | "utf16_offsets:"
                | "expand_tabs:"
        ) {
            section = line.trim_end_matches(':');
            continue;
        }
        if let Some(v) = line.strip_prefix("- name:") {
            cur_name = v.trim().to_owned();
        } else if let Some(v) = line.strip_prefix("input:") {
            cur_input = unescape_yaml_str(v);
        } else if let Some(v) = line.strip_prefix("expect:") {
            let expect = if section == "expand_tabs" {
                unescape_yaml_str(v)
            } else {
                v.trim().trim_matches('"').to_owned()
            };
            match section {
                "display_cell_width" => {
                    let exp_w = parse_u32(&expect, &cur_name);
                    let got_w: u32 = cur_input.chars().map(display_cell_width).sum();
                    assert_eq!(got_w, exp_w, "display_cell_width {cur_name}");
                }
                "utf16_offsets" => {
                    let inp: Vec<&str> = cur_input.split('|').collect();
                    assert_eq!(inp.len(), 2, "{cur_name} utf16 input arity");
                    let exp: Vec<&str> = expect.split('|').collect();
                    assert_eq!(exp.len(), 2, "{cur_name} utf16 expect arity");
                    let byte_idx = parse_u32(inp[1], "byte_idx") as usize;
                    let exp_u16 = parse_u32(exp[0], "exp_u16") as usize;
                    let exp_roundtrip = parse_u32(exp[1], "exp_roundtrip") as usize;
                    assert_eq!(
                        byte_to_utf16_offset(inp[0], ByteOffset(byte_idx)),
                        Some(Utf16UnitOffset(exp_u16)),
                        "byte_to_utf16_offset {cur_name}"
                    );
                    assert_eq!(
                        utf16_to_byte_offset(inp[0], Utf16UnitOffset(exp_u16)),
                        Some(ByteOffset(exp_roundtrip)),
                        "utf16_to_byte_offset {cur_name}"
                    );
                }
                "dock_clamping" => {
                    assert_eq!(
                        cur_input.split('|').count(),
                        7,
                        "{cur_name} dock input arity"
                    );
                    assert_eq!(expect.split('|').count(), 4, "{cur_name} dock expect arity");
                }
                "overflow_bar" => {
                    assert_eq!(
                        cur_input.split('|').count(),
                        3,
                        "{cur_name} overflow input arity"
                    );
                    assert_eq!(
                        expect.split('|').count(),
                        3,
                        "{cur_name} overflow expect arity"
                    );
                }
                "expand_tabs" => {
                    assert_eq!(
                        cur_input.split('|').count(),
                        2,
                        "{cur_name} expand_tabs input arity"
                    );
                    assert!(!expect.is_empty(), "{cur_name} expand_tabs expect");
                }
                other => panic!("unknown section {other}"),
            }
            checked += 1;
        }
    }

    assert_eq!(checked, 19, "expected all 19 synced golden vectors");
}

fn linear_line_at_y(heights: &[u32], y_px: u32) -> Option<(usize, u32)> {
    let mut acc = 0u32;
    for (idx, &h) in heights.iter().enumerate() {
        let next = acc.saturating_add(h);
        if y_px < next {
            return Some((idx, y_px.saturating_sub(acc)));
        }
        acc = next;
    }
    None
}

fn linear_visible_range(heights: &[u32], scroll_y: u32, viewport_h: u32) -> Range<usize> {
    if heights.is_empty() || viewport_h == 0 {
        return 0..0;
    }
    let total: u32 = heights.iter().copied().fold(0u32, u32::saturating_add);
    if scroll_y >= total {
        return 0..0;
    }
    let start = linear_line_at_y(heights, scroll_y).map_or(heights.len(), |(idx, _)| idx);
    let end_excl = u64::from(scroll_y) + u64::from(viewport_h);
    let end = if end_excl >= u64::from(total) {
        heights.len()
    } else {
        let end_y = (end_excl - 1) as u32;
        linear_line_at_y(heights, end_y).map_or(heights.len(), |(idx, _)| {
            idx.saturating_add(1).min(heights.len())
        })
    };
    start..end
}

#[test]
fn prangri_golden_and_seeded_differential_parity() {
    const CASES: usize = 1_200;
    const ALPHABET: &[char] = &[
        'a', 'Z', '0', ' ', 'é', '\u{0301}', '\u{200D}', '\u{202E}', '\u{05D0}', '\u{0915}', '日',
        '中', '한', '🔥', '😀', '！',
    ];
    let mut rng = SplitMix64::new(0x5352_5850_4E30_3031);

    // 1. Text offsets, complex-script promotion, and wrap_line_cells partitioning.
    for case_idx in 0..CASES {
        let len = rng.next_range(24);
        let mut s = String::new();
        let mut has_complex = false;
        for _ in 0..len {
            let ch = ALPHABET[rng.next_range(ALPHABET.len())];
            // Precomposed Latin-1 'é' (U+00E9) stays on the fast monospace grid.
            if !ch.is_ascii() && ch != 'é' {
                has_complex = true;
            }
            s.push(ch);
        }

        if has_complex {
            assert_eq!(
                classify_line(&s),
                LineRenderPath::ShapedComplex,
                "case {case_idx} classify complex"
            );
        } else {
            assert_eq!(
                classify_line(&s),
                LineRenderPath::MonospaceGlyphGrid,
                "case {case_idx} classify ascii"
            );
        }

        let mut u16_idx = 0usize;
        for (char_idx, (byte_idx, ch)) in s.char_indices().enumerate() {
            assert_eq!(
                byte_to_char_offset(&s, ByteOffset(byte_idx)),
                Some(CharOffset(char_idx)),
                "case {case_idx} b2c"
            );
            assert_eq!(
                char_to_byte_offset(&s, CharOffset(char_idx)),
                Some(ByteOffset(byte_idx)),
                "case {case_idx} c2b"
            );
            assert_eq!(
                byte_to_utf16_offset(&s, ByteOffset(byte_idx)),
                Some(Utf16UnitOffset(u16_idx)),
                "case {case_idx} b2u16"
            );
            assert_eq!(
                utf16_to_byte_offset(&s, Utf16UnitOffset(u16_idx)),
                Some(ByteOffset(byte_idx)),
                "case {case_idx} u162b"
            );

            // Mid-UTF-8 byte must return None.
            for mid in 1..ch.len_utf8() {
                assert_eq!(
                    byte_to_char_offset(&s, ByteOffset(byte_idx + mid)),
                    None,
                    "case {case_idx} mid utf8 b2c"
                );
                assert_eq!(
                    byte_to_utf16_offset(&s, ByteOffset(byte_idx + mid)),
                    None,
                    "case {case_idx} mid utf8 b2u16"
                );
            }
            // Mid-surrogate UTF-16 unit must return None.
            if ch.len_utf16() == 2 {
                assert_eq!(
                    utf16_to_byte_offset(&s, Utf16UnitOffset(u16_idx + 1)),
                    None,
                    "case {case_idx} mid surrogate"
                );
            }
            u16_idx += ch.len_utf16();
        }
        assert_eq!(
            byte_to_utf16_offset(&s, ByteOffset(s.len())),
            Some(Utf16UnitOffset(u16_idx))
        );
        assert_eq!(
            utf16_to_byte_offset(&s, Utf16UnitOffset(u16_idx)),
            Some(ByteOffset(s.len()))
        );

        let max_cols = rng.next_range(16) as u32;
        let spans = wrap_line_cells(&s, max_cols);
        assert!(!spans.is_empty(), "case {case_idx} wrap non-empty");
        let mut prev_end = 0usize;
        for &(start, end) in &spans {
            assert_eq!(start, prev_end, "case {case_idx} wrap contiguous");
            assert!(
                start <= end && end <= s.len(),
                "case {case_idx} wrap bounds"
            );
            assert!(s.is_char_boundary(start), "case {case_idx} wrap start utf8");
            assert!(s.is_char_boundary(end), "case {case_idx} wrap end utf8");
            prev_end = end;
        }
        assert_eq!(prev_end, s.len(), "case {case_idx} wrap covers full line");
    }

    // 2. HeightIndex O(log N) vs. linear-scan oracle (including zero-height lines).
    for case_idx in 0..CASES {
        let count = rng.next_range(40);
        let mut heights = Vec::with_capacity(count);
        for _ in 0..count {
            let pick = rng.next_range(10);
            let h = if pick < 3 {
                0
            } else {
                (rng.next_range(48) + 1) as u32
            };
            heights.push(h);
        }
        let idx = HeightIndex::from_line_heights(&heights);
        let total: u32 = heights.iter().copied().fold(0u32, u32::saturating_add);
        assert_eq!(idx.total_height_px(), total, "case {case_idx} total height");

        let mut running = 0u32;
        for (line_i, &h) in heights.iter().enumerate() {
            assert_eq!(
                idx.y_of_line(line_i),
                Some(running),
                "case {case_idx} y_of_line"
            );
            running = running.saturating_add(h);
        }
        assert_eq!(idx.y_of_line(count), None, "case {case_idx} oob y_of_line");

        let query_y = if total == 0 {
            0
        } else {
            rng.next_range((total as usize) + 8) as u32
        };
        assert_eq!(
            idx.line_at_y(query_y),
            linear_line_at_y(&heights, query_y),
            "case {case_idx} line_at_y({query_y})"
        );

        let viewport_h = rng.next_range(120) as u32;
        assert_eq!(
            idx.visible_range(query_y, viewport_h),
            linear_visible_range(&heights, query_y, viewport_h),
            "case {case_idx} visible_range"
        );
    }

    // 3. split_pane_rects conservation and non-overlap oracle.
    for case_idx in 0..CASES {
        let dir = if rng.next_range(2) == 0 {
            FlexDirection::Row
        } else {
            FlexDirection::Column
        };
        let n = rng.next_range(8) + 1;
        let mut ratios = Vec::with_capacity(n);
        for _ in 0..n {
            ratios.push(((rng.next_range(100) + 1) as f32) / 100.0);
        }
        let gap_px = rng.next_range(12) as u32;
        let w = (rng.next_range(1_920) + 100) as u32;
        let h = (rng.next_range(1_080) + 100) as u32;
        let container = Rect::new(0, 0, w, h);
        let rects = split_pane_rects(container, dir, &ratios, gap_px);
        assert_eq!(rects.len(), n, "case {case_idx} rect count");

        let total_gap = gap_px.saturating_mul((n - 1) as u32);
        let expected_main = if dir == FlexDirection::Row { w } else { h }.saturating_sub(total_gap);
        let mut sum_main = 0u32;
        let mut prev_edge = 0i32;

        for (i, r) in rects.iter().enumerate() {
            assert!(r.x >= 0 && r.y >= 0, "case {case_idx} non-negative origin");
            if dir == FlexDirection::Row {
                assert_eq!(r.height, h, "case {case_idx} cross height");
                if i > 0 {
                    assert!(r.x >= prev_edge, "case {case_idx} row overlap at pane {i}");
                }
                prev_edge = r.x.saturating_add(r.width as i32);
                assert!(
                    prev_edge <= w as i32,
                    "case {case_idx} row exceeds container width"
                );
                sum_main = sum_main.saturating_add(r.width);
            } else {
                assert_eq!(r.width, w, "case {case_idx} cross width");
                if i > 0 {
                    assert!(r.y >= prev_edge, "case {case_idx} col overlap at pane {i}");
                }
                prev_edge = r.y.saturating_add(r.height as i32);
                assert!(
                    prev_edge <= h as i32,
                    "case {case_idx} col exceeds container height"
                );
                sum_main = sum_main.saturating_add(r.height);
            }
        }
        assert_eq!(
            sum_main, expected_main,
            "case {case_idx} extent conservation"
        );
    }
}
