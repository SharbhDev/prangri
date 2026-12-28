//! Feature-gated mobile, tablet, and TV `OsSurfaceLeafV1` adapters (`--features surface-leaves`,
//! `ADR-0015`). Reuses `SoftwareCompositor`, `FramePacer`, and `pn_core::tv::NormalizedTileGrid`.

#![deny(unsafe_code)]

use core::fmt;

use pn_core::{Rect, RenderError, SrxDisplayList, TvGridError};

use crate::host_abi::PnSurfaceDescriptorV1;

pub mod mobile;
pub mod tv;

pub use mobile::{MobilePlatformKind, MobileSurfaceAdapter};
pub use tv::{TvPlatformKind, TvSurfaceAdapter};

/// Outcome returned by one [`SurfaceLeafAdapter::present_frame`] pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SurfaceFrameResult {
    pub ops_executed: usize,
    /// `None` encodes `0 Hz` dormant idle (`PN-AF-007`).
    pub next_deadline_us: Option<u64>,
    pub fallback_engaged: bool,
    pub active_insets_px: [u16; 4],
}

/// Fail-closed error returned by mobile, tablet, and TV surface adapters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SurfaceAdapterError {
    InvalidDimensions,
    InvalidSurfaceKind,
    Render(RenderError),
    TvGrid(TvGridError),
    ReadOnlyTextInput,
}

impl fmt::Display for SurfaceAdapterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDimensions => f.write_str("surface dimensions must be non-zero"),
            Self::InvalidSurfaceKind => f.write_str("descriptor surface kind mismatch"),
            Self::Render(err) => write!(f, "surface compositor error: {err}"),
            Self::TvGrid(err) => write!(f, "TV focus grid error: {err}"),
            Self::ReadOnlyTextInput => {
                f.write_str("text mutation rejected on ReadOnly 10-foot TV surface")
            }
        }
    }
}

impl core::error::Error for SurfaceAdapterError {}

/// Shared contract across mobile, tablet, and TV host adapters.
pub trait SurfaceLeafAdapter: fmt::Debug {
    /// Returns the active [`PnSurfaceDescriptorV1`].
    fn descriptor(&self) -> PnSurfaceDescriptorV1;

    /// Clamps and returns active `[top, right, bottom, left]` safe insets in pixels.
    fn safe_insets_px(&self) -> [u16; 4];

    /// Presents one frame through `SoftwareCompositor` and optional `OsLeafBridgeV1`.
    fn present_frame(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
        now_ms: u64,
    ) -> Result<SurfaceFrameResult, SurfaceAdapterError>;
}

/// Clamps `[top, right, bottom, left]` insets so `top + bottom < height` and `left + right < width`.
#[must_use]
pub fn clamp_safe_insets(width_px: u32, height_px: u32, raw: [u16; 4]) -> [u16; 4] {
    let max_x_total = width_px.saturating_sub(1);
    let max_y_total = height_px.saturating_sub(1);
    let max_top = (max_y_total / 2).min(u32::from(u16::MAX)) as u16;
    let max_left = (max_x_total / 2).min(u32::from(u16::MAX)) as u16;

    let top = raw[0].min(max_top);
    let bottom = raw[2].min(
        max_y_total
            .saturating_sub(u32::from(top))
            .min(u32::from(u16::MAX)) as u16,
    );
    let left = raw[3].min(max_left);
    let right = raw[1].min(
        max_x_total
            .saturating_sub(u32::from(left))
            .min(u32::from(u16::MAX)) as u16,
    );
    [top, right, bottom, left]
}
