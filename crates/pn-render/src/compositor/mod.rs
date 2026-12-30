//! Three-band pure-Rust software [`RenderBackend`] compositor for [`SrxDisplayList`].

use std::collections::HashMap;

use pn_core::GlyphProvider;
#[cfg(doc)]
use pn_core::{RenderBackend, SrxDisplayList};

use crate::optical::OpticalBlurPipeline;
use crate::surface::{RgbaAtlas, RgbaSurface, VectorTileCache};

mod blit;
mod fill;
mod frame;
mod geometry;
mod line;
mod state;
#[cfg(test)]
mod tests;
mod text;

/// Maximum damage rectangles accepted per [`SoftwareCompositor::submit_frame`] call.
pub const MAX_DAMAGE_RECTS: usize = 1_024;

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
