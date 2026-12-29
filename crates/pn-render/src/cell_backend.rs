//! `DisplayListCellBackend` projecting `SrxDisplayList` onto `pn_sbc::DirtyGrid` (`0 B` tiles).

use std::collections::HashMap;

use pn_core::sanitize::is_unsafe_ui_char;
use pn_core::{DisplayOp, Rect, RenderBackend, RenderBand, RenderError, SrxDisplayList};
use pn_sbc::{
    BG_CANVAS_SLOT, BlitError, C8Palette, Cell, DirtyGrid, GLYPH_HEIGHT, GLYPH_WIDTH, PixelColor,
    SLOT_FG_PRIMARY, argb_to_rgb,
};

use crate::compositor::MAX_DAMAGE_RECTS;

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

    fn execute_band(
        &mut self,
        list: &SrxDisplayList,
        band: RenderBand,
        damage: &[Rect],
        viewport: Rect,
    ) -> usize {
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
                } => self.fill_cells(rect, color_argb, clip, damage),
                DisplayOp::HairlineRule {
                    x0,
                    y0,
                    x1,
                    y1,
                    color_argb,
                } => self.draw_rule((x0, y0), (x1, y1), color_argb, clip, damage),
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
                    damage,
                ),
                DisplayOp::ShapedRun {
                    rect,
                    fg_argb,
                    run_id,
                } => self.draw_shaped_run(rect, fg_argb, run_id, clip, damage),
                DisplayOp::ImeUnderline {
                    x,
                    y,
                    width,
                    color_argb,
                    ..
                } => {
                    // Two pixel rows (`y` and `y + 1`) match the software compositor underline.
                    let rule_rect = Rect::new(x, y, width, 2);
                    self.fill_rule_glyph(rule_rect, '_', color_argb, clip, damage);
                }
                DisplayOp::AtlasQuad { .. } | DisplayOp::CachedVectorTile { .. } => {}
            }
        }
        executed
    }

    fn set_cell_checked(&mut self, col: i64, row: i64, cell: Cell, clip: Rect, damage: &[Rect]) {
        write_grid_cell(
            &mut self.grid,
            &mut self.stats.cells_written,
            col,
            row,
            cell,
            clip,
            damage,
        );
    }

    fn fill_cells(&mut self, rect: Rect, color_argb: u32, clip: Rect, damage: &[Rect]) {
        if (color_argb >> 24) == 0 {
            return;
        }
        let bg = nearest_c8_color(&self.palette, color_argb);
        let clipped = intersect_rect(rect, clip);
        if clipped.width == 0 || clipped.height == 0 {
            return;
        }
        let (c0, c1, r0, r1) = clamp_cell_bounds(
            rect_to_cell_bounds(clipped),
            self.grid.cols(),
            self.grid.rows(),
        );
        for r in r0..r1 {
            for c in c0..c1 {
                self.set_cell_checked(c, r, Cell::new(' ', self.default_fg, bg), clip, damage);
            }
        }
    }

    fn fill_rule_glyph(
        &mut self,
        rect: Rect,
        ch: char,
        color_argb: u32,
        clip: Rect,
        damage: &[Rect],
    ) {
        if (color_argb >> 24) == 0 {
            return;
        }
        let fg = nearest_c8_color(&self.palette, color_argb);
        let clipped = intersect_rect(rect, clip);
        if clipped.width == 0 || clipped.height == 0 {
            return;
        }
        let (c0, c1, r0, r1) = clamp_cell_bounds(
            rect_to_cell_bounds(clipped),
            self.grid.cols(),
            self.grid.rows(),
        );
        for r in r0..r1 {
            for c in c0..c1 {
                let bg = grid_bg_at(&self.grid, self.default_bg, c, r);
                write_grid_cell(
                    &mut self.grid,
                    &mut self.stats.cells_written,
                    c,
                    r,
                    Cell::new(ch, fg, bg),
                    clip,
                    damage,
                );
            }
        }
    }

    fn draw_rule(
        &mut self,
        start: (i32, i32),
        end: (i32, i32),
        color_argb: u32,
        clip: Rect,
        damage: &[Rect],
    ) {
        let (x0, y0) = start;
        let (x1, y1) = end;
        let dx = x1.abs_diff(x0);
        let dy = y1.abs_diff(y0);
        // Map the rule by its 1 px thickness, not the glyph size, so an unaligned rule does
        // not spill into the neighbor cell row or column.
        let (ch, rect) = if dy <= dx {
            let lx = x0.min(x1);
            let w = dx.max(1);
            ('-', Rect::new(lx, y0, w, 1))
        } else {
            let ly = y0.min(y1);
            let h = dy.max(1);
            ('|', Rect::new(x0, ly, 1, h))
        };
        self.fill_rule_glyph(rect, ch, color_argb, clip, damage);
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
        damage: &[Rect],
    ) {
        if (bg_argb >> 24) != 0 {
            self.fill_cells(rect, bg_argb, clip, damage);
        }
        if rect.width == 0 || rect.height == 0 || cols == 0 || rows == 0 || (fg_argb >> 24) == 0 {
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
        let base_c = i64::from(rect.x).div_euclid(GLYPH_WIDTH as i64);
        let base_r = i64::from(rect.y).div_euclid(GLYPH_HEIGHT as i64);
        let max_chars = usize::from(cols)
            .saturating_mul(usize::from(rows))
            .saturating_add(usize::from(rows))
            .min(MAX_CELL_GLYPH_CHARS);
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
            let c = base_c + i64::from(col);
            let r = base_r + i64::from(row);
            let bg = bg_override.unwrap_or_else(|| grid_bg_at(&self.grid, self.default_bg, c, r));
            write_grid_cell(
                &mut self.grid,
                &mut self.stats.cells_written,
                c,
                r,
                Cell::new(ch, fg, bg),
                clip,
                damage,
            );
            col = col.saturating_add(1);
        }
    }

    fn draw_shaped_run(
        &mut self,
        rect: Rect,
        fg_argb: u32,
        run_id: u64,
        clip: Rect,
        damage: &[Rect],
    ) {
        if rect.width == 0 || rect.height == 0 || (fg_argb >> 24) == 0 {
            return;
        }
        let Some(text) = self.shaped_runs.get(&run_id) else {
            return;
        };
        let fg = nearest_c8_color(&self.palette, fg_argb);
        let base_c = i64::from(rect.x).div_euclid(GLYPH_WIDTH as i64);
        let base_r = i64::from(rect.y).div_euclid(GLYPH_HEIGHT as i64);
        let max_cols = i64::from(rect.width).div_euclid(GLYPH_WIDTH as i64).max(1);
        let mut written_cols = 0i64;
        for ch in text.chars().take(MAX_CELL_GLYPH_CHARS) {
            if is_unsafe_ui_char(ch) {
                continue;
            }
            if written_cols >= max_cols {
                break;
            }
            let c = base_c + written_cols;
            let bg = grid_bg_at(&self.grid, self.default_bg, c, base_r);
            write_grid_cell(
                &mut self.grid,
                &mut self.stats.cells_written,
                c,
                base_r,
                Cell::new(ch, fg, bg),
                clip,
                damage,
            );
            written_cols += 1;
        }
    }
}

