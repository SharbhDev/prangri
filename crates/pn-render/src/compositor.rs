//! Three-band pure-Rust software [`RenderBackend`] compositor for [`SrxDisplayList`].

use std::collections::HashMap;

use pn_core::sanitize::is_unsafe_ui_char;
use pn_core::{
    DisplayOp, EffectIntent, GlyphKey, GlyphProvider, Rect, RenderBackend, RenderBand, RenderError,
    SrxDisplayList,
};
use pn_sbc::{GLYPH_HEIGHT, GLYPH_WIDTH};

use crate::optical::{OpticalBlurPipeline, OpticalPassOutcome};
use crate::pacer::PacingMode;
use crate::rom_glyph::Rom8x16Provider;
use crate::sdf::{self, mul_cov};
use crate::surface::{CachedTile, RgbaAtlas, RgbaSurface, VectorTileCache};

/// Default LRU vector tile cache entry cap.
#[cfg(feature = "desktop-vector-tiles")]
const DEFAULT_TILE_CACHE_ENTRIES: usize = 64;
#[cfg(not(feature = "desktop-vector-tiles"))]
const DEFAULT_TILE_CACHE_ENTRIES: usize = 0;

/// Default LRU vector tile cache byte cap (`4 MiB` desktop, `0 B` SBC baseline).
#[cfg(feature = "desktop-vector-tiles")]
const DEFAULT_TILE_CACHE_BYTES: usize = 4 * 1024 * 1024;
#[cfg(not(feature = "desktop-vector-tiles"))]
const DEFAULT_TILE_CACHE_BYTES: usize = 0;

/// Maximum disjoint damage rectangles eligible for Stage A row-span fast fills.
const MAX_FAST_DISJOINT_DAMAGE: usize = 16;

/// Maximum damage rectangles accepted per [`SoftwareCompositor::submit_frame`] call.
pub const MAX_DAMAGE_RECTS: usize = 1_024;

/// Maximum character cells materialized from `glyph_text` per `GlyphSlab` draw call.
const MAX_GLYPH_SLAB_CHARS: usize = 65_536;

/// Maximum distinct `ShapedRun` strings retained inside [`SoftwareCompositor`].
pub const MAX_SHAPED_RUNS: usize = 2_048;

/// Maximum concurrent nested rounded clip masks; 5th+ degrade to axis-aligned rect clips.
pub const MAX_ACTIVE_ROUNDED_CLIPS: usize = 4;

/// Fixed scratch buffer size (`128 x 128` `R8`) for zero-allocation glyph rasterization.
pub const MAX_GLYPH_SCRATCH_BYTES: usize = 16_384;

/// Telemetry counters recorded by [`SoftwareCompositor`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompositorStats {
    pub frames_submitted: u64,
    pub ops_executed: usize,
    pub pixels_written: u64,
    pub tile_hits: u64,
    pub tile_misses: u64,
    pub tile_evictions: u64,
    pub band_ops: [usize; 3],
    pub band0_clears: u64,
    pub flat_rect_fast_fills: u64,
}

/// Three-band (`Chrome`, `GlyphGrid`, `Overlay`) software rasterizer with damage scissoring.
#[derive(Debug)]
pub struct SoftwareCompositor {
    surface: RgbaSurface,
    clear_argb: u32,
    glyph_text: String,
    shaped_runs: Vec<(u64, String)>,
    shaped_run_index: HashMap<u64, usize>,
    atlases: Vec<RgbaAtlas>,
    tile_cache: VectorTileCache,
    optical: OpticalBlurPipeline,
    sdf_aa: bool,
    glyph_provider: Box<dyn GlyphProvider>,
    glyph_scratch: Vec<u8>,
    stats: CompositorStats,
}

impl Clone for SoftwareCompositor {
    fn clone(&self) -> Self {
        Self {
            surface: self.surface.clone(),
            clear_argb: self.clear_argb,
            glyph_text: self.glyph_text.clone(),
            shaped_runs: self.shaped_runs.clone(),
            shaped_run_index: self.shaped_run_index.clone(),
            atlases: self.atlases.clone(),
            tile_cache: self.tile_cache.clone(),
            optical: self.optical.clone(),
            sdf_aa: self.sdf_aa,
            glyph_provider: self.glyph_provider.clone_box(),
            glyph_scratch: self.glyph_scratch.clone(),
            stats: self.stats,
        }
    }
}

impl SoftwareCompositor {
    /// Creates a new software compositor initialized with `clear_argb`.
    pub fn new(width: u32, height: u32, clear_argb: u32) -> Result<Self, RenderError> {
        Self::new_with_tile_budget(
            width,
            height,
            clear_argb,
            DEFAULT_TILE_CACHE_ENTRIES,
            DEFAULT_TILE_CACHE_BYTES,
            true,
        )
    }

    /// Creates a new software compositor with explicit LRU vector tile cache caps and SDF AA flag.
    pub fn new_with_tile_budget(
        width: u32,
        height: u32,
        clear_argb: u32,
        max_tiles: usize,
        max_tile_bytes: usize,
        sdf_aa: bool,
    ) -> Result<Self, RenderError> {
        let mut surface = RgbaSurface::new(width, height)?;
        surface.clear(clear_argb);
        Ok(Self {
            surface,
            clear_argb,
            glyph_text: String::new(),
            shaped_runs: Vec::new(),
            shaped_run_index: HashMap::new(),
            atlases: Vec::new(),
            tile_cache: VectorTileCache::new(max_tiles, max_tile_bytes),
            optical: OpticalBlurPipeline::new(),
            sdf_aa,
            glyph_provider: Box::new(Rom8x16Provider),
            glyph_scratch: vec![0u8; MAX_GLYPH_SCRATCH_BYTES],
            stats: CompositorStats::default(),
        })
    }

    /// Reports whether integer half-pixel SDF anti-aliasing is enabled.
    #[must_use]
    pub const fn sdf_aa(&self) -> bool {
        self.sdf_aa
    }

    /// Enables or disables integer half-pixel SDF anti-aliasing.
    pub fn set_sdf_aa(&mut self, enabled: bool) {
        self.sdf_aa = enabled;
    }

    /// Replaces the active zero-allocation glyph rasterizer provider.
    pub fn set_glyph_provider(&mut self, provider: Box<dyn GlyphProvider>) {
        self.glyph_provider = provider;
    }

    /// Borrows the Phase-B `F5 Optical` modal blur pipeline.
    #[must_use]
    pub const fn optical(&self) -> &OpticalBlurPipeline {
        &self.optical
    }

    /// Mutably borrows the Phase-B `F5 Optical` modal blur pipeline.
    pub fn optical_mut(&mut self) -> &mut OpticalBlurPipeline {
        &mut self.optical
    }

    /// Notifies the compositor of a pacing mode change, purging scratch targets on `Dormant0Hz`.
    pub fn on_pacing_mode_change(&mut self, mode: PacingMode) -> u64 {
        self.optical.on_pacing_mode_change(mode)
    }

