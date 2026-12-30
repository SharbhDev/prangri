//! [`KitSurface`] dispatch over the software, wire, and custom backends.

use pn_core::theme::DesignSystem;
use pn_core::{GlyphProvider, Rect, SrxDisplayList};
use pn_render::RgbaSurface;

#[cfg(doc)]
use super::PnKitHost;
use crate::driver::{
    DriverFrameOutput, PnBackendDriver, SoftwareSurfaceDriver, SurfaceCapabilities,
    WireSurfaceDriver,
};
use crate::handles::KitError;

/// Active surface backend owned by [`PnKitHost`].
#[derive(Debug)]
pub enum KitSurface {
    Software(Box<SoftwareSurfaceDriver>),
    Wire(Box<WireSurfaceDriver>),
    Custom {
        driver: Box<dyn PnBackendDriver>,
        active_theme: Box<DesignSystem>,
    },
}

impl KitSurface {
    /// Returns surface capabilities for this active backend.
    #[must_use]
    pub fn capabilities(&self) -> SurfaceCapabilities {
        match self {
            Self::Software(driver) => driver.capabilities(),
            Self::Wire(driver) => driver.capabilities(),
            Self::Custom { driver, .. } => driver.capabilities(),
        }
    }

    /// Presents `list` over `damage` with `glyph_text`, returning a `0 Hz` idle deadline by default.
    pub fn present(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
        glyph_text: &str,
    ) -> Result<DriverFrameOutput, KitError> {
        match self {
            Self::Software(driver) => driver.present(list, damage, glyph_text),
            Self::Wire(driver) => driver.present(list, damage, glyph_text),
            Self::Custom { driver, .. } => driver.present(list, damage, glyph_text),
        }
    }

    /// Applies a validated [`DesignSystem`] to this surface backend.
    pub fn set_theme(&mut self, ds: &DesignSystem) -> Result<(), KitError> {
        match self {
            Self::Software(driver) => driver.set_theme(ds),
            Self::Wire(driver) => driver.set_theme(ds),
            Self::Custom {
                driver,
                active_theme,
            } => {
                let validated = DesignSystem::try_from_tokens(ds.tokens, ds.metrics, ds.trust)
                    .map_err(KitError::ThemeRejected)?;
                driver.set_theme(&validated)?;
                **active_theme = validated;
                Ok(())
            }
        }
    }

    /// Returns the active [`DesignSystem`] applied to this surface.
    #[must_use]
    pub const fn theme(&self) -> &DesignSystem {
        match self {
            Self::Software(driver) => driver.theme(),
            Self::Wire(driver) => driver.theme(),
            Self::Custom { active_theme, .. } => active_theme,
        }
    }

    /// Returns the last encoded `PNW1` command stream for `Web` wire surfaces.
    #[must_use]
    pub fn wire_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Software(_) => None,
            Self::Wire(driver) => Some(driver.wire_bytes()),
            Self::Custom { driver, .. } => driver.wire_bytes(),
        }
    }

    /// Returns the FNV-1a 64-bit digest for CPU software surfaces.
    #[must_use]
    pub fn rgba_fnv1a64(&self) -> Option<u64> {
        match self {
            Self::Software(driver) => Some(driver.rgba_fnv1a64()),
            Self::Wire(_) => None,
            Self::Custom { driver, .. } => driver.rgba_surface().map(RgbaSurface::fnv1a64),
        }
    }

    /// Borrows the rendered CPU `RGBA8` framebuffer for built-in software or custom CPU surfaces.
    #[must_use]
    pub fn rgba_surface(&self) -> Option<&RgbaSurface> {
        match self {
            Self::Software(driver) => Some(driver.surface()),
            Self::Wire(_) => None,
            Self::Custom { driver, .. } => driver.rgba_surface(),
        }
    }

    /// Installs a glyph rasterizer provider on CPU or custom backend surfaces.
    pub fn set_glyph_provider(&mut self, provider: Box<dyn GlyphProvider>) -> Result<(), KitError> {
        match self {
            Self::Software(driver) => {
                driver.set_glyph_provider(provider);
                Ok(())
            }
            Self::Wire(_) => Err(KitError::DriverUnavailable),
            Self::Custom { driver, .. } => driver.set_glyph_provider(provider),
        }
    }
}
