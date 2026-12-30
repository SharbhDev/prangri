//! Cell fills, rule glyphs, and hairline projection.

use pn_core::Rect;
use pn_sbc::Cell;

use super::DisplayListCellBackend;
use super::grid::{
    clamp_cell_bounds, grid_bg_at, intersect_rect, nearest_c8_color, rect_to_cell_bounds,
    write_grid_cell,
};

impl DisplayListCellBackend {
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

    pub(super) fn fill_cells(&mut self, rect: Rect, color_argb: u32, clip: Rect, damage: &[Rect]) {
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

    pub(super) fn fill_rule_glyph(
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

    pub(super) fn draw_rule(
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
}
