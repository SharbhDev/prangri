//! Glyph slab grids, shaped text runs, and provider glyph blits.

use pn_core::sanitize::is_unsafe_ui_char;
use pn_core::{GlyphKey, GlyphProvider, Rect, RenderBand};
use pn_sbc::{GLYPH_HEIGHT, GLYPH_WIDTH};

use super::SoftwareCompositor;
use super::geometry::{point_in_rect, rounded_clip_coverage};
use crate::sdf::mul_cov;
use crate::surface::RgbaSurface;

/// Maximum character cells materialized from `glyph_text` per `GlyphSlab` draw call.
const MAX_GLYPH_SLAB_CHARS: usize = 65_536;

impl SoftwareCompositor {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_glyph_slab(
        &mut self,
        rect: Rect,
        cols: u16,
        rows: u16,
        cell_w: u16,
        cell_h: u16,
        fg_argb: u32,
        bg_argb: u32,
        glyph_offset: u32,
        glyph_len: u32,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        let viewport = Rect::new(0, 0, self.surface.width(), self.surface.height());
        self.draw_fill_rect(
            RenderBand::GlyphGrid,
            0,
            viewport,
            rect,
            bg_argb,
            0,
            0,
            0,
            clip,
            rounded_clips,
            damage,
        );
        if rect.width == 0
            || rect.height == 0
            || cols == 0
            || rows == 0
            || cell_w == 0
            || cell_h == 0
            || (fg_argb >> 24) == 0
        {
            return;
        }
        let buf_len = self.glyph_text.len();
        let start = (glyph_offset as usize).min(buf_len);
        let end = start.saturating_add(glyph_len as usize).min(buf_len);
        if !self.glyph_text.is_char_boundary(start) || !self.glyph_text.is_char_boundary(end) {
            return;
        }
        let max_chars = usize::from(cols)
            .saturating_mul(usize::from(rows))
            .saturating_add(usize::from(rows))
            .min(MAX_GLYPH_SLAB_CHARS);
        let clip_x0 = i64::from(clip.x);
        let clip_y0 = i64::from(clip.y);
        let clip_x1 = clip_x0 + i64::from(clip.width);
        let clip_y1 = clip_y0 + i64::from(clip.height);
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
            let gx_i64 = i64::from(rect.x) + i64::from(col) * i64::from(cell_w);
            let gy_i64 = i64::from(rect.y) + i64::from(row) * i64::from(cell_h);
            let visible = gx_i64 < clip_x1
                && gx_i64 + (GLYPH_WIDTH as i64) > clip_x0
                && gy_i64 < clip_y1
                && gy_i64 + (GLYPH_HEIGHT as i64) > clip_y0;
            if visible && let (Ok(gx), Ok(gy)) = (i32::try_from(gx_i64), i32::try_from(gy_i64)) {
                blit_provider_glyph(
                    &mut self.surface,
                    &mut self.stats.pixels_written,
                    self.glyph_provider.as_mut(),
                    &mut self.glyph_scratch,
                    ch,
                    gx,
                    gy,
                    fg_argb,
                    clip,
                    rounded_clips,
                    self.sdf_aa,
                    damage,
                );
            }
            col = col.saturating_add(1);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_shaped_run(
        &mut self,
        rect: Rect,
        fg_argb: u32,
        run_id: u64,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        if rect.width == 0
            || rect.height == 0
            || clip.width == 0
            || clip.height == 0
            || (fg_argb >> 24) == 0
        {
            return;
        }
        let Some(&idx) = self.shaped_run_index.get(&run_id) else {
            return;
        };
        let Some((_, text)) = self.shaped_runs.get(idx) else {
            return;
        };
        let clip_x0 = i64::from(clip.x);
        let clip_y0 = i64::from(clip.y);
        let clip_x1 = clip_x0 + i64::from(clip.width);
        let clip_y1 = clip_y0 + i64::from(clip.height);
        let gy_i64 = i64::from(rect.y);
        if gy_i64 >= clip_y1 || gy_i64 + (GLYPH_HEIGHT as i64) <= clip_y0 {
            return;
        }
        let mut gx = i64::from(rect.x);
        let limit_x = (gx + i64::from(rect.width)).min(clip_x1);
        for ch in text.chars().take(MAX_GLYPH_SLAB_CHARS) {
            if is_unsafe_ui_char(ch) {
                continue;
            }
            if gx >= limit_x {
                break;
            }
            if gx + (GLYPH_WIDTH as i64) > clip_x0
                && let Ok(px) = i32::try_from(gx)
            {
                blit_provider_glyph(
                    &mut self.surface,
                    &mut self.stats.pixels_written,
                    self.glyph_provider.as_mut(),
                    &mut self.glyph_scratch,
                    ch,
                    px,
                    rect.y,
                    fg_argb,
                    clip,
                    rounded_clips,
                    self.sdf_aa,
                    damage,
                );
            }
            gx = gx.saturating_add(GLYPH_WIDTH as i64);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn blit_provider_glyph(
    surface: &mut RgbaSurface,
    pixels_written: &mut u64,
    provider: &mut dyn GlyphProvider,
    scratch: &mut [u8],
    ch: char,
    ox: i32,
    oy: i32,
    fg_argb: u32,
    clip: Rect,
    rounded_clips: &[(Rect, u16)],
    sdf_aa: bool,
    damage: &[Rect],
) {
    let fg_a = (fg_argb >> 24) & 0xFF;
    if fg_a == 0 {
        return;
    }
    let key = GlyphKey {
        codepoint: u32::from(ch),
        font_role: 0,
        px_size_q4: 16 * 16,
        scale_q8: 256,
    };
    let Ok(metrics) = provider.rasterize_into(key, scratch) else {
        return;
    };
    let w = usize::from(metrics.width);
    let h = usize::from(metrics.height);
    let rgb = fg_argb & 0x00FF_FFFF;
    for ry in 0..h {
        let Some(y) = oy.checked_add(ry as i32) else {
            continue;
        };
        for rx in 0..w {
            let Some(&cov) = scratch.get(ry * w + rx) else {
                continue;
            };
            if cov == 0 {
                continue;
            }
            let Some(x) = ox.checked_add(rx as i32) else {
                continue;
            };
            if !point_in_rect(x, y, clip) {
                continue;
            }
            if !damage.is_empty() && !damage.iter().any(|d| point_in_rect(x, y, *d)) {
                continue;
            }
            let clip_cov = rounded_clip_coverage(x, y, rounded_clips, sdf_aa);
            let total_cov = mul_cov(cov, clip_cov);
            let a = (fg_a * u32::from(total_cov) + 127) / 255;
            if a == 0 {
                continue;
            }
            if surface.blend_pixel(x, y, (a << 24) | rgb) {
                *pixels_written = pixels_written.saturating_add(1);
            }
        }
    }
}
