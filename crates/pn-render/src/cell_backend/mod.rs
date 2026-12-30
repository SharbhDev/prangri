//! `DisplayListCellBackend` projecting `SrxDisplayList` onto `pn_sbc::DirtyGrid` (`0 B` tiles).

use std::collections::HashMap;

#[cfg(doc)]
use pn_core::RenderBackend;
use pn_sbc::{BG_CANVAS_SLOT, BlitError, C8Palette, Cell, DirtyGrid, PixelColor, SLOT_FG_PRIMARY};

mod execute;
mod grid;
mod shapes;
mod text;

use grid::{nearest_c8_color, truncate_utf8};

/// Hard upper bound on the shared UTF-8 glyph buffer (`256 KiB`).
pub const MAX_CELL_GLYPH_BUFFER_BYTES: usize = 262_144;

/// Hard upper bound on distinct `ShapedRun` strings cached inside [`DisplayListCellBackend`].
pub const MAX_CELL_SHAPED_RUNS: usize = 2_048;

/// Hard upper bound on each cached `ShapedRun` UTF-8 payload (`4 KiB`).
pub const MAX_CELL_SHAPED_RUN_BYTES: usize = 4_096;

/// Maximum character cells scanned per `GlyphSlab` or `ShapedRun` projection.
const MAX_CELL_GLYPH_CHARS: usize = 65_536;

/// Telemetry counters recorded by [`DisplayListCellBackend`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellBackendStats {
    pub frames_submitted: u64,
    pub ops_executed: usize,
    pub cells_written: u64,
    pub shadow_ops_skipped: u64,
    pub vector_tile_bytes_allocated: usize,
}

/// Zero-vector-tile [`RenderBackend`] lowering `SrxDisplayList` onto an `8x16` [`DirtyGrid`].
#[derive(Clone, Debug)]
pub struct DisplayListCellBackend {
    grid: DirtyGrid,
    palette: C8Palette,
    default_fg: PixelColor,
    default_bg: PixelColor,
    glyph_text: String,
    shaped_runs: HashMap<u64, String>,
    stats: CellBackendStats,
}

impl DisplayListCellBackend {
    /// Creates a cell backend covering `(cols, rows)` with zero vector-tile allocation.
    pub fn new(cols: u32, rows: u32, palette: C8Palette) -> Result<Self, BlitError> {
        let bg_argb = palette.get(BG_CANVAS_SLOT).unwrap_or(0xFF00_0000);
        let fg_argb = palette.get(SLOT_FG_PRIMARY).unwrap_or(0xFFFF_FFFF);
        let default_bg = nearest_c8_color(&palette, bg_argb);
        let default_fg = nearest_c8_color(&palette, fg_argb);
        let grid = DirtyGrid::new(0, 0, cols, rows, Cell::new(' ', default_fg, default_bg))?;
        Ok(Self {
            grid,
            palette,
            default_fg,
            default_bg,
            glyph_text: String::new(),
            shaped_runs: HashMap::new(),
            stats: CellBackendStats::default(),
        })
    }

    /// Replaces the shared UTF-8 glyph buffer referenced by `GlyphSlab` operations.
    pub fn set_glyph_buffer(&mut self, text: impl Into<String>) {
        self.glyph_text = truncate_utf8(text.into(), MAX_CELL_GLYPH_BUFFER_BYTES);
    }

    /// Registers or replaces a `ShapedRun` text payload by ID.
    pub fn register_shaped_run(&mut self, run_id: u64, text: impl Into<String>) {
        if !self.shaped_runs.contains_key(&run_id) && self.shaped_runs.len() >= MAX_CELL_SHAPED_RUNS
        {
            return;
        }
        self.shaped_runs.insert(
            run_id,
            truncate_utf8(text.into(), MAX_CELL_SHAPED_RUN_BYTES),
        );
    }

    /// Borrows the underlying `8x16` cell grid.
    #[must_use]
    pub const fn grid(&self) -> &DirtyGrid {
        &self.grid
    }

    /// Mutably borrows the underlying `8x16` cell grid.
    pub fn grid_mut(&mut self) -> &mut DirtyGrid {
        &mut self.grid
    }

    /// Returns cumulative backend statistics.
    #[must_use]
    pub const fn stats(&self) -> CellBackendStats {
        self.stats
    }

    /// Always returns `0` because SBC cells allocate zero vector tile cache bytes.
    #[must_use]
    pub const fn vector_tile_bytes(&self) -> usize {
        self.stats.vector_tile_bytes_allocated
    }
}

#[cfg(test)]
mod tests;
