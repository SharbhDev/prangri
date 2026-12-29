//! Safe `pn_kit::PnBackendDriver` adapters wrapping `OsLeafBridgeV1`, `MobileSurfaceAdapter`,
//! and `TvSurfaceAdapter` (`--features kit-driver`, `ADR-0015`).

#![forbid(unsafe_code)]

use pn_core::{
    DesignSystem, GlyphProvider, PRANGRI_DARK, PRANGRI_METRICS, Rect, RenderBackend,
    SrxDisplayList, ThemeTrustTier,
};
use pn_kit::KitError;
use pn_kit::internal::{DriverFrameOutput, PnBackendDriver, SurfaceCapabilities, SurfaceKind};
use pn_render::{RgbaSurface, SoftwareCompositor};

use crate::fault_ring::LEAF_PRESENT;
use crate::host_abi::{OsLeafBridgeV1, PnSurfaceDescriptorV1, PnSurfaceKind};
use crate::surfaces::{MobileSurfaceAdapter, SurfaceLeafAdapter, TvSurfaceAdapter};

/// Converts a `pn-ffi` [`PnSurfaceKind`] into a `pn-kit` [`SurfaceKind`].
#[must_use]
pub const fn to_kit_surface_kind(kind: PnSurfaceKind) -> SurfaceKind {
    match kind {
        PnSurfaceKind::Desktop => SurfaceKind::Desktop,
        PnSurfaceKind::Web => SurfaceKind::Web,
        PnSurfaceKind::Mobile => SurfaceKind::Mobile,
        PnSurfaceKind::Tablet => SurfaceKind::Tablet,
        PnSurfaceKind::Tv10ft => SurfaceKind::Tv10ft,
        PnSurfaceKind::Sbc512MiB => SurfaceKind::Sbc512MiB,
    }
}

/// Converts a `pn-kit` [`SurfaceKind`] into a `pn-ffi` [`PnSurfaceKind`].
#[must_use]
pub const fn from_kit_surface_kind(kind: SurfaceKind) -> PnSurfaceKind {
    match kind {
        SurfaceKind::Desktop => PnSurfaceKind::Desktop,
        SurfaceKind::Web => PnSurfaceKind::Web,
        SurfaceKind::Mobile => PnSurfaceKind::Mobile,
        SurfaceKind::Tablet => PnSurfaceKind::Tablet,
        SurfaceKind::Tv10ft => PnSurfaceKind::Tv10ft,
        SurfaceKind::Sbc512MiB => PnSurfaceKind::Sbc512MiB,
    }
}

fn capabilities_from_descriptor(
    descriptor: PnSurfaceDescriptorV1,
    kind: PnSurfaceKind,
    supports_native_fonts: bool,
) -> SurfaceCapabilities {
    SurfaceCapabilities {
        kind: to_kit_surface_kind(kind),
        max_width_px: descriptor.width_px,
        max_height_px: descriptor.height_px,
        scale_q8: descriptor.scale_q8,
        refresh_hz_q8: descriptor.refresh_hz_q8,
        supports_sdf_aa: !matches!(kind, PnSurfaceKind::Sbc512MiB),
        supports_native_fonts,
        supports_shadows: !matches!(kind, PnSurfaceKind::Sbc512MiB),
        safe_insets_px: [
            descriptor.inset_top_px,
            descriptor.inset_right_px,
            descriptor.inset_bottom_px,
            descriptor.inset_left_px,
        ],
    }
}

fn default_dark_theme() -> Result<DesignSystem, KitError> {
    DesignSystem::try_from_tokens(PRANGRI_DARK, PRANGRI_METRICS, ThemeTrustTier::Builtin)
        .map_err(KitError::ThemeRejected)
}

/// `PnBackendDriver` bridging a validated [`OsLeafBridgeV1`] with fail-closed CPU fallback.
#[derive(Debug)]
pub struct OsLeafKitDriver {
    descriptor: PnSurfaceDescriptorV1,
    kind: PnSurfaceKind,
    compositor: SoftwareCompositor,
    bridge: OsLeafBridgeV1,
    active_theme: DesignSystem,
    clock_ms: u64,
}

