//! `RGBA8` atlas quads and cached vector tile blits.

use pn_core::Rect;

use super::SoftwareCompositor;
use super::geometry::{intersect_rect, point_in_rect, rounded_clip_coverage};
use crate::surface::{CachedTile, RgbaSurface};

impl SoftwareCompositor {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_atlas_quad(
        &mut self,
        dst: Rect,
        src: Rect,
        atlas_id: u32,
        tint_argb: u32,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        let ta = (tint_argb >> 24) & 0xFF;
        if ta == 0 || dst.width == 0 || dst.height == 0 || src.width == 0 || src.height == 0 {
            return;
        }
        let clipped = intersect_rect(dst, clip);
        if clipped.width == 0 || clipped.height == 0 {
            return;
        }
        let Some(atlas_idx) = self.atlases.iter().position(|a| a.id() == atlas_id) else {
            return;
        };
        let tr = (tint_argb >> 16) & 0xFF;
        let tg = (tint_argb >> 8) & 0xFF;
        let tb = tint_argb & 0xFF;

        let dst_x0 = i64::from(dst.x);
        let dst_y0 = i64::from(dst.y);
        let dst_w = u128::from(dst.width);
        let dst_h = u128::from(dst.height);
        let src_x0 = i64::from(src.x);
        let src_y0 = i64::from(src.y);
        let src_w = u128::from(src.width);
        let src_h = u128::from(src.height);

        let cy0 = i64::from(clipped.y);
        let cy1 = cy0 + i64::from(clipped.height);
        let cx0 = i64::from(clipped.x);
        let cx1 = cx0 + i64::from(clipped.width);

        for py_i64 in cy0..cy1 {
            let Ok(py) = i32::try_from(py_i64) else {
                continue;
            };
            let dy = (py_i64 - dst_y0) as u128;
            let sy_i64 = src_y0 + ((dy * src_h) / dst_h) as i64;
            let Ok(sy) = u32::try_from(sy_i64) else {
                continue;
            };
            for px_i64 in cx0..cx1 {
                let Ok(px) = i32::try_from(px_i64) else {
                    continue;
                };
                let dx = (px_i64 - dst_x0) as u128;
                let sx_i64 = src_x0 + ((dx * src_w) / dst_w) as i64;
                let Ok(sx) = u32::try_from(sx_i64) else {
                    continue;
                };
                let Some(texel) = self.atlases[atlas_idx].sample(sx, sy) else {
                    continue;
                };
                let r = (u32::from(texel[0]) * tr + 127) / 255;
                let g = (u32::from(texel[1]) * tg + 127) / 255;
                let b = (u32::from(texel[2]) * tb + 127) / 255;
                let a = (u32::from(texel[3]) * ta + 127) / 255;
                let argb = (a << 24) | (r << 16) | (g << 8) | b;
                self.write_pixel(px, py, argb, clip, rounded_clips, damage);
            }
        }
    }

    pub(super) fn draw_cached_tile(
        &mut self,
        rect: Rect,
        tile_hash: u64,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        let Some(tile) = self.tile_cache.get(tile_hash) else {
            self.stats.tile_misses = self.stats.tile_misses.saturating_add(1);
            return;
        };
        self.stats.tile_hits = self.stats.tile_hits.saturating_add(1);
        blit_cached_tile_on_surface(
            &mut self.surface,
            &mut self.stats.pixels_written,
            tile,
            rect,
            clip,
            rounded_clips,
            self.sdf_aa,
            damage,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn blit_cached_tile_on_surface(
    surface: &mut RgbaSurface,
    pixels_written: &mut u64,
    tile: &CachedTile,
    rect: Rect,
    clip: Rect,
    rounded_clips: &[(Rect, u16)],
    sdf_aa: bool,
    damage: &[Rect],
) {
    let draw_w = rect.width.min(tile.width);
    let draw_h = rect.height.min(tile.height);
    let clipped = intersect_rect(Rect::new(rect.x, rect.y, draw_w, draw_h), clip);
    if clipped.width == 0 || clipped.height == 0 {
        return;
    }
    let rect_x0 = i64::from(rect.x);
    let rect_y0 = i64::from(rect.y);
    let cy0 = i64::from(clipped.y);
    let cy1 = cy0 + i64::from(clipped.height);
    let cx0 = i64::from(clipped.x);
    let cx1 = cx0 + i64::from(clipped.width);
    for py_i64 in cy0..cy1 {
        let Ok(py) = i32::try_from(py_i64) else {
            continue;
        };
        let dy = (py_i64 - rect_y0) as usize;
        for px_i64 in cx0..cx1 {
            let Ok(px) = i32::try_from(px_i64) else {
                continue;
            };
            let dx = (px_i64 - rect_x0) as usize;
            let idx = (dy * (tile.width as usize) + dx) * 4;
            if idx + 3 >= tile.pixels.len() {
                continue;
            }
            if !point_in_rect(px, py, clip) {
                continue;
            }
            if !damage.is_empty() && !damage.iter().any(|d| point_in_rect(px, py, *d)) {
                continue;
            }
            let cov = rounded_clip_coverage(px, py, rounded_clips, sdf_aa);
            if cov == 0 {
                continue;
            }
            let r = u32::from(tile.pixels[idx]);
            let g = u32::from(tile.pixels[idx + 1]);
            let b = u32::from(tile.pixels[idx + 2]);
            let a = (u32::from(tile.pixels[idx + 3]) * u32::from(cov) + 127) / 255;
            if a == 0 {
                continue;
            }
            let argb = (a << 24) | (r << 16) | (g << 8) | b;
            if surface.blend_pixel(px, py, argb) {
                *pixels_written = pixels_written.saturating_add(1);
            }
        }
    }
}
