//! Fidelity, theme, and adaptive morph controls.

use pn_core::{
    Bps, DEFAULT_REFRESH_MHZ, DirtyReason, EffectIntent, FidelityControlState,
    FidelityEffectIntent, FidelityMode, FidelityPressureEvent, FidelityProfile, GpuBackend,
    HostCapabilitySnapshot, MorphPolicyEngine, OverlayEntry, OverlayError, OverlayLayer, Rect,
    ShaderPassId, TierRange, UiTelemetryEvent, UiTelemetrySink,
    graphics::{
        ClampReason as GraphicsClampReason, EffectiveGraphicsState, GraphicsConfig,
        SurfaceBackdropCap, resolve_effective_graphics,
    },
    sanitize_bounded_ui_text,
    sentinel::{BootSentinelState, SentinelStatus},
    shader_pack::{
        ShaderPackError, ShaderPackManifestView, ShaderProfileTier, parse_envelope_v1_metadata,
    },
};
use pn_render::PacingMode;
use pn_render::optical::{OffscreenPool, RenderGraphPlan, VramAccounting};
use pn_sbc::SbcThemeId;

use super::{FIDELITY_POPOVER_OVERLAY_ID, PrangriWorkbench, kernel_snapshot_for_theme};

#[derive(Clone, Debug, Default)]
pub(super) struct RenderGraphRequest {
    sealed: bool,
    background: bool,
    blur: bool,
}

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

    fn clamp_fidelity_and_morph_to_flat(&mut self, now_ms: u64) -> FidelityControlState {
        let state = self
            .fidelity_kernel
            .set_mode(FidelityMode::Pinned(FidelityProfile::Flat), now_ms);
        self.morph_slider.auto = false;
        self.morph_slider.level_pct = 0;
        self.morph_slider.preferred_profile = Some(FidelityProfile::Flat);
        self.morph_slider.active_profile = FidelityProfile::Flat;
        self.morph_slider.clamped_ceiling = Some(FidelityProfile::Flat);
        self.morph_engine =
            MorphPolicyEngine::new(TierRange::new(FidelityProfile::Flat, FidelityProfile::Flat));
        let intent =
            self.morph_engine
                .evaluate(&self.morph_snapshot, &self.morph_slider, &[], now_ms);
        self.last_morph_intent = EffectIntent {
            profile: FidelityProfile::Flat,
            effect_mix_bps: FidelityProfile::Flat.default_effect_mix_bps(),
            blur_enabled: false,
            shadow_enabled: false,
            motion_horizon_ms: 0,
            shader_pass: ShaderPassId::None,
            color_space: intent.color_space,
        };
        state
    }

    /// Sets the requested [`FidelityMode`] (`Auto` or `Pinned(tier)`) and marks overlays dirty.
    ///
    /// Keeps [`FidelityMode::Pinned(FidelityProfile::Flat)`] latched while quarantined.
    pub fn set_fidelity_mode(&mut self, mode: FidelityMode, now_ms: u64) -> FidelityControlState {
        let effective_mode = if self.boot_sentinel.is_quarantined() {
            FidelityMode::Pinned(FidelityProfile::Flat)
        } else {
            mode
        };
        let state = self.fidelity_kernel.set_mode(effective_mode, now_ms);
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
        if self.boot_sentinel.is_quarantined() {
            let _ = self.clamp_fidelity_and_morph_to_flat(now_ms);
        } else {
            self.last_morph_intent =
                self.morph_engine
                    .evaluate(&self.morph_snapshot, &self.morph_slider, &[], now_ms);
        }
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
        if self.graphics_refresh_hz != refresh_hz {
            self.graphics_refresh_hz = refresh_hz;
            self.refresh_render_graph();
        }
        self.graphics_is_fullscreen = is_fullscreen;
        self.graphics_host_min_opacity = host_min_opacity;
        if self.boot_sentinel.is_quarantined() {
            self.graphics_config = GraphicsConfig::default();
            let state = resolve_effective_graphics(
                self.graphics_config,
                SurfaceBackdropCap::OpaqueOnly,
                refresh_hz,
                is_fullscreen,
                self.theme.is_high_contrast(),
                self.theme == SbcThemeId::ShunyaDark,
                host_min_opacity,
            );
            self.effective_graphics = state;
            self.chrome_dirty = true;
            return state;
        }
        self.graphics_config = req;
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
    ///
    /// Keeps adaptive morph clamped to `Flat` while quarantined.
    pub fn set_morph_level(&mut self, auto: bool, level_pct: u8, now_ms: u64) -> EffectIntent {
        if self.boot_sentinel.is_quarantined() {
            let _ = self.clamp_fidelity_and_morph_to_flat(now_ms);
            self.chrome_dirty = true;
            self.overlay_dirty = true;
            return self.last_morph_intent;
        }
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
    ///
    /// Keeps adaptive morph clamped to `Flat` while quarantined.
    pub fn update_morph_snapshot(
        &mut self,
        snapshot: HostCapabilitySnapshot,
        now_ms: u64,
    ) -> EffectIntent {
        self.morph_snapshot = snapshot;
        if self.boot_sentinel.is_quarantined() {
            let _ = self.clamp_fidelity_and_morph_to_flat(now_ms);
            self.chrome_dirty = true;
            self.overlay_dirty = true;
            return self.last_morph_intent;
        }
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

    /// Initializes the `graphics-boot-sentinel.v1` state machine on startup.
    ///
    /// Ignores `prev` and keeps quarantine latched if quarantine is already active.
    /// Returns `true` when prior crash recovery latches quarantine mode.
    pub fn init_graphics_boot_sentinel(
        &mut self,
        prev: Option<SentinelStatus>,
        now_ms: u64,
    ) -> bool {
        self.boot_sentinel_initialized = true;
        let quarantined = if self.boot_sentinel.is_quarantined() {
            true
        } else {
            let (state, q) = BootSentinelState::on_startup(prev);
            self.boot_sentinel = state;
            q
        };
        if quarantined {
            let _ = self.clamp_fidelity_and_morph_to_flat(now_ms);
            self.active_shader_manifest = None;
            self.graphics_config = GraphicsConfig::default();
            self.effective_graphics = resolve_effective_graphics(
                self.graphics_config,
                SurfaceBackdropCap::OpaqueOnly,
                self.graphics_refresh_hz,
                self.graphics_is_fullscreen,
                self.theme.is_high_contrast(),
                self.theme == SbcThemeId::ShunyaDark,
                self.graphics_host_min_opacity,
            );
            self.render_graph_request.background = false;
            self.render_graph_request.blur = false;
            self.refresh_render_graph();
            self.telemetry.record(UiTelemetryEvent {
                backend: GpuBackend::Cpu,
                adapter_name: "graphics-boot-sentinel".to_owned(),
                is_software_fallback: true,
                device_lost_events: 0,
                web_gpu_fallback_reason: None,
                frame_p99_us: 0,
                untouched_pane_repaints: 0,
                timestamp_ms: now_ms,
                is_startup: false,
                note: "graphics-boot-sentinel fault".to_owned(),
                backdrop_cap: Some(self.effective_graphics.backdrop_cap),
                presentation_regime: Some(self.effective_graphics.regime),
                graphics_clamp_reason: Some(self.effective_graphics.clamp_reason),
            });
            self.chrome_dirty = true;
            self.overlay_dirty = true;
        }
        quarantined
    }

    /// Disarms the boot sentinel after Frame-0 fence completion.
    pub fn on_frame0_fence_complete(&mut self) {
        self.boot_sentinel.on_frame0_fence_complete();
    }

    /// Disarms the boot sentinel during clean shutdown.
    pub fn on_clean_exit_sentinel(&mut self) {
        self.boot_sentinel.on_clean_exit();
    }

    /// Clears boot sentinel quarantine after explicit user recovery.
    pub fn reset_graphics_quarantine(&mut self) {
        let was_quarantined = self.boot_sentinel.is_quarantined();
        self.boot_sentinel.reset_quarantine();
        if was_quarantined {
            self.morph_engine = MorphPolicyEngine::new(TierRange::new(
                FidelityProfile::Flat,
                FidelityProfile::Optical,
            ));
            self.morph_slider.clamped_ceiling = None;
        }
        self.chrome_dirty = true;
        self.overlay_dirty = true;
    }

    /// Returns the active [`SentinelStatus`].
    #[must_use]
    pub const fn boot_sentinel_status(&self) -> SentinelStatus {
        self.boot_sentinel.status()
    }

    /// Returns the sealed plan while any safety dialog is visible.
    #[must_use]
    pub fn active_render_graph(&self) -> &RenderGraphPlan {
        // Use the same live condition as the Band 2 paint pass. Modal changes
        // must take effect even when the host does not request a new plan.
        if self.overlays.has_active_unminimized_safety_modal() {
            &self.sealed_render_graph
        } else {
            &self.host_render_graph
        }
    }

    /// Returns the installed shader pack manifest view, if any.
    #[must_use]
    pub const fn active_shader_manifest(&self) -> Option<&ShaderPackManifestView> {
        self.active_shader_manifest.as_ref()
    }

    /// Rebuilds the five-pass `Gfx-M2` render graph with quarantine and manifest guards.
    pub fn rebuild_render_graph(
        &mut self,
        sealed_safety_active: bool,
        allow_bg_shader: bool,
        allow_chrome_blur: bool,
    ) -> &RenderGraphPlan {
        let enabled = !self.boot_sentinel.is_quarantined();
        self.render_graph_request = RenderGraphRequest {
            sealed: sealed_safety_active,
            background: allow_bg_shader && enabled,
            blur: allow_chrome_blur && enabled,
        };
        self.refresh_render_graph();
        self.active_render_graph()
    }

    fn refresh_render_graph(&mut self) {
        let request = &self.render_graph_request;
        self.host_render_graph = RenderGraphPlan::build(
            request.sealed,
            self.graphics_refresh_hz,
            request.background
                && self
                    .active_shader_manifest
                    .as_ref()
                    .is_some_and(|manifest| manifest.profile_tier == ShaderProfileTier::Layer0BgV1),
            request.blur,
        );
        self.sealed_render_graph =
            RenderGraphPlan::build(true, self.graphics_refresh_hz, false, false);
    }

    /// Returns split reclaimable offscreen and fixed swapchain VRAM accounting.
    #[must_use]
    pub const fn vram_accounting(&self) -> VramAccounting {
        self.offscreen_pool.accounting(self.fixed_swapchain_bytes)
    }

    /// Borrows the workbench [`OffscreenPool`] for read-only inspection.
    #[must_use]
    pub const fn offscreen_pool(&self) -> &OffscreenPool {
        &self.offscreen_pool
    }

    /// Mutably borrows the workbench [`OffscreenPool`] for target lifecycle updates.
    pub fn offscreen_pool_mut(&mut self) -> &mut OffscreenPool {
        &mut self.offscreen_pool
    }

    /// Handles external GPU yield by deferring pending fences and reclaiming completed ones.
    ///
    /// Returns `(freed_bytes, updated_accounting)`.
    pub fn handle_external_yield(&mut self, completed_fence_ids: &[u64]) -> (u64, VramAccounting) {
        let _ = self.offscreen_pool.on_fence_timeout();
        let freed = self.offscreen_pool.reclaim_completed(completed_fence_ids);
        let accounting = self.offscreen_pool.accounting(self.fixed_swapchain_bytes);
        (freed, accounting)
    }

    /// Validates and installs an `EnvelopeV1` shader pack manifest.
    ///
    /// Fails closed before [`Self::init_graphics_boot_sentinel`] runs or while quarantined.
    pub fn install_shader_manifest_json(
        &mut self,
        json: &str,
    ) -> Result<&ShaderPackManifestView, ShaderPackError> {
        if !self.boot_sentinel_initialized || self.boot_sentinel.is_quarantined() {
            return Err(ShaderPackError::BootSentinelQuarantined);
        }
        let manifest = parse_envelope_v1_metadata(json)?;
        self.active_shader_manifest = Some(manifest);
        self.refresh_render_graph();
        self.chrome_dirty = true;
        self.active_shader_manifest
            .as_ref()
            .ok_or(ShaderPackError::MissingField("active_shader_manifest"))
    }
}
