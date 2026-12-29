//! Safe `PnBackendDriver` SPI and built-in CPU / Web wire drivers.

#![forbid(unsafe_code)]

use pn_core::theme::{DesignSystem, PRANGRI_DARK, PRANGRI_METRICS, ThemeTrustTier};
use pn_core::{GlyphProvider, Rect, RenderBackend, SrxDisplayList};
use pn_render::{RgbaSurface, SoftwareCompositor};
use pn_web::Canvas2dBackend;
use pn_web::wire::encode_wire_v1;

use pn_widgets::SurfaceProfile;

use crate::handles::KitError;

/// Canonical degradation mode mapped from a [`SurfaceKind`].
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SurfaceDegradationMode {
    Full = 0,
    WebAriaMirror = 1,
    MobileSheet = 2,
    TvDpadReadOnly = 3,
    SbcQuantized = 4,
}

/// Canonical six-surface target classification matching `design/pn-kit-and-host-abi.md`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SurfaceKind {
    Desktop = 0,
    Web = 1,
    Mobile = 2,
    Tablet = 3,
    Tv10ft = 4,
    Sbc512MiB = 5,
}

impl SurfaceKind {
    /// Returns the canonical degradation mode for this surface.
    #[must_use]
    pub const fn degradation_mode(self) -> SurfaceDegradationMode {
        match self {
            Self::Desktop => SurfaceDegradationMode::Full,
            Self::Web => SurfaceDegradationMode::WebAriaMirror,
            Self::Mobile | Self::Tablet => SurfaceDegradationMode::MobileSheet,
            Self::Tv10ft => SurfaceDegradationMode::TvDpadReadOnly,
            Self::Sbc512MiB => SurfaceDegradationMode::SbcQuantized,
        }
    }

    /// Maps this surface kind to the corresponding `pn-widgets` [`SurfaceProfile`].
    #[must_use]
    pub const fn to_surface_profile(self) -> SurfaceProfile {
        match self {
            Self::Desktop => SurfaceProfile::Desktop,
            Self::Web => SurfaceProfile::WebCanvas,
            Self::Mobile | Self::Tablet => SurfaceProfile::MobileTablet,
            Self::Tv10ft => SurfaceProfile::Tv10Foot,
            Self::Sbc512MiB => SurfaceProfile::Sbc512MiB,
        }
    }

    /// Returns default `[top, right, bottom, left]` safe insets (`>= 5%` overscan on `Tv10ft`).
    #[must_use]
    pub const fn default_safe_insets_px(self, width: u32, height: u32) -> [u16; 4] {
        match self {
            Self::Tv10ft => {
                let top_bottom = ((height as u64) * 5).div_ceil(100);
                let left_right = ((width as u64) * 5).div_ceil(100);
                let tb = if top_bottom > u16::MAX as u64 {
                    u16::MAX
                } else {
                    top_bottom as u16
                };
                let lr = if left_right > u16::MAX as u64 {
                    u16::MAX
                } else {
                    left_right as u16
                };
                [tb, lr, tb, lr]
            }
            Self::Desktop | Self::Web | Self::Mobile | Self::Tablet | Self::Sbc512MiB => [0; 4],
        }
    }
}

/// Capabilities reported by a [`PnBackendDriver`] implementation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SurfaceCapabilities {
    pub kind: SurfaceKind,
    pub max_width_px: u32,
    pub max_height_px: u32,
    pub scale_q8: u16,
    pub refresh_hz_q8: u16,
    pub supports_sdf_aa: bool,
    pub supports_native_fonts: bool,
    pub supports_shadows: bool,
    pub safe_insets_px: [u16; 4],
}

/// Outcome returned by [`PnBackendDriver::present`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriverFrameOutput {
    pub ops_executed: usize,
    pub next_deadline_us: Option<u64>,
    pub fallback_engaged: bool,
}

/// Safe SPI implemented by every surface host adapter consumed by `pn-kit`.
pub trait PnBackendDriver: core::fmt::Debug {
    fn capabilities(&self) -> SurfaceCapabilities;
    fn present(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
        glyph_text: &str,
    ) -> Result<DriverFrameOutput, KitError>;
    fn set_theme(&mut self, ds: &DesignSystem) -> Result<(), KitError>;
    /// Replaces the backend glyph rasterizer provider when supported by the surface.
    fn set_glyph_provider(&mut self, _provider: Box<dyn GlyphProvider>) -> Result<(), KitError> {
        Err(KitError::DriverUnavailable)
    }
    /// Borrows the rendered CPU `RGBA8` framebuffer when backed by a software compositor.
    fn rgba_surface(&self) -> Option<&RgbaSurface> {
        None
    }
    /// Borrows the last encoded `PNW1` wire command stream when backed by a web wire driver.
    fn wire_bytes(&self) -> Option<&[u8]> {
        None
    }
}

