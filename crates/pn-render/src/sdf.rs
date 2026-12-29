//! Deterministic integer half-pixel SDF anti-aliasing for rounded fills, borders, shadows, and clips.

use pn_core::Rect;

use crate::surface::RgbaSurface;

/// Fixed-point sub-pixel scale (`1 px = 256` units).
const Q8: i64 = 256;
/// Half-pixel AA transition half-width (`0.5 px = 128` units).
const HALF_Q8: i64 = 128;

/// Clamps `radius_px` to at most half the shorter dimension of `rect`.
#[must_use]
pub fn clamp_radius(rect: Rect, radius_px: u16) -> u16 {
    let max_r = (rect.width.min(rect.height) / 2).min(u32::from(u16::MAX)) as u16;
    radius_px.min(max_r)
}

/// Insets `rect` by `inset` pixels on all four sides, returning `None` if collapsed.
#[must_use]
pub fn inset_rect(rect: Rect, inset: u16) -> Option<Rect> {
    let double = u32::from(inset).saturating_mul(2);
    if double >= rect.width || double >= rect.height {
        return None;
    }
    let delta = i32::from(inset);
    Some(Rect::new(
        rect.x.saturating_add(delta),
        rect.y.saturating_add(delta),
        rect.width - double,
        rect.height - double,
    ))
}

/// Evaluates the signed distance in `Q8` pixels from pixel center `(x + 0.5, y + 0.5)` to `rect`.
#[must_use]
pub fn rounded_rect_sdf_q8(x: i32, y: i32, rect: Rect, radius_px: u16) -> i64 {
    if rect.width == 0 || rect.height == 0 {
        return i64::MAX / 4;
    }
    let r = i64::from(clamp_radius(rect, radius_px));
    let px2 = i64::from(x).saturating_mul(2).saturating_add(1);
    let py2 = i64::from(y).saturating_mul(2).saturating_add(1);
    let cx2 = i64::from(rect.x)
        .saturating_mul(2)
        .saturating_add(i64::from(rect.width));
    let cy2 = i64::from(rect.y)
        .saturating_mul(2)
        .saturating_add(i64::from(rect.height));

    let hx2 = i64::from(rect.width).saturating_sub(r.saturating_mul(2));
    let hy2 = i64::from(rect.height).saturating_sub(r.saturating_mul(2));

    let qx2 = px2.saturating_sub(cx2).saturating_abs().saturating_sub(hx2);
    let qy2 = py2.saturating_sub(cy2).saturating_abs().saturating_sub(hy2);

    let qx = qx2.saturating_mul(HALF_Q8);
    let qy = qy2.saturating_mul(HALF_Q8);

    let ox = u128::from(qx.max(0) as u64);
    let oy = u128::from(qy.max(0) as u64);
    let outside = ox
        .saturating_mul(ox)
        .saturating_add(oy.saturating_mul(oy))
        .isqrt()
        .min(i64::MAX as u128) as i64;
    let inside = qx.max(qy).min(0);
    outside
        .saturating_add(inside)
        .saturating_sub(r.saturating_mul(Q8))
}

/// Converts a `Q8` signed distance into linear `0..=255` coverage across `[-0.5 px, +0.5 px]`.
#[must_use]
pub fn sdf_q8_to_coverage(d_q8: i64) -> u8 {
    let t = HALF_Q8.saturating_sub(d_q8).clamp(0, Q8);
    ((t * 255) / Q8) as u8
}

/// Returns rounded-rectangle pixel coverage (`0..=255`), optionally anti-aliased.
#[must_use]
pub fn rounded_rect_coverage(x: i32, y: i32, rect: Rect, radius_px: u16, sdf_aa: bool) -> u8 {
    let d_q8 = rounded_rect_sdf_q8(x, y, rect, radius_px);
    if sdf_aa {
        sdf_q8_to_coverage(d_q8)
    } else if d_q8 <= 0 {
        255
    } else {
        0
    }
}

/// Evaluates rounded shadow coverage across `radius_px + spread_px + blur_px` without cutout.
#[must_use]
pub fn evaluate_shadow_coverage(
    x: i32,
    y: i32,
    rect: Rect,
    radius_px: u16,
    spread_px: u16,
    blur_px: u16,
    sdf_aa: bool,
) -> u8 {
    if rect.width == 0 || rect.height == 0 {
        return 0;
    }
    let spread = i32::from(spread_px);
    let pad = u32::from(spread_px).saturating_mul(2);
    let expanded = Rect::new(
        rect.x.saturating_sub(spread),
        rect.y.saturating_sub(spread),
        rect.width.saturating_add(pad),
        rect.height.saturating_add(pad),
    );
    let expanded_r = radius_px.saturating_add(spread_px);
    let d_q8 = rounded_rect_sdf_q8(x, y, expanded, expanded_r);
    if blur_px == 0 {
        return if sdf_aa {
            sdf_q8_to_coverage(d_q8)
        } else if d_q8 <= 0 {
            255
        } else {
            0
        };
    }
    if d_q8 <= 0 {
        return 255;
    }
    let blur_q8 = i64::from(blur_px).saturating_mul(Q8);
    if d_q8 >= blur_q8 {
        return 0;
    }
    (((blur_q8 - d_q8) * 255) / blur_q8) as u8
}

