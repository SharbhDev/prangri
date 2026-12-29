//! Safe single-crate `PnKitHost` session managing handles, themes, atlas, and all six surfaces.

#![forbid(unsafe_code)]

use pn_core::theme::{
    DesignSystem, PRANGRI_DARK, PRANGRI_LIGHT, PRANGRI_METRICS, ThemePolarity, ThemeTrustTier,
};
use pn_core::theme_pack::decode_theme_pack_v1;
use pn_core::{GlyphProvider, Rect, SrxDisplayList};
use pn_render::glyph_atlas::{GlyphAtlas, MAX_GLYPH_ATLAS_PAGES};
use pn_render::{MAX_SURFACE_HEIGHT, MAX_SURFACE_WIDTH, RgbaSurface};
use pn_sbc::SbcThemeId;
use pn_widgets::{RenderContext, WIDGET_CATALOG, WidgetSpec};

use crate::driver::{
    DriverFrameOutput, PnBackendDriver, SoftwareSurfaceDriver, SurfaceCapabilities, SurfaceKind,
    WireSurfaceDriver,
};
use crate::handles::{
    HandleTable, KitError, KitHandle, MAX_KIT_SURFACES, MAX_KIT_THEMES, MAX_KIT_TIMERS,
    MAX_KIT_WIDGETS,
};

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

/// Mounted widget handle entry linked to a canonical [`WIDGET_CATALOG`] identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KitWidgetSlot {
    pub catalog_id: &'static str,
    pub surface: KitHandle<KitSurface>,
}

/// Single-crate host session exporting Prangri widgets, themes, atlas, and six surfaces to Sharbh.
#[derive(Debug)]
pub struct PnKitHost {
    themes: HandleTable<DesignSystem, MAX_KIT_THEMES>,
    surfaces: HandleTable<KitSurface, MAX_KIT_SURFACES>,
    widgets: HandleTable<KitWidgetSlot, MAX_KIT_WIDGETS>,
    timers: HandleTable<u64, MAX_KIT_TIMERS>,
    atlas: GlyphAtlas,
    dark_theme: KitHandle<DesignSystem>,
    light_theme: KitHandle<DesignSystem>,
}

impl PnKitHost {
    /// Creates a new host session preloaded with built-in dark and light Prangri themes.
    ///
    /// Initializes [`GlyphAtlas`] lazily with zero allocated pages (`0 B`) until a desktop native
    /// rasterizer requests glyph storage.
    pub fn new() -> Result<Self, KitError> {
        let mut themes = HandleTable::new();
        let dark =
            DesignSystem::try_from_tokens(PRANGRI_DARK, PRANGRI_METRICS, ThemeTrustTier::Builtin)
                .map_err(KitError::ThemeRejected)?;
        let light =
            DesignSystem::try_from_tokens(PRANGRI_LIGHT, PRANGRI_METRICS, ThemeTrustTier::Builtin)
                .map_err(KitError::ThemeRejected)?;
        let dark_theme = themes.insert(dark)?;
        let light_theme = themes.insert(light)?;
        Ok(Self {
            themes,
            surfaces: HandleTable::new(),
            widgets: HandleTable::new(),
            timers: HandleTable::new(),
            atlas: GlyphAtlas::new(MAX_GLYPH_ATLAS_PAGES),
            dark_theme,
            light_theme,
        })
    }

    /// Returns the built-in dark theme handle.
    #[must_use]
    pub const fn dark_theme(&self) -> KitHandle<DesignSystem> {
        self.dark_theme
    }

    /// Returns the built-in light theme handle.
    #[must_use]
    pub const fn light_theme(&self) -> KitHandle<DesignSystem> {
        self.light_theme
    }

    /// Decodes an external `ThemePackV1` (`PNT1`) as `ThemeTrustTier::Untrusted` and registers it.
    pub fn register_theme_pack(
        &mut self,
        bytes: &[u8],
    ) -> Result<KitHandle<DesignSystem>, KitError> {
        let ds = decode_theme_pack_v1(bytes).map_err(KitError::ThemePackInvalid)?;
        self.themes.insert(ds)
    }

    /// Resolves a live theme handle immutably.
    pub fn theme(&self, handle: KitHandle<DesignSystem>) -> Result<&DesignSystem, KitError> {
        self.themes.get(handle).ok_or(KitError::StaleHandle)
    }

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

    /// Applies a registered theme handle to a live surface handle.
    pub fn apply_theme(
        &mut self,
        surface: KitHandle<KitSurface>,
        theme: KitHandle<DesignSystem>,
    ) -> Result<(), KitError> {
        let ds = *self.themes.get(theme).ok_or(KitError::StaleHandle)?;
        let target = self
            .surfaces
            .get_mut(surface)
            .ok_or(KitError::StaleHandle)?;
        target.set_theme(&ds)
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

    /// Looks up a canonical [`WidgetSpec`] by its catalog identifier.
    #[must_use]
    pub fn catalog_spec(&self, catalog_id: &str) -> Option<&'static WidgetSpec> {
        WIDGET_CATALOG.iter().find(|spec| spec.id == catalog_id)
    }

    /// Lists all live `(handle, catalog_id)` widget bindings mounted on `surface`.
    pub fn widgets_on_surface(
        &self,
        surface: KitHandle<KitSurface>,
    ) -> Result<Vec<(KitHandle<KitWidgetSlot>, &'static str)>, KitError> {
        if self.surfaces.get(surface).is_none() {
            return Err(KitError::StaleHandle);
        }
        Ok(self
            .widgets
            .iter()
            .filter(|(_, slot)| slot.surface == surface)
            .map(|(handle, slot)| (handle, slot.catalog_id))
            .collect())
    }

    /// Mounts a canonical [`WIDGET_CATALOG`] entry onto a live surface handle.
    pub fn mount_catalog_widget(
        &mut self,
        surface: KitHandle<KitSurface>,
        catalog_id: &str,
    ) -> Result<KitHandle<KitWidgetSlot>, KitError> {
        if self.surfaces.get(surface).is_none() {
            return Err(KitError::StaleHandle);
        }
        let Some(spec) = WIDGET_CATALOG.iter().find(|s| s.id == catalog_id) else {
            return Err(KitError::InvalidSurface);
        };
        self.widgets.insert(KitWidgetSlot {
            catalog_id: spec.id,
            surface,
        })
    }

    /// Resolves a live mounted widget handle.
    pub fn widget(&self, handle: KitHandle<KitWidgetSlot>) -> Result<KitWidgetSlot, KitError> {
        self.widgets
            .get(handle)
            .copied()
            .ok_or(KitError::StaleHandle)
    }

    /// Unmounts a live widget handle and bumps its slot generation.
    pub fn unmount_widget(
        &mut self,
        handle: KitHandle<KitWidgetSlot>,
    ) -> Result<KitWidgetSlot, KitError> {
        self.widgets.remove(handle)
    }

    /// Returns the number of live mounted widget handles across all surfaces.
    #[must_use]
    pub const fn live_widget_count(&self) -> usize {
        self.widgets.len()
    }

    /// Registers a timer deadline handle (used for bounded wake scheduling).
    pub fn schedule_timer(&mut self, deadline_us: u64) -> Result<KitHandle<u64>, KitError> {
        self.timers.insert(deadline_us)
    }

    /// Cancels a live timer handle.
    pub fn cancel_timer(&mut self, handle: KitHandle<u64>) -> Result<u64, KitError> {
        self.timers.remove(handle)
    }

    /// Unregisters an external theme handle while protecting built-in dark and light themes.
    pub fn unregister_theme(
        &mut self,
        handle: KitHandle<DesignSystem>,
    ) -> Result<DesignSystem, KitError> {
        if handle == self.dark_theme || handle == self.light_theme {
            return Err(KitError::ProtectedBuiltin);
        }
        self.themes.remove(handle)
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

    /// Returns the earliest scheduled timer deadline in microseconds (`None` for `0 Hz` dormant idle).
    #[must_use]
    pub fn next_timer_deadline_us(&self) -> Option<u64> {
        self.timers.iter().map(|(_, &deadline)| deadline).min()
    }

    /// Drains and returns all timers due at or before `now_us`, sorted by `(deadline, index)`.
    pub fn poll_due_timers(&mut self, now_us: u64) -> Vec<KitHandle<u64>> {
        let mut due = self.timers.drain_where(|&deadline| deadline <= now_us);
        due.sort_by_key(|(handle, deadline)| (*deadline, handle.index));
        due.into_iter().map(|(handle, _)| handle).collect()
    }

    /// Returns the number of live registered surface handles.
    #[must_use]
    pub const fn live_surface_count(&self) -> usize {
        self.surfaces.len()
    }

    /// Returns the number of live registered theme handles (including built-in dark and light).
    #[must_use]
    pub const fn live_theme_count(&self) -> usize {
        self.themes.len()
    }

    /// Returns the number of live scheduled timer handles.
    #[must_use]
    pub const fn live_timer_count(&self) -> usize {
        self.timers.len()
    }

    /// Returns all canonical [`WIDGET_CATALOG`] entries exported by `pn-kit`.
    #[must_use]
    pub const fn catalog_entries(&self) -> &'static [WidgetSpec] {
        WIDGET_CATALOG
    }

    /// Borrows the lazy `R8` [`GlyphAtlas`].
    #[must_use]
    pub const fn glyph_atlas(&self) -> &GlyphAtlas {
        &self.atlas
    }

