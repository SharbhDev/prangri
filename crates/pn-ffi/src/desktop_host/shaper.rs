//! Local `parley` + `swash` text shaping cache for `pn-ffi --features desktop-host`.

use std::collections::HashMap;

use parley::{FontContext, Layout, LayoutContext, PositionedLayoutItem, StyleProperty};
use swash::scale::ScaleContext;

/// Maximum cached shaped runs retained in [`ShapedRunCache`].
pub const MAX_SHAPED_CACHE_ENTRIES: usize = 1_024;

const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0000_0100_0000_01b3;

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
    cache: HashMap<u64, ShapedRunMetrics>,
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
        self.cache.len()
    }

    /// Reports whether the shaping cache is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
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
        let quantized_tenths = (clamped_px * 10.0).round() as u32;
        let run_id = compute_run_id(text, quantized_tenths);
        if let Some(&cached) = self.cache.get(&run_id) {
            self.hits = self.hits.saturating_add(1);
            return cached;
        }
        self.misses = self.misses.saturating_add(1);
        let metrics = self.measure_with_parley(run_id, text, clamped_px);
        if self.cache.len() >= MAX_SHAPED_CACHE_ENTRIES {
            self.cache.clear();
        }
        self.cache.insert(run_id, metrics);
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
                let raw = line.metrics().baseline;
                if raw.is_finite() && raw > 0.0 {
                    baseline_px = raw.round() as u32;
                }
            }
            for item in line.items() {
                if let PositionedLayoutItem::GlyphRun(run) = item {
                    let count = u32::try_from(run.glyphs().count()).unwrap_or(u32::MAX);
                    glyph_count = glyph_count.saturating_add(count);
                }
            }
        }
        let width_px = if layout.width().is_finite() && layout.width() > 0.0 {
            layout.width().ceil() as u32
        } else {
            0
        };
        let height_px = if layout.height().is_finite() && layout.height() > 0.0 {
            layout.height().ceil() as u32
        } else {
            0
        };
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