/// Built-in zero-dependency CPU software driver wrapping `SoftwareCompositor`.
#[derive(Debug)]
pub struct SoftwareSurfaceDriver {
    kind: SurfaceKind,
    compositor: SoftwareCompositor,
    caps: SurfaceCapabilities,
    active_theme: DesignSystem,
}

impl SoftwareSurfaceDriver {
    /// Creates a software surface driver with `0 B` tile budget by default.
    pub fn new(kind: SurfaceKind, width: u32, height: u32, sdf_aa: bool) -> Result<Self, KitError> {
        let active_theme =
            DesignSystem::try_from_tokens(PRANGRI_DARK, PRANGRI_METRICS, ThemeTrustTier::Builtin)
                .map_err(KitError::ThemeRejected)?;
        let compositor = SoftwareCompositor::new_with_tile_budget(
            width,
            height,
            active_theme.tokens.bg_canvas,
            0,
            0,
            sdf_aa,
        )
        .map_err(|_| KitError::InvalidSurface)?;
        let caps = SurfaceCapabilities {
            kind,
            max_width_px: width,
            max_height_px: height,
            scale_q8: if matches!(kind, SurfaceKind::Sbc512MiB) {
                256
            } else {
                512
            },
            refresh_hz_q8: 60 * 256,
            supports_sdf_aa: sdf_aa,
            supports_native_fonts: false,
            supports_shadows: !matches!(kind, SurfaceKind::Sbc512MiB),
            safe_insets_px: kind.default_safe_insets_px(width, height),
        };
        Ok(Self {
            kind,
            compositor,
            caps,
            active_theme,
        })
    }

    /// Returns the FNV-1a 64-bit digest of the rendered `RGBA8` framebuffer.
    #[must_use]
    pub fn rgba_fnv1a64(&self) -> u64 {
        self.compositor.surface().fnv1a64()
    }

    /// Borrows the rendered `RGBA8` surface.
    #[must_use]
    pub const fn surface(&self) -> &RgbaSurface {
        self.compositor.surface()
    }

    /// Returns the active validated [`DesignSystem`].
    #[must_use]
    pub const fn theme(&self) -> &DesignSystem {
        &self.active_theme
    }

    /// Replaces the compositor glyph rasterizer provider (for example [`pn_render::CachedGlyphProvider`]).
    pub fn set_glyph_provider(&mut self, provider: Box<dyn GlyphProvider>) {
        self.compositor.set_glyph_provider(provider);
    }

    /// Returns the surface kind.
    #[must_use]
    pub const fn kind(&self) -> SurfaceKind {
        self.kind
    }
}

impl PnBackendDriver for SoftwareSurfaceDriver {
    fn capabilities(&self) -> SurfaceCapabilities {
        self.caps
    }

    fn present(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
        glyph_text: &str,
    ) -> Result<DriverFrameOutput, KitError> {
        self.compositor.set_glyph_buffer_str(glyph_text);
        self.compositor
            .submit_frame(list, damage)
            .map_err(|_| KitError::DriverUnavailable)?;
        Ok(DriverFrameOutput {
            ops_executed: list.len(),
            next_deadline_us: None,
            fallback_engaged: false,
        })
    }

    fn set_theme(&mut self, ds: &DesignSystem) -> Result<(), KitError> {
        let _ = self
            .active_theme
            .try_apply_tokens(ds.tokens, ds.metrics, ds.trust)
            .map_err(KitError::ThemeRejected)?;
        self.compositor
            .set_clear_argb(self.active_theme.tokens.bg_canvas);
        self.compositor.clear_surface();
        Ok(())
    }

    fn set_glyph_provider(&mut self, provider: Box<dyn GlyphProvider>) -> Result<(), KitError> {
        self.compositor.set_glyph_provider(provider);
        Ok(())
    }

    fn rgba_surface(&self) -> Option<&RgbaSurface> {
        Some(self.surface())
    }
}

/// Built-in Web wire driver encoding `DisplayListWireV1` (`PNW1`) frames.
#[derive(Debug)]
pub struct WireSurfaceDriver {
    backend: Canvas2dBackend,
    wire_buf: Vec<u8>,
    caps: SurfaceCapabilities,
    active_theme: DesignSystem,
}

