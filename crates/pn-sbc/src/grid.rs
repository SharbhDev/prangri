//! Retained dirty-row cell grid with age-2 double-buffer synchronization.

use crate::abi::{
    DamageRect, DirtyRowSpan, MAX_BLITTER_HEIGHT, MAX_BLITTER_WIDTH, sbc_coalesce_row_span,
    sbc_flush_row_rect, sbc_swap_can_write_slot,
};
use crate::blitter::{BlitError, GLYPH_HEIGHT, GLYPH_WIDTH, PixelColor, SbcFramebuffer};
use crate::font::glyph_8x16;

/// Single monochrome text cell with foreground and background colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: PixelColor,
    pub bg: PixelColor,
}

impl Cell {
    /// Creates a new cell holding `ch` with explicit colors.
    #[must_use]
    pub const fn new(ch: char, fg: PixelColor, bg: PixelColor) -> Self {
        Self { ch, fg, bg }
    }
}

/// Retained cell grid that tracks current and prior frame dirty spans for ping-pong buffers.
#[derive(Clone, Debug)]
pub struct DirtyGrid {
    origin_x: u32,
    origin_y: u32,
    cols: u32,
    rows: u32,
    cells: Vec<Cell>,
    dirty_rows: Vec<DirtyRowSpan>,
    prev_dirty_rows: Vec<DirtyRowSpan>,
}

fn is_disallowed_grid_char(c: char) -> bool {
    c.is_control() || crate::input::is_disallowed_invisible_or_bidi(c)
}

impl DirtyGrid {
    /// Allocates a grid aligned inside the `1080p` blitter cap and marks all rows dirty.
    pub fn new(
        origin_x: u32,
        origin_y: u32,
        cols: u32,
        rows: u32,
        fill: Cell,
    ) -> Result<Self, BlitError> {
        if cols == 0 || rows == 0 {
            return Err(BlitError::OutOfBounds);
        }
        let gw = u32::try_from(GLYPH_WIDTH).map_err(|_| BlitError::SizeOverflow)?;
        let gh = u32::try_from(GLYPH_HEIGHT).map_err(|_| BlitError::SizeOverflow)?;
        let width_px = cols.checked_mul(gw).ok_or(BlitError::SizeOverflow)?;
        let height_px = rows.checked_mul(gh).ok_or(BlitError::SizeOverflow)?;
        let end_x = origin_x
            .checked_add(width_px)
            .ok_or(BlitError::OutOfBounds)?;
        let end_y = origin_y
            .checked_add(height_px)
            .ok_or(BlitError::OutOfBounds)?;
        if end_x > MAX_BLITTER_WIDTH || end_y > MAX_BLITTER_HEIGHT {
            return Err(BlitError::OutOfBounds);
        }

        let cell_count = usize::try_from(cols)
            .map_err(|_| BlitError::SizeOverflow)?
            .checked_mul(usize::try_from(rows).map_err(|_| BlitError::SizeOverflow)?)
            .ok_or(BlitError::SizeOverflow)?;
        let row_count = usize::try_from(rows).map_err(|_| BlitError::SizeOverflow)?;
        let full_span = sbc_coalesce_row_span(DirtyRowSpan::clean(), 0, cols, gw, width_px);

        Ok(Self {
            origin_x,
            origin_y,
            cols,
            rows,
            cells: vec![fill; cell_count],
            dirty_rows: vec![full_span; row_count],
            prev_dirty_rows: vec![DirtyRowSpan::clean(); row_count],
        })
    }

    /// Returns the grid left pixel offset.
    #[must_use]
    pub const fn origin_x(&self) -> u32 {
        self.origin_x
    }

    /// Returns the grid top pixel offset.
    #[must_use]
    pub const fn origin_y(&self) -> u32 {
        self.origin_y
    }

    /// Returns the number of character columns.
    #[must_use]
    pub const fn cols(&self) -> u32 {
        self.cols
    }

    /// Returns the number of character rows.
    #[must_use]
    pub const fn rows(&self) -> u32 {
        self.rows
    }

    /// Returns the cell at `(col, row)`, or `None` when out of bounds.
    #[must_use]
    pub fn cell(&self, col: u32, row: u32) -> Option<Cell> {
        let idx = self.cell_index(col, row)?;
        self.cells.get(idx).copied()
    }