impl OsLeafKitDriver {
    /// Constructs a driver backed by `SoftwareCompositor` (`0 B` tiles) and `bridge`.
    pub fn new(
        descriptor: PnSurfaceDescriptorV1,
        mut bridge: OsLeafBridgeV1,
    ) -> Result<Self, KitError> {
        descriptor
            .validate_bounds(bridge.fault_ring_mut(), 0)
            .map_err(|_| KitError::InvalidSurface)?;
        let kind = descriptor.surface_kind().ok_or(KitError::InvalidSurface)?;
        if descriptor.width_px == 0 || descriptor.height_px == 0 {
            return Err(KitError::InvalidSurface);
        }
        let active_theme = default_dark_theme()?;
        let sdf_aa = !matches!(kind, PnSurfaceKind::Sbc512MiB);
        let compositor = SoftwareCompositor::new_with_tile_budget(
            descriptor.width_px,
            descriptor.height_px,
            active_theme.tokens.bg_canvas,
            0,
            0,
            sdf_aa,
        )
        .map_err(|_| KitError::InvalidSurface)?;
        Ok(Self {
            descriptor,
            kind,
            compositor,
            bridge,
            active_theme,
            clock_ms: 0,
        })
    }

    /// Sets the monotonic timestamp (ms) forwarded to [`FfiFaultRing`] breaker checks.
    pub fn set_clock_ms(&mut self, now_ms: u64) {
        self.clock_ms = now_ms;
    }

    /// Advances the internal monotonic timestamp (ms) saturating at `u64::MAX`.
    pub fn advance_clock_ms(&mut self, delta_ms: u64) {
        self.clock_ms = self.clock_ms.saturating_add(delta_ms);
    }

    /// Borrows the underlying [`OsLeafBridgeV1`].
    #[must_use]
    pub const fn bridge(&self) -> &OsLeafBridgeV1 {
        &self.bridge
    }

    /// Returns the active [`DesignSystem`].
    #[must_use]
    pub const fn theme(&self) -> &DesignSystem {
        &self.active_theme
    }

    /// Replaces the compositor glyph rasterizer provider.
    pub fn set_glyph_provider(&mut self, provider: Box<dyn GlyphProvider>) {
        self.compositor.set_glyph_provider(provider);
    }

    /// Installs a [`pn_render::CachedGlyphProvider`] wrapping [`crate::fonts::NativeGlyphProvider`].
    ///
    /// Uses `0` atlas pages on `Sbc512MiB` (`0 B` pass-through) and `MAX_GLYPH_ATLAS_PAGES` elsewhere.
    #[cfg(feature = "native-fonts")]
    pub fn enable_native_fonts(&mut self, backend: crate::fonts::NativeFontBackend) {
        let mut provider =
            crate::fonts::NativeGlyphProvider::new(backend, Some(self.bridge.clone()));
        provider.set_clock_ms(self.clock_ms);
        let max_pages = if matches!(self.kind, PnSurfaceKind::Sbc512MiB) {
            0
        } else {
            pn_render::MAX_GLYPH_ATLAS_PAGES
        };
        let cached = pn_render::CachedGlyphProvider::new(Box::new(provider), max_pages);
        self.compositor.set_glyph_provider(Box::new(cached));
    }

    /// Borrows the rendered CPU `RGBA8` framebuffer.
    #[must_use]
    pub const fn surface(&self) -> &RgbaSurface {
        self.compositor.surface()
    }

    /// Returns the FNV-1a 64-bit digest of the rendered CPU framebuffer.
    #[must_use]
    pub fn rgba_fnv1a64(&self) -> u64 {
        self.compositor.surface().fnv1a64()
    }
}

impl PnBackendDriver for OsLeafKitDriver {
    fn capabilities(&self) -> SurfaceCapabilities {
        capabilities_from_descriptor(self.descriptor, self.kind, true)
    }

