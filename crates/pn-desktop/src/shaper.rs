//! Local `parley` + `swash` text shaping cache for `pn-desktop`.

use std::collections::HashMap;

use parley::{FontContext, Layout, LayoutContext, PositionedLayoutItem, StyleProperty};
use pn_core::{UnicodeTextMode, is_unsafe_ui_char_for_mode};
use swash::scale::ScaleContext;

/// Maximum cached shaped runs retained in [`ShapedRunCache`].
pub const MAX_SHAPED_CACHE_ENTRIES: usize = 1_024;

/// Maximum UTF-8 byte length shaped for one text run.
pub const MAX_SHAPED_RUN_BYTES: usize = 4_096;

const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0000_0100_0000_01b3;

fn truncate_utf8(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn sanitize_shaped_text(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_SHAPED_RUN_BYTES);
    let mut out = String::with_capacity(bounded.len());
    for ch in bounded.chars() {
        if ch == '\n'
            || ch == '\t'
            || !is_unsafe_ui_char_for_mode(ch, UnicodeTextMode::ContentBuffer)
        {
            out.push(ch);
        }
    }
    out
}

fn f32_to_clamped_u32(value: f32) -> u32 {
    const MAX_U32_F32: f32 = u32::MAX as f32;
    if !value.is_finite() || value <= 0.0 {
        0
    } else if value >= MAX_U32_F32 {
        u32::MAX
    } else {
        value as u32
    }
}

/// Summary metrics for one locally shaped text run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapedRunMetrics {
    pub run_id: u64,
    pub width_px: u32,
    pub height_px: u32,
    pub baseline_px: u32,
    pub glyph_count: u32,
}

/// Content-addressed shaping cache backed by `parley` (`harfrust`) and `swash`.
pub struct ShapedRunCache {
    font_cx: FontContext,
    layout_cx: LayoutContext<[u8; 4]>,
    scale_cx: ScaleContext,
    cache: HashMap<u64, Vec<(u32, String, ShapedRunMetrics)>>,
    entry_count: usize,
    hits: u64,
    misses: u64,
}

impl Default for ShapedRunCache {
    fn default() -> Self {
        Self::new()
    }
}

impl ShapedRunCache {
    /// Creates an empty shaping cache initialized with system font discovery.
    #[must_use]
    pub fn new() -> Self {
        Self {
            font_cx: FontContext::new(),
            layout_cx: LayoutContext::new(),
            scale_cx: ScaleContext::new(),
            cache: HashMap::new(),
            entry_count: 0,
            hits: 0,
            misses: 0,
        }
    }

    /// Returns total cache hits recorded since creation.
    #[must_use]
    pub const fn hits(&self) -> u64 {
        self.hits
    }

    /// Returns total cache misses recorded since creation.
    #[must_use]
    pub const fn misses(&self) -> u64 {
        self.misses
    }

    /// Returns the number of cached shaped runs.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entry_count
    }

    /// Reports whether the shaping cache is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entry_count == 0
    }

    /// Borrows the internal `swash` glyph scale context for `1x`-DPI rasterization.
    pub fn scale_context_mut(&mut self) -> &mut ScaleContext {
        &mut self.scale_cx
    }

    /// Shapes `text` at `font_size_px`, returning cached metrics on repeat lookups.
    pub fn shape_run(&mut self, text: &str, font_size_px: f32) -> ShapedRunMetrics {
        let clamped_px = if font_size_px.is_finite() {
            font_size_px.clamp(6.0, 128.0)
        } else {
            14.0
        };
        let cleaned = sanitize_shaped_text(text);
        let quantized_tenths = f32_to_clamped_u32((clamped_px * 10.0).round());
        let quantized_px = (quantized_tenths as f32) / 10.0;
        let run_id = compute_run_id(&cleaned, quantized_tenths);
        if let Some(bucket) = self.cache.get(&run_id)
            && let Some(&(_, _, cached)) = bucket
                .iter()
                .find(|(q, s, _)| *q == quantized_tenths && *s == cleaned)
        {
            self.hits = self.hits.saturating_add(1);
            return cached;
        }
        self.misses = self.misses.saturating_add(1);
        let metrics = self.measure_with_parley(run_id, &cleaned, quantized_px);
        if self.entry_count >= MAX_SHAPED_CACHE_ENTRIES {
            self.cache.clear();
            self.entry_count = 0;
        }
        self.cache
            .entry(run_id)
            .or_default()
            .push((quantized_tenths, cleaned, metrics));
        self.entry_count = self.entry_count.saturating_add(1);
        metrics
    }

    fn measure_with_parley(
        &mut self,
        run_id: u64,
        text: &str,
        font_size_px: f32,
    ) -> ShapedRunMetrics {
        let mut builder = self
            .layout_cx
            .ranged_builder(&mut self.font_cx, text, 1.0, true);
        builder.push_default(StyleProperty::FontSize(font_size_px));
        let mut layout: Layout<[u8; 4]> = builder.build(text);
        layout.break_all_lines(None);

        let mut glyph_count = 0u32;
        let mut baseline_px = 0u32;
        for (idx, line) in layout.lines().enumerate() {
            if idx == 0 {
                baseline_px = f32_to_clamped_u32(line.metrics().baseline.round());
            }
            for item in line.items() {
                if let PositionedLayoutItem::GlyphRun(run) = item {
                    let count = u32::try_from(run.glyphs().count()).unwrap_or(u32::MAX);
                    glyph_count = glyph_count.saturating_add(count);
                }
            }
        }
        let width_px = f32_to_clamped_u32(layout.width().ceil());
        let height_px = f32_to_clamped_u32(layout.height().ceil());
        ShapedRunMetrics {
            run_id,
            width_px,
            height_px,
            baseline_px,
            glyph_count,
        }
    }
}

fn compute_run_id(text: &str, quantized_tenths: u32) -> u64 {
    let mut hash = FNV1A_OFFSET_BASIS;
    for byte in quantized_tenths.to_le_bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV1A_PRIME);
    }
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV1A_PRIME);
    }
    hash
}