    /// Updates `(col, row)` and marks its horizontal span dirty only when the cell changes.
    pub fn set_cell(&mut self, col: u32, row: u32, cell: Cell) -> Result<bool, BlitError> {
        let idx = self.cell_index(col, row).ok_or(BlitError::OutOfBounds)?;
        if self.cells[idx] == cell {
            return Ok(false);
        }
        self.cells[idx] = cell;
        let gw = u32::try_from(GLYPH_WIDTH).map_err(|_| BlitError::SizeOverflow)?;
        let max_w = self.cols.saturating_mul(gw);
        let row_idx = usize::try_from(row).map_err(|_| BlitError::SizeOverflow)?;
        let existing = self.dirty_rows[row_idx];
        self.dirty_rows[row_idx] = sbc_coalesce_row_span(existing, col, 1, gw, max_w);
        Ok(true)
    }

    /// Writes UTF-8 characters on `row` starting at `col`, clipping cleanly at `cols`.
    pub fn write_str(
        &mut self,
        col: u32,
        row: u32,
        text: &str,
        fg: PixelColor,
        bg: PixelColor,
    ) -> Result<u32, BlitError> {
        if row >= self.rows {
            return Err(BlitError::OutOfBounds);
        }
        let mut cursor = col;
        let mut changed = 0u32;
        for ch in text.chars() {
            if is_disallowed_grid_char(ch) {
                continue;
            }
            if cursor >= self.cols {
                break;
            }
            if self.set_cell(cursor, row, Cell::new(ch, fg, bg))? {
                changed = changed.saturating_add(1);
            }
            cursor = cursor.saturating_add(1);
        }
        Ok(changed)
    }

    /// Scrolls grid contents upward by `lines`, filling vacated bottom rows with `fill`.
    pub fn scroll_up_lines(&mut self, lines: u32, fill: Cell) {
        if lines == 0 {
            return;
        }
        let shift = lines.min(self.rows);
        let cols_usize = match usize::try_from(self.cols) {
            Ok(v) => v,
            Err(_) => return,
        };
        let shift_usize = match usize::try_from(shift) {
            Ok(v) => v,
            Err(_) => return,
        };
        let keep_rows = self.dirty_rows.len().saturating_sub(shift_usize);
        let keep_cells = keep_rows.saturating_mul(cols_usize);
        let start_src = shift_usize.saturating_mul(cols_usize);
        if keep_cells > 0 {
            self.cells.copy_within(start_src..start_src + keep_cells, 0);
        }
        self.cells[keep_cells..].fill(fill);
        self.mark_all_dirty();
    }

    /// Marks every row dirty across its full width.
    pub fn mark_all_dirty(&mut self) {
        let gw = u32::try_from(GLYPH_WIDTH).unwrap_or(8);
        let max_w = self.cols.saturating_mul(gw);
        let full_span = sbc_coalesce_row_span(DirtyRowSpan::clean(), 0, self.cols, gw, max_w);
        self.dirty_rows.fill(full_span);
    }

    /// Returns the number of rows modified since the last flush.
    #[must_use]
    pub fn dirty_row_count(&self) -> usize {
        self.dirty_rows.iter().filter(|s| s.dirty != 0).count()
    }

    /// Reports whether either the current or prior frame has unflushed double-buffer damage.
    #[must_use]
    pub fn has_pending_damage(&self) -> bool {
        self.dirty_rows.iter().any(|s| s.dirty != 0)
            || self.prev_dirty_rows.iter().any(|s| s.dirty != 0)
    }