    fn present(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
        glyph_text: &str,
    ) -> Result<DriverFrameOutput, KitError> {
        self.bridge
            .validate_display_list_ops(list.len(), self.clock_ms)
            .map_err(|_| KitError::InvalidSurface)?;
        self.compositor.set_glyph_buffer_str(glyph_text);
        self.compositor
            .submit_frame(list, damage)
            .map_err(|_| KitError::DriverUnavailable)?;

        let fallback_engaged = if self.bridge.fault_ring().is_breaker_open(LEAF_PRESENT) {
            true
        } else {
            let stride = self
                .descriptor
                .width_px
                .checked_mul(4)
                .ok_or(KitError::InvalidSurface)?;
            let expected = (stride as usize)
                .checked_mul(self.descriptor.height_px as usize)
                .ok_or(KitError::InvalidSurface)?;
            let pixels = self.compositor.surface().pixels();
            if pixels.len() != expected {
                return Err(KitError::InvalidSurface);
            }
            let err = self.bridge.present_rgba(pixels, stride, self.clock_ms);
            self.clock_ms = self.clock_ms.saturating_add(1);
            err.is_err()
        };

        Ok(DriverFrameOutput {
            ops_executed: list.len(),
            next_deadline_us: None,
            fallback_engaged,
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
        Some(self.compositor.surface())
    }
}

/// `PnBackendDriver` wrapping [`MobileSurfaceAdapter`] (`iOS`, `iPadOS`, `Android`).
#[derive(Debug)]
pub struct MobileKitDriver {
    adapter: MobileSurfaceAdapter,
    active_theme: DesignSystem,
    clock_ms: u64,
}

impl MobileKitDriver {
    /// Wraps a validated [`MobileSurfaceAdapter`].
    pub fn new(adapter: MobileSurfaceAdapter) -> Result<Self, KitError> {
        let active_theme = default_dark_theme()?;
        Ok(Self {
            adapter,
            active_theme,
            clock_ms: 0,
        })
    }

    /// Sets the monotonic timestamp (ms) forwarded to [`MobileSurfaceAdapter::present_frame`].
    pub fn set_clock_ms(&mut self, now_ms: u64) {
        self.clock_ms = now_ms;
    }

    /// Borrows the wrapped [`MobileSurfaceAdapter`].
    #[must_use]
    pub const fn adapter(&self) -> &MobileSurfaceAdapter {
        &self.adapter
    }

    /// Mutably borrows the wrapped [`MobileSurfaceAdapter`].
    pub fn adapter_mut(&mut self) -> &mut MobileSurfaceAdapter {
        &mut self.adapter
    }

    /// Replaces the adapter glyph rasterizer provider.
    pub fn set_glyph_provider(&mut self, provider: Box<dyn GlyphProvider>) {
        self.adapter.set_glyph_provider(provider);
    }

    /// Installs a [`pn_render::CachedGlyphProvider`] wrapping [`crate::fonts::NativeGlyphProvider`].
    #[cfg(feature = "native-fonts")]
    pub fn enable_native_fonts(&mut self, backend: crate::fonts::NativeFontBackend) {
        let mut provider =
            crate::fonts::NativeGlyphProvider::new(backend, self.adapter.bridge().cloned());
        provider.set_clock_ms(self.clock_ms);
        let cached = pn_render::CachedGlyphProvider::with_default_budget(Box::new(provider));
        self.adapter.set_glyph_provider(Box::new(cached));
    }

    /// Returns the active [`DesignSystem`].
    #[must_use]
    pub const fn theme(&self) -> &DesignSystem {
        &self.active_theme
    }
}

impl PnBackendDriver for MobileKitDriver {
    fn capabilities(&self) -> SurfaceCapabilities {
        let desc = self.adapter.descriptor();
        let kind = desc.surface_kind().unwrap_or(PnSurfaceKind::Mobile);
        capabilities_from_descriptor(desc, kind, true)
    }

    fn present(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
        glyph_text: &str,
    ) -> Result<DriverFrameOutput, KitError> {
        self.adapter.set_glyph_buffer_str(glyph_text);
        let res = self
            .adapter
            .present_frame(list, damage, self.clock_ms)
            .map_err(|_| KitError::DriverUnavailable)?;
        self.clock_ms = self.clock_ms.saturating_add(1);
        Ok(DriverFrameOutput {
            ops_executed: list.len(),
            next_deadline_us: res.next_deadline_us,
            fallback_engaged: res.fallback_engaged,
        })
    }

    fn set_theme(&mut self, ds: &DesignSystem) -> Result<(), KitError> {
        let _ = self
            .active_theme
            .try_apply_tokens(ds.tokens, ds.metrics, ds.trust)
            .map_err(KitError::ThemeRejected)?;
        self.adapter
            .set_clear_argb(self.active_theme.tokens.bg_canvas);
        Ok(())
    }

    fn set_glyph_provider(&mut self, provider: Box<dyn GlyphProvider>) -> Result<(), KitError> {
        self.adapter.set_glyph_provider(provider);
        Ok(())
    }

    fn rgba_surface(&self) -> Option<&RgbaSurface> {
        Some(self.adapter.surface())
    }
}

/// `PnBackendDriver` wrapping [`TvSurfaceAdapter`] (`tvOS`, `Android TV`, `5%` overscan).
#[derive(Debug)]
pub struct TvKitDriver {
    adapter: TvSurfaceAdapter,
    active_theme: DesignSystem,
    clock_ms: u64,
}

impl TvKitDriver {
    /// Wraps a validated [`TvSurfaceAdapter`].
    pub fn new(adapter: TvSurfaceAdapter) -> Result<Self, KitError> {
        let active_theme = default_dark_theme()?;
        Ok(Self {
            adapter,
            active_theme,
            clock_ms: 0,
        })
    }

    /// Sets the monotonic timestamp (ms) forwarded to [`TvSurfaceAdapter::present_frame`].
    pub fn set_clock_ms(&mut self, now_ms: u64) {
        self.clock_ms = now_ms;
    }

    /// Borrows the wrapped [`TvSurfaceAdapter`].
    #[must_use]
    pub const fn adapter(&self) -> &TvSurfaceAdapter {
        &self.adapter
    }

    /// Mutably borrows the wrapped [`TvSurfaceAdapter`].
    pub fn adapter_mut(&mut self) -> &mut TvSurfaceAdapter {
        &mut self.adapter
    }

    /// Replaces the adapter glyph rasterizer provider.
    pub fn set_glyph_provider(&mut self, provider: Box<dyn GlyphProvider>) {
        self.adapter.set_glyph_provider(provider);
    }

    /// Installs a [`pn_render::CachedGlyphProvider`] wrapping [`crate::fonts::NativeGlyphProvider`].
    #[cfg(feature = "native-fonts")]
    pub fn enable_native_fonts(&mut self, backend: crate::fonts::NativeFontBackend) {
        let mut provider =
            crate::fonts::NativeGlyphProvider::new(backend, self.adapter.bridge().cloned());
        provider.set_clock_ms(self.clock_ms);
        let cached = pn_render::CachedGlyphProvider::with_default_budget(Box::new(provider));
        self.adapter.set_glyph_provider(Box::new(cached));
    }

    /// Returns the active [`DesignSystem`].
    #[must_use]
    pub const fn theme(&self) -> &DesignSystem {
        &self.active_theme
    }
}

impl PnBackendDriver for TvKitDriver {
    fn capabilities(&self) -> SurfaceCapabilities {
        let desc = self.adapter.descriptor();
        capabilities_from_descriptor(desc, PnSurfaceKind::Tv10ft, true)
    }

    fn present(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
        glyph_text: &str,
    ) -> Result<DriverFrameOutput, KitError> {
        self.adapter.set_glyph_buffer_str(glyph_text);
        let res = self
            .adapter
            .present_frame(list, damage, self.clock_ms)
            .map_err(|_| KitError::DriverUnavailable)?;
        self.clock_ms = self.clock_ms.saturating_add(1);
        Ok(DriverFrameOutput {
            ops_executed: list.len(),
            next_deadline_us: res.next_deadline_us,
            fallback_engaged: res.fallback_engaged,
        })
    }

    fn set_theme(&mut self, ds: &DesignSystem) -> Result<(), KitError> {
        let _ = self
            .active_theme
            .try_apply_tokens(ds.tokens, ds.metrics, ds.trust)
            .map_err(KitError::ThemeRejected)?;
        self.adapter
            .set_clear_argb(self.active_theme.tokens.bg_canvas);
        Ok(())
    }

    fn set_glyph_provider(&mut self, provider: Box<dyn GlyphProvider>) -> Result<(), KitError> {
        self.adapter.set_glyph_provider(provider);
        Ok(())
    }

    fn rgba_surface(&self) -> Option<&RgbaSurface> {
        Some(self.adapter.surface())
    }
}
