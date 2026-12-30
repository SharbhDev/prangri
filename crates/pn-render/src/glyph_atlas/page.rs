//! Single shelf-packed `R8` atlas page.

use super::{GLYPH_ATLAS_PAGE_DIM, PAGE_PIXELS};

#[derive(Clone, Debug)]
pub(super) struct AtlasPage {
    pub(super) pixels: Vec<u8>,
    cursor_x: u16,
    row_y: u16,
    shelf_h: u16,
    pub(super) last_used_epoch: u64,
    pub(super) pinned: bool,
}

impl AtlasPage {
    pub(super) fn new(pinned: bool, epoch: u64) -> Self {
        Self {
            pixels: vec![0u8; PAGE_PIXELS],
            cursor_x: 0,
            row_y: 0,
            shelf_h: 0,
            last_used_epoch: epoch,
            pinned,
        }
    }

    pub(super) fn reset(&mut self, epoch: u64) {
        self.pixels.fill(0);
        self.cursor_x = 0;
        self.row_y = 0;
        self.shelf_h = 0;
        self.last_used_epoch = epoch;
    }

    pub(super) fn alloc_rect(&mut self, width: u16, height: u16) -> Option<(u16, u16)> {
        if width == 0 || height == 0 {
            return Some((0, 0));
        }
        let dim = GLYPH_ATLAS_PAGE_DIM;
        if width > dim || height > dim {
            return None;
        }
        if self.cursor_x.saturating_add(width) > dim {
            let next_y = self.row_y.saturating_add(self.shelf_h);
            if next_y.saturating_add(height) > dim {
                return None;
            }
            self.row_y = next_y;
            self.cursor_x = 0;
            self.shelf_h = 0;
        } else if self.row_y.saturating_add(height) > dim {
            return None;
        }
        let x = self.cursor_x;
        let y = self.row_y;
        self.cursor_x = self.cursor_x.saturating_add(width);
        if height > self.shelf_h {
            self.shelf_h = height;
        }
        Some((x, y))
    }

    pub(super) fn blit_r8(&mut self, x: u16, y: u16, width: u16, height: u16, src: &[u8]) {
        let dim = GLYPH_ATLAS_PAGE_DIM as usize;
        let w = width as usize;
        let h = height as usize;
        let ox = x as usize;
        let oy = y as usize;
        for row in 0..h {
            let dst_start = (oy + row) * dim + ox;
            let src_start = row * w;
            if let (Some(dst), Some(s)) = (
                self.pixels.get_mut(dst_start..dst_start + w),
                src.get(src_start..src_start + w),
            ) {
                dst.copy_from_slice(s);
            }
        }
    }
}