    /// Flushes the union of current and prior dirty spans into a writable swapchain `slot`.
    ///
    /// Dirty state stays intact if `slot` is busy, front, invalid, or any blit fails.
    pub fn flush_into(
        &mut self,
        fb: &mut SbcFramebuffer,
        slot: u8,
    ) -> Result<(Vec<DamageRect>, u32), BlitError> {
        let swap = fb.swap_state();
        if slot > 1 || slot == swap.front_slot || !sbc_swap_can_write_slot(swap, slot) {
            // Delegate fail-closed rejection accounting to SbcFramebuffer without mutating state.
            let _ = fb.fill_rect(slot, 0, 0, 0, 0, PixelColor::Indexed(0))?;
            return Err(if slot > 1 {
                BlitError::InvalidSlot { slot }
            } else {
                BlitError::SlotBusyOrFront { slot }
            });
        }

        let gw = u32::try_from(GLYPH_WIDTH).map_err(|_| BlitError::SizeOverflow)?;
        let gh = u32::try_from(GLYPH_HEIGHT).map_err(|_| BlitError::SizeOverflow)?;
        let mut rects = Vec::new();
        let mut cells_repainted = 0u32;

        for row in 0..self.rows {
            let row_idx = usize::try_from(row).map_err(|_| BlitError::SizeOverflow)?;
            let span = union_spans(self.dirty_rows[row_idx], self.prev_dirty_rows[row_idx]);
            if span.dirty == 0 || span.x1 <= span.x0 {
                continue;
            }
            let local_rect = sbc_flush_row_rect(span, row, gh);
            let start_col = span.x0 / gw;
            let end_col = (span.x1 / gw).min(self.cols);
            for col in start_col..end_col {
                let idx = self.cell_index(col, row).ok_or(BlitError::OutOfBounds)?;
                let cell = self.cells[idx];
                let dst_x = self
                    .origin_x
                    .checked_add(col.checked_mul(gw).ok_or(BlitError::SizeOverflow)?)
                    .ok_or(BlitError::OutOfBounds)?;
                let dst_y = self
                    .origin_y
                    .checked_add(row.checked_mul(gh).ok_or(BlitError::SizeOverflow)?)
                    .ok_or(BlitError::OutOfBounds)?;
                let bitmap = glyph_8x16(cell.ch);
                fb.blit_glyph_8x16(slot, dst_x, dst_y, &bitmap, cell.fg, Some(cell.bg))?;
                cells_repainted = cells_repainted.saturating_add(1);
            }
            rects.push(DamageRect {
                x: self.origin_x.saturating_add(local_rect.x),
                y: self.origin_y.saturating_add(local_rect.y),
                width: local_rect.width,
                height: local_rect.height,
            });
        }

        self.prev_dirty_rows.copy_from_slice(&self.dirty_rows);
        self.dirty_rows.fill(DirtyRowSpan::clean());
        Ok((rects, cells_repainted))
    }

    fn cell_index(&self, col: u32, row: u32) -> Option<usize> {
        if col >= self.cols || row >= self.rows {
            return None;
        }
        let cols_u = usize::try_from(self.cols).ok()?;
        let row_u = usize::try_from(row).ok()?;
        let col_u = usize::try_from(col).ok()?;
        row_u.checked_mul(cols_u)?.checked_add(col_u)
    }
}

const fn union_spans(a: DirtyRowSpan, b: DirtyRowSpan) -> DirtyRowSpan {
    if a.dirty == 0 {
        return b;
    }
    if b.dirty == 0 {
        return a;
    }
    let x0 = if a.x0 < b.x0 { a.x0 } else { b.x0 };
    let x1 = if a.x1 > b.x1 { a.x1 } else { b.x1 };
    DirtyRowSpan {
        x0,
        x1,
        dirty: 1,
        pad0: 0,
        pad1: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_str_skips_controls_bidi_and_invisibles_without_shifting_columns() {
        let fg = PixelColor::Indexed(1);
        let bg = PixelColor::Indexed(0);
        let fill = Cell::new(' ', fg, bg);
        let Ok(mut grid) = DirtyGrid::new(0, 0, 10, 2, fill) else {
            panic!("grid allocation failed");
        };
        let res = grid.write_str(0, 0, "A\x1b\u{202E}\u{200B}B\0C", fg, bg);
        assert_eq!(res, Ok(3));
        assert_eq!(grid.cell(0, 0).map(|c| c.ch), Some('A'));
        assert_eq!(grid.cell(1, 0).map(|c| c.ch), Some('B'));
        assert_eq!(grid.cell(2, 0).map(|c| c.ch), Some('C'));
        assert_eq!(grid.cell(3, 0).map(|c| c.ch), Some(' '));
    }

    #[test]
    fn write_str_skips_filler_soft_hyphen_and_unicode_tags() {
        let fg = PixelColor::Indexed(1);
        let bg = PixelColor::Indexed(0);
        let fill = Cell::new(' ', fg, bg);
        let Ok(mut grid) = DirtyGrid::new(0, 0, 10, 2, fill) else {
            panic!("grid allocation failed");
        };
        let hostile = concat!(
            "X",
            "\u{00AD}\u{034F}\u{115F}\u{17B4}\u{180E}\u{2061}\u{3164}\u{FFA0}\u{E0041}",
            "Y"
        );
        let res = grid.write_str(0, 0, hostile, fg, bg);
        assert_eq!(res, Ok(2));
        assert_eq!(grid.cell(0, 0).map(|c| c.ch), Some('X'));
        assert_eq!(grid.cell(1, 0).map(|c| c.ch), Some('Y'));
        assert_eq!(grid.cell(2, 0).map(|c| c.ch), Some(' '));
    }
}
