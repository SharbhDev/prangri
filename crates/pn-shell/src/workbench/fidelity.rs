//! Fidelity, theme, and adaptive morph controls.

#[cfg(doc)]
use pn_core::MorphPolicyEngine;
use pn_core::{
    Bps, DEFAULT_REFRESH_MHZ, DirtyReason, EffectIntent, FidelityControlState,
    FidelityEffectIntent, FidelityMode, FidelityPressureEvent, FidelityProfile, GpuBackend,
    HostCapabilitySnapshot, OverlayEntry, OverlayError, OverlayLayer, Rect, TierRange,
    UiTelemetryEvent, UiTelemetrySink,
    graphics::{
        ClampReason as GraphicsClampReason, EffectiveGraphicsState, GraphicsConfig,
        SurfaceBackdropCap, resolve_effective_graphics,
    },
    sanitize_bounded_ui_text,
};
use pn_render::PacingMode;
use pn_sbc::SbcThemeId;

use super::{FIDELITY_POPOVER_OVERLAY_ID, PrangriWorkbench, kernel_snapshot_for_theme};

impl PrangriWorkbench {
    /// Returns the active [`FidelityControlState`] from the allocation-free kernel.
    #[must_use]
    pub fn fidelity_state(&self) -> FidelityControlState {
        self.fidelity_kernel.state()
    }

    /// Returns the resolved [`FidelityEffectIntent`] from the allocation-free kernel.
    #[must_use]
    pub fn fidelity_effect_intent(&self) -> FidelityEffectIntent {
        self.fidelity_kernel.effect_intent()
    }

    /// Sets the requested [`FidelityMode`] (`Auto` or `Pinned(tier)`) and marks overlays dirty.
    pub fn set_fidelity_mode(&mut self, mode: FidelityMode, now_ms: u64) -> FidelityControlState {
        let state = self.fidelity_kernel.set_mode(mode, now_ms);
        self.chrome_dirty = true;
        self.overlay_dirty = true;
        state
    }

    /// Applies an external pressure update with bounded sanitization and `K-INV-12` scrubbing.
    pub fn apply_external_pressure(
        &mut self,
        event: FidelityPressureEvent,
        note: &str,
        now_ms: u64,
    ) -> FidelityControlState {
        let state = self.fidelity_kernel.apply_external_pressure(event, now_ms);
        self.telemetry.record(UiTelemetryEvent {
            backend: GpuBackend::Cpu,
            adapter_name: "fidelity-pressure".to_owned(),
            is_software_fallback: event.software_fallback,
            device_lost_events: 0,
            web_gpu_fallback_reason: None,
            frame_p99_us: state.ewma_p95_us.min(u64::from(u32::MAX)) as u32,
            untouched_pane_repaints: 0,
            timestamp_ms: now_ms,
            is_startup: false,
            note: sanitize_bounded_ui_text(note, pn_core::telemetry::MAX_TELEMETRY_TEXT_BYTES),
            backdrop_cap: None,
            presentation_regime: None,
            graphics_clamp_reason: None,
        });
        self.chrome_dirty = true;
        self.overlay_dirty = true;
        state
    }

    /// Switches the workbench theme and synchronizes OLED/high-contrast fidelity clamps.
    pub fn set_theme(&mut self, theme: SbcThemeId, now_ms: u64) {
        self.theme = theme;
        self.morph_snapshot.high_contrast = theme.is_high_contrast();
        self.morph_snapshot.true_black_oled = theme == SbcThemeId::ShunyaDark;
        self.last_morph_intent =
            self.morph_engine
                .evaluate(&self.morph_snapshot, &self.morph_slider, &[], now_ms);
        let snap = kernel_snapshot_for_theme(theme, TierRange::DESKTOP_HW);
        let _ = self.fidelity_kernel.update_snapshot(snap, now_ms);
        let _ = self.resolve_graphics_policy(
            self.graphics_config,
            self.effective_graphics.backdrop_cap,
            self.graphics_refresh_hz,
            self.graphics_is_fullscreen,
            self.graphics_host_min_opacity,
            now_ms,
        );
        self.telemetry.record_dirty_source(DirtyReason::Theme, 0);
        self.chrome_dirty = true;
        self.overlay_dirty = true;
    }

    /// Returns the active resolved [`EffectiveGraphicsState`] for `Gfx-M1`.
    #[must_use]
    pub const fn effective_graphics(&self) -> EffectiveGraphicsState {
        self.effective_graphics
    }