/// Composites one rounded fill + optional inner border pixel in a single non-overlapping pass.
///
/// Returns `true` when the pixel lies inside the surface and receives non-zero coverage.
#[allow(clippy::too_many_arguments)]
pub fn blend_fill_and_border_pixel(
    surface: &mut RgbaSurface,
    x: i32,
    y: i32,
    rect: Rect,
    radius_px: u16,
    fill_argb: u32,
    border_width_px: u16,
    border_argb: u32,
    clip_cov: u8,
    sdf_aa: bool,
) -> bool {
    if clip_cov == 0 || x < 0 || y < 0 {
        return false;
    }
    let ux = x as u32;
    let uy = y as u32;
    if ux >= surface.width() || uy >= surface.height() {
        return false;
    }
    let r = clamp_radius(rect, radius_px);
    let raw_outer = rounded_rect_coverage(x, y, rect, r, sdf_aa);
    let outer_cov = mul_cov(raw_outer, clip_cov);
    if outer_cov == 0 {
        return false;
    }

    let fill_a = (fill_argb >> 24) & 0xFF;
    let border_a = (border_argb >> 24) & 0xFF;
    let has_border = border_width_px > 0 && border_a > 0;

    let (fa, ba) = if !has_border {
        ((fill_a * u32::from(outer_cov) + 127) / 255, 0)
    } else if let Some(inner) = inset_rect(rect, border_width_px) {
        let inner_r = r.saturating_sub(border_width_px);
        let raw_inner = rounded_rect_coverage(x, y, inner, inner_r, sdf_aa);
        let inner_cov = mul_cov(raw_inner, clip_cov);
        let border_cov = outer_cov.saturating_sub(inner_cov);
        (
            (fill_a * u32::from(inner_cov) + 127) / 255,
            (border_a * u32::from(border_cov) + 127) / 255,
        )
    } else {
        (0, (border_a * u32::from(outer_cov) + 127) / 255)
    };

    let sa = (fa + ba).min(255);
    if sa == 0 {
        return false;
    }

    let fr = (fill_argb >> 16) & 0xFF;
    let fg = (fill_argb >> 8) & 0xFF;
    let fb = fill_argb & 0xFF;
    let br = (border_argb >> 16) & 0xFF;
    let bg = (border_argb >> 8) & 0xFF;
    let bb = border_argb & 0xFF;

    let pr_255 = fr * fa + br * ba;
    let pg_255 = fg * fa + bg * ba;
    let pb_255 = fb * fa + bb * ba;

    let idx = ((uy as usize) * (surface.width() as usize) + (ux as usize)) * 4;
    let px = surface.pixels_mut();
    if sa == 255 {
        px[idx] = ((pr_255 + 127) / 255).min(255) as u8;
        px[idx + 1] = ((pg_255 + 127) / 255).min(255) as u8;
        px[idx + 2] = ((pb_255 + 127) / 255).min(255) as u8;
        px[idx + 3] = 255;
    } else {
        let inv = 255 - sa;
        let dr = u32::from(px[idx]);
        let dg = u32::from(px[idx + 1]);
        let db = u32::from(px[idx + 2]);
        let da = u32::from(px[idx + 3]);
        px[idx] = ((pr_255 + dr * inv + 127) / 255).min(255) as u8;
        px[idx + 1] = ((pg_255 + dg * inv + 127) / 255).min(255) as u8;
        px[idx + 2] = ((pb_255 + db * inv + 127) / 255).min(255) as u8;
        px[idx + 3] = ((sa * 255 + da * inv + 127) / 255).min(255) as u8;
    }
    true
}

