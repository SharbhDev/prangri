//! `DisplayListCellBackend` projecting `SrxDisplayList` onto `pn_sbc::DirtyGrid` (`0 B` tiles).

use std::collections::HashMap;

use pn_core::{DisplayOp, Rect, RenderBackend, RenderBand, RenderError, SrxDisplayList};
use pn_sbc::{
    BG_CANVAS_SLOT, BlitError, C8Palette, Cell, DirtyGrid, GLYPH_HEIGHT, GLYPH_WIDTH, PixelColor,
    SLOT_FG_PRIMARY, argb_to_rgb,
};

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
        self.glyph_text = text.into();
    }

    /// Registers or replaces a `ShapedRun` text payload by ID.
    pub fn register_shaped_run(&mut self, run_id: u64, text: impl Into<String>) {
        self.shaped_runs.insert(run_id, text.into());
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

    fn execute_band(&mut self, list: &SrxDisplayList, band: RenderBand, viewport: Rect) -> usize {
        let mut clip_stack = vec![viewport];
        let mut executed = 0usize;

        for tagged in list.ops() {
            if tagged.band != band {
                continue;
            }
            executed = executed.saturating_add(1);
            let clip = clip_stack.last().copied().unwrap_or(viewport);
            match tagged.op {
                DisplayOp::ClipPush { rect, .. } => clip_stack.push(intersect_rect(clip, rect)),
                DisplayOp::ClipPop => {
                    if clip_stack.len() > 1 {
                        let _ = clip_stack.pop();
                    }
                }
                DisplayOp::ShadowRect { .. } => {
                    self.stats.shadow_ops_skipped = self.stats.shadow_ops_skipped.saturating_add(1);
                }
                DisplayOp::FillRect {
                    rect, color_argb, ..
                } => self.fill_cells(rect, color_argb, clip),
                DisplayOp::HairlineRule {
                    x0,
                    y0,
                    x1,
                    y1,
                    color_argb,
                } => self.draw_rule(x0, y0, x1, y1, color_argb, clip),
                DisplayOp::GlyphSlab {
                    rect,
                    cols,
                    rows,
                    fg_argb,
                    bg_argb,
                    glyph_offset,
                    glyph_len,
                    ..
                } => self.draw_glyph_slab(
                    rect,
                    cols,
                    rows,
                    fg_argb,
                    bg_argb,
                    glyph_offset,
                    glyph_len,
                    clip,
                ),
                DisplayOp::ShapedRun {
                    rect,
                    fg_argb,
                    run_id,
                } => self.draw_shaped_run(rect, fg_argb, run_id, clip),
                DisplayOp::ImeUnderline {
                    x,
                    y,
                    width,
                    color_argb,
                    ..
                } => {
                    let rule_rect = Rect::new(x, y, width, GLYPH_HEIGHT as u32);
                    self.fill_rule_glyph(rule_rect, '_', color_argb, clip);
                }
                DisplayOp::AtlasQuad { .. } | DisplayOp::CachedVectorTile { .. } => {}
            }
        }
        executed
    }

    fn set_cell_checked(&mut self, col: i64, row: i64, cell: Cell, clip: Rect) {
        write_grid_cell(
            &mut self.grid,
            &mut self.stats.cells_written,
            col,
            row,
            cell,
            clip,
        );
    }

    fn fill_cells(&mut self, rect: Rect, color_argb: u32, clip: Rect) {
        if (color_argb >> 24) == 0 {
            return;
        }
        let bg = nearest_c8_color(&self.palette, color_argb);
        let clipped = intersect_rect(rect, clip);
        if clipped.width == 0 || clipped.height == 0 {
            return;
        }
        let (c0, c1, r0, r1) = rect_to_cell_bounds(clipped);
        for r in r0..r1 {
            for c in c0..c1 {
                self.set_cell_checked(c, r, Cell::new(' ', self.default_fg, bg), clip);
            }
        }
    }

    fn fill_rule_glyph(&mut self, rect: Rect, ch: char, color_argb: u32, clip: Rect) {
        let fg = nearest_c8_color(&self.palette, color_argb);
        let clipped = intersect_rect(rect, clip);
        if clipped.width == 0 || clipped.height == 0 {
            return;
        }
        let (c0, c1, r0, r1) = rect_to_cell_bounds(clipped);
        for r in r0..r1 {
            for c in c0..c1 {
                let bg = self
                    .grid
                    .cell(c as u32, r as u32)
                    .map_or(self.default_bg, |cell| cell.bg);
                write_grid_cell(
                    &mut self.grid,
                    &mut self.stats.cells_written,
                    c,
                    r,
                    Cell::new(ch, fg, bg),
                    clip,
                );
            }
        }
    }

    fn draw_rule(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color_argb: u32, clip: Rect) {
        let (ch, rect) = if (y1 - y0).abs() <= (x1 - x0).abs() {
            let lx = x0.min(x1);
            let w = (x1 - x0).unsigned_abs().max(1);
            ('-', Rect::new(lx, y0, w, GLYPH_HEIGHT as u32))
        } else {
            let ly = y0.min(y1);
            let h = (y1 - y0).unsigned_abs().max(1);
            ('|', Rect::new(x0, ly, GLYPH_WIDTH as u32, h))
        };
        self.fill_rule_glyph(rect, ch, color_argb, clip);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_glyph_slab(
        &mut self,
        rect: Rect,
        cols: u16,
        rows: u16,
        fg_argb: u32,
        bg_argb: u32,
        glyph_offset: u32,
        glyph_len: u32,
        clip: Rect,
    ) {
        if (bg_argb >> 24) != 0 {
            self.fill_cells(rect, bg_argb, clip);
        }
        if cols == 0 || rows == 0 {
            return;
        }
        let start = (glyph_offset as usize).min(self.glyph_text.len());
        let end = start
            .saturating_add(glyph_len as usize)
            .min(self.glyph_text.len());
        if !self.glyph_text.is_char_boundary(start) || !self.glyph_text.is_char_boundary(end) {
            return;
        }
        let fg = nearest_c8_color(&self.palette, fg_argb);
        let bg_override = ((bg_argb >> 24) != 0).then(|| nearest_c8_color(&self.palette, bg_argb));
        let base_c = i64::from(rect.x) / (GLYPH_WIDTH as i64);
        let base_r = i64::from(rect.y) / (GLYPH_HEIGHT as i64);
        let mut col = 0u16;
        let mut row = 0u16;
        for ch in self.glyph_text[start..end].chars() {
            if ch == '\n' {
                col = 0;
                row = row.saturating_add(1);
                if row >= rows {
                    break;
                }
                continue;
            }
            if col >= cols {
                col = 0;
                row = row.saturating_add(1);
                if row >= rows {
                    break;
                }
            }
            let c = base_c + i64::from(col);
            let r = base_r + i64::from(row);
            let bg = bg_override.unwrap_or_else(|| {
                if c >= 0 && r >= 0 {
                    self.grid
                        .cell(c as u32, r as u32)
                        .map_or(self.default_bg, |cell| cell.bg)
                } else {
                    self.default_bg
                }
            });
            write_grid_cell(
                &mut self.grid,
                &mut self.stats.cells_written,
                c,
                r,
                Cell::new(ch, fg, bg),
                clip,
            );
            col = col.saturating_add(1);
        }
    }

    fn draw_shaped_run(&mut self, rect: Rect, fg_argb: u32, run_id: u64, clip: Rect) {
        let Some(text) = self.shaped_runs.get(&run_id).cloned() else {
            return;
        };
        let fg = nearest_c8_color(&self.palette, fg_argb);
        let base_c = i64::from(rect.x) / (GLYPH_WIDTH as i64);
        let base_r = i64::from(rect.y) / (GLYPH_HEIGHT as i64);
        let max_cols = (i64::from(rect.width) / (GLYPH_WIDTH as i64)).max(1);
        for (idx, ch) in text.chars().enumerate() {
            if (idx as i64) >= max_cols {
                break;
            }
            let c = base_c + idx as i64;
            let bg = if c >= 0 && base_r >= 0 {
                self.grid
                    .cell(c as u32, base_r as u32)
                    .map_or(self.default_bg, |cell| cell.bg)
            } else {
                self.default_bg
            };
            self.set_cell_checked(c, base_r, Cell::new(ch, fg, bg), clip);
        }
    }
}

impl RenderBackend for DisplayListCellBackend {
    fn submit_frame(&mut self, list: &SrxDisplayList, _damage: &[Rect]) -> Result<(), RenderError> {
        list.finalize()?;
        let viewport = Rect::new(
            0,
            0,
            self.grid.cols().saturating_mul(GLYPH_WIDTH as u32),
            self.grid.rows().saturating_mul(GLYPH_HEIGHT as u32),
        );
        let mut total = 0usize;
        for band in [
            RenderBand::Chrome,
            RenderBand::GlyphGrid,
            RenderBand::Overlay,
        ] {
            total = total.saturating_add(self.execute_band(list, band, viewport));
        }
        self.stats.ops_executed = self.stats.ops_executed.saturating_add(total);
        self.stats.frames_submitted = self.stats.frames_submitted.saturating_add(1);
        Ok(())
    }
}

fn nearest_c8_color(palette: &C8Palette, argb: u32) -> PixelColor {
    let (r, g, b) = argb_to_rgb(argb);
    let mut best_idx = BG_CANVAS_SLOT;
    let mut best_dist = u32::MAX;
    for idx in 0..palette.len() {
        let Some(entry) = palette.get(idx as u8) else {
            continue;
        };
        let (er, eg, eb) = argb_to_rgb(entry);
        let dr = i32::from(r) - i32::from(er);
        let dg = i32::from(g) - i32::from(eg);
        let db = i32::from(b) - i32::from(eb);
        let dist = (dr * dr + dg * dg + db * db) as u32;
        if dist < best_dist {
            best_dist = dist;
            best_idx = idx as u8;
            if dist == 0 {
                break;
            }
        }
    }
    PixelColor::Indexed(best_idx)
}

fn write_grid_cell(
    grid: &mut DirtyGrid,
    cells_written: &mut u64,
    col: i64,
    row: i64,
    cell: Cell,
    clip: Rect,
) {
    if col < 0 || row < 0 {
        return;
    }
    let Ok(c) = u32::try_from(col) else {
        return;
    };
    let Ok(r) = u32::try_from(row) else {
        return;
    };
    if c >= grid.cols() || r >= grid.rows() {
        return;
    }
    let px = (c.saturating_mul(GLYPH_WIDTH as u32)) as i32;
    let py = (r.saturating_mul(GLYPH_HEIGHT as u32)) as i32;
    if !clip.contains(px, py) {
        return;
    }
    if grid.set_cell(c, r, cell).unwrap_or(false) {
        *cells_written = cells_written.saturating_add(1);
    }
}

fn rect_to_cell_bounds(rect: Rect) -> (i64, i64, i64, i64) {
    let gw = GLYPH_WIDTH as i64;
    let gh = GLYPH_HEIGHT as i64;
    let c0 = i64::from(rect.x).div_euclid(gw);
    let c1 = (i64::from(rect.x) + i64::from(rect.width) + gw - 1).div_euclid(gw);
    let r0 = i64::from(rect.y).div_euclid(gh);
    let r1 = (i64::from(rect.y) + i64::from(rect.height) + gh - 1).div_euclid(gh);
    (c0, c1, r0, r1)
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
