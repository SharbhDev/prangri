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
    pub passed: bool,
}

impl PixelDiffReport {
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
            "{{\"width\":{},\"height\":{},\"total_pixels\":{},\"diff_pixels\":{},\"diff_ratio_ppm\":{},\"max_channel_delta_observed\":{},\"mean_abs_delta_x100\":{},\"diff_bbox\":{bbox_json},\"left_fnv1a64\":\"0x{:016x}\",\"right_fnv1a64\":\"0x{:016x}\",\"passed\":{}}}",
            self.width,
            self.height,
            self.total_pixels,
            self.diff_pixels,
            self.diff_ratio_ppm,
            self.max_channel_delta_observed,
            self.mean_abs_delta_x100,
            self.left_fnv1a64,
            self.right_fnv1a64,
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

/// Compares two same-sized [`RgbaSurface`] images and emits a deterministic [`PixelDiffReport`].
pub fn diff_surfaces(
    left: &RgbaSurface,
    right: &RgbaSurface,
    cfg: PixelDiffConfig,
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

    let left_chunks = left.pixels().as_chunks::<4>().0;
    let right_chunks = right.pixels().as_chunks::<4>().0;
    let mut diff_pixels = 0u64;
    let mut max_delta_obs = 0u8;
    let mut sum_delta = 0u64;
    let mut min_x = u32::MAX;
    let mut min_y = u32::MAX;
    let mut max_x = 0u32;
    let mut max_y = 0u32;

    let width_u64 = u64::from(width);
    for (idx, (lp, rp)) in left_chunks.iter().zip(right_chunks.iter()).enumerate() {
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

    #[test]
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
}