    /// Resolves `Gfx-M1` graphics policy against active theme locks and records clamped faults.
    pub fn resolve_graphics_policy(
        &mut self,
        req: GraphicsConfig,
        cap: SurfaceBackdropCap,
        refresh_hz: u16,
        is_fullscreen: bool,
        host_min_opacity: Option<Bps>,
        now_ms: u64,
    ) -> EffectiveGraphicsState {
        self.graphics_config = req;
        self.graphics_refresh_hz = refresh_hz;
        self.graphics_is_fullscreen = is_fullscreen;
        self.graphics_host_min_opacity = host_min_opacity;
        let state = resolve_effective_graphics(
            req,
            cap,
            refresh_hz,
            is_fullscreen,
            self.theme.is_high_contrast(),
            self.theme == SbcThemeId::ShunyaDark,
            host_min_opacity,
        );
        let clamped_value = req.chrome_opacity != state.chrome_opacity
            || req.content_opacity != state.content_opacity;
        if clamped_value && state.clamp_reason != GraphicsClampReason::None {
            self.telemetry.record(UiTelemetryEvent {
                backend: GpuBackend::Cpu,
                adapter_name: "graphics-policy".to_owned(),
                is_software_fallback: false,
                device_lost_events: 0,
                web_gpu_fallback_reason: None,
                frame_p99_us: 0,
                untouched_pane_repaints: 0,
                timestamp_ms: now_ms,
                is_startup: false,
                note: format!("graphics clamp: {:?}", state.clamp_reason),
                backdrop_cap: Some(state.backdrop_cap),
                presentation_regime: Some(state.regime),
                graphics_clamp_reason: Some(state.clamp_reason),
            });
        }
        self.effective_graphics = state;
        self.chrome_dirty = true;
        state
    }

    /// Opens the accessible fidelity slider popover inside `OverlayLayer::ContextMenu`.
    pub fn open_fidelity_popover(&mut self, bounds: Rect) -> Result<(), OverlayError> {
        let _ = self.overlays.dismiss(FIDELITY_POPOVER_OVERLAY_ID);
        self.overlays.push(OverlayEntry {
            id: FIDELITY_POPOVER_OVERLAY_ID,
            layer: OverlayLayer::ContextMenu,
            title: "Visual Fidelity".to_owned(),
            bounds,
            traps_focus: false,
        })?;
        self.fidelity_popover_open = true;
        self.telemetry
            .record_dirty_source(DirtyReason::Overlay, FIDELITY_POPOVER_OVERLAY_ID);
        self.overlay_dirty = true;
        Ok(())
    }

    /// Closes the fidelity slider popover if open.
    pub fn close_fidelity_popover(&mut self) -> bool {
        let removed = self.overlays.dismiss(FIDELITY_POPOVER_OVERLAY_ID).is_some();
        self.fidelity_popover_open = false;
        if removed {
            self.overlay_dirty = true;
        }
        removed
    }

    /// Returns the active [`FidelityProfile`] evaluated by [`MorphPolicyEngine`].
    #[must_use]
    pub const fn morph_profile(&self) -> FidelityProfile {
        self.morph_engine.active_profile()
    }

    /// Returns the most recently evaluated adaptive fidelity [`EffectIntent`].
    #[must_use]
    pub const fn morph_intent(&self) -> EffectIntent {
        self.last_morph_intent
    }

    /// Updates the Morph Level Slider and synchronizes `FramePacer` to native VRR.
    pub fn set_morph_level(&mut self, auto: bool, level_pct: u8, now_ms: u64) -> EffectIntent {
        let clamped_pct = level_pct.min(100);
        if self.morph_slider.auto != auto || self.morph_slider.level_pct != clamped_pct {
            self.morph_slider.auto = auto;
            self.morph_slider.level_pct = clamped_pct;
            self.morph_slider.preferred_profile = None;
            self.morph_engine.reset_backoff();
        }
        let intent =
            self.morph_engine
                .evaluate(&self.morph_snapshot, &self.morph_slider, &[], now_ms);
        self.morph_slider.active_profile = intent.profile;
        self.last_morph_intent = intent;
        let refresh_mhz = if self.morph_snapshot.display_refresh_mhz == 0 {
            DEFAULT_REFRESH_MHZ
        } else {
            self.morph_snapshot.display_refresh_mhz
        };
        self.pacer
            .set_mode(PacingMode::InteractiveNative { refresh_mhz });
        self.chrome_dirty = true;
        intent
    }

    /// Updates the host capability snapshot and synchronizes `FramePacer` to native VRR.
    pub fn update_morph_snapshot(
        &mut self,
        snapshot: HostCapabilitySnapshot,
        now_ms: u64,
    ) -> EffectIntent {
        self.morph_snapshot = snapshot;
        self.morph_engine.reset_backoff();
        let intent =
            self.morph_engine
                .evaluate(&self.morph_snapshot, &self.morph_slider, &[], now_ms);
        self.morph_slider.active_profile = intent.profile;
        self.last_morph_intent = intent;
        let refresh_mhz = if self.morph_snapshot.display_refresh_mhz == 0 {
            DEFAULT_REFRESH_MHZ
        } else {
            self.morph_snapshot.display_refresh_mhz
        };
        self.pacer
            .set_mode(PacingMode::InteractiveNative { refresh_mhz });
        self.chrome_dirty = true;
        intent
    }
}