impl RenderBackend for DisplayListCellBackend {
    fn submit_frame(&mut self, list: &SrxDisplayList, damage: &[Rect]) -> Result<(), RenderError> {
        if damage.len() > MAX_DAMAGE_RECTS {
            return Err(RenderError::InvalidDisplayList(
                pn_core::DisplayListError::CapacityExceeded {
                    max: MAX_DAMAGE_RECTS,
                },
            ));
        }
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
            total = total.saturating_add(self.execute_band(list, band, damage, viewport));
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
    damage: &[Rect],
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
    let Some(px) = c
        .checked_mul(GLYPH_WIDTH as u32)
        .and_then(|v| i32::try_from(v).ok())
    else {
        return;
    };
    let Some(py) = r
        .checked_mul(GLYPH_HEIGHT as u32)
        .and_then(|v| i32::try_from(v).ok())
    else {
        return;
    };
    // Test the full `8x16` cell rectangle, not only its top-left pixel. A clip or
    // damage rectangle that covers part of the cell then still repaints it.
    let cell_rect = Rect::new(px, py, GLYPH_WIDTH as u32, GLYPH_HEIGHT as u32);
    let overlaps = |other: Rect| {
        let hit = intersect_rect(cell_rect, other);
        hit.width != 0 && hit.height != 0
    };
    if !overlaps(clip) {
        return;
    }
    if !damage.is_empty() && !damage.iter().any(|d| overlaps(*d)) {
        return;
    }
    if grid.set_cell(c, r, cell).unwrap_or(false) {
        *cells_written = cells_written.saturating_add(1);
    }
}

fn clamp_cell_bounds(bounds: (i64, i64, i64, i64), cols: u32, rows: u32) -> (i64, i64, i64, i64) {
    let max_c = i64::from(cols);
    let max_r = i64::from(rows);
    let c0 = bounds.0.clamp(0, max_c);
    let c1 = bounds.1.clamp(c0, max_c);
    let r0 = bounds.2.clamp(0, max_r);
    let r1 = bounds.3.clamp(r0, max_r);
    (c0, c1, r0, r1)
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

fn truncate_utf8(mut s: String, max_bytes: usize) -> String {
    if s.len() > max_bytes {
        let mut end = max_bytes;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        s.truncate(end);
    }
    s
}

fn grid_bg_at(grid: &DirtyGrid, default_bg: PixelColor, col: i64, row: i64) -> PixelColor {
    u32::try_from(col)
        .ok()
        .zip(u32::try_from(row).ok())
        .and_then(|(c, r)| grid.cell(c, r))
        .map_or(default_bg, |cell| cell.bg)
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

#[cfg(test)]
mod tests {
    use super::*;
    use pn_sbc::{SbcThemeId, build_theme_palette};

    #[test]
    fn draw_rule_handles_extreme_i32_endpoints_without_overflow() -> Result<(), RenderError> {
        let palette = build_theme_palette(SbcThemeId::SharbhDark);
        let mut backend = DisplayListCellBackend::new(10, 4, palette)
            .map_err(|_| RenderError::BackendUnavailable)?;
        let mut list = SrxDisplayList::new();
        list.push(
            RenderBand::Chrome,
            DisplayOp::HairlineRule {
                x0: i32::MIN,
                y0: 0,
                x1: i32::MAX,
                y1: 0,
                color_argb: 0xFFFF_FFFF,
            },
        )?;
        list.push(
            RenderBand::Chrome,
            DisplayOp::HairlineRule {
                x0: i32::MAX,
                y0: 16,
                x1: i32::MIN,
                y1: 16,
                color_argb: 0xFFFF_FFFF,
            },
        )?;
        list.push(
            RenderBand::Chrome,
            DisplayOp::HairlineRule {
                x0: 0,
                y0: i32::MIN,
                x1: 0,
                y1: i32::MAX,
                color_argb: 0xFFFF_FFFF,
            },
        )?;
        list.push(
            RenderBand::Chrome,
            DisplayOp::HairlineRule {
                x0: 8,
                y0: i32::MIN,
                x1: 8,
                y1: i32::MAX,
                color_argb: 0x00FF_FFFF,
            },
        )?;
        backend.submit_frame(&list, &[])?;
        assert_eq!(backend.grid().cell(1, 0).map(|c| c.ch), Some('-'));
        assert_eq!(backend.grid().cell(1, 1).map(|c| c.ch), Some('-'));
        assert_eq!(backend.grid().cell(0, 2).map(|c| c.ch), Some('|'));
        assert_eq!(backend.grid().cell(1, 2).map(|c| c.ch), Some(' '));
        Ok(())
    }

    #[test]
    fn glyph_buffer_and_shaped_runs_enforce_utf8_and_capacity_bounds() -> Result<(), BlitError> {
        let palette = build_theme_palette(SbcThemeId::SharbhDark);
        let mut backend = DisplayListCellBackend::new(8, 2, palette)?;

        let huge_glyphs = "é".repeat(MAX_CELL_GLYPH_BUFFER_BYTES);
        backend.set_glyph_buffer(huge_glyphs);
        assert!(backend.glyph_text.len() <= MAX_CELL_GLYPH_BUFFER_BYTES);
        assert_eq!(backend.glyph_text.len(), MAX_CELL_GLYPH_BUFFER_BYTES);

        let odd_emoji = format!("a{}", "😀".repeat(MAX_CELL_GLYPH_BUFFER_BYTES / 4 + 2));
        backend.set_glyph_buffer(odd_emoji);
        assert!(backend.glyph_text.len() <= MAX_CELL_GLYPH_BUFFER_BYTES);
        assert_eq!(backend.glyph_text.len() % 4, 1);

        let huge_run = format!("z{}", "😀".repeat(MAX_CELL_SHAPED_RUN_BYTES / 4 + 2));
        for id in 0..MAX_CELL_SHAPED_RUNS as u64 {
            backend.register_shaped_run(id, "ok");
        }
        assert_eq!(backend.shaped_runs.len(), MAX_CELL_SHAPED_RUNS);

        // New key beyond capacity is dropped fail-closed.
        backend.register_shaped_run(MAX_CELL_SHAPED_RUNS as u64, "dropped");
        assert!(
            !backend
                .shaped_runs
                .contains_key(&(MAX_CELL_SHAPED_RUNS as u64))
        );
        assert_eq!(backend.shaped_runs.len(), MAX_CELL_SHAPED_RUNS);

        // Existing key update still succeeds and truncates on a UTF-8 boundary.
        backend.register_shaped_run(0, huge_run);
        let updated = backend
            .shaped_runs
            .get(&0)
            .map(String::as_str)
            .unwrap_or("");
        assert!(updated.len() <= MAX_CELL_SHAPED_RUN_BYTES);
        assert_eq!(updated.len() % 4, 1);
        Ok(())
    }

    #[test]
    fn unaligned_damage_and_clip_repaint_every_intersecting_cell() -> Result<(), RenderError> {
        let palette = build_theme_palette(SbcThemeId::SharbhDark);
        let red = nearest_c8_color(&palette, 0xFFFF_0000);
        let new_backend = || {
            DisplayListCellBackend::new(10, 2, palette.clone())
                .map_err(|_| RenderError::BackendUnavailable)
        };
        let default_bg = new_backend()?.default_bg;
        assert_ne!(red, default_bg);
        let fill = |rect: Rect| -> Result<SrxDisplayList, RenderError> {
            let mut list = SrxDisplayList::new();
            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect,
                    color_argb: 0xFFFF_0000,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )?;
            Ok(list)
        };
        let bg_at = |backend: &DisplayListCellBackend, c: u32, r: u32| {
            backend.grid().cell(c, r).map(|cell| cell.bg)
        };

        // Damage `x = 4..12` covers half of cell `(0, 0)` and half of cell `(1, 0)`.
        let mut backend = new_backend()?;
        backend.submit_frame(&fill(Rect::new(0, 0, 80, 16))?, &[Rect::new(4, 0, 8, 16)])?;
        assert_eq!(bg_at(&backend, 0, 0), Some(red));
        assert_eq!(bg_at(&backend, 1, 0), Some(red));
        assert_eq!(bg_at(&backend, 2, 0), Some(default_bg));
        assert_eq!(backend.stats().cells_written, 2);

        // Workbench IME underline damage `Rect(x + 2, y + 18, 24, 2)` touches row 1 cols 0..=3.
        let mut backend = new_backend()?;
        backend.submit_frame(&fill(Rect::new(0, 0, 80, 32))?, &[Rect::new(2, 18, 24, 2)])?;
        for c in 0..4 {
            assert_eq!(bg_at(&backend, c, 1), Some(red), "row 1 col {c}");
            assert_eq!(bg_at(&backend, c, 0), Some(default_bg), "row 0 col {c}");
        }
        assert_eq!(bg_at(&backend, 4, 1), Some(default_bg));
        assert_eq!(backend.stats().cells_written, 4);

        // Damage fully outside the grid still repaints nothing.
        let mut backend = new_backend()?;
        backend.submit_frame(&fill(Rect::new(0, 0, 80, 32))?, &[Rect::new(0, 32, 80, 16)])?;
        assert_eq!(bg_at(&backend, 0, 0), Some(default_bg));
        assert_eq!(backend.stats().cells_written, 0);

        // A clip that starts mid-cell keeps the partially covered left cell as well.
        let mut backend = new_backend()?;
        let mut list = SrxDisplayList::new();
        list.push(
            RenderBand::Chrome,
            DisplayOp::ClipPush {
                rect: Rect::new(4, 0, 8, 16),
                radius_px: 0,
            },
        )?;
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(0, 0, 80, 32),
                color_argb: 0xFFFF_0000,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        list.push(RenderBand::Chrome, DisplayOp::ClipPop)?;
        backend.submit_frame(&list, &[])?;
        assert_eq!(bg_at(&backend, 0, 0), Some(red));
        assert_eq!(bg_at(&backend, 1, 0), Some(red));
        assert_eq!(bg_at(&backend, 2, 0), Some(default_bg));
        assert_eq!(bg_at(&backend, 0, 1), Some(default_bg));
        assert_eq!(backend.stats().cells_written, 2);
        Ok(())
    }

    #[test]
    fn glyph_slab_and_shaped_run_sanitize_unsafe_chars_use_floor_div_and_honor_damage()
    -> Result<(), RenderError> {
        let Ok(mut backend) =
            DisplayListCellBackend::new(10, 2, build_theme_palette(SbcThemeId::PrangriDark))
        else {
            panic!("cell backend init failed");
        };
        // Negative x = -4 floors to col -1, so 'A' is off-grid and 'B' lands at col 0.
        let slab_text = "A\x1b\u{202E}\u{E0041}B\u{200B}C";
        backend.set_glyph_buffer(slab_text);
        backend.register_shaped_run(1, "X\x1b\u{202E}Y");
        let mut list = SrxDisplayList::new();
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(-4, 0, 32, 16),
                cols: 6,
                rows: 1,
                cell_w: 8,
                cell_h: 16,
                fg_argb: 0xFFFF_FFFF,
                bg_argb: 0,
                glyph_offset: 0,
                glyph_len: slab_text.len() as u32,
            },
        )?;
        // Empty shaped run rect must not paint.
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::ShapedRun {
                rect: Rect::new(0, 16, 0, 16),
                fg_argb: 0xFFFF_FFFF,
                run_id: 1,
            },
        )?;
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::ShapedRun {
                rect: Rect::new(0, 16, 24, 16),
                fg_argb: 0xFFFF_FFFF,
                run_id: 1,
            },
        )?;
        // Damage only covers row 0 col 0..2 and row 1 col 0..1.
        let damage = [Rect::new(0, 0, 16, 16), Rect::new(0, 16, 8, 16)];
        backend.submit_frame(&list, &damage)?;
        assert_eq!(backend.grid().cell(0, 0).map(|c| c.ch), Some('B'));
        assert_eq!(backend.grid().cell(1, 0).map(|c| c.ch), Some('C'));
        assert_eq!(backend.grid().cell(0, 1).map(|c| c.ch), Some('X'));
        // Col 1 on row 1 is outside damage, so 'Y' is scissored out.
        assert_eq!(backend.grid().cell(1, 1).map(|c| c.ch), Some(' '));

        let too_many = vec![Rect::new(0, 0, 8, 16); MAX_DAMAGE_RECTS + 1];
        assert_eq!(
            backend.submit_frame(&list, &too_many),
            Err(RenderError::InvalidDisplayList(
                pn_core::DisplayListError::CapacityExceeded {
                    max: MAX_DAMAGE_RECTS,
                },
            ))
        );
        Ok(())
    }

    fn paint_single_op(
        band: RenderBand,
        op: DisplayOp,
    ) -> Result<DisplayListCellBackend, RenderError> {
        let palette = build_theme_palette(SbcThemeId::SharbhDark);
        let mut backend = DisplayListCellBackend::new(10, 2, palette)
            .map_err(|_| RenderError::BackendUnavailable)?;
        let mut list = SrxDisplayList::new();
        list.push(band, op)?;
        backend.submit_frame(&list, &[])?;
        Ok(backend)
    }

    fn cell_char(backend: &DisplayListCellBackend, col: u32, row: u32) -> Option<char> {
        backend.grid().cell(col, row).map(|c| c.ch)
    }

    #[test]
    fn rules_and_ime_underline_cover_only_the_cells_they_occupy() -> Result<(), RenderError> {
        // `CodeEditorWidget` emits the IME underline at `row_y + line_height - 2`, so the
        // 2 px underline at `y = 14` lies inside row 0 and must not touch row 1.
        let ime = paint_single_op(
            RenderBand::Overlay,
            DisplayOp::ImeUnderline {
                x: 0,
                y: 14,
                width: 16,
                color_argb: 0xFFFF_FFFF,
                dashed: true,
            },
        )?;
        assert_eq!(cell_char(&ime, 0, 0), Some('_'));
        assert_eq!(cell_char(&ime, 1, 0), Some('_'));
        assert_eq!(cell_char(&ime, 2, 0), Some(' '));
        assert_eq!(cell_char(&ime, 0, 1), Some(' '));
        assert_eq!(cell_char(&ime, 1, 1), Some(' '));
        assert_eq!(ime.stats().cells_written, 2);

        // A 1 px horizontal rule at `y = 8` lies inside row 0 only.
        let horizontal = paint_single_op(
            RenderBand::Chrome,
            DisplayOp::HairlineRule {
                x0: 0,
                y0: 8,
                x1: 16,
                y1: 8,
                color_argb: 0xFFFF_FFFF,
            },
        )?;
        assert_eq!(cell_char(&horizontal, 0, 0), Some('-'));
        assert_eq!(cell_char(&horizontal, 1, 0), Some('-'));
        assert_eq!(cell_char(&horizontal, 0, 1), Some(' '));
        assert_eq!(cell_char(&horizontal, 1, 1), Some(' '));
        assert_eq!(horizontal.stats().cells_written, 2);

        // A 1 px vertical rule at `x = 4` lies inside column 0 only.
        let vertical = paint_single_op(
            RenderBand::Chrome,
            DisplayOp::HairlineRule {
                x0: 4,
                y0: 0,
                x1: 4,
                y1: 32,
                color_argb: 0xFFFF_FFFF,
            },
        )?;
        assert_eq!(cell_char(&vertical, 0, 0), Some('|'));
        assert_eq!(cell_char(&vertical, 0, 1), Some('|'));
        assert_eq!(cell_char(&vertical, 1, 0), Some(' '));
        assert_eq!(cell_char(&vertical, 1, 1), Some(' '));
        assert_eq!(vertical.stats().cells_written, 2);
        Ok(())
    }

    #[test]
    fn transparent_fg_and_zero_area_glyph_slab_skip_glyph_writes() -> Result<(), RenderError> {
        let palette = build_theme_palette(SbcThemeId::SharbhDark);
        let red = nearest_c8_color(&palette, 0xFFFF_0000);
        let mut backend = DisplayListCellBackend::new(8, 2, palette)
            .map_err(|_| RenderError::BackendUnavailable)?;
        backend.set_glyph_buffer("ABCD");
        backend.register_shaped_run(1, "WXYZ");

        let mut list = SrxDisplayList::new();
        // Zero-area GlyphSlab writes neither background nor foreground cells.
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(0, 0, 0, 16),
                cols: 4,
                rows: 1,
                cell_w: 8,
                cell_h: 16,
                fg_argb: 0xFFFF_FFFF,
                bg_argb: 0xFFFF_0000,
                glyph_offset: 0,
                glyph_len: 4,
            },
        )?;
        // Transparent foreground still paints opaque bg_argb, but leaves cell characters blank.
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(0, 0, 16, 16),
                cols: 2,
                rows: 1,
                cell_w: 8,
                cell_h: 16,
                fg_argb: 0x00FF_FFFF,
                bg_argb: 0xFFFF_0000,
                glyph_offset: 0,
                glyph_len: 2,
            },
        )?;
        // Transparent ShapedRun writes nothing.
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::ShapedRun {
                rect: Rect::new(0, 16, 32, 16),
                fg_argb: 0x00FF_FFFF,
                run_id: 1,
            },
        )?;
        backend.submit_frame(&list, &[])?;
        assert_eq!(cell_char(&backend, 0, 0), Some(' '));
        assert_eq!(cell_char(&backend, 1, 0), Some(' '));
        assert_eq!(backend.grid().cell(0, 0).map(|c| c.bg), Some(red));
        assert_eq!(backend.grid().cell(1, 0).map(|c| c.bg), Some(red));
        assert_eq!(cell_char(&backend, 0, 1), Some(' '));
        assert_eq!(backend.stats().cells_written, 2);
        Ok(())
    }
}
