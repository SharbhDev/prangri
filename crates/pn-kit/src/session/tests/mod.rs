//! Unit tests for [`PnKitHost`], grouped by domain.

use pn_core::theme::{
    DesignSystem, PRANGRI_DARK, PRANGRI_LIGHT, PRANGRI_METRICS, ThemePolarity, ThemeTrustTier,
};
use pn_core::theme_pack::encode_theme_pack_v1;
use pn_core::{DisplayOp, Rect, RenderBand, SrxDisplayList};
use pn_render::{MAX_SURFACE_HEIGHT, MAX_SURFACE_WIDTH, RgbaSurface};
use pn_sbc::SbcThemeId;
use pn_web::wire::validate_wire_v1;
use pn_widgets::WIDGET_CATALOG;

use super::*;
use crate::driver::{
    DriverFrameOutput, PnBackendDriver, SoftwareSurfaceDriver, SurfaceCapabilities, SurfaceKind,
    WireSurfaceDriver,
};
use crate::handles::KitError;

mod baseline;
mod drivers;
mod exports;
mod kit;
mod lifecycle;
mod m3b_early;
mod m3b_late;
mod m3b_mid;

fn sample_list() -> Result<SrxDisplayList, KitError> {
    let mut list = SrxDisplayList::new();
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(0, 0, 120, 48),
            color_argb: PRANGRI_DARK.bg_elevated,
            radius_px: 8,
            border_width_px: 1,
            border_argb: PRANGRI_DARK.border_subtle,
        },
    )
    .map_err(|_| KitError::InvalidSurface)?;
    Ok(list)
}

fn six_surface_test_specs() -> [(SurfaceKind, u32, u32); 6] {
    #[cfg(miri)]
    {
        [
            (SurfaceKind::Desktop, 64, 40),
            (SurfaceKind::Web, 64, 40),
            (SurfaceKind::Mobile, 40, 64),
            (SurfaceKind::Tablet, 64, 48),
            (SurfaceKind::Tv10ft, 80, 48),
            (SurfaceKind::Sbc512MiB, 48, 32),
        ]
    }
    #[cfg(not(miri))]
    {
        [
            (SurfaceKind::Desktop, 640, 360),
            (SurfaceKind::Web, 640, 360),
            (SurfaceKind::Mobile, 360, 640),
            (SurfaceKind::Tablet, 768, 512),
            (SurfaceKind::Tv10ft, 1280, 720),
            (SurfaceKind::Sbc512MiB, 320, 240),
        ]
    }
}

fn six_surface_compact_test_specs() -> [(SurfaceKind, u32, u32); 6] {
    #[cfg(miri)]
    {
        six_surface_test_specs()
    }
    #[cfg(not(miri))]
    {
        [
            (SurfaceKind::Desktop, 320, 240),
            (SurfaceKind::Web, 320, 240),
            (SurfaceKind::Mobile, 320, 240),
            (SurfaceKind::Tablet, 320, 240),
            (SurfaceKind::Tv10ft, 640, 360),
            (SurfaceKind::Sbc512MiB, 320, 240),
        ]
    }
}
