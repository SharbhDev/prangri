//! Surface lifecycle, presentation, and readback on [`PnKitHost`].

use pn_core::theme::{DesignSystem, ThemePolarity};
use pn_core::{GlyphProvider, Rect, SrxDisplayList};
use pn_render::{MAX_SURFACE_HEIGHT, MAX_SURFACE_WIDTH, RgbaSurface};
use pn_sbc::SbcThemeId;
use pn_widgets::RenderContext;

use super::{KitSurface, PnKitHost};
use crate::driver::{
    DriverFrameOutput, PnBackendDriver, SoftwareSurfaceDriver, SurfaceCapabilities, SurfaceKind,
    WireSurfaceDriver,
};
use crate::handles::{KitError, KitHandle};

impl PnKitHost {
    /// Creates a live surface handle for any of the six canonical [`SurfaceKind`] variants.
    pub fn create_surface(
        &mut self,
        kind: SurfaceKind,
        width: u32,
        height: u32,
    ) -> Result<KitHandle<KitSurface>, KitError> {
        let surface = match kind {
            SurfaceKind::Web => KitSurface::Wire(Box::new(WireSurfaceDriver::new(width, height)?)),
            other => {
                let sdf_aa = !matches!(other, SurfaceKind::Sbc512MiB);
                KitSurface::Software(Box::new(SoftwareSurfaceDriver::new(
                    other, width, height, sdf_aa,
                )?))
            }
        };
        self.surfaces.insert(surface)
    }

    /// Registers an external [`PnBackendDriver`] implementation as a live surface handle.
    pub fn register_driver(
        &mut self,
        mut driver: Box<dyn PnBackendDriver>,
    ) -> Result<KitHandle<KitSurface>, KitError> {
        let caps = driver.capabilities();
        if caps.max_width_px == 0
            || caps.max_height_px == 0
            || caps.max_width_px > MAX_SURFACE_WIDTH
            || caps.max_height_px > MAX_SURFACE_HEIGHT
            || caps.scale_q8 == 0
            || caps.refresh_hz_q8 == 0
        {
            return Err(KitError::InvalidSurface);
        }
        let active_theme = *self
            .themes
            .get(self.dark_theme)
            .ok_or(KitError::StaleHandle)?;
        driver.set_theme(&active_theme)?;
        self.surfaces.insert(KitSurface::Custom {
            driver,
            active_theme: Box::new(active_theme),
        })
    }

    /// Destroys a live surface handle, sweeps its mounted widgets, and bumps slot generations.
    pub fn destroy_surface(&mut self, handle: KitHandle<KitSurface>) -> Result<(), KitError> {
        let _ = self.surfaces.remove(handle)?;
        let _ = self.widgets.remove_where(|slot| slot.surface == handle);
        Ok(())
    }

    /// Returns the active [`DesignSystem`] bound to a live surface handle.
    pub fn surface_theme(&self, surface: KitHandle<KitSurface>) -> Result<&DesignSystem, KitError> {
        let target = self.surfaces.get(surface).ok_or(KitError::StaleHandle)?;
        Ok(target.theme())
    }

    /// Builds a polarity- and profile-matched [`RenderContext`] for a live surface handle.
    pub fn render_context(
        &self,
        surface: KitHandle<KitSurface>,
        cvd_safe: bool,
        now_ms: u64,
    ) -> Result<RenderContext, KitError> {
        let target = self.surfaces.get(surface).ok_or(KitError::StaleHandle)?;
        let sbc_theme = match target.theme().tokens.polarity {
            ThemePolarity::Dark => SbcThemeId::PrangriDark,
            ThemePolarity::Light => SbcThemeId::PrangriLight,
        };
        let profile = target.capabilities().kind.to_surface_profile();
        Ok(RenderContext::new(sbc_theme, profile, cvd_safe, now_ms))
    }

    /// Presents a display list onto a live surface handle.
    pub fn present_surface(
        &mut self,
        surface: KitHandle<KitSurface>,
        list: &SrxDisplayList,
        damage: &[Rect],
        glyph_text: &str,
    ) -> Result<DriverFrameOutput, KitError> {
        let target = self
            .surfaces
            .get_mut(surface)
            .ok_or(KitError::StaleHandle)?;
        target.present(list, damage, glyph_text)
    }

    /// Returns capabilities for a live surface handle.
    pub fn surface_capabilities(
        &self,
        surface: KitHandle<KitSurface>,
    ) -> Result<SurfaceCapabilities, KitError> {
        let target = self.surfaces.get(surface).ok_or(KitError::StaleHandle)?;
        Ok(target.capabilities())
    }

    /// Returns the last `PNW1` wire stream for a live `Web` surface handle.
    pub fn surface_wire_bytes(
        &self,
        surface: KitHandle<KitSurface>,
    ) -> Result<Option<&[u8]>, KitError> {
        let target = self.surfaces.get(surface).ok_or(KitError::StaleHandle)?;
        Ok(target.wire_bytes())
    }

    /// Returns the last FNV-1a 64-bit framebuffer digest for a live CPU software surface handle.
    pub fn surface_rgba_fnv1a64(
        &self,
        surface: KitHandle<KitSurface>,
    ) -> Result<Option<u64>, KitError> {
        let target = self.surfaces.get(surface).ok_or(KitError::StaleHandle)?;
        Ok(target.rgba_fnv1a64())
    }

    /// Borrows the rendered CPU [`RgbaSurface`] for a live built-in software surface handle.
    pub fn surface_rgba(
        &self,
        surface: KitHandle<KitSurface>,
    ) -> Result<Option<&RgbaSurface>, KitError> {
        let target = self.surfaces.get(surface).ok_or(KitError::StaleHandle)?;
        Ok(target.rgba_surface())
    }

    /// Borrows the raw `RGBA8` framebuffer bytes for a live built-in software surface handle.
    pub fn surface_rgba_pixels(
        &self,
        surface: KitHandle<KitSurface>,
    ) -> Result<Option<&[u8]>, KitError> {
        let target = self.surfaces.get(surface).ok_or(KitError::StaleHandle)?;
        Ok(target.rgba_surface().map(RgbaSurface::pixels))
    }

    /// Installs a glyph rasterizer provider on a live CPU or custom surface handle.
    pub fn set_surface_glyph_provider(
        &mut self,
        surface: KitHandle<KitSurface>,
        provider: Box<dyn GlyphProvider>,
    ) -> Result<(), KitError> {
        let target = self
            .surfaces
            .get_mut(surface)
            .ok_or(KitError::StaleHandle)?;
        target.set_glyph_provider(provider)
    }

    /// Returns the number of live registered surface handles.
    #[must_use]
    pub const fn live_surface_count(&self) -> usize {
        self.surfaces.len()
    }

    /// Verifies that the optional `window` feature is enabled on this `pn-kit` build.
    pub const fn check_window_feature(&self) -> Result<(), KitError> {
        #[cfg(feature = "window")]
        {
            Ok(())
        }
        #[cfg(not(feature = "window"))]
        {
            Err(KitError::WindowFeatureDisabled)
        }
    }
}
