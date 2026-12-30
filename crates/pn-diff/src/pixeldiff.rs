//! Pure-Rust `pixeldiff` regression comparator and high-contrast heatmap renderer.

use core::fmt;

use pn_core::{Rect, RenderError};
use pn_render::RgbaSurface;

/// Threshold configuration for [`diff_surfaces`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PixelDiffConfig {
    /// Maximum tolerated absolute per-channel difference (`0..=255`).
    pub max_channel_delta: u8,
    /// Maximum tolerated fraction of differing pixels in parts-per-million (`0..=1_000_000`).
    pub max_diff_ratio_ppm: u32,
}

/// Errors emitted by [`diff_surfaces`] and [`render_diff_heatmap`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffError {
    /// Input surfaces differ in pixel dimensions.
    DimensionMismatch { left: (u32, u32), right: (u32, u32) },
    /// Allocation or rendering error from `pn-render`.
    Render(RenderError),
}

impl From<RenderError> for DiffError {
    fn from(err: RenderError) -> Self {
        Self::Render(err)
    }
}

impl fmt::Display for DiffError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DimensionMismatch { left, right } => {
                write!(
                    f,
                    "surface dimension mismatch: {}x{} vs {}x{}",
                    left.0, left.1, right.0, right.1
                )
            }
            Self::Render(err) => err.fmt(f),
        }
    }
}

impl core::error::Error for DiffError {}

/// Deterministic comparison metrics produced by [`diff_surfaces`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelDiffReport {
    pub width: u32,
    pub height: u32,
    pub total_pixels: u64,
    pub diff_pixels: u64,
    pub diff_ratio_ppm: u32,
    pub max_channel_delta_observed: u8,
    pub mean_abs_delta_x100: u32,
    pub diff_bbox: Option<Rect>,
    pub left_fnv1a64: u64,
    pub right_fnv1a64: u64,
    pub fg_left_pixels: u64,
    pub fg_right_pixels: u64,
    pub fg_iou_ppm: u32,
    pub passed: bool,
}

impl PixelDiffReport {
    /// Checks both full-frame diff pass status and minimum foreground-mask IoU in ppm.
    #[must_use]
    pub const fn passed_with_min_fg_iou(&self, min_fg_iou_ppm: u32) -> bool {
        self.passed && self.fg_iou_ppm >= min_fg_iou_ppm
    }

    /// Serializes this report into compact deterministic JSON with zero external crates.
    #[must_use]
    pub fn to_json(&self) -> String {
        let bbox_json = match self.diff_bbox {
            Some(r) => format!(
                "{{\"x\":{},\"y\":{},\"width\":{},\"height\":{}}}",
                r.x, r.y, r.width, r.height
            ),
            None => "null".to_owned(),
        };
        format!(
            "{{\"width\":{},\"height\":{},\"total_pixels\":{},\"diff_pixels\":{},\"diff_ratio_ppm\":{},\"max_channel_delta_observed\":{},\"mean_abs_delta_x100\":{},\"diff_bbox\":{bbox_json},\"left_fnv1a64\":\"0x{:016x}\",\"right_fnv1a64\":\"0x{:016x}\",\"fg_left_pixels\":{},\"fg_right_pixels\":{},\"fg_iou_ppm\":{},\"passed\":{}}}",
            self.width,
            self.height,
            self.total_pixels,
            self.diff_pixels,
            self.diff_ratio_ppm,
            self.max_channel_delta_observed,
            self.mean_abs_delta_x100,
            self.left_fnv1a64,
            self.right_fnv1a64,
            self.fg_left_pixels,
            self.fg_right_pixels,
            self.fg_iou_ppm,
            self.passed
        )
    }
}

fn pixel_max_delta(a: &[u8; 4], b: &[u8; 4]) -> u8 {
    let dr = a[0].abs_diff(b[0]);
    let dg = a[1].abs_diff(b[1]);
    let db = a[2].abs_diff(b[2]);
    let da = a[3].abs_diff(b[3]);
    dr.max(dg).max(db).max(da)
}

