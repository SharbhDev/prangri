//! Glyph slab and shaped run text projection.

use pn_core::Rect;
use pn_core::sanitize::is_unsafe_ui_char;
use pn_sbc::{Cell, GLYPH_HEIGHT, GLYPH_WIDTH};

use super::grid::{grid_bg_at, nearest_c8_color, write_grid_cell};
use super::{DisplayListCellBackend, MAX_CELL_GLYPH_CHARS};

impl DisplayListCellBackend {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_glyph_slab(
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

    pub(super) fn draw_shaped_run(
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