    /// Applies a scissor-clipped Phase-B `F5 Optical` modal blur pass respecting `SealedSafety`.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_optical_modal_blur(
        &mut self,
        list: &SrxDisplayList,
        intent: &EffectIntent,
        modal_rect: Rect,
        theme_scrim_argb: u32,
        backdrop_apca_lc: u8,
        now_ms: u64,
    ) -> OpticalPassOutcome {
        self.optical.execute_modal_blur_pass(
            &mut self.surface,
            intent,
            modal_rect,
            theme_scrim_argb,
            backdrop_apca_lc,
            list.is_safety_sealed(),
            now_ms,
        )
    }

    /// Borrows the rendered `RGBA8` surface.
    #[must_use]
    pub const fn surface(&self) -> &RgbaSurface {
        &self.surface
    }

    /// Mutably borrows the rendered `RGBA8` surface.
    pub fn surface_mut(&mut self) -> &mut RgbaSurface {
        &mut self.surface
    }

    /// Returns cumulative compositor statistics.
    #[must_use]
    pub const fn stats(&self) -> CompositorStats {
        self.stats
    }

    /// Borrows the vector tile cache.
    #[must_use]
    pub const fn tile_cache(&self) -> &VectorTileCache {
        &self.tile_cache
    }

    /// Mutably borrows the vector tile cache.
    pub fn tile_cache_mut(&mut self) -> &mut VectorTileCache {
        &mut self.tile_cache
    }

    /// Replaces the text buffer referenced by `GlyphSlab` primitives.
    pub fn set_glyph_buffer(&mut self, text: impl Into<String>) {
        self.glyph_text = text.into();
    }

    /// Replaces the retained UTF-8 glyph buffer in place without allocating when capacity suffices.
    pub fn set_glyph_buffer_str(&mut self, text: &str) {
        self.glyph_text.clear();
        self.glyph_text.push_str(text);
    }

    /// Mutably borrows the retained UTF-8 glyph buffer for zero-allocation caller formatting.
    pub fn glyph_buffer_mut(&mut self) -> &mut String {
        &mut self.glyph_text
    }

    /// Borrows the retained UTF-8 glyph buffer referenced by `GlyphSlab` ops.
    #[must_use]
    pub fn glyph_text(&self) -> &str {
        &self.glyph_text
    }

    /// Borrows registered `ShapedRun` text entries.
    #[must_use]
    pub fn shaped_runs(&self) -> &[(u64, String)] {
        &self.shaped_runs
    }

    /// Borrows registered `RGBA8` texture atlases.
    #[must_use]
    pub fn atlases(&self) -> &[RgbaAtlas] {
        &self.atlases
    }

    /// Registers or updates a `ShapedRun` text payload by ID in `O(1)` amortized time.
    ///
    /// Drops new IDs fail-closed once [`MAX_SHAPED_RUNS`] is reached while still allowing updates.
    pub fn register_shaped_run(&mut self, run_id: u64, text: impl Into<String>) {
        if let Some(&idx) = self.shaped_run_index.get(&run_id) {
            self.shaped_runs[idx].1 = text.into();
            return;
        }
        if self.shaped_runs.len() >= MAX_SHAPED_RUNS {
            return;
        }
        let idx = self.shaped_runs.len();
        self.shaped_runs.push((run_id, text.into()));
        self.shaped_run_index.insert(run_id, idx);
    }

    /// Registers or replaces an `RGBA8` atlas by ID.
    pub fn register_atlas(&mut self, atlas: RgbaAtlas) {
        if let Some(entry) = self.atlases.iter_mut().find(|a| a.id() == atlas.id()) {
            *entry = atlas;
        } else {
            self.atlases.push(atlas);
        }
    }

    /// Clears the full surface back to the configured clear color.
    pub fn clear_surface(&mut self) {
        self.surface.clear(self.clear_argb);
    }

    /// Updates the background clear color used by [`Self::clear_surface`].
    pub fn set_clear_argb(&mut self, clear_argb: u32) {
        self.clear_argb = clear_argb;
    }

    /// Returns the configured background clear color.
    #[must_use]
    pub const fn clear_argb(&self) -> u32 {
        self.clear_argb
    }

    fn execute_band(
        &mut self,
        list: &SrxDisplayList,
        band: RenderBand,
        damage: &[Rect],
        viewport: Rect,
    ) -> usize {
        let mut clip_stack = [viewport; pn_core::MAX_CLIP_DEPTH as usize + 1];
        let mut clip_depth = 1usize;
        let mut rounded_clips = [(viewport, 0u16); MAX_ACTIVE_ROUNDED_CLIPS];
        let mut rounded_depths = [0usize; MAX_ACTIVE_ROUNDED_CLIPS];
        let mut rounded_len = 0usize;
        let mut executed = 0usize;

        for tagged in list.ops() {
            if tagged.band != band {
                continue;
            }
            executed = executed.saturating_add(1);
            let active_clip = clip_stack[clip_depth - 1];
            let active_rounded = &rounded_clips[..rounded_len];

            match tagged.op {
                DisplayOp::ClipPush { rect, radius_px } => {
                    if clip_depth < clip_stack.len() {
                        clip_stack[clip_depth] = intersect_rect(active_clip, rect);
                        if radius_px > 0 && rounded_len < MAX_ACTIVE_ROUNDED_CLIPS {
                            rounded_clips[rounded_len] = (rect, radius_px);
                            rounded_depths[rounded_len] = clip_depth;
                            rounded_len += 1;
                        }
                        clip_depth += 1;
                    }
                }
                DisplayOp::ClipPop => {
                    if clip_depth > 1 {
                        clip_depth -= 1;
                        if rounded_len > 0 && rounded_depths[rounded_len - 1] == clip_depth {
                            rounded_len -= 1;
                        }
                    }
                }
                DisplayOp::FillRect {
                    rect,
                    color_argb,
                    radius_px,
                    border_width_px,
                    border_argb,
                } => {
                    self.draw_fill_rect(
                        band,
                        clip_depth,
                        viewport,
                        rect,
                        color_argb,
                        radius_px,
                        border_width_px,
                        border_argb,
                        active_clip,
                        active_rounded,
                        damage,
                    );
                }
                DisplayOp::ShadowRect {
                    rect,
                    spread_px,
                    blur_px,
                    radius_px,
                    color_argb,
                } => {
                    self.draw_shadow_rect(
                        rect,
                        spread_px,
                        blur_px,
                        radius_px,
                        color_argb,
                        active_clip,
                        active_rounded,
                        damage,
                    );
                }
                DisplayOp::HairlineRule {
                    x0,
                    y0,
                    x1,
                    y1,
                    color_argb,
                } => {
                    self.draw_line(
                        x0,
                        y0,
                        x1,
                        y1,
                        color_argb,
                        active_clip,
                        active_rounded,
                        damage,
                    );
                }
                DisplayOp::GlyphSlab {
                    rect,
                    cols,
                    rows,
                    cell_w,
                    cell_h,
                    fg_argb,
                    bg_argb,
                    glyph_offset,
                    glyph_len,
                } => {
                    self.draw_glyph_slab(
                        rect,
                        cols,
                        rows,
                        cell_w,
                        cell_h,
                        fg_argb,
                        bg_argb,
                        glyph_offset,
                        glyph_len,
                        active_clip,
                        active_rounded,
                        damage,
                    );
                }
                DisplayOp::ShapedRun {
                    rect,
                    fg_argb,
                    run_id,
                } => {
                    self.draw_shaped_run(
                        rect,
                        fg_argb,
                        run_id,
                        active_clip,
                        active_rounded,
                        damage,
                    );
                }
                DisplayOp::ImeUnderline {
                    x,
                    y,
                    width,
                    color_argb,
                    dashed,
                } => {
                    self.draw_ime_underline(
                        x,
                        y,
                        width,
                        color_argb,
                        dashed,
                        active_clip,
                        active_rounded,
                        damage,
                    );
                }
                DisplayOp::AtlasQuad {
                    dst,
                    src,
                    atlas_id,
                    tint_argb,
                } => {
                    self.draw_atlas_quad(
                        dst,
                        src,
                        atlas_id,
                        tint_argb,
                        active_clip,
                        active_rounded,
                        damage,
                    );
                }
                DisplayOp::CachedVectorTile { rect, tile_hash } => {
                    self.draw_cached_tile(rect, tile_hash, active_clip, active_rounded, damage);
                }
            }
        }
        executed
    }

    #[allow(clippy::too_many_arguments)]
    fn write_pixel(
        &mut self,
        x: i32,
        y: i32,
        argb: u32,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        if !point_in_rect(x, y, clip) {
            return;
        }
        if !damage.is_empty() && !damage.iter().any(|d| point_in_rect(x, y, *d)) {
            return;
        }
        let cov = rounded_clip_coverage(x, y, rounded_clips, self.sdf_aa);
        if cov == 0 {
            return;
        }
        let modulated = if cov == 255 {
            argb
        } else {
            let a = (((argb >> 24) & 0xFF) * u32::from(cov) + 127) / 255;
            if a == 0 {
                return;
            }
            (a << 24) | (argb & 0x00FF_FFFF)
        };
        if self.surface.blend_pixel(x, y, modulated) {
            self.stats.pixels_written = self.stats.pixels_written.saturating_add(1);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_fill_rect(
        &mut self,
        band: RenderBand,
        clip_depth: usize,
        viewport: Rect,
        rect: Rect,
        argb: u32,
        radius_px: u16,
        border_width_px: u16,
        border_argb: u32,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        let alpha = (argb >> 24) & 0xFF;
        let border_alpha = if border_width_px > 0 {
            (border_argb >> 24) & 0xFF
        } else {
            0
        };
        if alpha == 0 && border_alpha == 0 {
            return;
        }
        let clipped = intersect_rect(rect, clip);
        if clipped.width == 0 || clipped.height == 0 {
            return;
        }
        if radius_px == 0 && border_alpha == 0 && rounded_clips.is_empty() {
            if band == RenderBand::Chrome
                && clip_depth == 1
                && alpha == 0xFF
                && damage.is_empty()
                && rect_covers(rect, viewport)
            {
                self.surface.clear(argb);
                self.stats.band0_clears = self.stats.band0_clears.saturating_add(1);
                let px = u64::from(viewport.width).saturating_mul(u64::from(viewport.height));
                self.stats.pixels_written = self.stats.pixels_written.saturating_add(px);
                return;
            }
            if damage.is_empty() {
                let written = self.surface.blend_rect_translucent(clipped, argb);
                if written > 0 {
                    self.stats.pixels_written = self.stats.pixels_written.saturating_add(written);
                    self.stats.flat_rect_fast_fills =
                        self.stats.flat_rect_fast_fills.saturating_add(1);
                }
                return;
            }
            if damage.len() == 1 {
                let span = intersect_rect(clipped, damage[0]);
                let written = self.surface.blend_rect_translucent(span, argb);
                if written > 0 {
                    self.stats.pixels_written = self.stats.pixels_written.saturating_add(written);
                    self.stats.flat_rect_fast_fills =
                        self.stats.flat_rect_fast_fills.saturating_add(1);
                }
                return;
            }
            if damage.len() <= MAX_FAST_DISJOINT_DAMAGE && rects_pairwise_disjoint(damage) {
                let mut total = 0u64;
                for &d in damage {
                    let span = intersect_rect(clipped, d);
                    total = total.saturating_add(self.surface.blend_rect_translucent(span, argb));
                }
                if total > 0 {
                    self.stats.pixels_written = self.stats.pixels_written.saturating_add(total);
                    self.stats.flat_rect_fast_fills =
                        self.stats.flat_rect_fast_fills.saturating_add(1);
                }
                return;
            }
        }
        let x0 = i64::from(clipped.x);
        let y0 = i64::from(clipped.y);
        let x1 = x0 + i64::from(clipped.width);
        let y1 = y0 + i64::from(clipped.height);
        for py in y0..y1 {
            let Ok(y) = i32::try_from(py) else {
                continue;
            };
            for px in x0..x1 {
                let Ok(x) = i32::try_from(px) else {
                    continue;
                };
                if !damage.is_empty() && !damage.iter().any(|d| point_in_rect(x, y, *d)) {
                    continue;
                }
                let clip_cov = rounded_clip_coverage(x, y, rounded_clips, self.sdf_aa);
                if sdf::blend_fill_and_border_pixel(
                    &mut self.surface,
                    x,
                    y,
                    rect,
                    radius_px,
                    argb,
                    border_width_px,
                    border_argb,
                    clip_cov,
                    self.sdf_aa,
                ) {
                    self.stats.pixels_written = self.stats.pixels_written.saturating_add(1);
                }
            }
        }
    }

    /// Paints a rounded SDF drop shadow around and beneath `rect`.
    ///
    /// The `spread_px` band keeps the full source alpha, and the `blur_px` band
    /// outside it ramps alpha linearly toward zero without an interior cutout.
    #[allow(clippy::too_many_arguments)]
    fn draw_shadow_rect(
        &mut self,
        rect: Rect,
        spread_px: u16,
        blur_px: u16,
        radius_px: u16,
        argb: u32,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        let base_a = (argb >> 24) & 0xFF;
        if base_a == 0 || rect.width == 0 || rect.height == 0 {
            return;
        }
        let grow = i32::from(spread_px).saturating_add(i32::from(blur_px));
        let pad = (grow.max(0) as u32).saturating_mul(2);
        let outer = Rect::new(
            rect.x.saturating_sub(grow),
            rect.y.saturating_sub(grow),
            rect.width.saturating_add(pad),
            rect.height.saturating_add(pad),
        );
        let clipped = intersect_rect(outer, clip);
        if clipped.width == 0 || clipped.height == 0 {
            return;
        }
        let rgb = argb & 0x00FF_FFFF;
        let y0 = i64::from(clipped.y);
        let y1 = y0 + i64::from(clipped.height);
        let x0 = i64::from(clipped.x);
        let x1 = x0 + i64::from(clipped.width);
        for py in y0..y1 {
            let Ok(y) = i32::try_from(py) else {
                continue;
            };
            for px in x0..x1 {
                let Ok(x) = i32::try_from(px) else {
                    continue;
                };
                if !damage.is_empty() && !damage.iter().any(|d| point_in_rect(x, y, *d)) {
                    continue;
                }
                let cov = sdf::evaluate_shadow_coverage(
                    x,
                    y,
                    rect,
                    radius_px,
                    spread_px,
                    blur_px,
                    self.sdf_aa,
                );
                if cov == 0 {
                    continue;
                }
                let clip_cov = rounded_clip_coverage(x, y, rounded_clips, self.sdf_aa);
                let total_cov = mul_cov(cov, clip_cov);
                let alpha = (base_a * u32::from(total_cov) + 127) / 255;
                if alpha > 0 && self.surface.blend_pixel(x, y, (alpha << 24) | rgb) {
                    self.stats.pixels_written = self.stats.pixels_written.saturating_add(1);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_line(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        argb: u32,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        if (argb >> 24) == 0 {
            return;
        }
        let x0 = i64::from(x0);
        let y0 = i64::from(y0);
        let tx = i64::from(x1);
        let ty = i64::from(y1);
        let dx = (tx - x0).abs();
        let sx = if x0 < tx { 1i64 } else { -1i64 };
        let dy = -(ty - y0).abs();
        let sy = if y0 < ty { 1i64 } else { -1i64 };
        // Skip the steps before the clip span, so a start far off-screen still
        // reaches the visible pixels. The step cap stays as a DoS backstop.
        let Some(span) = clip_line_span(x0, y0, tx, ty, clip) else {
            return;
        };
        let LineSpan {
            mut cx,
            mut cy,
            mut err,
            steps,
        } = span;
        let max_steps = steps.min(16_384);
        for _ in 0..max_steps {
            if let (Ok(px), Ok(py)) = (i32::try_from(cx), i32::try_from(cy)) {
                self.write_pixel(px, py, argb, clip, rounded_clips, damage);
            }
            if cx == tx && cy == ty {
                break;
            }
            let e2 = err.saturating_mul(2);
            if e2 >= dy {
                err += dy;
                cx += sx;
            }
            if e2 <= dx {
                err += dx;
                cy += sy;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_glyph_slab(
        &mut self,
        rect: Rect,
        cols: u16,
        rows: u16,
        cell_w: u16,
        cell_h: u16,
        fg_argb: u32,
        bg_argb: u32,
        glyph_offset: u32,
        glyph_len: u32,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        let viewport = Rect::new(0, 0, self.surface.width(), self.surface.height());
        self.draw_fill_rect(
            RenderBand::GlyphGrid,
            0,
            viewport,
            rect,
            bg_argb,
            0,
            0,
            0,
            clip,
            rounded_clips,
            damage,
        );
        if rect.width == 0
            || rect.height == 0
            || cols == 0
            || rows == 0
            || cell_w == 0
            || cell_h == 0
            || (fg_argb >> 24) == 0
        {
            return;
        }
        let buf_len = self.glyph_text.len();
        let start = (glyph_offset as usize).min(buf_len);
        let end = start.saturating_add(glyph_len as usize).min(buf_len);
        if !self.glyph_text.is_char_boundary(start) || !self.glyph_text.is_char_boundary(end) {
            return;
        }
        let max_chars = usize::from(cols)
            .saturating_mul(usize::from(rows))
            .saturating_add(usize::from(rows))
            .min(MAX_GLYPH_SLAB_CHARS);
        let clip_x0 = i64::from(clip.x);
        let clip_y0 = i64::from(clip.y);
        let clip_x1 = clip_x0 + i64::from(clip.width);
        let clip_y1 = clip_y0 + i64::from(clip.height);
        let mut col = 0u16;
        let mut row = 0u16;
        for ch in self.glyph_text[start..end].chars().take(max_chars) {
            if ch == '\n' {
                col = 0;
                row = row.saturating_add(1);
                if row >= rows {
                    break;
                }
                continue;
            }
            if is_unsafe_ui_char(ch) {
                continue;
            }
            if col >= cols {
                col = 0;
                row = row.saturating_add(1);
                if row >= rows {
                    break;
                }
            }
            let gx_i64 = i64::from(rect.x) + i64::from(col) * i64::from(cell_w);
            let gy_i64 = i64::from(rect.y) + i64::from(row) * i64::from(cell_h);
            let visible = gx_i64 < clip_x1
                && gx_i64 + (GLYPH_WIDTH as i64) > clip_x0
                && gy_i64 < clip_y1
                && gy_i64 + (GLYPH_HEIGHT as i64) > clip_y0;
            if visible && let (Ok(gx), Ok(gy)) = (i32::try_from(gx_i64), i32::try_from(gy_i64)) {
                blit_provider_glyph(
                    &mut self.surface,
                    &mut self.stats.pixels_written,
                    self.glyph_provider.as_mut(),
                    &mut self.glyph_scratch,
                    ch,
                    gx,
                    gy,
                    fg_argb,
                    clip,
                    rounded_clips,
                    self.sdf_aa,
                    damage,
                );
            }
            col = col.saturating_add(1);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_shaped_run(
        &mut self,
        rect: Rect,
        fg_argb: u32,
        run_id: u64,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        if rect.width == 0
            || rect.height == 0
            || clip.width == 0
            || clip.height == 0
            || (fg_argb >> 24) == 0
        {
            return;
        }
        let Some(&idx) = self.shaped_run_index.get(&run_id) else {
            return;
        };
        let Some((_, text)) = self.shaped_runs.get(idx) else {
            return;
        };
        let clip_x0 = i64::from(clip.x);
        let clip_y0 = i64::from(clip.y);
        let clip_x1 = clip_x0 + i64::from(clip.width);
        let clip_y1 = clip_y0 + i64::from(clip.height);
        let gy_i64 = i64::from(rect.y);
        if gy_i64 >= clip_y1 || gy_i64 + (GLYPH_HEIGHT as i64) <= clip_y0 {
            return;
        }
        let mut gx = i64::from(rect.x);
        let limit_x = (gx + i64::from(rect.width)).min(clip_x1);
        for ch in text.chars().take(MAX_GLYPH_SLAB_CHARS) {
            if is_unsafe_ui_char(ch) {
                continue;
            }
            if gx >= limit_x {
                break;
            }
            if gx + (GLYPH_WIDTH as i64) > clip_x0
                && let Ok(px) = i32::try_from(gx)
            {
                blit_provider_glyph(
                    &mut self.surface,
                    &mut self.stats.pixels_written,
                    self.glyph_provider.as_mut(),
                    &mut self.glyph_scratch,
                    ch,
                    px,
                    rect.y,
                    fg_argb,
                    clip,
                    rounded_clips,
                    self.sdf_aa,
                    damage,
                );
            }
            gx = gx.saturating_add(GLYPH_WIDTH as i64);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_ime_underline(
        &mut self,
        x: i32,
        y: i32,
        width: u32,
        argb: u32,
        dashed: bool,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        if width == 0 || clip.width == 0 || clip.height == 0 || (argb >> 24) == 0 {
            return;
        }
        let y_i64 = i64::from(y);
        let clip_y0 = i64::from(clip.y);
        let clip_y1 = clip_y0 + i64::from(clip.height);
        if y_i64 + 1 < clip_y0 || y_i64 >= clip_y1 {
            return;
        }
        let x_i64 = i64::from(x);
        let start_x = x_i64.max(i64::from(clip.x));
        let end_x = (x_i64 + i64::from(width)).min(i64::from(clip.x) + i64::from(clip.width));
        if start_x >= end_x {
            return;
        }
        let y_next = y.checked_add(1);
        for px_i64 in start_x..end_x {
            let dx = (px_i64 - x_i64) as u64;
            if dashed && (dx / 4) % 2 == 1 {
                continue;
            }
            let Ok(px) = i32::try_from(px_i64) else {
                continue;
            };
            self.write_pixel(px, y, argb, clip, rounded_clips, damage);
            if let Some(y1) = y_next {
                self.write_pixel(px, y1, argb, clip, rounded_clips, damage);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_atlas_quad(
        &mut self,
        dst: Rect,
        src: Rect,
        atlas_id: u32,
        tint_argb: u32,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        let ta = (tint_argb >> 24) & 0xFF;
        if ta == 0 || dst.width == 0 || dst.height == 0 || src.width == 0 || src.height == 0 {
            return;
        }
        let clipped = intersect_rect(dst, clip);
        if clipped.width == 0 || clipped.height == 0 {
            return;
        }
        let Some(atlas_idx) = self.atlases.iter().position(|a| a.id() == atlas_id) else {
            return;
        };
        let tr = (tint_argb >> 16) & 0xFF;
        let tg = (tint_argb >> 8) & 0xFF;
        let tb = tint_argb & 0xFF;

        let dst_x0 = i64::from(dst.x);
        let dst_y0 = i64::from(dst.y);
        let dst_w = u128::from(dst.width);
        let dst_h = u128::from(dst.height);
        let src_x0 = i64::from(src.x);
        let src_y0 = i64::from(src.y);
        let src_w = u128::from(src.width);
        let src_h = u128::from(src.height);

        let cy0 = i64::from(clipped.y);
        let cy1 = cy0 + i64::from(clipped.height);
        let cx0 = i64::from(clipped.x);
        let cx1 = cx0 + i64::from(clipped.width);

        for py_i64 in cy0..cy1 {
            let Ok(py) = i32::try_from(py_i64) else {
                continue;
            };
            let dy = (py_i64 - dst_y0) as u128;
            let sy_i64 = src_y0 + ((dy * src_h) / dst_h) as i64;
            let Ok(sy) = u32::try_from(sy_i64) else {
                continue;
            };
            for px_i64 in cx0..cx1 {
                let Ok(px) = i32::try_from(px_i64) else {
                    continue;
                };
                let dx = (px_i64 - dst_x0) as u128;
                let sx_i64 = src_x0 + ((dx * src_w) / dst_w) as i64;
                let Ok(sx) = u32::try_from(sx_i64) else {
                    continue;
                };
                let Some(texel) = self.atlases[atlas_idx].sample(sx, sy) else {
                    continue;
                };
                let r = (u32::from(texel[0]) * tr + 127) / 255;
                let g = (u32::from(texel[1]) * tg + 127) / 255;
                let b = (u32::from(texel[2]) * tb + 127) / 255;
                let a = (u32::from(texel[3]) * ta + 127) / 255;
                let argb = (a << 24) | (r << 16) | (g << 8) | b;
                self.write_pixel(px, py, argb, clip, rounded_clips, damage);
            }
        }
    }

    fn draw_cached_tile(
        &mut self,
        rect: Rect,
        tile_hash: u64,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        let Some(tile) = self.tile_cache.get(tile_hash) else {
            self.stats.tile_misses = self.stats.tile_misses.saturating_add(1);
            return;
        };
        self.stats.tile_hits = self.stats.tile_hits.saturating_add(1);
        blit_cached_tile_on_surface(
            &mut self.surface,
            &mut self.stats.pixels_written,
            tile,
            rect,
            clip,
            rounded_clips,
            self.sdf_aa,
            damage,
        );
    }
}

fn rounded_clip_coverage(x: i32, y: i32, clips: &[(Rect, u16)], sdf_aa: bool) -> u8 {
    let mut cov = 255u8;
    for &(rect, radius_px) in clips {
        let c = sdf::rounded_rect_coverage(x, y, rect, radius_px, sdf_aa);
        cov = mul_cov(cov, c);
        if cov == 0 {
            return 0;
        }
    }
    cov
}

#[allow(clippy::too_many_arguments)]
fn blit_cached_tile_on_surface(
    surface: &mut RgbaSurface,
    pixels_written: &mut u64,
    tile: &CachedTile,
    rect: Rect,
    clip: Rect,
    rounded_clips: &[(Rect, u16)],
    sdf_aa: bool,
    damage: &[Rect],
) {
    let draw_w = rect.width.min(tile.width);
    let draw_h = rect.height.min(tile.height);
    let clipped = intersect_rect(Rect::new(rect.x, rect.y, draw_w, draw_h), clip);
    if clipped.width == 0 || clipped.height == 0 {
        return;
    }
    let rect_x0 = i64::from(rect.x);
    let rect_y0 = i64::from(rect.y);
    let cy0 = i64::from(clipped.y);
    let cy1 = cy0 + i64::from(clipped.height);
    let cx0 = i64::from(clipped.x);
    let cx1 = cx0 + i64::from(clipped.width);
    for py_i64 in cy0..cy1 {
        let Ok(py) = i32::try_from(py_i64) else {
            continue;
        };
        let dy = (py_i64 - rect_y0) as usize;
        for px_i64 in cx0..cx1 {
            let Ok(px) = i32::try_from(px_i64) else {
                continue;
            };
            let dx = (px_i64 - rect_x0) as usize;
            let idx = (dy * (tile.width as usize) + dx) * 4;
            if idx + 3 >= tile.pixels.len() {
                continue;
            }
            if !point_in_rect(px, py, clip) {
                continue;
            }
            if !damage.is_empty() && !damage.iter().any(|d| point_in_rect(px, py, *d)) {
                continue;
            }
            let cov = rounded_clip_coverage(px, py, rounded_clips, sdf_aa);
            if cov == 0 {
                continue;
            }
            let r = u32::from(tile.pixels[idx]);
            let g = u32::from(tile.pixels[idx + 1]);
            let b = u32::from(tile.pixels[idx + 2]);
            let a = (u32::from(tile.pixels[idx + 3]) * u32::from(cov) + 127) / 255;
            if a == 0 {
                continue;
            }
            let argb = (a << 24) | (r << 16) | (g << 8) | b;
            if surface.blend_pixel(px, py, argb) {
                *pixels_written = pixels_written.saturating_add(1);
            }
        }
    }
}

impl RenderBackend for SoftwareCompositor {
    fn submit_frame(&mut self, list: &SrxDisplayList, damage: &[Rect]) -> Result<(), RenderError> {
        if damage.len() > MAX_DAMAGE_RECTS {
            return Err(RenderError::InvalidDisplayList(
                pn_core::DisplayListError::CapacityExceeded {
                    max: MAX_DAMAGE_RECTS,
                },
            ));
        }
        list.finalize()?;
        let viewport = Rect::new(0, 0, self.surface.width(), self.surface.height());
        let effective_damage: &[Rect] = if damage.iter().any(|&d| rect_covers(d, viewport)) {
            &[]
        } else {
            damage
        };
        let mut frame_ops = 0usize;

        for band in [
            RenderBand::Chrome,
            RenderBand::GlyphGrid,
            RenderBand::Overlay,
        ] {
            let count = self.execute_band(list, band, effective_damage, viewport);
            self.stats.band_ops[band as usize] =
                self.stats.band_ops[band as usize].saturating_add(count);
            frame_ops = frame_ops.saturating_add(count);
        }

        self.stats.tile_evictions = self.tile_cache.evictions();
        self.stats.ops_executed = self.stats.ops_executed.saturating_add(frame_ops);
        self.stats.frames_submitted = self.stats.frames_submitted.saturating_add(1);
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
fn blit_provider_glyph(
    surface: &mut RgbaSurface,
    pixels_written: &mut u64,
    provider: &mut dyn GlyphProvider,
    scratch: &mut [u8],
    ch: char,
    ox: i32,
    oy: i32,
    fg_argb: u32,
    clip: Rect,
    rounded_clips: &[(Rect, u16)],
    sdf_aa: bool,
    damage: &[Rect],
) {
    let fg_a = (fg_argb >> 24) & 0xFF;
    if fg_a == 0 {
        return;
    }
    let key = GlyphKey {
        codepoint: u32::from(ch),
        font_role: 0,
        px_size_q4: 16 * 16,
        scale_q8: 256,
    };
    let Ok(metrics) = provider.rasterize_into(key, scratch) else {
        return;
    };
    let w = usize::from(metrics.width);
    let h = usize::from(metrics.height);
    let rgb = fg_argb & 0x00FF_FFFF;
    for ry in 0..h {
        let Some(y) = oy.checked_add(ry as i32) else {
            continue;
        };
        for rx in 0..w {
            let Some(&cov) = scratch.get(ry * w + rx) else {
                continue;
            };
            if cov == 0 {
                continue;
            }
            let Some(x) = ox.checked_add(rx as i32) else {
                continue;
            };
            if !point_in_rect(x, y, clip) {
                continue;
            }
            if !damage.is_empty() && !damage.iter().any(|d| point_in_rect(x, y, *d)) {
                continue;
            }
            let clip_cov = rounded_clip_coverage(x, y, rounded_clips, sdf_aa);
            let total_cov = mul_cov(cov, clip_cov);
            let a = (fg_a * u32::from(total_cov) + 127) / 255;
            if a == 0 {
                continue;
            }
            if surface.blend_pixel(x, y, (a << 24) | rgb) {
                *pixels_written = pixels_written.saturating_add(1);
            }
        }
    }
}

fn point_in_rect(x: i32, y: i32, rect: Rect) -> bool {
    rect.contains(x, y)
}

fn rect_covers(outer: Rect, inner: Rect) -> bool {
    if inner.width == 0 || inner.height == 0 {
        return true;
    }
    if outer.width == 0 || outer.height == 0 {
        return false;
    }
    let ox0 = i64::from(outer.x);
    let oy0 = i64::from(outer.y);
    let ox1 = ox0 + i64::from(outer.width);
    let oy1 = oy0 + i64::from(outer.height);
    let ix0 = i64::from(inner.x);
    let iy0 = i64::from(inner.y);
    let ix1 = ix0 + i64::from(inner.width);
    let iy1 = iy0 + i64::from(inner.height);
    ox0 <= ix0 && oy0 <= iy0 && ox1 >= ix1 && oy1 >= iy1
}

fn rects_pairwise_disjoint(rects: &[Rect]) -> bool {
    for (i, &a) in rects.iter().enumerate() {
        for &b in &rects[i + 1..] {
            let inter = intersect_rect(a, b);
            if inter.width > 0 && inter.height > 0 {
                return false;
            }
        }
    }
    true
}

fn intersect_rect(a: Rect, b: Rect) -> Rect {
    let x0 = i64::from(a.x).max(i64::from(b.x));
    let y0 = i64::from(a.y).max(i64::from(b.y));
    let x1 = (i64::from(a.x) + i64::from(a.width)).min(i64::from(b.x) + i64::from(b.width));
    let y1 = (i64::from(a.y) + i64::from(a.height)).min(i64::from(b.y) + i64::from(b.height));
    let rx = i32::try_from(x0).unwrap_or(if x0 < 0 { i32::MIN } else { i32::MAX });
    let ry = i32::try_from(y0).unwrap_or(if y0 < 0 { i32::MIN } else { i32::MAX });
    if x1 <= x0 || y1 <= y0 {
        Rect::new(rx, ry, 0, 0)
    } else {
        let w = u32::try_from(x1 - x0).unwrap_or(u32::MAX);
        let h = u32::try_from(y1 - y0).unwrap_or(u32::MAX);
        Rect::new(rx, ry, w, h)
    }
}

/// Bresenham walk state at the first step inside the clip span.
struct LineSpan {
    cx: i64,
    cy: i64,
    err: i64,
    /// Number of steps whose major-axis coordinate lies inside the clip span.
    steps: i64,
}

/// Returns the walk state of `draw_line` at the first step whose major-axis
/// coordinate lies inside `clip`. The walk runs from `(x0, y0)` to `(x1, y1)`.
/// The result also holds the number of steps that stay inside that span.
/// Returns `None` when no step reaches the span.
///
/// The closed form reproduces the walk exactly, so a clipped start paints the
/// same pixels as the unclipped walk would paint on the visible part.
fn clip_line_span(x0: i64, y0: i64, x1: i64, y1: i64, clip: Rect) -> Option<LineSpan> {
    let dx = (x1 - x0).abs();
    let ady = (y1 - y0).abs();
    let x_major = dx >= ady;
    let (amajor, aminor) = if x_major { (dx, ady) } else { (ady, dx) };
    let (m0, m1, span_lo, span_len) = if x_major {
        (x0, x1, i64::from(clip.x), i64::from(clip.width))
    } else {
        (y0, y1, i64::from(clip.y), i64::from(clip.height))
    };
    if span_len == 0 {
        return None;
    }
    let span_hi = span_lo + span_len - 1;
    let (k_lo, k_hi) = if m0 <= m1 {
        (span_lo - m0, span_hi - m0)
    } else {
        (m0 - span_hi, m0 - span_lo)
    };
    let k_lo = k_lo.max(0);
    let k_hi = k_hi.min(amajor);
    if k_lo > k_hi {
        return None;
    }
    let steps = k_hi - k_lo + 1;
    if k_lo == 0 {
        // The start already lies inside the span. This return also keeps an
        // `amajor == 0` point away from the division below.
        return Some(LineSpan {
            cx: x0,
            cy: y0,
            err: dx - ady,
            steps,
        });
    }
    let sx = if x0 < x1 { 1i64 } else { -1i64 };
    let sy = if y0 < y1 { 1i64 } else { -1i64 };
    let k = i128::from(k_lo);
    let dx_w = i128::from(dx);
    let ady_w = i128::from(ady);
    // Minor-axis steps after `k_lo` major-axis steps; ties round toward the end.
    let minor_steps = (2 * i128::from(aminor) * k + i128::from(amajor)) / (2 * i128::from(amajor));
    let err = if x_major {
        dx_w - ady_w * (k + 1) + dx_w * minor_steps
    } else {
        dx_w - ady_w + dx_w * k - ady_w * minor_steps
    };
    let minor_steps = i64::try_from(minor_steps).ok()?;
    let err = i64::try_from(err).ok()?;
    let (cx, cy) = if x_major {
        (x0 + k_lo * sx, y0 + minor_steps * sy)
    } else {
        (x0 + minor_steps * sx, y0 + k_lo * sy)
    };
    Some(LineSpan { cx, cy, err, steps })
}
#[cfg(test)]
fn rect_distance_axis(v: i32, start: i32, end_excl: i32) -> i32 {
    let dist = if v < start {
        i64::from(start) - i64::from(v)
    } else if v >= end_excl {
        i64::from(v) - i64::from(end_excl) + 1
    } else {
        0
    };
    i32::try_from(dist).unwrap_or(i32::MAX)
}

#[cfg(test)]
fn rect_distance_axis_span(v: i32, start: i32, span: u32) -> i32 {
    let start_i64 = i64::from(start);
    let end_excl = start_i64 + i64::from(span);
    let v_i64 = i64::from(v);
    let dist = if v_i64 < start_i64 {
        start_i64 - v_i64
    } else if v_i64 >= end_excl {
        v_i64 - end_excl + 1
    } else {
        0
    };
    i32::try_from(dist).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draw_line_and_geometry_helpers_do_not_overflow_on_extreme_i32_coords() {
        let Ok(mut comp) = SoftwareCompositor::new(32, 32, 0xFF00_0000) else {
            panic!("compositor init failed");
        };
        let mut list = SrxDisplayList::new();
        assert!(
            list.push(
                RenderBand::Chrome,
                DisplayOp::HairlineRule {
                    x0: i32::MIN,
                    y0: i32::MIN,
                    x1: i32::MAX,
                    y1: i32::MAX,
                    color_argb: 0xFFFF_FFFF,
                },
            )
            .is_ok()
        );
        assert!(
            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: Rect::new(i32::MIN + 2, i32::MIN + 2, 100, 100),
                    color_argb: 0xFFFF_0000,
                    radius_px: 10,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )
            .is_ok()
        );
        assert!(comp.submit_frame(&list, &[]).is_ok());
        // The diagonal crosses (0, 0)..(31, 31); the fill rect stays off-screen.
        assert_eq!(comp.stats().pixels_written, 32);
        assert_eq!(
            comp.surface().get_pixel(0, 0),
            Some([0xFF, 0xFF, 0xFF, 0xFF])
        );
        assert_eq!(
            comp.surface().get_pixel(31, 31),
            Some([0xFF, 0xFF, 0xFF, 0xFF])
        );
        assert_eq!(rect_distance_axis(i32::MIN, i32::MAX, i32::MAX), i32::MAX);
        assert_eq!(rect_distance_axis(i32::MAX, i32::MIN, i32::MIN), i32::MAX);
    }

    /// Renders one white hairline on a black surface and returns the written
    /// pixel count plus the row-major list of white pixel coordinates.
    fn hairline_pixels(
        width: u32,
        height: u32,
        (x0, y0, x1, y1): (i32, i32, i32, i32),
    ) -> (u64, Vec<(u32, u32)>) {
        let Ok(mut comp) = SoftwareCompositor::new(width, height, 0xFF00_0000) else {
            panic!("compositor init failed");
        };
        let mut list = SrxDisplayList::new();
        assert!(
            list.push(
                RenderBand::Chrome,
                DisplayOp::HairlineRule {
                    x0,
                    y0,
                    x1,
                    y1,
                    color_argb: 0xFFFF_FFFF,
                },
            )
            .is_ok()
        );
        assert!(comp.submit_frame(&list, &[]).is_ok());
        let mut lit = Vec::new();
        for y in 0..height {
            for x in 0..width {
                if comp.surface().get_pixel(x, y) == Some([0xFF, 0xFF, 0xFF, 0xFF]) {
                    lit.push((x, y));
                }
            }
        }
        (comp.stats().pixels_written, lit)
    }

    #[test]
    fn draw_line_reaches_the_clip_when_the_start_lies_far_outside_it() {
        // Both endpoint orders must paint the same 64 pixels on row 5.
        let (forward_count, forward) = hairline_pixels(64, 64, (-20_000, 5, 100, 5));
        let (reverse_count, reverse) = hairline_pixels(64, 64, (100, 5, -20_000, 5));
        assert_eq!(forward_count, 64);
        assert_eq!(reverse_count, 64);
        assert_eq!(forward.len(), 64);
        assert!(forward.iter().all(|&(_, y)| y == 5));
        assert_eq!(forward, reverse);

        // A line that never enters the clip writes nothing.
        let (outside_count, outside) = hairline_pixels(64, 64, (-20_000, 70, 100, 70));
        assert_eq!(outside_count, 0);
        assert!(outside.is_empty());

        // A diagonal from far outside paints its visible part (0, 0)..(10, 10).
        let (diag_count, diag) = hairline_pixels(64, 64, (-20_000, -20_000, 10, 10));
        assert_eq!(diag_count, 11);
        assert_eq!(diag, (0u32..=10).map(|i| (i, i)).collect::<Vec<_>>());
    }

    #[test]
    fn draw_line_clipped_start_matches_the_unclipped_walk_bit_for_bit() {
        // Bresenham is translation invariant. Render each segment once with the
        // start inside a large surface, then shifted by (-40, -40) so the start
        // lies outside a 64x64 surface. The visible pixels must be identical.
        // The fixtures cover all eight octants in both major-axis directions.
        let segments: [(i32, i32, i32, i32); 10] = [
            (2, 9, 102, 56),
            (2, 9, 56, 102),
            (122, 66, 22, 19),
            (66, 122, 19, 22),
            (3, 100, 101, 7),
            (100, 3, 7, 101),
            (121, 3, 22, 70),
            (3, 121, 70, 22),
            (2, 2, 102, 102),
            (2, 3, 101, 70),
        ];
        for (x0, y0, x1, y1) in segments {
            // The shifted start must lie outside the 64 px span on the major
            // axis, so the clip skips at least one step before the walk.
            let x_major = (x1 - x0).abs() >= (y1 - y0).abs();
            let start_major = if x_major { x0 - 40 } else { y0 - 40 };
            assert!(
                !(0..64).contains(&start_major),
                "segment {x0},{y0}->{x1},{y1} must start outside the span"
            );
            let (_, reference) = hairline_pixels(128, 128, (x0, y0, x1, y1));
            let expected: Vec<(u32, u32)> = reference
                .into_iter()
                .filter(|&(x, y)| (40..104).contains(&x) && (40..104).contains(&y))
                .map(|(x, y)| (x - 40, y - 40))
                .collect();
            let (count, shifted) = hairline_pixels(64, 64, (x0 - 40, y0 - 40, x1 - 40, y1 - 40));
            assert!(
                !expected.is_empty(),
                "segment {x0},{y0}->{x1},{y1} must be visible"
            );
            assert_eq!(shifted, expected, "segment {x0},{y0}->{x1},{y1}");
            assert_eq!(
                count as usize,
                expected.len(),
                "segment {x0},{y0}->{x1},{y1}"
            );
        }
    }

    #[test]
    fn glyph_slab_uses_validated_utf8_byte_offsets_and_exposes_readonly_getters() {
        let Ok(mut comp) = SoftwareCompositor::new(64, 32, 0xFF00_0000) else {
            panic!("compositor init failed");
        };
        let buf = "café─中";
        comp.set_glyph_buffer(buf);
        assert_eq!(comp.glyph_text(), buf);
        assert!(comp.shaped_runs().is_empty());
        assert!(comp.atlases().is_empty());

        let mut list = SrxDisplayList::new();
        // Valid byte slice covering "─中" starting after "café" (5 bytes).
        assert!(
            list.push(
                RenderBand::GlyphGrid,
                DisplayOp::GlyphSlab {
                    rect: Rect::new(0, 0, 32, 16),
                    cols: 4,
                    rows: 1,
                    cell_w: 8,
                    cell_h: 16,
                    fg_argb: 0xFFFF_FFFF,
                    bg_argb: 0xFF00_0000,
                    glyph_offset: "café".len() as u32,
                    glyph_len: "─中".len() as u32,
                },
            )
            .is_ok()
        );
        // Invalid mid-character byte offset must fail closed without panicking.
        assert!(
            list.push(
                RenderBand::GlyphGrid,
                DisplayOp::GlyphSlab {
                    rect: Rect::new(0, 16, 32, 16),
                    cols: 4,
                    rows: 1,
                    cell_w: 8,
                    cell_h: 16,
                    fg_argb: 0xFFFF_FFFF,
                    bg_argb: 0xFF00_0000,
                    glyph_offset: 4, // mid-'é'
                    glyph_len: 2,
                },
            )
            .is_ok()
        );
        assert!(comp.submit_frame(&list, &[]).is_ok());
    }

    #[test]
    fn hostile_glyph_slab_ime_atlas_and_shadow_bounds_do_not_panic_or_spin() {
        let Ok(mut comp) = SoftwareCompositor::new(32, 32, 0xFF00_0000) else {
            panic!("compositor init failed");
        };
        comp.set_glyph_buffer("A".repeat(2_048));
        let Some(atlas) = RgbaAtlas::new(1, 2, 2, vec![0xFFu8; 2 * 2 * 4]) else {
            panic!("atlas init failed");
        };
        comp.register_atlas(atlas);

        let mut list = SrxDisplayList::new();
        assert!(
            list.push(
                RenderBand::GlyphGrid,
                DisplayOp::GlyphSlab {
                    rect: Rect::new(0, 0, 32, 32),
                    cols: u16::MAX,
                    rows: u16::MAX,
                    cell_w: u16::MAX,
                    cell_h: u16::MAX,
                    fg_argb: 0xFFFF_FFFF,
                    bg_argb: 0xFF00_0000,
                    glyph_offset: 0,
                    glyph_len: 2_048,
                },
            )
            .is_ok()
        );
        assert!(
            list.push(
                RenderBand::Overlay,
                DisplayOp::ImeUnderline {
                    x: -10,
                    y: 4,
                    width: u32::MAX,
                    color_argb: 0xFF00_FF00,
                    dashed: true,
                },
            )
            .is_ok()
        );
        assert!(
            list.push(
                RenderBand::Overlay,
                DisplayOp::AtlasQuad {
                    dst: Rect::new(-5, -5, u32::MAX, u32::MAX),
                    src: Rect::new(0, 0, u32::MAX, u32::MAX),
                    atlas_id: 1,
                    tint_argb: 0xFFFF_FFFF,
                },
            )
            .is_ok()
        );
        assert!(
            list.push(
                RenderBand::Chrome,
                DisplayOp::ShadowRect {
                    rect: Rect::new(0, 0, u32::MAX, u32::MAX),
                    spread_px: 4,
                    blur_px: 4,
                    radius_px: 0,
                    color_argb: 0x8000_0000,
                },
            )
            .is_ok()
        );
        assert!(comp.submit_frame(&list, &[]).is_ok());

        let huge = Rect::new(0, 0, u32::MAX, u32::MAX);
        assert!(point_in_rect(10, 10, huge));
        assert_eq!(
            intersect_rect(huge, Rect::new(2, 3, 10, 12)),
            Rect::new(2, 3, 10, 12)
        );
        assert_eq!(rect_distance_axis_span(10, 0, u32::MAX), 0);
        assert_eq!(rect_distance_axis_span(-3, 0, u32::MAX), 3);
    }

    #[test]
    fn submit_frame_rejects_oversized_damage_without_mutating_stats() {
        let Ok(mut comp) = SoftwareCompositor::new(16, 16, 0xFF00_0000) else {
            panic!("compositor init failed");
        };
        let list = SrxDisplayList::new();
        let too_many = vec![Rect::new(0, 0, 1, 1); MAX_DAMAGE_RECTS + 1];
        assert_eq!(
            comp.submit_frame(&list, &too_many),
            Err(RenderError::InvalidDisplayList(
                pn_core::DisplayListError::CapacityExceeded {
                    max: MAX_DAMAGE_RECTS,
                },
            ))
        );
        assert_eq!(comp.stats().frames_submitted, 0);
    }

    #[test]
    fn ime_underline_clipping_preserves_dash_phase_and_cached_tile_clips_negative_origin() {
        let Ok(mut unclipped) = SoftwareCompositor::new(32, 16, 0xFF00_0000) else {
            panic!("compositor init failed");
        };
        let Ok(mut clipped) =
            SoftwareCompositor::new_with_tile_budget(32, 16, 0xFF00_0000, 4, 4096, true)
        else {
            panic!("compositor init failed");
        };
        let mut full_list = SrxDisplayList::new();
        assert!(
            full_list
                .push(
                    RenderBand::Overlay,
                    DisplayOp::ImeUnderline {
                        x: 2,
                        y: 6,
                        width: 24,
                        color_argb: 0xFFFF_AA00,
                        dashed: true,
                    },
                )
                .is_ok()
        );
        assert!(unclipped.submit_frame(&full_list, &[]).is_ok());

        let mut clip_list = SrxDisplayList::new();
        let sub_clip = Rect::new(5, 0, 18, 16);
        assert!(
            clip_list
                .push(
                    RenderBand::Overlay,
                    DisplayOp::ClipPush {
                        rect: sub_clip,
                        radius_px: 0,
                    },
                )
                .is_ok()
        );
        assert!(
            clip_list
                .push(
                    RenderBand::Overlay,
                    DisplayOp::ImeUnderline {
                        x: 2,
                        y: 6,
                        width: 24,
                        color_argb: 0xFFFF_AA00,
                        dashed: true,
                    },
                )
                .is_ok()
        );
        assert!(
            clip_list
                .push(RenderBand::Overlay, DisplayOp::ClipPop)
                .is_ok()
        );
        assert!(clipped.submit_frame(&clip_list, &[]).is_ok());
        for x in 5u32..23u32 {
            assert_eq!(
                clipped.surface().get_pixel(x, 6),
                unclipped.surface().get_pixel(x, 6)
            );
            assert_eq!(
                clipped.surface().get_pixel(x, 7),
                unclipped.surface().get_pixel(x, 7)
            );
        }

        // CachedVectorTile at (-2, -2) paints its bottom-right 2x2 texels at (0..2, 0..2).
        let mut tile_px = vec![0u8; 4 * 4 * 4];
        for y in 0usize..4 {
            for x in 0usize..4 {
                let idx = (y * 4 + x) * 4;
                tile_px[idx] = (x * 60) as u8;
                tile_px[idx + 1] = (y * 60) as u8;
                tile_px[idx + 2] = 0xAA;
                tile_px[idx + 3] = 0xFF;
            }
        }
        assert!(clipped.tile_cache_mut().insert(crate::surface::CachedTile {
            tile_hash: 99,
            width: 4,
            height: 4,
            pixels: tile_px,
        }));
        let mut tile_list = SrxDisplayList::new();
        assert!(
            tile_list
                .push(
                    RenderBand::Overlay,
                    DisplayOp::CachedVectorTile {
                        rect: Rect::new(-2, -2, 4, 4),
                        tile_hash: 99,
                    },
                )
                .is_ok()
        );
        assert!(clipped.submit_frame(&tile_list, &[]).is_ok());
        assert_eq!(
            clipped.surface().get_pixel(0, 0),
            Some([120, 120, 0xAA, 0xFF])
        );
        assert_eq!(
            clipped.surface().get_pixel(1, 1),
            Some([180, 180, 0xAA, 0xFF])
        );
    }

    #[test]
    fn shaped_run_handles_u32_max_width_zero_height_and_unsafe_ui_chars() {
        let Ok(mut comp) = SoftwareCompositor::new(32, 16, 0xFF00_0000) else {
            panic!("compositor init failed");
        };
        comp.register_shaped_run(1, "\x1b\u{202E}\u{E0041}A");
        let mut zero_h = SrxDisplayList::new();
        assert!(
            zero_h
                .push(
                    RenderBand::GlyphGrid,
                    DisplayOp::ShapedRun {
                        rect: Rect::new(0, 0, 32, 0),
                        fg_argb: 0xFFFF_FFFF,
                        run_id: 1,
                    },
                )
                .is_ok()
        );
        assert!(comp.submit_frame(&zero_h, &[]).is_ok());
        assert_eq!(comp.stats().pixels_written, 0);

        let mut wide = SrxDisplayList::new();
        assert!(
            wide.push(
                RenderBand::GlyphGrid,
                DisplayOp::ShapedRun {
                    rect: Rect::new(0, 0, u32::MAX, 16),
                    fg_argb: 0xFFFF_FFFF,
                    run_id: 1,
                },
            )
            .is_ok()
        );
        assert!(comp.submit_frame(&wide, &[]).is_ok());
        // With unsafe control/BiDi/Tag chars stripped, 'A' renders in cell 0 (x in 0..8).
        assert!(comp.stats().pixels_written > 0);
        let mut cell0_lit = false;
        let mut cell1_lit = false;
        for y in 0..16u32 {
            for x in 0..8u32 {
                if comp.surface().get_pixel(x, y) == Some([0xFF, 0xFF, 0xFF, 0xFF]) {
                    cell0_lit = true;
                }
            }
            for x in 8..16u32 {
                if comp.surface().get_pixel(x, y) == Some([0xFF, 0xFF, 0xFF, 0xFF]) {
                    cell1_lit = true;
                }
            }
        }
        assert!(cell0_lit);
        assert!(!cell1_lit);
    }

    fn naive_reference_fill(
        surface: &mut RgbaSurface,
        rect: Rect,
        argb: u32,
        clip: Rect,
        damage: &[Rect],
    ) -> u64 {
        let clipped = intersect_rect(rect, clip);
        let mut written = 0u64;
        for py in i64::from(clipped.y)..(i64::from(clipped.y) + i64::from(clipped.height)) {
            let Ok(y) = i32::try_from(py) else { continue };
            for px in i64::from(clipped.x)..(i64::from(clipped.x) + i64::from(clipped.width)) {
                let Ok(x) = i32::try_from(px) else { continue };
                if !damage.is_empty() && !damage.iter().any(|d| point_in_rect(x, y, *d)) {
                    continue;
                }
                if surface.blend_pixel(x, y, argb) {
                    written = written.saturating_add(1);
                }
            }
        }
        written
    }

    #[test]
    fn stage_a_fast_paths_match_naive_reference_bit_for_bit() {
        let vp = Rect::new(0, 0, 64, 48);
        let mut list = SrxDisplayList::new();
        assert!(
            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: vp,
                    color_argb: 0xFF10_2030,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )
            .is_ok()
        );
        assert!(
            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: Rect::new(4, 4, 24, 20),
                    color_argb: 0x00AA_BBCC,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )
            .is_ok()
        );
        assert!(
            list.push(
                RenderBand::Overlay,
                DisplayOp::FillRect {
                    rect: Rect::new(8, 8, 48, 32),
                    color_argb: 0x8020_4080,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )
            .is_ok()
        );

        let damage_cases: &[&[Rect]] = &[
            &[],
            &[vp],
            &[Rect::new(10, 10, 20, 16)],
            &[Rect::new(0, 0, 20, 20), Rect::new(24, 12, 24, 24)],
            &[Rect::new(8, 8, 24, 20), Rect::new(16, 12, 24, 20)],
        ];

        for damage in damage_cases {
            let Ok(mut comp) = SoftwareCompositor::new(64, 48, 0xFF00_0000) else {
                panic!("compositor init");
            };
            assert!(comp.submit_frame(&list, damage).is_ok());

            let Ok(mut ref_surf) = RgbaSurface::new(64, 48) else {
                panic!("surface init");
            };
            ref_surf.clear(0xFF00_0000);
            let mut ref_written = 0u64;
            ref_written += naive_reference_fill(&mut ref_surf, vp, 0xFF10_2030, vp, damage);
            ref_written += naive_reference_fill(
                &mut ref_surf,
                Rect::new(4, 4, 24, 20),
                0x00AA_BBCC,
                vp,
                damage,
            );
            ref_written += naive_reference_fill(
                &mut ref_surf,
                Rect::new(8, 8, 48, 32),
                0x8020_4080,
                vp,
                damage,
            );

            assert_eq!(comp.surface().pixels(), ref_surf.pixels());
            assert_eq!(comp.stats().pixels_written, ref_written);
            if damage.is_empty() || (damage.len() == 1 && rect_covers(damage[0], vp)) {
                assert_eq!(comp.stats().band0_clears, 1);
                assert_eq!(comp.stats().flat_rect_fast_fills, 1);
            }
        }
    }

    #[test]
    fn default_tile_cache_budget_tracks_feature_flag() {
        let Ok(comp) = SoftwareCompositor::new(32, 32, 0xFF00_0000) else {
            panic!("compositor init");
        };
        #[cfg(feature = "desktop-vector-tiles")]
        assert_eq!(comp.tile_cache().max_bytes(), 4 * 1024 * 1024);
        #[cfg(not(feature = "desktop-vector-tiles"))]
        assert_eq!(comp.tile_cache().max_bytes(), 0);
    }

    #[test]
    fn atlas_quad_uses_rgba_atlas() {
        let Ok(mut comp) = SoftwareCompositor::new(16, 16, 0xFF00_0000) else {
            panic!("compositor init");
        };
        let Some(atlas) = RgbaAtlas::new(7, 2, 2, [0x80, 0x40, 0x20, 0xFF].repeat(4)) else {
            panic!("atlas init");
        };
        comp.register_atlas(atlas);
        let mut list = SrxDisplayList::new();
        assert!(
            list.push(
                RenderBand::Overlay,
                DisplayOp::AtlasQuad {
                    dst: Rect::new(2, 2, 4, 4),
                    src: Rect::new(0, 0, 2, 2),
                    atlas_id: 7,
                    tint_argb: 0xFFFF_FFFF,
                },
            )
            .is_ok()
        );
        assert!(comp.submit_frame(&list, &[]).is_ok());
        assert_eq!(
            comp.surface().get_pixel(3, 3),
            Some([0x80, 0x40, 0x20, 0xFF])
        );
    }

    #[test]
    fn shaped_runs_caps_at_2048() {
        let Ok(mut comp) = SoftwareCompositor::new(16, 16, 0xFF00_0000) else {
            panic!("compositor init");
        };
        for id in 0..(MAX_SHAPED_RUNS as u64 + 16) {
            comp.register_shaped_run(id, "ok");
        }
        assert_eq!(comp.shaped_runs().len(), MAX_SHAPED_RUNS);
        // Existing ID update still works at capacity.
        comp.register_shaped_run(0, "updated");
        assert_eq!(comp.shaped_runs()[0].1, "updated");
        assert_eq!(comp.shaped_runs().len(), MAX_SHAPED_RUNS);
    }

    #[derive(Clone, Debug)]
    struct CountingProvider {
        calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    }

    impl GlyphProvider for CountingProvider {
        fn rasterize_into(
            &mut self,
            key: GlyphKey,
            dst_r8: &mut [u8],
        ) -> Result<pn_core::GlyphMetrics, pn_core::GlyphError> {
            self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Rom8x16Provider.rasterize_into(key, dst_r8)
        }

        fn clone_box(&self) -> Box<dyn GlyphProvider> {
            Box::new(self.clone())
        }
    }

    #[test]
    fn zero_area_shadow_and_transparent_glyph_ops_skip_provider() -> Result<(), RenderError> {
        let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut comp = SoftwareCompositor::new(32, 32, 0xFF00_0000)?;
        comp.set_glyph_provider(Box::new(CountingProvider {
            calls: std::sync::Arc::clone(&calls),
        }));
        comp.set_glyph_buffer("ABCD");
        comp.register_shaped_run(1, "EFGH");

        let mut list = SrxDisplayList::new();
        // Zero-area shadow with non-zero spread/blur must paint nothing.
        list.push(
            RenderBand::Chrome,
            DisplayOp::ShadowRect {
                rect: Rect::new(8, 8, 0, 12),
                spread_px: 4,
                blur_px: 4,
                radius_px: 2,
                color_argb: 0xFFFF_0000,
            },
        )?;
        // Zero-area GlyphSlab must paint nothing and skip glyph rasterization.
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(0, 0, 0, 16),
                cols: 4,
                rows: 1,
                cell_w: 8,
                cell_h: 16,
                fg_argb: 0xFFFF_FFFF,
                bg_argb: 0xFF10_2030,
                glyph_offset: 0,
                glyph_len: 4,
            },
        )?;
        // Transparent foreground GlyphSlab and ShapedRun must skip glyph provider calls.
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(0, 0, 32, 16),
                cols: 4,
                rows: 1,
                cell_w: 8,
                cell_h: 16,
                fg_argb: 0x00FF_FFFF,
                bg_argb: 0x0000_0000,
                glyph_offset: 0,
                glyph_len: 4,
            },
        )?;
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::ShapedRun {
                rect: Rect::new(0, 16, 32, 16),
                fg_argb: 0x00FF_FFFF,
                run_id: 1,
            },
        )?;
        comp.submit_frame(&list, &[])?;
        assert_eq!(comp.stats().pixels_written, 0);
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        assert_eq!(comp.surface().get_pixel(8, 8), Some([0, 0, 0, 255]));
        Ok(())
    }
}