impl WireSurfaceDriver {
    /// Creates a `Web` wire driver for logical viewport `width x height`.
    pub fn new(width: u32, height: u32) -> Result<Self, KitError> {
        let active_theme =
            DesignSystem::try_from_tokens(PRANGRI_DARK, PRANGRI_METRICS, ThemeTrustTier::Builtin)
                .map_err(KitError::ThemeRejected)?;
        let backend = Canvas2dBackend::new(width, height).map_err(|_| KitError::InvalidSurface)?;
        let caps = SurfaceCapabilities {
            kind: SurfaceKind::Web,
            max_width_px: width,
            max_height_px: height,
            scale_q8: 512,
            refresh_hz_q8: 60 * 256,
            supports_sdf_aa: true,
            supports_native_fonts: true,
            supports_shadows: true,
            safe_insets_px: [0; 4],
        };
        Ok(Self {
            backend,
            wire_buf: Vec::new(),
            caps,
            active_theme,
        })
    }

    /// Borrows the last encoded `PNW1` command stream.
    #[must_use]
    pub fn wire_bytes(&self) -> &[u8] {
        &self.wire_buf
    }

    /// Returns the active validated [`DesignSystem`].
    #[must_use]
    pub const fn theme(&self) -> &DesignSystem {
        &self.active_theme
    }
}

impl PnBackendDriver for WireSurfaceDriver {
    fn capabilities(&self) -> SurfaceCapabilities {
        self.caps
    }

    fn present(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
        glyph_text: &str,
    ) -> Result<DriverFrameOutput, KitError> {
        self.wire_buf.clear();
        self.backend.set_glyph_buffer(glyph_text);
        self.backend
            .submit_frame(list, damage)
            .map_err(|_| KitError::DriverUnavailable)?;
        encode_wire_v1(&self.backend, &mut self.wire_buf)
            .map_err(|_| KitError::DriverUnavailable)?;
        Ok(DriverFrameOutput {
            ops_executed: list.len(),
            next_deadline_us: None,
            fallback_engaged: false,
        })
    }

    fn set_theme(&mut self, ds: &DesignSystem) -> Result<(), KitError> {
        let _ = self
            .active_theme
            .try_apply_tokens(ds.tokens, ds.metrics, ds.trust)
            .map_err(KitError::ThemeRejected)?;
        Ok(())
    }

    fn wire_bytes(&self) -> Option<&[u8]> {
        Some(Self::wire_bytes(self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tv_default_safe_insets_enforces_ceiling_five_percent_and_avoids_u32_overflow() {
        assert_eq!(
            SurfaceKind::Tv10ft.default_safe_insets_px(1920, 1080),
            [54, 96, 54, 96]
        );
        assert_eq!(
            SurfaceKind::Tv10ft.default_safe_insets_px(1366, 768),
            [39, 69, 39, 69]
        );
        assert_eq!(
            SurfaceKind::Tv10ft.default_safe_insets_px(0, 0),
            [0, 0, 0, 0]
        );
        assert_eq!(
            SurfaceKind::Tv10ft.default_safe_insets_px(u32::MAX, u32::MAX),
            [u16::MAX; 4]
        );
        for kind in [
            SurfaceKind::Desktop,
            SurfaceKind::Web,
            SurfaceKind::Mobile,
            SurfaceKind::Tablet,
            SurfaceKind::Sbc512MiB,
        ] {
            assert_eq!(kind.default_safe_insets_px(1920, 1080), [0; 4]);
        }
    }

    #[test]
    fn software_and_wire_drivers_reject_forged_design_system_without_mutating_state()
    -> Result<(), KitError> {
        let mut sw = SoftwareSurfaceDriver::new(SurfaceKind::Desktop, 64, 64, false)?;
        let mut wire = WireSurfaceDriver::new(64, 64)?;
        let sw_before_theme = *sw.theme();
        let sw_before_hash = sw.rgba_fnv1a64();
        let wire_before_theme = *wire.theme();

        let mut forged = sw_before_theme;
        forged.tokens.fg_primary = forged.tokens.bg_canvas;

        assert!(matches!(
            sw.set_theme(&forged),
            Err(KitError::ThemeRejected(_))
        ));
        assert_eq!(*sw.theme(), sw_before_theme);
        assert_eq!(sw.rgba_fnv1a64(), sw_before_hash);

        assert!(matches!(
            wire.set_theme(&forged),
            Err(KitError::ThemeRejected(_))
        ));
        assert_eq!(*wire.theme(), wire_before_theme);
        Ok(())
    }
}
