//! Pixel writes, filled and bordered rectangles, and SDF drop shadows.

use pn_core::{Rect, RenderBand};

use super::SoftwareCompositor;
use super::geometry::{
    intersect_rect, point_in_rect, rect_covers, rects_pairwise_disjoint, rounded_clip_coverage,
};
use crate::sdf::{self, mul_cov};

/// Maximum disjoint damage rectangles eligible for Stage A row-span fast fills.
const MAX_FAST_DISJOINT_DAMAGE: usize = 16;

impl SoftwareCompositor {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn write_pixel(
        &mut self,
        x: i32,
        y: i32,
        argb: u32,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        if !point_in_rect(x, y, clip) {
            return;
        }
        if !damage.is_empty() && !damage.iter().any(|d| point_in_rect(x, y, *d)) {
            return;
        }
        let cov = rounded_clip_coverage(x, y, rounded_clips, self.sdf_aa);
        if cov == 0 {
            return;
        }
        let modulated = if cov == 255 {
            argb
        } else {
            let a = (((argb >> 24) & 0xFF) * u32::from(cov) + 127) / 255;
            if a == 0 {
                return;
            }
            (a << 24) | (argb & 0x00FF_FFFF)
        };
        if self.surface.blend_pixel(x, y, modulated) {
            self.stats.pixels_written = self.stats.pixels_written.saturating_add(1);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_fill_rect(
        &mut self,
        band: RenderBand,
        clip_depth: usize,
        viewport: Rect,
        rect: Rect,
        argb: u32,
        radius_px: u16,
        border_width_px: u16,
        border_argb: u32,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        let alpha = (argb >> 24) & 0xFF;
        let border_alpha = if border_width_px > 0 {
            (border_argb >> 24) & 0xFF
        } else {
            0
        };
        if alpha == 0 && border_alpha == 0 {
            return;
        }
        let clipped = intersect_rect(rect, clip);
        if clipped.width == 0 || clipped.height == 0 {
            return;
        }
        if radius_px == 0 && border_alpha == 0 && rounded_clips.is_empty() {
            if band == RenderBand::Chrome
                && clip_depth == 1
                && alpha == 0xFF
                && damage.is_empty()
                && rect_covers(rect, viewport)
            {
                self.surface.clear(argb);
                self.stats.band0_clears = self.stats.band0_clears.saturating_add(1);
                let px = u64::from(viewport.width).saturating_mul(u64::from(viewport.height));
                self.stats.pixels_written = self.stats.pixels_written.saturating_add(px);
                return;
            }
            if damage.is_empty() {
                let written = self.surface.blend_rect_translucent(clipped, argb);
                if written > 0 {
                    self.stats.pixels_written = self.stats.pixels_written.saturating_add(written);
                    self.stats.flat_rect_fast_fills =
                        self.stats.flat_rect_fast_fills.saturating_add(1);
                }
                return;
            }
            if damage.len() == 1 {
                let span = intersect_rect(clipped, damage[0]);
                let written = self.surface.blend_rect_translucent(span, argb);
                if written > 0 {
                    self.stats.pixels_written = self.stats.pixels_written.saturating_add(written);
                    self.stats.flat_rect_fast_fills =
                        self.stats.flat_rect_fast_fills.saturating_add(1);
                }
                return;
            }
            if damage.len() <= MAX_FAST_DISJOINT_DAMAGE && rects_pairwise_disjoint(damage) {
                let mut total = 0u64;
                for &d in damage {
                    let span = intersect_rect(clipped, d);
                    total = total.saturating_add(self.surface.blend_rect_translucent(span, argb));
                }
                if total > 0 {
                    self.stats.pixels_written = self.stats.pixels_written.saturating_add(total);
                    self.stats.flat_rect_fast_fills =
                        self.stats.flat_rect_fast_fills.saturating_add(1);
                }
                return;
            }
        }
        let x0 = i64::from(clipped.x);
        let y0 = i64::from(clipped.y);
        let x1 = x0 + i64::from(clipped.width);
        let y1 = y0 + i64::from(clipped.height);
        for py in y0..y1 {
            let Ok(y) = i32::try_from(py) else {
                continue;
            };
            for px in x0..x1 {
                let Ok(x) = i32::try_from(px) else {
                    continue;
                };
                if !damage.is_empty() && !damage.iter().any(|d| point_in_rect(x, y, *d)) {
                    continue;
                }
                let clip_cov = rounded_clip_coverage(x, y, rounded_clips, self.sdf_aa);
                if sdf::blend_fill_and_border_pixel(
                    &mut self.surface,
                    x,
                    y,
                    rect,
                    radius_px,
                    argb,
                    border_width_px,
                    border_argb,
                    clip_cov,
                    self.sdf_aa,
                ) {
                    self.stats.pixels_written = self.stats.pixels_written.saturating_add(1);
                }
            }
        }
    }

    /// Paints a rounded SDF drop shadow around and beneath `rect`.
    ///
    /// The `spread_px` band keeps the full source alpha, and the `blur_px` band
    /// outside it ramps alpha linearly toward zero without an interior cutout.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_shadow_rect(
        &mut self,
        rect: Rect,
        spread_px: u16,
        blur_px: u16,
        radius_px: u16,
        argb: u32,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        let base_a = (argb >> 24) & 0xFF;
        if base_a == 0 || rect.width == 0 || rect.height == 0 {
            return;
        }
        let grow = i32::from(spread_px).saturating_add(i32::from(blur_px));
        let pad = (grow.max(0) as u32).saturating_mul(2);
        let outer = Rect::new(
            rect.x.saturating_sub(grow),
            rect.y.saturating_sub(grow),
            rect.width.saturating_add(pad),
            rect.height.saturating_add(pad),
        );
        let clipped = intersect_rect(outer, clip);
        if clipped.width == 0 || clipped.height == 0 {
            return;
        }
        let rgb = argb & 0x00FF_FFFF;
        let y0 = i64::from(clipped.y);
        let y1 = y0 + i64::from(clipped.height);
        let x0 = i64::from(clipped.x);
        let x1 = x0 + i64::from(clipped.width);
        for py in y0..y1 {
            let Ok(y) = i32::try_from(py) else {
                continue;
            };
            for px in x0..x1 {
                let Ok(x) = i32::try_from(px) else {
                    continue;
                };
                if !damage.is_empty() && !damage.iter().any(|d| point_in_rect(x, y, *d)) {
                    continue;
                }
                let cov = sdf::evaluate_shadow_coverage(
                    x,
                    y,
                    rect,
                    radius_px,
                    spread_px,
                    blur_px,
                    self.sdf_aa,
                );
                if cov == 0 {
                    continue;
                }
                let clip_cov = rounded_clip_coverage(x, y, rounded_clips, self.sdf_aa);
                let total_cov = mul_cov(cov, clip_cov);
                let alpha = (base_a * u32::from(total_cov) + 127) / 255;
                if alpha > 0 && self.surface.blend_pixel(x, y, (alpha << 24) | rgb) {
                    self.stats.pixels_written = self.stats.pixels_written.saturating_add(1);
                }
            }
        }
    }
}