    /// Mutably borrows the lazy `R8` [`GlyphAtlas`].
    pub fn glyph_atlas_mut(&mut self) -> &mut GlyphAtlas {
        &mut self.atlas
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

#[cfg(test)]
mod tests {
    use super::*;
    use pn_core::theme_pack::encode_theme_pack_v1;
    use pn_core::{DisplayOp, RenderBand};
    use pn_web::wire::validate_wire_v1;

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

    #[test]
    fn host_mounts_all_six_surfaces_with_presets_and_dormant_idle() -> Result<(), KitError> {
        let mut host = PnKitHost::new()?;
        let list = sample_list()?;
        let specs = [
            (SurfaceKind::Desktop, 640, 360),
            (SurfaceKind::Web, 640, 360),
            (SurfaceKind::Mobile, 360, 640),
            (SurfaceKind::Tablet, 768, 512),
            (SurfaceKind::Tv10ft, 1280, 720),
            (SurfaceKind::Sbc512MiB, 320, 240),
        ];

        for (kind, w, h) in specs {
            let handle = host.create_surface(kind, w, h)?;
            let caps = host.surface_capabilities(handle)?;
            assert_eq!(caps.kind, kind);
            if matches!(kind, SurfaceKind::Tv10ft) {
                assert_eq!(caps.safe_insets_px, [36, 64, 36, 64]);
            }
            let out = host.present_surface(handle, &list, &[], "ok")?;
            assert_eq!(out.next_deadline_us, None);
            assert!(!out.fallback_engaged);
            if matches!(kind, SurfaceKind::Web) {
                let Some(wire) = host.surface_wire_bytes(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert!(validate_wire_v1(wire).is_ok());
            } else {
                assert!(host.surface_rgba_fnv1a64(handle)?.is_some());
                let Some(pixels) = host.surface_rgba_pixels(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
            }
        }
        assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
        Ok(())
    }

    #[test]
    fn host_theme_pack_hot_swap_admits_untrusted_and_rejects_stale_handles() -> Result<(), KitError>
    {
        let mut host = PnKitHost::new()?;
        let mut pack = Vec::new();
        let _header = encode_theme_pack_v1(&PRANGRI_LIGHT, &PRANGRI_METRICS, &mut pack)
            .map_err(KitError::ThemePackInvalid)?;
        let theme_handle = host.register_theme_pack(&pack)?;
        assert_eq!(host.theme(theme_handle)?.trust, ThemeTrustTier::Untrusted);

        let surface = host.create_surface(SurfaceKind::Desktop, 320, 240)?;
        host.apply_theme(surface, theme_handle)?;
        host.destroy_surface(surface)?;

        let list = sample_list()?;
        assert_eq!(
            host.apply_theme(surface, theme_handle),
            Err(KitError::StaleHandle)
        );
        assert_eq!(
            host.present_surface(surface, &list, &[], ""),
            Err(KitError::StaleHandle)
        );
        Ok(())
    }

    #[test]
    fn host_mounts_every_catalog_entry_and_rejects_unknown_id() -> Result<(), KitError> {
        let mut host = PnKitHost::new()?;
        let surface = host.create_surface(SurfaceKind::Desktop, 640, 360)?;
        let mut count = 0usize;
        for spec in host.catalog_entries() {
            let _ = host.mount_catalog_widget(surface, spec.id)?;
            count += 1;
        }
        assert_eq!(count, WIDGET_CATALOG.len());
        assert_eq!(
            host.mount_catalog_widget(surface, "unknown.widget"),
            Err(KitError::InvalidSurface)
        );
        Ok(())
    }

    #[test]
    fn host_renders_m2_and_m3a_baseline_widgets_across_six_surfaces_with_seal()
    -> Result<(), KitError> {
        use pn_core::{
            AriaMirrorBuilder, FidelityHostSnapshot, FidelityMode, FidelityPolicyKernel,
            FidelityProfile, NormalizedTileGrid, OverlayDispatcher, OverlayEntry, OverlayLayer,
            SafetyModalMeta, TileSlot, WidgetId,
        };
        use pn_layout::{ByteOffset, FlexDirection};
        use pn_sbc::{RiskTier, SbcThemeId, WorkspaceKind};
        use pn_widgets::composites::{
            AmbientUsageBadge, CodeEditorWidget, CommandPaletteWidget, FidelityControlWidget,
            PlanChecklistWidget, SafetyCapsuleCard, ThreadTimelineWidget, TileWallboardWidget,
            UnifiedDiffWidget,
        };
        use pn_widgets::{
            ActionItem, ActionList, ActionListOrientation, ButtonBar, DensityProfile, DiffLine,
            DiffLineKind, HitMap, PaintContext, PaletteItem, PlanStepItem, PlanStepKind,
            RenderContext, SplitTabStrip, TabItem, TextField, ThreadCard, ThreadCardKind,
            UsageSnapshot,
        };

        let mut host = PnKitHost::new()?;
        let specs = [
            (SurfaceKind::Desktop, 640u32, 360u32),
            (SurfaceKind::Web, 640, 360),
            (SurfaceKind::Mobile, 360, 640),
            (SurfaceKind::Tablet, 768, 512),
            (SurfaceKind::Tv10ft, 1280, 720),
            (SurfaceKind::Sbc512MiB, 320, 240),
        ];
        let catalog_ids = [
            "controls.text_field",
            "controls.action_list",
            "controls.button_bar",
            "composites.split_tab_strip",
            "composites.code_editor",
            "composites.unified_diff",
            "composites.command_palette",
            "composites.safety_capsule_card",
            "composites.tile_wallboard",
            "composites.plan_checklist",
            "composites.thread_timeline",
            "composites.ambient_usage_badge",
            "composites.fidelity_control",
        ];

        for (kind, w, h) in specs {
            let handle = host.create_surface(kind, w, h)?;
            for id in catalog_ids {
                assert!(host.catalog_spec(id).is_some(), "missing catalog id {id}");
                let _ = host.mount_catalog_widget(handle, id)?;
            }
            assert_eq!(host.widgets_on_surface(handle)?.len(), catalog_ids.len());
            let render =
                RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 10);
            let mut list = SrxDisplayList::new();
            let mut glyph_buf = String::new();
            let mut shaped = Vec::new();
            let mut hit_map = HitMap::new();
            let mut aria = AriaMirrorBuilder::new();
            let mut overlays = OverlayDispatcher::new();
            overlays
                .push_safety_modal(
                    OverlayEntry {
                        id: 6018,
                        layer: OverlayLayer::SafetyModal,
                        title: "Approve".to_owned(),
                        bounds: Rect::new(20, 20, w.saturating_sub(40).max(1), 96),
                        traps_focus: true,
                    },
                    SafetyModalMeta {
                        summary: "Verify baseline seal".to_owned(),
                        risk_tier_code: RiskTier::High as u8,
                        cvd_safe: true,
                    },
                )
                .map_err(|_| KitError::InvalidSurface)?;
            aria.set_safety_modal_active(overlays.has_active_unminimized_safety_modal());

            let text_field = TextField::new(WidgetId(6001), "Prompt", "Type...", 64);
            let action_list = ActionList::new(
                WidgetId(6002),
                "Actions",
                vec![ActionItem::new(1, "Run"), ActionItem::new(2, "Check")],
                ActionListOrientation::Vertical,
            );
            let button_bar = ButtonBar::new(
                WidgetId(6003),
                "Bar",
                vec![ActionItem::new(1, "Save"), ActionItem::new(2, "Cancel")],
                ActionListOrientation::Horizontal,
            );
            let split_tabs = SplitTabStrip::new(
                WidgetId(6004),
                "Tabs",
                vec![TabItem::new(1, "Main"), TabItem::new(2, "Diff")],
                FlexDirection::Row,
                5_000,
                6,
            );
            let mut editor = CodeEditorWidget::new(
                6010,
                "Editor",
                vec!["fn main() {}".to_owned(), "日本語".to_owned()],
                64,
            );
            let _ = editor.set_caret(0, ByteOffset(3));
            editor.set_ime_preedit(true);

            let diff = UnifiedDiffWidget::new(
                6011,
                "Diff",
                vec![DiffLine {
                    kind: DiffLineKind::Added,
                    old_line: None,
                    new_line: Some(1),
                    text: "added_line".to_owned(),
                }],
                64,
            );
            let plan = PlanChecklistWidget::new(
                6012,
                "Plan",
                vec![PlanStepItem {
                    id: 1,
                    kind: PlanStepKind::Write,
                    summary: "Verify baseline".to_owned(),
                    selected: true,
                    risk: RiskTier::Low,
                }],
                64,
            );
            let thread = ThreadTimelineWidget::new(
                6013,
                "Thread",
                WorkspaceKind::ThreadFirst,
                vec![ThreadCard {
                    turn_id: 1,
                    kind: ThreadCardKind::Prompt,
                    title: "Run M3A".to_owned(),
                    body: "Six surfaces".to_owned(),
                    provenance: None,
                }],
                80,
            );
            let usage = AmbientUsageBadge::new(
                6014,
                UsageSnapshot {
                    prompt_tokens: 100,
                    completion_tokens: 50,
                    total_usd_micros: 10_000,
                    task_usd_cap_micros: 1_000_000,
                    breaker_state: "closed".to_owned(),
                },
            );
            let mut grid = NormalizedTileGrid::new(
                2,
                1,
                vec![
                    TileSlot {
                        id: 1,
                        col: 0,
                        row: 0,
                        col_span: 1,
                        row_span: 1,
                        stale: true,
                    },
                    TileSlot {
                        id: 2,
                        col: 1,
                        row: 0,
                        col_span: 1,
                        row_span: 1,
                        stale: true,
                    },
                ],
            )
            .map_err(|_| KitError::InvalidSurface)?;
            grid.update_offline_duration(90);
            let wallboard = TileWallboardWidget::new(6015, "Wallboard", grid);

            let palette = CommandPaletteWidget::new(
                6016,
                "Palette",
                vec![PaletteItem {
                    id: 1,
                    label: "Open Diff".to_owned(),
                    shortcut: "Cmd+D".to_owned(),
                    category: "View".to_owned(),
                }],
                4,
            );
            let mut kernel = FidelityPolicyKernel::new(FidelityHostSnapshot::default(), 0);
            let fstate = kernel.set_mode(FidelityMode::Pinned(FidelityProfile::Balanced), 10);
            let fidelity =
                FidelityControlWidget::new(6017, "Fidelity", fstate, DensityProfile::Spacious);
            let mut capsule = SafetyCapsuleCard::new(
                6018,
                "Approve",
                "Verify baseline seal",
                RiskTier::High,
                true,
            );
            let _ = capsule.handle_escape_blocked();

            {
                let mut ctx = PaintContext::new(
                    &mut list,
                    &mut glyph_buf,
                    &mut shaped,
                    &mut hit_map,
                    Some(&mut aria),
                    &render,
                );
                text_field
                    .paint(&mut ctx, Rect::new(8, 8, 140, 22))
                    .map_err(|_| KitError::InvalidSurface)?;
                action_list
                    .paint(&mut ctx, Rect::new(152, 8, 140, 36))
                    .map_err(|_| KitError::InvalidSurface)?;
                button_bar
                    .paint(&mut ctx, Rect::new(8, 32, 140, 22))
                    .map_err(|_| KitError::InvalidSurface)?;
                split_tabs
                    .paint(&mut ctx, Rect::new(8, 56, 284, 24))
                    .map_err(|_| KitError::InvalidSurface)?;
                let _ = editor
                    .paint_with_context(Rect::new(8, 82, 284, 48), &mut ctx)
                    .map_err(|_| KitError::InvalidSurface)?;
                let _ = diff
                    .paint_with_context(Rect::new(8, 132, 284, 36), &mut ctx)
                    .map_err(|_| KitError::InvalidSurface)?;
                let _ = plan
                    .paint_with_context(Rect::new(8, 170, 140, 36), &mut ctx)
                    .map_err(|_| KitError::InvalidSurface)?;
                let _ = thread
                    .paint_with_context(Rect::new(152, 170, 140, 44), &mut ctx)
                    .map_err(|_| KitError::InvalidSurface)?;
                usage
                    .paint_with_context(Rect::new(8, 208, 140, 22), &mut ctx)
                    .map_err(|_| KitError::InvalidSurface)?;
                let _ = wallboard
                    .paint_with_context(Rect::new(8, 232, 284, 48), &mut ctx)
                    .map_err(|_| KitError::InvalidSurface)?;

                let token = ctx
                    .begin_band2_pass(&overlays)
                    .map_err(|_| KitError::InvalidSurface)?;
                let _ = palette
                    .paint_with_context(Rect::new(24, 24, 240, 100), &token, &mut ctx)
                    .map_err(|_| KitError::InvalidSurface)?;
                fidelity
                    .paint_with_context(Rect::new(24, 128, 240, 56), &token, &mut ctx)
                    .map_err(|_| KitError::InvalidSurface)?;
                let _ = capsule
                    .paint_with_context(
                        Rect::new(20, 20, w.saturating_sub(40).max(1), 96),
                        &token,
                        &mut ctx,
                    )
                    .map_err(|_| KitError::InvalidSurface)?;
                ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
            }
            assert!(list.is_safety_sealed());
            let snap = aria.finish();
            assert!(
                snap.nodes.len() >= catalog_ids.len(),
                "expected >= {} ARIA nodes on {kind:?}, got {}",
                catalog_ids.len(),
                snap.nodes.len()
            );
            assert!(snap.safety_modal_active);
            let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
            assert_eq!(out.next_deadline_us, None);
            if matches!(kind, SurfaceKind::Web) {
                let Some(wire) = host.surface_wire_bytes(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert!(validate_wire_v1(wire).is_ok());
            } else {
                assert!(host.surface_rgba_fnv1a64(handle)?.is_some());
                let Some(pixels) = host.surface_rgba_pixels(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
            }
        }
        assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
        Ok(())
    }

    #[test]
    fn host_renders_m3b_batch1_to_3_widgets_across_six_surfaces_with_seal() -> Result<(), KitError>
    {
        use pn_core::{AriaMirrorBuilder, OverlayDispatcher, OverlayEntry, OverlayLayer, WidgetId};
        use pn_sbc::SbcThemeId;
        use pn_widgets::{
            AccordionGroup, AccordionSection, ActionItem, BreadcrumbSegment, BreadcrumbTrail,
            ChipGroup, ChipItem, ContextMenu, DataTable, DialogSheet, HitMap, LogEntry, LogLevel,
            LogStreamViewer, MenuItem, NumericStepper, PaintContext, ProgressMeter, RenderContext,
            SelectControl, ShortcutEntry, ShortcutHelpSheet, StatusSegment, StatusToastBar,
            TableColumn, TableRow, ThemeCvdPicker, ToastItem, ToastSeverity, ToggleControl,
            TreeNode, TreeView,
        };

        let mut host = PnKitHost::new()?;
        let specs = [
            (SurfaceKind::Desktop, 640u32, 360u32),
            (SurfaceKind::Web, 640, 360),
            (SurfaceKind::Mobile, 360, 640),
            (SurfaceKind::Tablet, 768, 512),
            (SurfaceKind::Tv10ft, 1280, 720),
            (SurfaceKind::Sbc512MiB, 320, 240),
        ];
        let catalog_ids = [
            "controls.toggle",
            "controls.select",
            "composites.tree_view",
            "composites.status_toast_bar",
            "composites.theme_cvd_picker",
            "controls.progress_meter",
            "controls.breadcrumb_trail",
            "composites.accordion_group",
            "composites.data_table",
            "composites.dialog_sheet",
            "controls.numeric_stepper",
            "controls.chip_group",
            "composites.context_menu",
            "composites.log_stream_viewer",
            "composites.shortcut_help_sheet",
        ];

        for (kind, w, h) in specs {
            let handle = host.create_surface(kind, w, h)?;
            for id in catalog_ids {
                assert!(host.catalog_spec(id).is_some(), "missing catalog id {id}");
                let _ = host.mount_catalog_widget(handle, id)?;
            }
            assert_eq!(host.widgets_on_surface(handle)?.len(), catalog_ids.len());
            let render =
                RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 0);
            let mut list = SrxDisplayList::new();
            let mut glyph_buf = String::new();
            let mut shaped = Vec::new();
            let mut hit_map = HitMap::new();
            let mut aria = AriaMirrorBuilder::new();
            let mut overlays = OverlayDispatcher::new();
            overlays
                .push(OverlayEntry {
                    id: 1,
                    layer: OverlayLayer::SafetyModal,
                    title: "Seal".to_owned(),
                    bounds: Rect::new(8, 8, w.saturating_sub(16), 48),
                    traps_focus: true,
                })
                .map_err(|_| KitError::InvalidSurface)?;

            let toggle = ToggleControl::checkbox(WidgetId(7001), "Enable", true);
            let select = SelectControl::new(
                WidgetId(7002),
                "Theme",
                "Dark",
                vec![ActionItem::new(1, "Dark"), ActionItem::new(2, "Light")],
            );
            let tree = TreeView::new(
                WidgetId(7003),
                "Files",
                vec![
                    TreeNode::branch(1, None, 0, "src", true),
                    TreeNode::leaf(2, Some(1), 1, "lib.rs"),
                ],
                16,
                48,
            );
            let mut status = StatusToastBar::new(
                WidgetId(7004),
                "Status",
                vec![StatusSegment::new(1, "OK", ToastSeverity::Pass)],
            );
            status.push_toast(ToastItem::new(10, "Note", ToastSeverity::Info, 0, 500));
            let picker =
                ThemeCvdPicker::new(WidgetId(7005), "Theme", SbcThemeId::PrangriDark, true);
            let meter = ProgressMeter::new(WidgetId(7006), "Build", 6_500);
            let trail = BreadcrumbTrail::new(
                WidgetId(7007),
                "Path",
                vec![
                    BreadcrumbSegment::new(1, "prangri"),
                    BreadcrumbSegment::new(2, "pn-kit"),
                ],
            );
            let accordion = AccordionGroup::new(
                WidgetId(7008),
                "Sections",
                vec![AccordionSection::new(1, "One", "Ready", true)],
                false,
            );
            let table = DataTable::new(
                WidgetId(7009),
                "Gates",
                vec![
                    TableColumn::new(1, "Gate", 8),
                    TableColumn::new(2, "Status", 6),
                ],
                vec![TableRow::new(10, vec!["G13".to_owned(), "PASS".to_owned()])],
                16,
                48,
            );
            let stepper = NumericStepper::new(WidgetId(7011), "Step", 100, 0, 5, 25);
            let chips = ChipGroup::new(
                WidgetId(7012),
                "Filters",
                vec![ChipItem::new(1, "All").with_selected(true)],
                false,
            );
            let mut logs = LogStreamViewer::new(WidgetId(7014), "Logs", 16, 48);
            logs.push_entry(LogEntry::new(1, 10, LogLevel::Info, "pn-kit", "ready"));

            let dialog = DialogSheet::new(
                WidgetId(7010),
                "Dialog",
                "Sealed",
                vec![ActionItem::new(1, "OK")],
                true,
            );
            let menu = ContextMenu::new(
                WidgetId(7013),
                "Menu",
                vec![MenuItem::action(1, "Open")],
                12,
                12,
                true,
            );
            let shortcuts = ShortcutHelpSheet::new(
                WidgetId(7015),
                "Shortcuts",
                vec![ShortcutEntry::new(1, "Nav", "Esc", "Close")],
                16,
                48,
                true,
            );

            {
                let mut ctx = PaintContext::new(
                    &mut list,
                    &mut glyph_buf,
                    &mut shaped,
                    &mut hit_map,
                    Some(&mut aria),
                    &render,
                );
                toggle
                    .paint(&mut ctx, Rect::new(8, 60, 140, 20))
                    .map_err(|_| KitError::InvalidSurface)?;
                select
                    .paint(&mut ctx, Rect::new(152, 60, 140, 20))
                    .map_err(|_| KitError::InvalidSurface)?;
                tree.paint(&mut ctx, Rect::new(8, 82, 140, 48))
                    .map_err(|_| KitError::InvalidSurface)?;
                table
                    .paint(&mut ctx, Rect::new(152, 82, 140, 48))
                    .map_err(|_| KitError::InvalidSurface)?;
                status
                    .paint(&mut ctx, Rect::new(8, 132, w.saturating_sub(16), 20))
                    .map_err(|_| KitError::InvalidSurface)?;
                picker
                    .paint(&mut ctx, Rect::new(8, 154, 140, 22))
                    .map_err(|_| KitError::InvalidSurface)?;
                meter
                    .paint(&mut ctx, Rect::new(152, 154, 140, 22))
                    .map_err(|_| KitError::InvalidSurface)?;
                trail
                    .paint(&mut ctx, Rect::new(8, 178, w.saturating_sub(16), 18))
                    .map_err(|_| KitError::InvalidSurface)?;
                accordion
                    .paint(&mut ctx, Rect::new(8, 198, 140, 32))
                    .map_err(|_| KitError::InvalidSurface)?;
                stepper
                    .paint(&mut ctx, Rect::new(152, 198, 70, 18))
                    .map_err(|_| KitError::InvalidSurface)?;
                chips
                    .paint(&mut ctx, Rect::new(226, 198, 70, 18))
                    .map_err(|_| KitError::InvalidSurface)?;
                logs.paint(&mut ctx, Rect::new(152, 218, 140, 18))
                    .map_err(|_| KitError::InvalidSurface)?;
                let _token = ctx
                    .begin_band2_pass(&overlays)
                    .map_err(|_| KitError::InvalidSurface)?;
                // Popover/sheet composites must be suppressed while Band 2 is sealed.
                dialog
                    .paint(&mut ctx, Rect::new(0, 0, w, h))
                    .map_err(|_| KitError::InvalidSurface)?;
                menu.paint(&mut ctx, Rect::new(0, 0, w, h))
                    .map_err(|_| KitError::InvalidSurface)?;
                shortcuts
                    .paint(&mut ctx, Rect::new(0, 0, w, h))
                    .map_err(|_| KitError::InvalidSurface)?;
                ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
            }
            let snap = aria.finish();
            for sealed_id in [7010u64, 7013, 7015] {
                assert!(
                    !snap.nodes.iter().any(|n| n.id == sealed_id),
                    "sealed widget {sealed_id} leaked ARIA node on {kind:?}"
                );
            }
            let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
            assert_eq!(out.next_deadline_us, None);
            if matches!(kind, SurfaceKind::Web) {
                let Some(wire) = host.surface_wire_bytes(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert!(validate_wire_v1(wire).is_ok());
            } else {
                assert!(host.surface_rgba_fnv1a64(handle)?.is_some());
                let Some(pixels) = host.surface_rgba_pixels(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
            }
        }
        assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
        Ok(())
    }

    #[test]
    fn host_renders_m3b_batch4_to_6_widgets_across_six_surfaces_with_seal() -> Result<(), KitError>
    {
        use pn_core::{AriaMirrorBuilder, OverlayDispatcher, OverlayEntry, OverlayLayer, WidgetId};
        use pn_layout::FlexDirection;
        use pn_sbc::SbcThemeId;
        use pn_widgets::{
            AlertBanner, EmptyStateCard, HitMap, KpiStatCard, PaintContext, RenderContext,
            SearchFilterBar, SplitDivider, TabPanelContainer, TabPanelPage, ToastSeverity,
            TooltipPopover,
        };

        let mut host = PnKitHost::new()?;
        let specs = [
            (SurfaceKind::Desktop, 640u32, 360u32),
            (SurfaceKind::Web, 640, 360),
            (SurfaceKind::Mobile, 360, 640),
            (SurfaceKind::Tablet, 768, 512),
            (SurfaceKind::Tv10ft, 1280, 720),
            (SurfaceKind::Sbc512MiB, 320, 240),
        ];
        let catalog_ids = [
            "composites.alert_banner",
            "composites.kpi_stat_card",
            "composites.tooltip_popover",
            "controls.split_divider",
            "composites.search_filter_bar",
            "composites.tab_panel",
            "composites.empty_state_card",
        ];

        for (kind, w, h) in specs {
            let handle = host.create_surface(kind, w, h)?;
            for id in catalog_ids {
                assert!(host.catalog_spec(id).is_some(), "missing catalog id {id}");
                let _ = host.mount_catalog_widget(handle, id)?;
            }
            assert_eq!(host.widgets_on_surface(handle)?.len(), catalog_ids.len());
            let render =
                RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 0);
            let mut list = SrxDisplayList::new();
            let mut glyph_buf = String::new();
            let mut shaped = Vec::new();
            let mut hit_map = HitMap::new();
            let mut aria = AriaMirrorBuilder::new();
            let mut overlays = OverlayDispatcher::new();
            overlays
                .push(OverlayEntry {
                    id: 1,
                    layer: OverlayLayer::SafetyModal,
                    title: "Seal".to_owned(),
                    bounds: Rect::new(8, 8, w.saturating_sub(16), 48),
                    traps_focus: true,
                })
                .map_err(|_| KitError::InvalidSurface)?;

            let alert = AlertBanner::new(WidgetId(8001), ToastSeverity::Info, "Info", "Ready");
            let kpi = KpiStatCard::new(WidgetId(8002), "Catalog", "48", ToastSeverity::Pass);
            let tip = TooltipPopover::new(WidgetId(8003), "Hint", "Sealed", 12, 12, true);
            let div = SplitDivider::new(WidgetId(8004), "Split", FlexDirection::Row, 5_000, 6);
            let search = SearchFilterBar::new(WidgetId(8005), "Find", "Filter...");
            let mut tabs = TabPanelContainer::new(
                WidgetId(8006),
                "Tabs",
                vec![TabPanelPage::new(1, "One", vec!["ok".to_owned()])],
            );
            let empty = EmptyStateCard::new(WidgetId(8007), ToastSeverity::Info, "Empty", "None");

            {
                let mut ctx = PaintContext::new(
                    &mut list,
                    &mut glyph_buf,
                    &mut shaped,
                    &mut hit_map,
                    Some(&mut aria),
                    &render,
                );
                alert
                    .paint(&mut ctx, Rect::new(8, 60, w.saturating_sub(16), 22))
                    .map_err(|_| KitError::InvalidSurface)?;
                search
                    .paint(&mut ctx, Rect::new(8, 84, w.saturating_sub(16), 22))
                    .map_err(|_| KitError::InvalidSurface)?;
                kpi.paint(&mut ctx, Rect::new(8, 108, 140, 44))
                    .map_err(|_| KitError::InvalidSurface)?;
                div.paint(&mut ctx, Rect::new(150, 108, 6, 80))
                    .map_err(|_| KitError::InvalidSurface)?;
                tabs.paint(&mut ctx, Rect::new(158, 108, 140, 80))
                    .map_err(|_| KitError::InvalidSurface)?;
                empty
                    .paint(&mut ctx, Rect::new(8, 154, 140, 44))
                    .map_err(|_| KitError::InvalidSurface)?;
                let _token = ctx
                    .begin_band2_pass(&overlays)
                    .map_err(|_| KitError::InvalidSurface)?;
                // TooltipPopover is suppressed while Band 2 is sealed.
                tip.paint(&mut ctx, Rect::new(0, 0, w, h))
                    .map_err(|_| KitError::InvalidSurface)?;
                ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
            }
            assert!(!aria.finish().nodes.iter().any(|n| n.id == 8003));
            let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
            assert_eq!(out.next_deadline_us, None);
            if matches!(kind, SurfaceKind::Web) {
                let Some(wire) = host.surface_wire_bytes(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert!(validate_wire_v1(wire).is_ok());
            } else {
                assert!(host.surface_rgba_fnv1a64(handle)?.is_some());
                let Some(pixels) = host.surface_rgba_pixels(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
            }
        }
        assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
        Ok(())
    }

    #[test]
    fn software_theme_hot_swap_updates_compositor_canvas_pixels() -> Result<(), KitError> {
        let mut host = PnKitHost::new()?;
        let surface = host.create_surface(SurfaceKind::Desktop, 32, 32)?;
        let empty = SrxDisplayList::new();
        let _ = host.present_surface(surface, &empty, &[], "")?;
        let dark_digest = host.surface_rgba_fnv1a64(surface)?;

        let light_handle = host.light_theme();
        host.apply_theme(surface, light_handle)?;
        let _ = host.present_surface(surface, &empty, &[], "")?;
        let light_digest = host.surface_rgba_fnv1a64(surface)?;

        assert_ne!(dark_digest, light_digest);
        let mut ref_surface =
            pn_render::RgbaSurface::new(32, 32).map_err(|_| KitError::InvalidSurface)?;
        ref_surface.clear(PRANGRI_LIGHT.bg_canvas);
        assert_eq!(light_digest, Some(ref_surface.fnv1a64()));
        Ok(())
    }

    #[derive(Debug)]
    struct MockCustomDriver {
        caps: SurfaceCapabilities,
        last_ops: usize,
        last_polarity: Option<ThemePolarity>,
    }

    impl PnBackendDriver for MockCustomDriver {
        fn capabilities(&self) -> SurfaceCapabilities {
            self.caps
        }

        fn present(
            &mut self,
            list: &SrxDisplayList,
            _damage: &[Rect],
            _glyph_text: &str,
        ) -> Result<DriverFrameOutput, KitError> {
            self.last_ops = list.len();
            Ok(DriverFrameOutput {
                ops_executed: list.len(),
                next_deadline_us: None,
                fallback_engaged: false,
            })
        }

        fn set_theme(&mut self, ds: &DesignSystem) -> Result<(), KitError> {
            self.last_polarity = Some(ds.tokens.polarity);
            Ok(())
        }
    }

    #[test]
    fn host_registers_custom_driver_and_derives_polarity_render_context() -> Result<(), KitError> {
        let mut host = PnKitHost::new()?;
        let zero = MockCustomDriver {
            caps: SurfaceCapabilities {
                kind: SurfaceKind::Mobile,
                max_width_px: 0,
                max_height_px: 844,
                scale_q8: 512,
                refresh_hz_q8: 60 * 256,
                supports_sdf_aa: true,
                supports_native_fonts: true,
                supports_shadows: true,
                safe_insets_px: [0; 4],
            },
            last_ops: 0,
            last_polarity: None,
        };
        assert_eq!(
            host.register_driver(Box::new(zero)),
            Err(KitError::InvalidSurface)
        );

        let custom = MockCustomDriver {
            caps: SurfaceCapabilities {
                kind: SurfaceKind::Mobile,
                max_width_px: 390,
                max_height_px: 844,
                scale_q8: 512,
                refresh_hz_q8: 60 * 256,
                supports_sdf_aa: true,
                supports_native_fonts: true,
                supports_shadows: true,
                safe_insets_px: [47, 0, 34, 0],
            },
            last_ops: 0,
            last_polarity: None,
        };
        let handle = host.register_driver(Box::new(custom))?;
        let dark_ctx = host.render_context(handle, true, 12)?;
        assert_eq!(dark_ctx.theme, SbcThemeId::PrangriDark);
        assert_eq!(
            dark_ctx.metrics.profile,
            SurfaceKind::Mobile.to_surface_profile()
        );

        let light = host.light_theme();
        host.apply_theme(handle, light)?;
        let light_ctx = host.render_context(handle, true, 24)?;
        assert_eq!(light_ctx.theme, SbcThemeId::PrangriLight);
        assert_eq!(
            host.surface_theme(handle)?.tokens.polarity,
            ThemePolarity::Light
        );
        assert_eq!(host.surface_wire_bytes(handle)?, None);
        assert_eq!(host.surface_rgba_fnv1a64(handle)?, None);

        let list = sample_list()?;
        let out = host.present_surface(handle, &list, &[], "custom")?;
        assert_eq!(out.ops_executed, list.len());
        assert_eq!(out.next_deadline_us, None);
        Ok(())
    }

    #[test]
    fn destroy_surface_sweeps_mounted_widgets_and_keeps_other_surfaces() -> Result<(), KitError> {
        let mut host = PnKitHost::new()?;
        let s1 = host.create_surface(SurfaceKind::Desktop, 320, 240)?;
        let s2 = host.create_surface(SurfaceKind::Web, 320, 240)?;
        let w1 = host.mount_catalog_widget(s1, "composites.alert_banner")?;
        let w2 = host.mount_catalog_widget(s1, "composites.kpi_stat_card")?;
        let w_other = host.mount_catalog_widget(s2, "composites.alert_banner")?;
        assert_eq!(host.live_widget_count(), 3);
        assert_eq!(host.widget(w1)?.surface, s1);

        host.destroy_surface(s1)?;
        assert_eq!(host.live_widget_count(), 1);
        assert_eq!(host.widget(w1), Err(KitError::StaleHandle));
        assert_eq!(host.widget(w2), Err(KitError::StaleHandle));
        assert_eq!(host.widget(w_other)?.surface, s2);
        let _ = host.unmount_widget(w_other)?;
        assert_eq!(host.live_widget_count(), 0);
        assert_eq!(host.widget(w_other), Err(KitError::StaleHandle));
        Ok(())
    }

    #[test]
    fn host_renders_m3b_batch7_to_8_widgets_across_six_surfaces_with_seal() -> Result<(), KitError>
    {
        use pn_core::{AriaMirrorBuilder, OverlayDispatcher, OverlayEntry, OverlayLayer, WidgetId};
        use pn_sbc::{RiskTier, SbcThemeId};
        use pn_widgets::{
            ChartBar, DrawerEdge, DrawerSheet, HitMap, HotkeyRecorder, KeyBinding, MetricBarChart,
            NotificationCenter, NotificationEntry, PaintContext, RatingControl, RenderContext,
            SafetyCapsuleCard, TerminalLine, TerminalLineKind, TerminalPane, TimeInput, TimeValue,
            ToastSeverity,
        };

        let mut host = PnKitHost::new()?;
        let specs = [
            (SurfaceKind::Desktop, 640u32, 360u32),
            (SurfaceKind::Web, 640, 360),
            (SurfaceKind::Mobile, 360, 640),
            (SurfaceKind::Tablet, 768, 512),
            (SurfaceKind::Tv10ft, 1280, 720),
            (SurfaceKind::Sbc512MiB, 320, 240),
        ];
        let catalog_ids = [
            "controls.calendar_grid",
            "controls.color_swatch_picker",
            "controls.time_input",
            "controls.rating_control",
            "controls.hotkey_recorder",
            "composites.drawer_sheet",
            "composites.terminal_pane",
            "composites.kanban_board",
            "composites.notification_center",
            "composites.metric_bar_chart",
        ];

        for (kind, w, h) in specs {
            let handle = host.create_surface(kind, w, h)?;
            for id in catalog_ids {
                assert!(host.catalog_spec(id).is_some(), "missing catalog id {id}");
                let _ = host.mount_catalog_widget(handle, id)?;
            }
            assert_eq!(host.widgets_on_surface(handle)?.len(), catalog_ids.len());
            let render =
                RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 0);
            let mut list = SrxDisplayList::new();
            let mut glyph_buf = String::new();
            let mut shaped = Vec::new();
            let mut hit_map = HitMap::new();
            let mut aria = AriaMirrorBuilder::new();
            let mut overlays = OverlayDispatcher::new();
            overlays
                .push(OverlayEntry {
                    id: 1,
                    layer: OverlayLayer::SafetyModal,
                    title: "Seal Batch 7-8".to_owned(),
                    bounds: Rect::new(8, 8, w.saturating_sub(16), 48),
                    traps_focus: true,
                })
                .map_err(|_| KitError::InvalidSurface)?;

            let time = TimeInput::new(WidgetId(9001), "Time", TimeValue::new(14, 30, 0));
            let rating = RatingControl::new(WidgetId(9002), "Score", 5, 4);
            let hotkey = HotkeyRecorder::new(
                WidgetId(9003),
                "Key",
                Some(KeyBinding::new(true, false, true, false, "P")),
            );
            let mut term = TerminalPane::new(WidgetId(9004), "TTY", 16, 48);
            term.push_line(TerminalLine::new(
                1,
                TerminalLineKind::Command,
                "srx-gui gates",
            ));
            let mut inbox = NotificationCenter::new(WidgetId(9100), "Inbox", 16, 48);
            inbox.push(NotificationEntry::new(
                1,
                ToastSeverity::Pass,
                "Catalog",
                "58/58",
                0,
            ));
            let chart = MetricBarChart::new(
                WidgetId(9200),
                "Ops",
                vec![ChartBar::new(1, "SBC", 12, ToastSeverity::Pass)],
            )
            .with_unit("us");
            let mut drawer = DrawerSheet::new(
                WidgetId(9300),
                DrawerEdge::Right,
                "Sealed",
                vec!["hidden".to_owned()],
                120,
                true,
            );
            let card = SafetyCapsuleCard::new(1, "Safety", "Confirm", RiskTier::High, true);

            {
                let mut ctx = PaintContext::new(
                    &mut list,
                    &mut glyph_buf,
                    &mut shaped,
                    &mut hit_map,
                    Some(&mut aria),
                    &render,
                );
                let inner_w = w.saturating_sub(16);
                time.paint(&mut ctx, Rect::new(8, 60, inner_w, 22))
                    .map_err(|_| KitError::InvalidSurface)?;
                rating
                    .paint(&mut ctx, Rect::new(8, 84, inner_w, 22))
                    .map_err(|_| KitError::InvalidSurface)?;
                hotkey
                    .paint(&mut ctx, Rect::new(8, 108, inner_w, 22))
                    .map_err(|_| KitError::InvalidSurface)?;
                term.paint(&mut ctx, Rect::new(8, 132, inner_w / 3, 48))
                    .map_err(|_| KitError::InvalidSurface)?;
                inbox
                    .paint(
                        &mut ctx,
                        Rect::new(
                            8 + i32::try_from(inner_w / 3).unwrap_or(0),
                            132,
                            inner_w / 3,
                            48,
                        ),
                    )
                    .map_err(|_| KitError::InvalidSurface)?;
                chart
                    .paint(
                        &mut ctx,
                        Rect::new(
                            8 + i32::try_from((inner_w / 3).saturating_mul(2)).unwrap_or(0),
                            132,
                            inner_w / 3,
                            48,
                        ),
                    )
                    .map_err(|_| KitError::InvalidSurface)?;
                let token = ctx
                    .begin_band2_pass(&overlays)
                    .map_err(|_| KitError::InvalidSurface)?;
                let ops_before_drawer = ctx.op_count();
                drawer
                    .paint(&mut ctx, Rect::new(0, 0, w, h))
                    .map_err(|_| KitError::InvalidSurface)?;
                assert_eq!(ctx.op_count(), ops_before_drawer);
                let _ = card
                    .paint_with_context(Rect::new(8, 8, inner_w, 48), &token, &mut ctx)
                    .map_err(|_| KitError::InvalidSurface)?;
                ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
            }
            assert!(!aria.finish().nodes.iter().any(|n| n.id == 9300));
            let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
            assert_eq!(out.next_deadline_us, None);
            if matches!(kind, SurfaceKind::Web) {
                let Some(wire) = host.surface_wire_bytes(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert!(validate_wire_v1(wire).is_ok());
            } else {
                assert!(host.surface_rgba_fnv1a64(handle)?.is_some());
                let Some(pixels) = host.surface_rgba_pixels(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
            }
            host.destroy_surface(handle)?;
        }
        assert_eq!(host.live_widget_count(), 0);
        assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
        Ok(())
    }

    #[test]
    fn host_renders_m3b_batch9_to_10_widgets_across_six_surfaces_with_seal() -> Result<(), KitError>
    {
        use std::collections::BTreeSet;

        use pn_core::{AriaMirrorBuilder, OverlayDispatcher, OverlayEntry, OverlayLayer, WidgetId};
        use pn_sbc::{RiskTier, SbcThemeId};
        use pn_widgets::{
            AvatarBadge, CollapsibleSection, CommandBar, CommandBarItem, FileDropZone, HitMap,
            MarkdownViewer, MeterGauge, PaintContext, PinCodeInput, PresenceStatus, RenderContext,
            SafetyCapsuleCard, SkeletonPlaceholder, SkeletonVariant, TagInput, TimelineEvent,
            TimelineFeed, ToastSeverity,
        };

        let mut host = PnKitHost::new()?;
        let specs = [
            (SurfaceKind::Desktop, 640u32, 360u32),
            (SurfaceKind::Web, 640, 360),
            (SurfaceKind::Mobile, 360, 640),
            (SurfaceKind::Tablet, 768, 512),
            (SurfaceKind::Tv10ft, 1280, 720),
            (SurfaceKind::Sbc512MiB, 320, 240),
        ];
        let catalog_ids = [
            "controls.pin_code_input",
            "controls.avatar_badge",
            "controls.skeleton_placeholder",
            "composites.markdown_viewer",
            "composites.file_drop_zone",
            "controls.meter_gauge",
            "controls.tag_input",
            "controls.collapsible_section",
            "composites.command_bar",
            "composites.timeline_feed",
        ];

        for (kind, w, h) in specs {
            let handle = host.create_surface(kind, w, h)?;
            for id in catalog_ids {
                assert!(host.catalog_spec(id).is_some(), "missing catalog id {id}");
                let _ = host.mount_catalog_widget(handle, id)?;
            }
            assert_eq!(host.widgets_on_surface(handle)?.len(), catalog_ids.len());
            let render =
                RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 0);
            let mut list = SrxDisplayList::new();
            let mut glyph_buf = String::new();
            let mut shaped = Vec::new();
            let mut hit_map = HitMap::new();
            let mut aria = AriaMirrorBuilder::new();
            let mut overlays = OverlayDispatcher::new();
            overlays
                .push(OverlayEntry {
                    id: 1,
                    layer: OverlayLayer::SafetyModal,
                    title: "Seal Batch 9-10".to_owned(),
                    bounds: Rect::new(8, 8, w.saturating_sub(16), 48),
                    traps_focus: true,
                })
                .map_err(|_| KitError::InvalidSurface)?;

            let pin = PinCodeInput::new(WidgetId(9401), "PIN", 4);
            let avatar = AvatarBadge::new(WidgetId(9402), "Sarvex Jatasra", PresenceStatus::Online)
                .with_interactive(true);
            let skel = SkeletonPlaceholder::new(WidgetId(9403), "Wait", SkeletonVariant::Lines, 2);
            let mut md = MarkdownViewer::new(WidgetId(9404), "Docs", "# Prangri\n- 68/68", 16, 48);
            let mut drop_zone = FileDropZone::new(WidgetId(9405), "Files");
            let _ = drop_zone.try_add_file(1, "tokens.toml", 2_048);
            let meter = MeterGauge::new(WidgetId(9406), "CPU", 0, 100, 38)
                .with_unit("%")
                .with_thresholds(50, 80, 20);
            let tags = TagInput::new(WidgetId(9407), "Tags", vec!["pn".to_owned()]);
            let sec =
                CollapsibleSection::new(WidgetId(9408), "Info", vec!["68/68 ok".to_owned()], true);
            let bar = CommandBar::new(
                WidgetId(9409),
                "Bar",
                vec![
                    CommandBarItem::button(1, "Run").with_shortcut("F5"),
                    CommandBarItem::separator(2),
                    CommandBarItem::toggle(3, "Pin", true),
                ],
            );
            let mut feed = TimelineFeed::new(
                WidgetId(9410),
                "Feed",
                vec![TimelineEvent::new(
                    1,
                    ToastSeverity::Pass,
                    "12:00",
                    "ci",
                    "68/68",
                )],
                16,
                48,
            );
            let card = SafetyCapsuleCard::new(1, "Safety", "Confirm", RiskTier::High, true);

            let expected_band2_ops = {
                let mut ctx = PaintContext::new(
                    &mut list,
                    &mut glyph_buf,
                    &mut shaped,
                    &mut hit_map,
                    Some(&mut aria),
                    &render,
                );
                let inner_w = w.saturating_sub(16);
                let half_w = inner_w / 2;
                let right_x = 8 + i32::try_from(half_w).unwrap_or(0);
                bar.paint(&mut ctx, Rect::new(8, 60, inner_w, 22))
                    .map_err(|_| KitError::InvalidSurface)?;
                pin.paint(&mut ctx, Rect::new(8, 84, half_w, 22))
                    .map_err(|_| KitError::InvalidSurface)?;
                avatar
                    .paint(&mut ctx, Rect::new(right_x, 84, half_w, 22))
                    .map_err(|_| KitError::InvalidSurface)?;
                meter
                    .paint(&mut ctx, Rect::new(8, 108, half_w, 26))
                    .map_err(|_| KitError::InvalidSurface)?;
                tags.paint(&mut ctx, Rect::new(right_x, 108, half_w, 26))
                    .map_err(|_| KitError::InvalidSurface)?;
                skel.paint(&mut ctx, Rect::new(8, 136, half_w, 28))
                    .map_err(|_| KitError::InvalidSurface)?;
                sec.paint(&mut ctx, Rect::new(right_x, 136, half_w, 28))
                    .map_err(|_| KitError::InvalidSurface)?;
                let third_w = inner_w / 3;
                md.paint(&mut ctx, Rect::new(8, 166, third_w, 48))
                    .map_err(|_| KitError::InvalidSurface)?;
                drop_zone
                    .paint(
                        &mut ctx,
                        Rect::new(8 + i32::try_from(third_w).unwrap_or(0), 166, third_w, 48),
                    )
                    .map_err(|_| KitError::InvalidSurface)?;
                feed.paint(
                    &mut ctx,
                    Rect::new(
                        8 + i32::try_from(third_w.saturating_mul(2)).unwrap_or(0),
                        166,
                        third_w,
                        48,
                    ),
                )
                .map_err(|_| KitError::InvalidSurface)?;
                let ops_before_seal = ctx.op_count();
                let token = ctx
                    .begin_band2_pass(&overlays)
                    .map_err(|_| KitError::InvalidSurface)?;
                let _ = card
                    .paint_with_context(Rect::new(8, 8, inner_w, 48), &token, &mut ctx)
                    .map_err(|_| KitError::InvalidSurface)?;
                let band2_ops = ctx.op_count().saturating_sub(ops_before_seal);
                ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
                band2_ops
            };
            assert_eq!(
                list.band_counts()[RenderBand::Overlay as usize],
                expected_band2_ops
            );
            let mut seen = BTreeSet::new();
            for node in aria.finish().nodes {
                assert_ne!(node.id, 0);
                assert!(seen.insert(node.id), "duplicate ARIA node id {}", node.id);
            }
            let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
            assert_eq!(out.next_deadline_us, None);
            if matches!(kind, SurfaceKind::Web) {
                let Some(wire) = host.surface_wire_bytes(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert!(validate_wire_v1(wire).is_ok());
            } else {
                assert!(host.surface_rgba_fnv1a64(handle)?.is_some());
                let Some(pixels) = host.surface_rgba_pixels(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
            }
            host.destroy_surface(handle)?;
        }
        assert_eq!(host.live_widget_count(), 0);
        assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
        Ok(())
    }

    #[test]
    fn custom_surface_rejects_forged_design_system_before_driver_call() -> Result<(), KitError> {
        let valid =
            DesignSystem::try_from_tokens(PRANGRI_DARK, PRANGRI_METRICS, ThemeTrustTier::Builtin)
                .map_err(KitError::ThemeRejected)?;
        let mut forged = valid;
        forged.tokens.fg_primary = forged.tokens.bg_canvas;

        let mut surface = KitSurface::Custom {
            driver: Box::new(MockCustomDriver {
                caps: SurfaceCapabilities {
                    kind: SurfaceKind::Mobile,
                    max_width_px: 390,
                    max_height_px: 844,
                    scale_q8: 512,
                    refresh_hz_q8: 60 * 256,
                    supports_sdf_aa: true,
                    supports_native_fonts: true,
                    supports_shadows: true,
                    safe_insets_px: [0; 4],
                },
                last_ops: 0,
                last_polarity: None,
            }),
            active_theme: Box::new(valid),
        };
        assert!(matches!(
            surface.set_theme(&forged),
            Err(KitError::ThemeRejected(_))
        ));
        assert_eq!(*surface.theme(), valid);
        Ok(())
    }

    #[test]
    fn wire_surface_driver_clears_stale_bytes_on_failed_present() -> Result<(), KitError> {
        let mut host = PnKitHost::new()?;
        let web = host.create_surface(SurfaceKind::Web, 320, 240)?;
        let list = sample_list()?;
        let _ = host.present_surface(web, &list, &[], "ok")?;
        assert!(host.surface_wire_bytes(web)?.is_some_and(|b| !b.is_empty()));

        let too_many = vec![Rect::new(0, 0, 1, 1); pn_web::canvas2d::MAX_DAMAGE_RECTS + 1];
        assert_eq!(
            host.present_surface(web, &list, &too_many, "bad"),
            Err(KitError::DriverUnavailable)
        );
        assert_eq!(host.surface_wire_bytes(web)?, Some(&[][..]));
        Ok(())
    }

    #[test]
    fn host_timer_deadline_and_poll_due_timers_return_to_dormant_idle() -> Result<(), KitError> {
        let mut host = PnKitHost::new()?;
        assert_eq!(host.next_timer_deadline_us(), None);
        assert_eq!(host.live_timer_count(), 0);

        let t_late = host.schedule_timer(50_000)?;
        let t_early = host.schedule_timer(10_000)?;
        let t_mid = host.schedule_timer(25_000)?;
        assert_eq!(host.next_timer_deadline_us(), Some(10_000));
        assert_eq!(host.live_timer_count(), 3);

        let due = host.poll_due_timers(25_000);
        assert_eq!(due, vec![t_early, t_mid]);
        assert_eq!(host.cancel_timer(t_early), Err(KitError::StaleHandle));
        assert_eq!(host.next_timer_deadline_us(), Some(50_000));
        assert_eq!(host.live_timer_count(), 1);

        let due_final = host.poll_due_timers(50_000);
        assert_eq!(due_final, vec![t_late]);
        assert_eq!(host.next_timer_deadline_us(), None);
        assert_eq!(host.live_timer_count(), 0);
        Ok(())
    }

    #[test]
    fn host_unregister_theme_protects_builtins_and_reclaims_external_slots() -> Result<(), KitError>
    {
        let mut host = PnKitHost::new()?;
        assert_eq!(host.live_theme_count(), 2);
        assert_eq!(
            host.unregister_theme(host.dark_theme()),
            Err(KitError::ProtectedBuiltin)
        );
        assert_eq!(
            host.unregister_theme(host.light_theme()),
            Err(KitError::ProtectedBuiltin)
        );

        let mut pack = Vec::new();
        let _header = encode_theme_pack_v1(&PRANGRI_LIGHT, &PRANGRI_METRICS, &mut pack)
            .map_err(KitError::ThemePackInvalid)?;
        let ext = host.register_theme_pack(&pack)?;
        assert_eq!(host.live_theme_count(), 3);

        let removed = host.unregister_theme(ext)?;
        assert_eq!(removed.trust, ThemeTrustTier::Untrusted);
        assert_eq!(host.live_theme_count(), 2);
        assert_eq!(host.theme(ext), Err(KitError::StaleHandle));
        Ok(())
    }

    #[test]
    fn host_set_surface_glyph_provider_installs_on_software_and_rejects_web_wire()
    -> Result<(), KitError> {
        use pn_render::{CachedGlyphProvider, Rom8x16Provider};

        let mut host = PnKitHost::new()?;
        let desktop = host.create_surface(SurfaceKind::Desktop, 64, 32)?;
        let web = host.create_surface(SurfaceKind::Web, 64, 32)?;
        assert_eq!(host.live_surface_count(), 2);

        host.set_surface_glyph_provider(
            desktop,
            Box::new(CachedGlyphProvider::with_default_budget(Box::new(
                Rom8x16Provider,
            ))),
        )?;
        let mut list = SrxDisplayList::new();
        list.push(
            RenderBand::Chrome,
            DisplayOp::GlyphSlab {
                rect: Rect::new(0, 0, 32, 16),
                cols: 4,
                rows: 1,
                cell_w: 8,
                cell_h: 16,
                fg_argb: PRANGRI_DARK.fg_primary,
                bg_argb: PRANGRI_DARK.bg_canvas,
                glyph_offset: 0,
                glyph_len: 4,
            },
        )
        .map_err(|_| KitError::InvalidSurface)?;
        let out = host.present_surface(desktop, &list, &[], "TEST")?;
        assert_eq!(out.next_deadline_us, None);

        assert_eq!(
            host.set_surface_glyph_provider(web, Box::new(Rom8x16Provider)),
            Err(KitError::DriverUnavailable)
        );
        Ok(())
    }

    #[test]
    fn host_widgets_on_surface_and_rgba_readback_reject_stale_handles() -> Result<(), KitError> {
        let mut host = PnKitHost::new()?;
        assert!(host.catalog_spec("composites.command_bar").is_some());
        assert!(host.catalog_spec("composites.missing").is_none());

        let desktop = host.create_surface(SurfaceKind::Desktop, 64, 32)?;
        let web = host.create_surface(SurfaceKind::Web, 64, 32)?;
        let w1 = host.mount_catalog_widget(desktop, "controls.meter_gauge")?;
        let w2 = host.mount_catalog_widget(desktop, "composites.command_bar")?;
        let w3 = host.mount_catalog_widget(web, "controls.tag_input")?;

        assert_eq!(
            host.widgets_on_surface(desktop)?,
            vec![(w1, "controls.meter_gauge"), (w2, "composites.command_bar")]
        );
        assert_eq!(
            host.widgets_on_surface(web)?,
            vec![(w3, "controls.tag_input")]
        );

        let list = sample_list()?;
        let _ = host.present_surface(desktop, &list, &[], "ok")?;
        let _ = host.present_surface(web, &list, &[], "ok")?;

        let Some(rgba) = host.surface_rgba(desktop)? else {
            return Err(KitError::DriverUnavailable);
        };
        assert_eq!((rgba.width(), rgba.height()), (64, 32));
        let Some(pixels) = host.surface_rgba_pixels(desktop)? else {
            return Err(KitError::DriverUnavailable);
        };
        assert_eq!(pixels.len(), 64 * 32 * 4);
        assert!(host.surface_rgba(web)?.is_none());
        assert!(host.surface_rgba_pixels(web)?.is_none());

        host.destroy_surface(desktop)?;
        assert_eq!(host.widgets_on_surface(desktop), Err(KitError::StaleHandle));
        assert!(matches!(
            host.surface_rgba(desktop),
            Err(KitError::StaleHandle)
        ));
        assert_eq!(
            host.surface_rgba_pixels(desktop),
            Err(KitError::StaleHandle)
        );
        Ok(())
    }

    #[derive(Debug)]
    struct CustomCpuDriver(SoftwareSurfaceDriver);

    impl PnBackendDriver for CustomCpuDriver {
        fn capabilities(&self) -> SurfaceCapabilities {
            self.0.capabilities()
        }

        fn present(
            &mut self,
            list: &SrxDisplayList,
            damage: &[Rect],
            glyph_text: &str,
        ) -> Result<DriverFrameOutput, KitError> {
            self.0.present(list, damage, glyph_text)
        }

        fn set_theme(&mut self, ds: &DesignSystem) -> Result<(), KitError> {
            self.0.set_theme(ds)
        }

        fn rgba_surface(&self) -> Option<&RgbaSurface> {
            Some(self.0.surface())
        }
    }

    #[derive(Debug)]
    struct CustomWireDriver(WireSurfaceDriver);

    impl PnBackendDriver for CustomWireDriver {
        fn capabilities(&self) -> SurfaceCapabilities {
            self.0.capabilities()
        }

        fn present(
            &mut self,
            list: &SrxDisplayList,
            damage: &[Rect],
            glyph_text: &str,
        ) -> Result<DriverFrameOutput, KitError> {
            self.0.present(list, damage, glyph_text)
        }

        fn set_theme(&mut self, ds: &DesignSystem) -> Result<(), KitError> {
            self.0.set_theme(ds)
        }

        fn wire_bytes(&self) -> Option<&[u8]> {
            Some(self.0.wire_bytes())
        }
    }

    #[test]
    fn host_custom_driver_exposes_rgba_and_wire_readback_uniformly() -> Result<(), KitError> {
        let mut host = PnKitHost::new()?;
        let cpu = SoftwareSurfaceDriver::new(SurfaceKind::Desktop, 64, 32, true)?;
        let cpu_handle = host.register_driver(Box::new(CustomCpuDriver(cpu)))?;
        let wire = WireSurfaceDriver::new(64, 32)?;
        let wire_handle = host.register_driver(Box::new(CustomWireDriver(wire)))?;

        let list = sample_list()?;
        let _ = host.present_surface(cpu_handle, &list, &[], "ok")?;
        let _ = host.present_surface(wire_handle, &list, &[], "ok")?;

        let Some(rgba) = host.surface_rgba(cpu_handle)? else {
            return Err(KitError::DriverUnavailable);
        };
        assert_eq!((rgba.width(), rgba.height()), (64, 32));
        let Some(pixels) = host.surface_rgba_pixels(cpu_handle)? else {
            return Err(KitError::DriverUnavailable);
        };
        assert_eq!(pixels.len(), 64 * 32 * 4);
        assert_eq!(host.surface_rgba_fnv1a64(cpu_handle)?, Some(rgba.fnv1a64()));
        assert!(host.surface_wire_bytes(cpu_handle)?.is_none());

        let Some(bytes) = host.surface_wire_bytes(wire_handle)? else {
            return Err(KitError::DriverUnavailable);
        };
        assert!(validate_wire_v1(bytes).is_ok());
        assert!(host.surface_rgba(wire_handle)?.is_none());
        assert!(host.surface_rgba_pixels(wire_handle)?.is_none());
        assert!(host.surface_rgba_fnv1a64(wire_handle)?.is_none());
        Ok(())
    }

    #[test]
    fn host_renders_m3b_batch11_widgets_across_six_surfaces_with_seal() -> Result<(), KitError> {
        use std::collections::BTreeSet;

        use pn_core::{AriaMirrorBuilder, OverlayDispatcher, OverlayEntry, OverlayLayer, WidgetId};
        use pn_sbc::{RiskTier, SbcThemeId};
        use pn_widgets::{
            CopyableCodeChip, DualRangeSlider, HitMap, JsonTreeInspector, JsonTreeNode,
            JsonValueKind, LinkButton, LinkTargetKind, PaintContext, RenderContext,
            SafetyCapsuleCard, TransferItem, TransferList,
        };

        let mut host = PnKitHost::new()?;
        let specs = [
            (SurfaceKind::Desktop, 320u32, 240u32),
            (SurfaceKind::Web, 320, 240),
            (SurfaceKind::Mobile, 320, 240),
            (SurfaceKind::Tablet, 320, 240),
            (SurfaceKind::Tv10ft, 640, 360),
            (SurfaceKind::Sbc512MiB, 320, 240),
        ];
        let catalog_ids = [
            "controls.dual_range_slider",
            "controls.copyable_code_chip",
            "controls.link_button",
            "composites.transfer_list",
            "composites.json_tree_inspector",
        ];

        for (kind, w, h) in specs {
            let handle = host.create_surface(kind, w, h)?;
            for id in catalog_ids {
                assert!(host.catalog_spec(id).is_some(), "missing catalog id {id}");
                let _ = host.mount_catalog_widget(handle, id)?;
            }
            assert_eq!(host.widgets_on_surface(handle)?.len(), catalog_ids.len());

            let slider =
                DualRangeSlider::new(WidgetId(16001), "Latency", 0, 100, 15, 65, 5).with_unit("ms");
            let chip = CopyableCodeChip::new(WidgetId(16002), "Token", "sk-1234567890abcdef")
                .with_masked(true);
            let link = LinkButton::new(
                WidgetId(16003),
                "Docs",
                "https://prangri.dev/docs",
                LinkTargetKind::Docs,
            );
            let transfer = TransferList::new(
                WidgetId(16004),
                "Flags",
                vec![TransferItem::new(1, "SBC"), TransferItem::new(2, "Web")],
                vec![TransferItem::new(3, "TV")],
            );
            let mut inspector = JsonTreeInspector::new(
                WidgetId(16005),
                "Config",
                vec![
                    JsonTreeNode::container(1, None, 0, "prangri", JsonValueKind::Object, true),
                    JsonTreeNode::leaf(2, Some(0), 1, "catalog", JsonValueKind::Number, "73"),
                    JsonTreeNode::leaf(3, Some(0), 1, "idle", JsonValueKind::String, "0Hz"),
                ],
                16,
                48,
            );
            let card =
                SafetyCapsuleCard::new(16099, "Batch11 Gate", "Sealed 73/73", RiskTier::High, true);
            let mut overlays = OverlayDispatcher::new();
            overlays
                .push(OverlayEntry {
                    id: 16099,
                    layer: OverlayLayer::SafetyModal,
                    title: "Batch11 Gate".to_owned(),
                    bounds: Rect::new(8, 8, 220, 48),
                    traps_focus: true,
                })
                .map_err(|_| KitError::InvalidSurface)?;

            let render =
                RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 0);
            let mut list = SrxDisplayList::new();
            let mut glyph_buf = String::new();
            let mut shaped = Vec::new();
            let mut hit_map = HitMap::new();
            let mut aria = AriaMirrorBuilder::new();
            let expected_band2_ops = {
                let mut ctx = PaintContext::new(
                    &mut list,
                    &mut glyph_buf,
                    &mut shaped,
                    &mut hit_map,
                    Some(&mut aria),
                    &render,
                );
                slider
                    .paint(&mut ctx, Rect::new(8, 8, 220, 32))
                    .map_err(|_| KitError::InvalidSurface)?;
                chip.paint(&mut ctx, Rect::new(8, 44, 220, 28))
                    .map_err(|_| KitError::InvalidSurface)?;
                link.paint(&mut ctx, Rect::new(8, 76, 160, 24))
                    .map_err(|_| KitError::InvalidSurface)?;
                transfer
                    .paint(&mut ctx, Rect::new(8, 104, 280, 64))
                    .map_err(|_| KitError::InvalidSurface)?;
                inspector
                    .paint(&mut ctx, Rect::new(8, 172, 280, 56))
                    .map_err(|_| KitError::InvalidSurface)?;
                let ops_before_seal = ctx.op_count();
                let token = ctx
                    .begin_band2_pass(&overlays)
                    .map_err(|_| KitError::InvalidSurface)?;
                let _ = card
                    .paint_with_context(Rect::new(8, 8, 220, 48), &token, &mut ctx)
                    .map_err(|_| KitError::InvalidSurface)?;
                let band2_ops = ctx.op_count().saturating_sub(ops_before_seal);
                ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
                band2_ops
            };

            assert!(expected_band2_ops > 0);
            assert_eq!(
                list.band_counts()[RenderBand::Overlay as usize],
                expected_band2_ops
            );
            let mut seen = BTreeSet::new();
            for node in aria.finish().nodes {
                assert_ne!(node.id, 0);
                assert!(seen.insert(node.id), "duplicate ARIA node id {}", node.id);
            }

            let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
            assert_eq!(out.next_deadline_us, None);
            assert_eq!(out.ops_executed, list.len());
            if matches!(kind, SurfaceKind::Web) {
                let Some(wire) = host.surface_wire_bytes(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert!(validate_wire_v1(wire).is_ok());
            } else {
                assert!(host.surface_rgba_fnv1a64(handle)?.is_some());
                let Some(pixels) = host.surface_rgba_pixels(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
            }
            host.destroy_surface(handle)?;
        }
        assert_eq!(host.live_widget_count(), 0);
        assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
        Ok(())
    }

    #[test]
    fn host_exports_pn_assure_trusted_chrome_and_banners_across_six_surfaces()
    -> Result<(), KitError> {
        use crate::WidgetId;
        use crate::internal::{
            APCA_SAFETY_BANNER_FLOOR_LC, ASSURANCE_CARD_EXT_TAG, AssuranceBannerModel,
            AssuranceTone, OverlayDispatcher, OverlayEntry, OverlayLayer, RenderContext,
            TrustLayer, TrustedModalKind, clip_untrusted_rect_against_trusted, rects_intersect,
        };
        use pn_widgets::{HitMap, PaintContext};

        let trusted = [Rect::new(8, 8, 220, 64)];
        let overlapping = Rect::new(16, 16, 100, 40);
        let safe_slot = Rect::new(8, 80, 280, 48);
        assert_eq!(
            clip_untrusted_rect_against_trusted(overlapping, &trusted),
            None
        );
        assert!(rects_intersect(overlapping, trusted[0]));
        assert_eq!(
            clip_untrusted_rect_against_trusted(safe_slot, &trusted),
            Some(safe_slot)
        );
        assert_ne!(TrustLayer::TrustedChrome, TrustLayer::UntrustedSlot);
        assert_ne!(
            TrustedModalKind::ApprovalCard,
            TrustedModalKind::AirgapReceipt
        );

        assert!(
            AssuranceBannerModel::new(
                AssuranceTone::Blocked,
                "Gate",
                "Summary",
                Some("bad\x1b[31m"),
                true,
                true,
            )
            .is_err()
        );
        let banner = AssuranceBannerModel::new(
            AssuranceTone::ReviewNeeded,
            "Policy Gate",
            "Check tool scope",
            Some("mcp:tool/fs"),
            true,
            true,
        )
        .map_err(|_| KitError::DriverUnavailable)?;
        let legacy = AssuranceBannerModel::new(
            AssuranceTone::ReviewNeeded,
            "Policy Gate",
            "Check tool scope",
            Some("mcp:tool/fs"),
            true,
            false,
        )
        .map_err(|_| KitError::DriverUnavailable)?;
        assert!(!legacy.should_render());
        assert!(legacy.to_alert_banner(WidgetId(17001)).is_none());
        assert!(legacy.to_safety_capsule(17002).is_none());
        assert!(
            legacy
                .format_for_surface(SurfaceKind::Desktop.to_surface_profile())
                .is_none()
        );
        assert_eq!(ASSURANCE_CARD_EXT_TAG, 0x0008);
        assert!(
            banner.safety_banner_apca_lc(SbcThemeId::PrangriDark) >= APCA_SAFETY_BANNER_FLOOR_LC
        );

        let mut host = PnKitHost::new()?;
        let specs = [
            (SurfaceKind::Desktop, 320u32, 240u32),
            (SurfaceKind::Web, 320, 240),
            (SurfaceKind::Mobile, 320, 240),
            (SurfaceKind::Tablet, 320, 240),
            (SurfaceKind::Tv10ft, 640, 360),
            (SurfaceKind::Sbc512MiB, 320, 240),
        ];
        for (kind, w, h) in specs {
            assert!(
                banner
                    .format_for_surface(kind.to_surface_profile())
                    .is_some()
            );
            let Some(alert) = banner.to_alert_banner(WidgetId(17010)) else {
                return Err(KitError::DriverUnavailable);
            };
            let Some(capsule) = banner.to_safety_capsule(17011) else {
                return Err(KitError::DriverUnavailable);
            };
            assert_eq!(capsule.taint_origin_label(), Some("mcp:tool/fs"));

            let mut overlays = OverlayDispatcher::new();
            overlays
                .push(OverlayEntry {
                    id: 17011,
                    layer: OverlayLayer::SafetyModal,
                    title: "Policy Gate".to_owned(),
                    bounds: trusted[0],
                    traps_focus: true,
                })
                .map_err(|_| KitError::InvalidSurface)?;

            let render =
                RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 0);
            let mut list = SrxDisplayList::new();
            let mut glyph_buf = String::new();
            let mut shaped = Vec::new();
            let mut hit_map = HitMap::new();
            let expected_band2_ops = {
                let mut ctx = PaintContext::new(
                    &mut list,
                    &mut glyph_buf,
                    &mut shaped,
                    &mut hit_map,
                    None,
                    &render,
                );
                alert
                    .paint(&mut ctx, safe_slot)
                    .map_err(|_| KitError::InvalidSurface)?;
                let ops_before_seal = ctx.op_count();
                let token = ctx
                    .begin_band2_pass(&overlays)
                    .map_err(|_| KitError::InvalidSurface)?;
                let _ = capsule
                    .paint_with_context(trusted[0], &token, &mut ctx)
                    .map_err(|_| KitError::InvalidSurface)?;
                let band2_ops = ctx.op_count().saturating_sub(ops_before_seal);
                ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
                band2_ops
            };
            assert!(expected_band2_ops > 0);
            assert_eq!(
                list.band_counts()[RenderBand::Overlay as usize],
                expected_band2_ops
            );

            let handle = host.create_surface(kind, w, h)?;
            let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
            assert_eq!(out.next_deadline_us, None);
            assert_eq!(out.ops_executed, list.len());
            if matches!(kind, SurfaceKind::Web) {
                let Some(wire) = host.surface_wire_bytes(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert!(validate_wire_v1(wire).is_ok());
            } else {
                assert!(host.surface_rgba_fnv1a64(handle)?.is_some());
                let Some(pixels) = host.surface_rgba_pixels(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
            }
            host.destroy_surface(handle)?;
        }
        assert_eq!(host.live_widget_count(), 0);
        assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
        Ok(())
    }

    #[test]
    fn host_renders_m3b_batch12_widgets_across_six_surfaces_with_seal() -> Result<(), KitError> {
        use std::collections::BTreeSet;

        use pn_core::{AriaMirrorBuilder, OverlayDispatcher, OverlayEntry, OverlayLayer, WidgetId};
        use pn_sbc::{RiskTier, SbcThemeId};
        use pn_widgets::{
            BentoCard, BentoGrid, ComparisonMatrix, ComparisonRow, CtaBadge, GaugeMetric,
            GaugeTone, HitMap, IslandCtaCard, PaintContext, PipelineFlowDiagram, PipelineStage,
            RadialGaugeStrip, RenderContext, SafetyCapsuleCard,
        };

        let mut host = PnKitHost::new()?;
        let specs = [
            (SurfaceKind::Desktop, 640u32, 360u32),
            (SurfaceKind::Web, 640, 360),
            (SurfaceKind::Mobile, 360, 640),
            (SurfaceKind::Tablet, 768, 512),
            (SurfaceKind::Tv10ft, 1280, 720),
            (SurfaceKind::Sbc512MiB, 320, 240),
        ];
        let catalog_ids = [
            "controls.radial_gauge_strip",
            "composites.comparison_matrix",
            "composites.bento_grid",
            "composites.pipeline_flow_diagram",
            "composites.island_cta_card",
        ];

        for (kind, w, h) in specs {
            let handle = host.create_surface(kind, w, h)?;
            for id in catalog_ids {
                assert!(host.catalog_spec(id).is_some(), "missing catalog id {id}");
                let _ = host.mount_catalog_widget(handle, id)?;
            }
            assert_eq!(host.widgets_on_surface(handle)?.len(), catalog_ids.len());

            let inner_w = w.saturating_sub(16);
            let gauges = RadialGaugeStrip::new(
                WidgetId(18001),
                "Budgets",
                vec![
                    GaugeMetric::new(1, "100%", "Zero JS", "Pass", 100, GaugeTone::Ok),
                    GaugeMetric::new(2, "0 Hz", "Idle", "Pass", 100, GaugeTone::Accent),
                ],
            );
            let compare = ComparisonMatrix::new(
                WidgetId(18002),
                "Compare",
                "Legacy",
                "Prangri",
                vec![ComparisonRow::new(
                    1,
                    "RAM",
                    "180 MiB",
                    25,
                    "32 MiB",
                    95,
                    "-82%",
                    GaugeTone::Ok,
                )],
            )
            .with_evidence("Evidence", "Measured");
            let bento = BentoGrid::new(
                WidgetId(18003),
                "Pillars",
                vec![
                    BentoCard::new(1, 6, "Core", "Zero Deps", "Pure Rust", GaugeTone::Accent)
                        .with_href("https://prangri.dev/docs"),
                    BentoCard::new(2, 6, "Safety", "Band 2", "Sealed", GaugeTone::Ok)
                        .with_foot("PN-ASSURE"),
                ],
            );
            let flow = PipelineFlowDiagram::new(
                WidgetId(18004),
                "Pipeline",
                vec![
                    PipelineStage::new(1, "01", "Layout", "Flex", GaugeTone::Info),
                    PipelineStage::new(2, "02", "Paint", "Band 2", GaugeTone::Ok),
                ],
            );
            let cta = IslandCtaCard::new(
                WidgetId(18005),
                "Launch",
                "Prangri",
                "Six Surfaces",
                "Docs",
                "https://prangri.dev/docs",
            )
            .with_secondary("Repo", "/repo")
            .with_badges(vec![CtaBadge::new("Apache-2.0", GaugeTone::Ok)]);

            let card =
                SafetyCapsuleCard::new(18099, "Batch12 Gate", "Sealed 78/78", RiskTier::High, true);
            let mut overlays = OverlayDispatcher::new();
            overlays
                .push(OverlayEntry {
                    id: 18099,
                    layer: OverlayLayer::SafetyModal,
                    title: "Batch12 Gate".to_owned(),
                    bounds: Rect::new(8, 8, inner_w, 48),
                    traps_focus: true,
                })
                .map_err(|_| KitError::InvalidSurface)?;

            let render =
                RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 0);
            let mut list = SrxDisplayList::new();
            let mut glyph_buf = String::new();
            let mut shaped = Vec::new();
            let mut hit_map = HitMap::new();
            let mut aria = AriaMirrorBuilder::new();
            let expected_band2_ops = {
                let mut ctx = PaintContext::new(
                    &mut list,
                    &mut glyph_buf,
                    &mut shaped,
                    &mut hit_map,
                    Some(&mut aria),
                    &render,
                );
                gauges
                    .paint(&mut ctx, Rect::new(8, 8, inner_w, 40))
                    .map_err(|_| KitError::InvalidSurface)?;
                compare
                    .paint(&mut ctx, Rect::new(8, 52, inner_w, 56))
                    .map_err(|_| KitError::InvalidSurface)?;
                bento
                    .paint(&mut ctx, Rect::new(8, 112, inner_w, 44))
                    .map_err(|_| KitError::InvalidSurface)?;
                flow.paint(&mut ctx, Rect::new(8, 160, inner_w, 32))
                    .map_err(|_| KitError::InvalidSurface)?;
                cta.paint(&mut ctx, Rect::new(8, 196, inner_w, 36))
                    .map_err(|_| KitError::InvalidSurface)?;
                let ops_before_seal = ctx.op_count();
                let token = ctx
                    .begin_band2_pass(&overlays)
                    .map_err(|_| KitError::InvalidSurface)?;
                let _ = card
                    .paint_with_context(Rect::new(8, 8, inner_w, 48), &token, &mut ctx)
                    .map_err(|_| KitError::InvalidSurface)?;
                let band2_ops = ctx.op_count().saturating_sub(ops_before_seal);
                ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
                band2_ops
            };

            assert!(expected_band2_ops > 0);
            assert_eq!(
                list.band_counts()[RenderBand::Overlay as usize],
                expected_band2_ops
            );
            let mut seen = BTreeSet::new();
            for node in aria.finish().nodes {
                assert_ne!(node.id, 0);
                assert!(seen.insert(node.id), "duplicate ARIA node id {}", node.id);
            }

            let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
            assert_eq!(out.next_deadline_us, None);
            assert_eq!(out.ops_executed, list.len());
            if matches!(kind, SurfaceKind::Web) {
                let Some(wire) = host.surface_wire_bytes(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert!(validate_wire_v1(wire).is_ok());
            } else {
                assert!(host.surface_rgba_fnv1a64(handle)?.is_some());
                let Some(pixels) = host.surface_rgba_pixels(handle)? else {
                    return Err(KitError::DriverUnavailable);
                };
                assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
            }
            host.destroy_surface(handle)?;
        }
        assert_eq!(host.live_widget_count(), 0);
        assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
        Ok(())
    }

    #[test]
    fn kit_exports_canonical_zero_js_web_components_with_xss_and_scheme_guards() {
        use crate::internal::{
            NX_COMPONENTS_CSS, NxAccordionItem, NxBadge, NxBentoCard, NxCompare, NxCompareRow,
            NxFlow, NxFlowNode, NxGauge, NxIslandCta, NxPopover, NxStep, NxStepper, NxTone,
            render_accordion, render_bento, render_compare, render_flow, render_gauges,
            render_island_cta, render_popover, render_stepper,
        };

        assert!(!NX_COMPONENTS_CSS.is_empty());
        assert!(!NX_COMPONENTS_CSS.to_ascii_lowercase().contains("<script"));

        let xss = "<script>alert(1)</script>";
        let bad_href = "javascript:alert(1)";
        let badges = [NxBadge {
            label: "Apache-2.0",
            tone: NxTone::Ok,
        }];
        let steps = [
            NxStep {
                label: "1",
                eyebrow: "Plan",
                title: xss,
                body: "Pure Rust",
                code: Some("cargo test"),
                badges: &badges,
            },
            NxStep {
                label: "2",
                eyebrow: "Build",
                title: "Compile",
                body: "Zero JS",
                code: None,
                badges: &[],
            },
            NxStep {
                label: "3",
                eyebrow: "Ship",
                title: "Verify",
                body: "Sealed",
                code: None,
                badges: &[],
            },
        ];
        let stepper = render_stepper(&NxStepper {
            id: "s-1",
            aria_label: "Workflow",
            steps: &steps,
        });
        let rows = [NxCompareRow {
            metric: xss,
            baseline_label: "180 MiB",
            baseline_pct: 25,
            native_label: "32 MiB",
            native_pct: 95,
            delta: "-82%",
            tone: NxTone::Ok,
        }];
        let compare = render_compare(&NxCompare {
            id: "c-1",
            baseline_name: "Legacy",
            native_name: "Prangri",
            rows: &rows,
            evidence_summary: Some("Evidence"),
            evidence_body: Some(xss),
        });
        let bento = render_bento(&[NxBentoCard {
            span: 6,
            eyebrow: "UI",
            title: xss,
            body: "Body",
            foot: Some("Foot"),
            href: Some(bad_href),
            tone: Some(NxTone::Info),
        }]);
        let gauges = render_gauges(&[NxGauge {
            value: "100%",
            label: xss,
            status: "Measured",
            pct: 100,
            tone: NxTone::Ok,
            aria_label: "Budget",
        }]);
        let accordion = render_accordion(
            "faq",
            &[NxAccordionItem {
                question: xss,
                answer: xss,
                open: true,
            }],
        );
        let popover = render_popover(&NxPopover {
            id: "pop-1",
            trigger_label: "Proof",
            title: xss,
            body: xss,
            code: Some("allow()"),
            link_href: Some(bad_href),
            link_label: Some("Link"),
        });
        let cta = render_island_cta(&NxIslandCta {
            eyebrow: "Launch",
            title: xss,
            body: "Zero JS",
            primary_href: "https://prangri.dev/docs",
            primary_label: "Docs",
            secondary_href: Some(bad_href),
            secondary_label: Some("Blocked"),
            badges: &badges,
        });
        let flow_nodes = [
            NxFlowNode {
                id: "n1",
                eyebrow: "01",
                title: xss,
                sub: "Input",
                tone: NxTone::Info,
            },
            NxFlowNode {
                id: "n2",
                eyebrow: "02",
                title: "Layout",
                sub: "Flex",
                tone: NxTone::Accent,
            },
            NxFlowNode {
                id: "n3",
                eyebrow: "03",
                title: "Paint",
                sub: "Band 2",
                tone: NxTone::Warn,
            },
            NxFlowNode {
                id: "n4",
                eyebrow: "04",
                title: "Present",
                sub: "Six surfaces",
                tone: NxTone::Ok,
            },
        ];
        let flow = render_flow(&NxFlow {
            id: "f-1",
            aria_label: "Pipeline",
            nodes: &flow_nodes,
        });

        for (html, marker) in [
            (stepper, "nx-stepper"),
            (compare, "nx-compare"),
            (bento, "nx-bento"),
            (gauges, "nx-gauges"),
            (accordion, "nx-accordion"),
            (popover, "nx-pop-wrap"),
            (cta, "nx-island-cta"),
            (flow, "nx-flow-svg"),
        ] {
            let lower = html.to_ascii_lowercase();
            assert!(!html.is_empty(), "empty output for {marker}");
            assert!(html.contains(marker), "missing marker {marker}");
            assert!(!lower.contains("<script"), "unescaped <script> in {marker}");
            assert!(
                !lower.contains("javascript:"),
                "unblocked javascript: in {marker}"
            );
        }
    }

    #[test]
    fn m22_register_driver_rejects_oversized_dimensions_and_zero_scale_or_refresh()
    -> Result<(), KitError> {
        let mut host = PnKitHost::new()?;
        for (w, h, scale, refresh) in [
            (MAX_SURFACE_WIDTH + 1, 240, 256, 60 * 256),
            (320, MAX_SURFACE_HEIGHT + 1, 256, 60 * 256),
            (320, 240, 0, 60 * 256),
            (320, 240, 256, 0),
        ] {
            let driver = MockCustomDriver {
                caps: SurfaceCapabilities {
                    kind: SurfaceKind::Desktop,
                    max_width_px: w,
                    max_height_px: h,
                    scale_q8: scale,
                    refresh_hz_q8: refresh,
                    supports_sdf_aa: true,
                    supports_native_fonts: false,
                    supports_shadows: true,
                    safe_insets_px: [0; 4],
                },
                last_ops: 0,
                last_polarity: None,
            };
            assert_eq!(
                host.register_driver(Box::new(driver)),
                Err(KitError::InvalidSurface),
                "expected InvalidSurface for w={w} h={h} scale={scale} refresh={refresh}"
            );
        }
        Ok(())
    }
}