/// Multiplies two `0..=255` coverage values with integer rounding.
#[must_use]
pub const fn mul_cov(a: u8, b: u8) -> u8 {
    ((a as u32 * b as u32 + 127) / 255) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compositor::SoftwareCompositor;
    use pn_core::{DisplayOp, RenderBackend, RenderBand, SrxDisplayList};

    #[test]
    fn sdf_4k_panel_and_192px_radius_do_not_overflow() {
        let panel = Rect::new(0, 0, 3_840, 2_160);
        let d_center = rounded_rect_sdf_q8(1_920, 1_080, panel, 192);
        assert!(d_center < 0);
        let d_corner = rounded_rect_sdf_q8(0, 0, panel, 192);
        assert!(d_corner > 0);
        let huge = Rect::new(i32::MIN / 2, i32::MIN / 2, u32::MAX, u32::MAX);
        let _ = rounded_rect_sdf_q8(i32::MAX / 2, i32::MAX / 2, huge, u16::MAX);
        assert_eq!(clamp_radius(Rect::new(0, 0, 10, 20), 192), 5);
    }

    #[test]
    fn border_width_ge_radius_clamps_inner_radius_zero() {
        let Ok(mut surf) = RgbaSurface::new(20, 20) else {
            panic!("surface init");
        };
        surf.clear(0xFF00_0000);
        let rect = Rect::new(2, 2, 16, 16);
        for y in 2..18 {
            for x in 2..18 {
                let _ = blend_fill_and_border_pixel(
                    &mut surf,
                    x,
                    y,
                    rect,
                    4,
                    0xFF00_FF00,
                    6,
                    0xFFFF_0000,
                    255,
                    true,
                );
            }
        }
        assert_eq!(surf.get_pixel(10, 10), Some([0x00, 0xFF, 0x00, 0xFF]));
        assert_eq!(surf.get_pixel(10, 3), Some([0xFF, 0x00, 0x00, 0xFF]));
        assert_eq!(surf.get_pixel(8, 8), Some([0x00, 0xFF, 0x00, 0xFF]));
    }

    #[test]
    fn translucent_fill_with_opaque_border_zero_double_blend() {
        let Ok(mut surf) = RgbaSurface::new(24, 24) else {
            panic!("surface init");
        };
        surf.clear(0xFF00_0000);
        let rect = Rect::new(2, 2, 20, 20);
        for y in 2..22 {
            for x in 2..22 {
                let _ = blend_fill_and_border_pixel(
                    &mut surf,
                    x,
                    y,
                    rect,
                    0,
                    0x8000_00FF,
                    2,
                    0xFFFF_0000,
                    255,
                    true,
                );
            }
        }
        assert_eq!(surf.get_pixel(2, 10), Some([0xFF, 0x00, 0x00, 0xFF]));
        assert_eq!(surf.get_pixel(3, 10), Some([0xFF, 0x00, 0x00, 0xFF]));
        assert_eq!(surf.get_pixel(10, 10), Some([0x00, 0x00, 128, 0xFF]));
    }

    #[test]
    fn rounded_shadow_includes_spread_and_interior() {
        let rect = Rect::new(10, 10, 20, 20);
        assert_eq!(evaluate_shadow_coverage(20, 20, rect, 6, 4, 8, true), 255);
        assert_eq!(evaluate_shadow_coverage(7, 20, rect, 6, 4, 8, true), 255);
        let mid = evaluate_shadow_coverage(2, 20, rect, 6, 4, 8, true);
        assert!(mid > 0 && mid < 255);
        assert_eq!(evaluate_shadow_coverage(0, 0, rect, 6, 4, 8, true), 0);
    }

    #[test]
    fn zero_area_shadow_returns_zero_coverage_even_with_spread() {
        for empty in [
            Rect::new(10, 10, 0, 20),
            Rect::new(10, 10, 20, 0),
            Rect::new(10, 10, 0, 0),
        ] {
            assert_eq!(evaluate_shadow_coverage(10, 10, empty, 4, 6, 8, true), 0);
            assert_eq!(evaluate_shadow_coverage(10, 10, empty, 0, 6, 0, false), 0);
        }
    }

    #[test]
    fn rounded_clip_5th_degrades_to_rect() {
        let Ok(mut comp) = SoftwareCompositor::new(40, 40, 0xFF00_0000) else {
            panic!("compositor init");
        };
        let mut list = SrxDisplayList::new();
        let rect = Rect::new(4, 4, 32, 32);
        for i in 0..5 {
            let r = if i == 4 { 14 } else { 4 };
            assert!(
                list.push(
                    RenderBand::Chrome,
                    DisplayOp::ClipPush { rect, radius_px: r },
                )
                .is_ok()
            );
        }
        assert!(
            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect,
                    color_argb: 0xFFFF_FFFF,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )
            .is_ok()
        );
        for _ in 0..5 {
            assert!(list.push(RenderBand::Chrome, DisplayOp::ClipPop).is_ok());
        }
        assert!(comp.submit_frame(&list, &[]).is_ok());
        assert_eq!(
            comp.surface().get_pixel(4, 4),
            Some([0x00, 0x00, 0x00, 0xFF])
        );
        assert_eq!(
            comp.surface().get_pixel(7, 7),
            Some([0xFF, 0xFF, 0xFF, 0xFF])
        );
    }
}
