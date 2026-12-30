//! Construction, accessors, and resource registration for [`SoftwareCompositor`].

use std::collections::HashMap;

use pn_core::{EffectIntent, GlyphProvider, Rect, RenderError, SrxDisplayList};

use super::{CompositorStats, MAX_GLYPH_SCRATCH_BYTES, MAX_SHAPED_RUNS, SoftwareCompositor};
use crate::optical::{OpticalBlurPipeline, OpticalPassOutcome};
use crate::pacer::PacingMode;
use crate::rom_glyph::Rom8x16Provider;
use crate::surface::{RgbaAtlas, RgbaSurface, VectorTileCache};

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
}
