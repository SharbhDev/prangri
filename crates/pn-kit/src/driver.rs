//! Safe `PnBackendDriver` SPI and built-in CPU / Web wire drivers.

#![forbid(unsafe_code)]

use pn_core::theme::{DesignSystem, PRANGRI_DARK, PRANGRI_METRICS, ThemeTrustTier};
use pn_core::{Rect, RenderBackend, SrxDisplayList};
use pn_render::{RgbaSurface, SoftwareCompositor};
use pn_web::Canvas2dBackend;
use pn_web::wire::encode_wire_v1;

use crate::handles::KitError;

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
            safe_insets_px: [0; 4],
        };
        Ok(Self {
            kind,
            compositor,
            caps,
            active_theme,
        })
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
        self.active_theme = *ds;
        Ok(())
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
        self.active_theme = *ds;
        Ok(())
    }
}