/// Compares two same-sized [`RgbaSurface`] images using `left`'s top-left pixel `(0, 0)` as the
/// foreground-mask background color.
///
/// Workbench and showcase callers MUST call [`diff_surfaces_with_bg`] with `swatches.bg_canvas`
/// explicitly because pixel `(0, 0)` sits inside the header bar (`hdr_bg`).
pub fn diff_surfaces(
    left: &RgbaSurface,
    right: &RgbaSurface,
    cfg: PixelDiffConfig,
) -> Result<PixelDiffReport, DiffError> {
    let bg_argb = left.get_pixel(0, 0).map_or(0, |[r, g, b, a]| {
        (u32::from(a) << 24) | (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
    });
    diff_surfaces_with_bg(left, right, cfg, bg_argb)
}

/// Compares two same-sized [`RgbaSurface`] images and computes integer foreground-mask IoU relative
/// to explicit `bg_argb` (`0xAARRGGBB`).
pub fn diff_surfaces_with_bg(
    left: &RgbaSurface,
    right: &RgbaSurface,
    cfg: PixelDiffConfig,
    bg_argb: u32,
) -> Result<PixelDiffReport, DiffError> {
    if left.width() != right.width() || left.height() != right.height() {
        return Err(DiffError::DimensionMismatch {
            left: (left.width(), left.height()),
            right: (right.width(), right.height()),
        });
    }
    let width = left.width();
    let height = left.height();
    let total_pixels = u64::from(width).saturating_mul(u64::from(height));
    let bg_rgba = [
        ((bg_argb >> 16) & 0xFF) as u8,
        ((bg_argb >> 8) & 0xFF) as u8,
        (bg_argb & 0xFF) as u8,
        ((bg_argb >> 24) & 0xFF) as u8,
    ];

    let left_chunks = left.pixels().as_chunks::<4>().0;
    let right_chunks = right.pixels().as_chunks::<4>().0;
    let mut diff_pixels = 0u64;
    let mut max_delta_obs = 0u8;
    let mut sum_delta = 0u64;
    let mut fg_left_pixels = 0u64;
    let mut fg_right_pixels = 0u64;
    let mut fg_intersection = 0u64;
    let mut fg_union = 0u64;
    let mut min_x = u32::MAX;
    let mut min_y = u32::MAX;
    let mut max_x = 0u32;
    let mut max_y = 0u32;

    let width_u64 = u64::from(width);
    for (idx, (lp, rp)) in left_chunks.iter().zip(right_chunks.iter()).enumerate() {
        let left_fg = pixel_max_delta(lp, &bg_rgba) > cfg.max_channel_delta;
        let right_fg = pixel_max_delta(rp, &bg_rgba) > cfg.max_channel_delta;
        if left_fg {
            fg_left_pixels = fg_left_pixels.saturating_add(1);
        }
        if right_fg {
            fg_right_pixels = fg_right_pixels.saturating_add(1);
        }
        if left_fg && right_fg {
            fg_intersection = fg_intersection.saturating_add(1);
        }
        if left_fg || right_fg {
            fg_union = fg_union.saturating_add(1);
        }

        let delta = pixel_max_delta(lp, rp);
        if delta > max_delta_obs {
            max_delta_obs = delta;
        }
        sum_delta = sum_delta.saturating_add(u64::from(delta));
        if delta > cfg.max_channel_delta {
            diff_pixels = diff_pixels.saturating_add(1);
            if width_u64 > 0 {
                let idx_u64 = idx as u64;
                let x = (idx_u64 % width_u64) as u32;
                let y = (idx_u64 / width_u64) as u32;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }

    let diff_ratio_ppm = if diff_pixels == 0 || total_pixels == 0 {
        0
    } else {
        u128::from(diff_pixels)
            .saturating_mul(1_000_000)
            .div_ceil(u128::from(total_pixels))
            .min(1_000_000) as u32
    };
    let fg_iou_ppm = if fg_union == 0 {
        1_000_000
    } else {
        (u128::from(fg_intersection).saturating_mul(1_000_000) / u128::from(fg_union))
            .min(1_000_000) as u32
    };
    let mean_abs_delta_x100 = if total_pixels == 0 {
        0
    } else {
        u128::from(sum_delta)
            .saturating_mul(100)
            .checked_div(u128::from(total_pixels))
            .unwrap_or(0)
            .min(u128::from(u32::MAX)) as u32
    };
    let diff_bbox = if diff_pixels == 0 {
        None
    } else {
        Some(Rect::new(
            min_x as i32,
            min_y as i32,
            max_x.saturating_sub(min_x).saturating_add(1),
            max_y.saturating_sub(min_y).saturating_add(1),
        ))
    };

    Ok(PixelDiffReport {
        width,
        height,
        total_pixels,
        diff_pixels,
        diff_ratio_ppm,
        max_channel_delta_observed: max_delta_obs,
        mean_abs_delta_x100,
        diff_bbox,
        left_fnv1a64: left.fnv1a64(),
        right_fnv1a64: right.fnv1a64(),
        fg_left_pixels,
        fg_right_pixels,
        fg_iou_ppm,
        passed: diff_ratio_ppm <= cfg.max_diff_ratio_ppm,
    })
}

/// Renders a high-contrast visual diff heatmap between two same-sized surfaces.
///
/// Matching pixels render as dimmed grayscale; differing pixels render magenta (`<= 32`)
/// or gold (`> 32`).
pub fn render_diff_heatmap(
    left: &RgbaSurface,
    right: &RgbaSurface,
    max_channel_delta: u8,
) -> Result<RgbaSurface, DiffError> {
    if left.width() != right.width() || left.height() != right.height() {
        return Err(DiffError::DimensionMismatch {
            left: (left.width(), left.height()),
            right: (right.width(), right.height()),
        });
    }
    let width = left.width();
    let height = left.height();
    let mut out = RgbaSurface::new(width, height)?;

    let width_u64 = u64::from(width);
    let left_chunks = left.pixels().as_chunks::<4>().0;
    let right_chunks = right.pixels().as_chunks::<4>().0;
    for (idx, (lp, rp)) in left_chunks.iter().zip(right_chunks.iter()).enumerate() {
        let delta = pixel_max_delta(lp, rp);
        let idx_u64 = idx as u64;
        let x = (idx_u64 % width_u64) as i32;
        let y = (idx_u64 / width_u64) as i32;
        let argb = if delta > max_channel_delta {
            if delta > 32 { 0xFFFF_D166 } else { 0xFFFF_20A0 }
        } else {
            let lum = (u32::from(lp[0]) + u32::from(lp[1]) + u32::from(lp[2])) / 12;
            0xFF00_0000 | (lum << 16) | (lum << 8) | lum
        };
        let _ = out.blend_pixel(x, y, argb);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Miri runs this 1001x1001 pixel loop too slowly for the 6-hour CI job limit.
    // Normal test runs still execute it.
    #[test]
    #[cfg_attr(miri, ignore)]
    fn single_pixel_diff_above_one_megapixel_never_truncates_ratio_to_zero() -> Result<(), DiffError>
    {
        let mut left = RgbaSurface::new(1001, 1001)?;
        left.clear(0xFF10_2030);
        let mut right = left.clone();

        let same = diff_surfaces(&left, &right, PixelDiffConfig::default())?;
        assert!(same.passed);
        assert_eq!(same.diff_ratio_ppm, 0);

        let _ = right.blend_pixel(500, 500, 0xFF11_2030);
        let strict = diff_surfaces(&left, &right, PixelDiffConfig::default())?;
        assert_eq!(strict.diff_pixels, 1);
        assert_eq!(strict.diff_ratio_ppm, 1);
        assert!(!strict.passed);

        let allow_one_ppm = diff_surfaces(
            &left,
            &right,
            PixelDiffConfig {
                max_channel_delta: 0,
                max_diff_ratio_ppm: 1,
            },
        )?;
        assert!(allow_one_ppm.passed);
        Ok(())
    }

    #[test]
    fn foreground_mask_iou_detects_sparse_drift_blank_screen_and_header_bar()
    -> Result<(), DiffError> {
        let bg = 0xFF05_1925;
        let hdr = 0xFF10_2A3A;
        let fg = 0xFFED_9C0A;

        let mut left = RgbaSurface::new(32, 32)?;
        left.clear(bg);
        left.fill_rect_opaque(Rect::new(0, 0, 32, 4), hdr);
        left.fill_rect_opaque(Rect::new(8, 8, 4, 4), fg);
        let identical = diff_surfaces_with_bg(&left, &left, PixelDiffConfig::default(), bg)?;
        assert_eq!(identical.fg_left_pixels, 144);
        assert_eq!(identical.fg_right_pixels, 144);
        assert_eq!(identical.fg_iou_ppm, 1_000_000);
        assert!(identical.passed_with_min_fg_iou(1_000_000));
        assert!(identical.to_json().contains("\"fg_iou_ppm\":1000000"));

        // Explicit bg_argb ignores header bar at (0, 0), unlike sampling (0, 0) directly.
        let sampled = diff_surfaces(&left, &left, PixelDiffConfig::default())?;
        assert_eq!(sampled.fg_left_pixels, 32 * 32 - 128);

        let mut blank = RgbaSurface::new(32, 32)?;
        blank.clear(bg);
        let blank_rep = diff_surfaces_with_bg(&left, &blank, PixelDiffConfig::default(), bg)?;
        assert_eq!(blank_rep.fg_right_pixels, 0);
        assert_eq!(blank_rep.fg_iou_ppm, 0);
        assert!(!blank_rep.passed_with_min_fg_iou(500_000));

        // Sparse-background foreground shift drops IoU sharply.
        let mut shifted = RgbaSurface::new(32, 32)?;
        shifted.clear(bg);
        shifted.fill_rect_opaque(Rect::new(16, 16, 4, 4), fg);
        let mut sparse_left = RgbaSurface::new(32, 32)?;
        sparse_left.clear(bg);
        sparse_left.fill_rect_opaque(Rect::new(8, 8, 4, 4), fg);
        let drift = diff_surfaces_with_bg(
            &sparse_left,
            &shifted,
            PixelDiffConfig {
                max_channel_delta: 0,
                max_diff_ratio_ppm: 50_000,
            },
            bg,
        )?;
        assert!(drift.passed);
        assert_eq!(drift.fg_iou_ppm, 0);
        assert!(!drift.passed_with_min_fg_iou(1));
        Ok(())
    }
}
