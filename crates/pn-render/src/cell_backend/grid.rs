//! Palette quantization, clipped cell writes, and cell-space rectangle math.

use pn_core::Rect;
use pn_sbc::{
    BG_CANVAS_SLOT, C8Palette, Cell, DirtyGrid, GLYPH_HEIGHT, GLYPH_WIDTH, PixelColor, argb_to_rgb,
};

pub(super) fn nearest_c8_color(palette: &C8Palette, argb: u32) -> PixelColor {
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

pub(super) fn write_grid_cell(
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

pub(super) fn clamp_cell_bounds(
    bounds: (i64, i64, i64, i64),
    cols: u32,
    rows: u32,
) -> (i64, i64, i64, i64) {
    let max_c = i64::from(cols);
    let max_r = i64::from(rows);
    let c0 = bounds.0.clamp(0, max_c);
    let c1 = bounds.1.clamp(c0, max_c);
    let r0 = bounds.2.clamp(0, max_r);
    let r1 = bounds.3.clamp(r0, max_r);
    (c0, c1, r0, r1)
}

pub(super) fn rect_to_cell_bounds(rect: Rect) -> (i64, i64, i64, i64) {
    let gw = GLYPH_WIDTH as i64;
    let gh = GLYPH_HEIGHT as i64;
    let c0 = i64::from(rect.x).div_euclid(gw);
    let c1 = (i64::from(rect.x) + i64::from(rect.width) + gw - 1).div_euclid(gw);
    let r0 = i64::from(rect.y).div_euclid(gh);
    let r1 = (i64::from(rect.y) + i64::from(rect.height) + gh - 1).div_euclid(gh);
    (c0, c1, r0, r1)
}

pub(super) fn truncate_utf8(mut s: String, max_bytes: usize) -> String {
    if s.len() > max_bytes {
        let mut end = max_bytes;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        s.truncate(end);
    }
    s
}

pub(super) fn grid_bg_at(
    grid: &DirtyGrid,
    default_bg: PixelColor,
    col: i64,
    row: i64,
) -> PixelColor {
    u32::try_from(col)
        .ok()
        .zip(u32::try_from(row).ok())
        .and_then(|(c, r)| grid.cell(c, r))
        .map_or(default_bg, |cell| cell.bg)
}

pub(super) fn intersect_rect(a: Rect, b: Rect) -> Rect {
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
