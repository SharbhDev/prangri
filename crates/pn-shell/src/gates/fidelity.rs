//! Adaptive fidelity probe plus the `G17` and `G18` gates.

use pn_core::{
    A11yNodeSpec, A11yRole, DisplayOp, EffectiveBackdropPresentation, FidelityAdapterKind,
    FidelityClampMask, FidelityHostSnapshot, FidelityMode, FidelityPolicyKernel,
    FidelityPressureEvent, FidelityProbeHealthMap, FidelityProfile, HostPolicyCeiling, Rect,
    RefreshRate, RenderBackend, RenderBand, RingTelemetrySink, SCRIM_OPAQUE_SNAP_THRESHOLD_BPS,
    SrxDisplayList, THEME_COUNT, THEME_SCRIM_MIN_BPS, TierRange, canonical_golden_vectors_yaml,
    canonical_minimal_chrome_vectors_yaml, theme_scrim_min_bps, validate_node_spec,
};
use pn_platform::GpuRecoveryController;
use pn_render::{FramePacer, PacingMode, SoftwareCompositor, WebGpuFailoverMachine};
use pn_sbc::{
    ALL_THEMES, APCA_LC_CODE_MIN, APCA_LC_HC_MIN, RiskTier, SbcThemeId, WorkspaceKind, apca_lc,
    theme_swatches,
};
use pn_web::{BrowserCapabilities, WebSessionState, WebSurfaceHost};
use pn_widgets::{DensityProfile, FidelityControlWidget, SafetyCapsuleCard};

use crate::workbench::PrangriWorkbench;

use super::GateResult;
use super::json::push_json_escaped;

/// Emits the deterministic headless adaptive fidelity probe payload in RFC 8259 JSON.
#[must_use]
pub fn morph_probe_json() -> String {
    let snap = FidelityHostSnapshot {
        surface_range: TierRange::DESKTOP_HW,
        refresh_rate: RefreshRate::from_hz(60),
        adapter_kind: FidelityAdapterKind::HardwareDiscrete,
        probe_health: FidelityProbeHealthMap::headless_unsupported(),
        ..FidelityHostSnapshot::default()
    };
    let engine = FidelityPolicyKernel::new(snap, 0);
    let state = engine.state();
    let mut out = String::with_capacity(256);
    out.push_str("{\"source\":\"");
    push_json_escaped(&mut out, "headless-simulated");
    out.push_str("\",\"version\":\"");
    push_json_escaped(&mut out, env!("CARGO_PKG_VERSION"));
    out.push_str("\",\"effective\":\"");
    push_json_escaped(&mut out, &format!("F{}", state.effective.as_u8()));
    out.push_str("\",\"requested\":\"");
    push_json_escaped(&mut out, &format!("F{}", state.requested.as_u8()));
    out.push_str("\",\"clamp_mask\":\"");
    push_json_escaped(&mut out, &format!("0x{:04x}", state.clamp_mask.bits()));
    let card_r = state.effective.card_radius_px();
    let ctrl_r = state.effective.control_radius_px();
    let inner_r = state.effective.inner_radius_px();
    let badge_r = state.effective.badge_radius_px();
    let _ = std::fmt::Write::write_fmt(
        &mut out,
        format_args!(
            "\",\"refresh_mhz\":{},\"theme_count\":{THEME_COUNT},\"radii_px\":{{\"card\":{card_r},\"control\":{ctrl_r},\"inner\":{inner_r},\"badge\":{badge_r}}},\"probe_health\":{{\"gpu\":\"unsupported\",\"display\":\"unsupported\",\"power\":\"unsupported\",\"thermal\":\"unsupported\",\"memory\":\"unsupported\"}}}}",
            snap.refresh_rate.millihertz()
        ),
    );
    out
}

pub(super) fn gate_g17_adaptive_fidelity() -> GateResult {
    let yaml_ok = canonical_golden_vectors_yaml()
        == include_str!("../../../pn-core/tests/fixtures/morph_golden_vectors.yaml")
        && canonical_minimal_chrome_vectors_yaml()
            == include_str!("../../../pn-core/tests/fixtures/minimal_chrome_vectors.yaml");
    let rate_ok = RefreshRate::from_millihertz(0).millihertz() == 60_000
        && RefreshRate::from_hz(480).interval_ns() == 2_083_333
        && RefreshRate::from_hz(1_000).interval_ns() == 1_000_000;

    let mut pacer = FramePacer::new(PacingMode::InteractiveNative {
        refresh_mhz: 480_000,
    });
    pacer.record_present_ns(10_000_000_000);
    let regressed_ok = pacer.next_deadline_ns(100, true) == Some(100)
        && pacer.next_deadline_ns(100, false).is_none();
    pacer.set_mode(PacingMode::Dormant0Hz);
    let dormant_ok = pacer.idle_timers() == 0 && pacer.next_deadline_ns(1_000, true).is_none();

    let snap_1k = FidelityHostSnapshot {
        refresh_rate: RefreshRate::from_hz(1_000),
        ..FidelityHostSnapshot::default()
    };
    let mut eng_1k = FidelityPolicyKernel::new(snap_1k, 0);
    for ms in 1u64..=750 {
        let _ = eng_1k.record_frame(1_000, ms);
    }
    let hist_ok = eng_1k.state().effective == FidelityProfile::F5
        && eng_1k.ewma_p95_us() >= 1_000
        && eng_1k.ewma_p95_us() <= 1_100;

    let mut eng_pol = FidelityPolicyKernel::new(FidelityHostSnapshot::default(), 1_000);
    let pol_st = eng_pol.apply_external_pressure(
        FidelityPressureEvent {
            host_ceiling: Some(HostPolicyCeiling {
                max_tier: FidelityProfile::F3,
                domain_id: 1,
                reason_code: 42,
            }),
            pressure_active: true,
            ..FidelityPressureEvent::default()
        },
        1_010,
    );
    let policy_ok = pol_st.effective == FidelityProfile::F3
        && pol_st.clamp_mask.contains(FidelityClampMask::HOST_POLICY)
        && pol_st.oscillation_level == 0
        && !pol_st.session_latched;

    let mut recovery = GpuRecoveryController::new("g17", pn_core::GpuBackend::Vulkan);
    let mut sink = RingTelemetrySink::default();
    let caps = pn_platform::HostCapabilities {
        has_display: true,
        has_tty: true,
        software_fallback_ok: true,
        is_windows: false,
    };
    let _ = recovery.on_device_lost(100, caps, &mut sink);
    let _ = recovery.on_device_lost(200, caps, &mut sink);
    let _ = recovery.on_device_lost(300, caps, &mut sink);
    let mut failover = WebGpuFailoverMachine::new();
    failover.force_canvas2d(100, &mut sink);
    let sw_ok = recovery.software_fallback_clamp_mask() == FidelityClampMask::SOFTWARE_BACKEND
        && failover.software_fallback_clamp_mask() == FidelityClampMask::SOFTWARE_BACKEND;

    let widget =
        FidelityControlWidget::new(1701, "Visual Fidelity", pol_st, DensityProfile::Compact);
    let a11y_ok = validate_node_spec(&widget) && widget.a11y_role() == A11yRole::Slider;

    let probe = morph_probe_json();
    let probe_ok = probe.contains("\"source\":\"headless-simulated\"")
        && probe.contains("\"gpu\":\"unsupported\"")
        && probe.contains("\"effective\":\"F3\"")
        && probe.contains("\"radii_px\":{\"card\":12,\"control\":10,\"inner\":7,\"badge\":6}");

    let gfx_m1_regime_ok = {
        let req = pn_core::graphics::GraphicsConfig {
            chrome_opacity: pn_core::Bps::new(8_500),
            content_opacity: pn_core::Bps::OPAQUE,
            ..pn_core::graphics::GraphicsConfig::default()
        };
        let high_hz = pn_core::graphics::resolve_effective_graphics(
            req,
            pn_core::graphics::SurfaceBackdropCap::MacVibrancy,
            240,
            false,
            false,
            false,
            None,
        );
        let x11 = pn_core::graphics::resolve_effective_graphics(
            req,
            pn_core::graphics::SurfaceBackdropCap::OpaqueOnly,
            60,
            false,
            false,
            false,
            None,
        );
        high_hz.regime == pn_core::graphics::PresentationRegime::DirectScanout
            && high_hz.clamp_reason == pn_core::graphics::ClampReason::HighRefreshDirectScanout
            && x11.regime == pn_core::graphics::PresentationRegime::DirectScanout
            && x11.clamp_reason == pn_core::graphics::ClampReason::UnsupportedCompositor
    };

    GateResult {
        id: "G17-adaptive-fidelity",
        passed: yaml_ok
            && rate_ok
            && regressed_ok
            && dormant_ok
            && hist_ok
            && policy_ok
            && sw_ok
            && a11y_ok
            && probe_ok
            && gfx_m1_regime_ok,
        detail: "20 YAML vectors, 1-1000Hz VRR, 0Hz idle, 1000Hz EWMA, HostPolicyCeiling, SOFTWARE_BACKEND<=F1, Slider, morph-probe, Gfx-M1 Two-Regime verified".to_owned(),
    }
}

fn gate_srgb_to_linear(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn gate_linear_to_srgb(v: f64) -> u8 {
    let clamped = v.clamp(0.0, 1.0);
    let s = if clamped <= 0.003_130_8 {
        clamped * 12.92
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

fn gate_scrim_passes_apca(id: SbcThemeId, bps: u16) -> bool {
    let sw = theme_swatches(id);
    let fg = (
        ((sw.fg_primary >> 16) & 0xFF) as u8,
        ((sw.fg_primary >> 8) & 0xFF) as u8,
        (sw.fg_primary & 0xFF) as u8,
    );
    let target_lc = if id.is_high_contrast() {
        APCA_LC_HC_MIN
    } else {
        APCA_LC_CODE_MIN
    };
    let alpha = f64::from(bps) / 10_000.0;
    for surface_argb in [sw.bg_canvas, sw.bg_recessed] {
        let s = (
            ((surface_argb >> 16) & 0xFF) as u8,
            ((surface_argb >> 8) & 0xFF) as u8,
            (surface_argb & 0xFF) as u8,
        );
        for bg in [(0u8, 0u8, 0u8), (255u8, 255u8, 255u8)] {
            let lin = (
                gate_linear_to_srgb(
                    gate_srgb_to_linear(s.0) * alpha + gate_srgb_to_linear(bg.0) * (1.0 - alpha),
                ),
                gate_linear_to_srgb(
                    gate_srgb_to_linear(s.1) * alpha + gate_srgb_to_linear(bg.1) * (1.0 - alpha),
                ),
                gate_linear_to_srgb(
                    gate_srgb_to_linear(s.2) * alpha + gate_srgb_to_linear(bg.2) * (1.0 - alpha),
                ),
            );
            let srgb = (
                (f64::from(s.0) * alpha + f64::from(bg.0) * (1.0 - alpha))
                    .round()
                    .clamp(0.0, 255.0) as u8,
                (f64::from(s.1) * alpha + f64::from(bg.1) * (1.0 - alpha))
                    .round()
                    .clamp(0.0, 255.0) as u8,
                (f64::from(s.2) * alpha + f64::from(bg.2) * (1.0 - alpha))
                    .round()
                    .clamp(0.0, 255.0) as u8,
            );
            for blended in [lin, srgb] {
                let lc = apca_lc(fg, blended);
                let pol_ok = if id.is_dark() { lc < 0.0 } else { lc > 0.0 };
                if !pol_ok || lc.abs() < target_lc {
                    return false;
                }
            }
        }
    }
    true
}

pub(super) fn gate_g18_optical_safety() -> GateResult {
    let mut scrim_ok = ALL_THEMES.len() == THEME_COUNT;
    for (idx, &id) in ALL_THEMES.iter().enumerate() {
        let bps = theme_scrim_min_bps(idx as u8).value();
        let raw = THEME_SCRIM_MIN_BPS[idx];
        if raw >= SCRIM_OPAQUE_SNAP_THRESHOLD_BPS && bps != 10_000 {
            scrim_ok = false;
        }
        if matches!(
            id,
            SbcThemeId::ShunyaDark | SbcThemeId::HcDark | SbcThemeId::HcLight
        ) && bps != 10_000
        {
            scrim_ok = false;
        }
        if !gate_scrim_passes_apca(id, bps) {
            scrim_ok = false;
        }
    }

    let mut sealed_list = SrxDisplayList::new();
    sealed_list.begin_sealed_safety();
    let blur_rejected = sealed_list
        .push(
            RenderBand::Overlay,
            DisplayOp::ShadowRect {
                rect: Rect::new(0, 0, 10, 10),
                spread_px: 1,
                blur_px: 4,
                radius_px: 0,
                color_argb: 0xFF00_0000,
            },
        )
        .is_err();
    let mut sealed_zero_blur = SrxDisplayList::new();
    sealed_zero_blur.begin_sealed_safety();
    let spread_opaque = sealed_zero_blur
        .push(
            RenderBand::Overlay,
            DisplayOp::ShadowRect {
                rect: Rect::new(4, 4, 8, 8),
                spread_px: 1,
                blur_px: 0,
                radius_px: 0,
                color_argb: 0xFF00_0000,
            },
        )
        .is_ok()
        && SoftwareCompositor::new(16, 16, 0xFFFF_FFFF).is_ok_and(|mut comp| {
            comp.submit_frame(&sealed_zero_blur, &[]).is_ok()
                && comp.surface().get_pixel(3, 4) == Some([0x00, 0x00, 0x00, 0xFF])
        });
    let card = SafetyCapsuleCard::new(18, "Approval", "Summary", RiskTier::High, true);
    let mut cards_ok = blur_rejected && spread_opaque;
    for theme in [
        SbcThemeId::SharbhDark,
        SbcThemeId::PrangriDark,
        SbcThemeId::ShunyaDark,
        SbcThemeId::HcDark,
        SbcThemeId::HcLight,
    ] {
        let mut l = SrxDisplayList::new();
        l.begin_sealed_safety();
        if card.paint(Rect::new(0, 0, 320, 96), theme, &mut l).is_err()
            || l.ops()
                .iter()
                .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
        {
            cards_ok = false;
        }
    }

    let mut opaque_ok = true;
    for theme in [
        SbcThemeId::ShunyaDark,
        SbcThemeId::HcDark,
        SbcThemeId::HcLight,
    ] {
        if let Ok(wb) = PrangriWorkbench::new(
            640,
            360,
            theme,
            WorkspaceKind::IdeFull,
            RiskTier::High,
            true,
        ) {
            if wb.fidelity_state().backdrop != EffectiveBackdropPresentation::OpaqueOccluded {
                opaque_ok = false;
            }
        } else {
            opaque_ok = false;
        }
    }

    let caps = BrowserCapabilities {
        cross_origin_isolated: true,
        web_crypto: true,
        has_navigator_gpu: true,
        airgap_local: false,
    };
    let web_ok = match WebSurfaceHost::init(
        &caps,
        320,
        180,
        WebSessionState {
            auth_token_hash: 1,
            manifest_id: 2,
            tv_mode: false,
        },
        0,
    ) {
        Ok(mut host) => {
            let gpu = host.set_fidelity_mode(FidelityMode::Pinned(FidelityProfile::F5), 10);
            let _ = host.inject_gpu_loss(20, 100);
            let _ = host.inject_gpu_loss(30, 100);
            let fb = host.fidelity_state();
            gpu.effective == FidelityProfile::F3
                && matches!(
                    gpu.backdrop,
                    EffectiveBackdropPresentation::TranslucentWithScrim { .. }
                )
                && fb.effective <= FidelityProfile::F1
                && fb.backdrop == EffectiveBackdropPresentation::OpaqueOccluded
        }
        Err(_) => false,
    };

    let phase_b_ok = {
        let wgsl_ok = pn_render::validate_optical_wgsl_contract(pn_render::OPTICAL_DOWNSAMPLE_WGSL)
            .is_ok()
            && pn_render::validate_optical_wgsl_contract(pn_render::OPTICAL_UPSAMPLE_WGSL).is_ok();
        let intent = pn_core::EffectIntent {
            profile: FidelityProfile::Optical,
            effect_mix_bps: pn_core::EFFECT_MIX_FULL_BPS,
            blur_enabled: true,
            shadow_enabled: true,
            motion_horizon_ms: 280,
            shader_pass: pn_core::ShaderPassId::None,
            color_space: pn_core::DisplayColorSpace::DisplayP3,
        };
        let modal = Rect::new(4, 4, 16, 16);
        match pn_render::SoftwareCompositor::new(32, 32, 0xFF10_2030) {
            Ok(mut comp) => {
                comp.optical_mut().set_phase_b_enabled(true);
                let unsealed = SrxDisplayList::new();
                let exec_ok = matches!(
                    comp.apply_optical_modal_blur(&unsealed, &intent, modal, 0x4000_0000, 85, 10),
                    pn_render::OpticalPassOutcome::Executed { .. }
                ) && comp.optical().budget().allocated_bytes() > 0;
                let mut sealed = SrxDisplayList::new();
                sealed.begin_sealed_safety();
                let sealed_ok =
                    comp.apply_optical_modal_blur(&sealed, &intent, modal, 0x4000_0000, 85, 11)
                        == pn_render::OpticalPassOutcome::Skipped(
                            pn_render::OpticalSkipReason::SealedSafety,
                        );
                let dormant_freed = comp.on_pacing_mode_change(PacingMode::Dormant0Hz);
                let dormant_ok = dormant_freed > 0
                    && comp.optical().budget().allocated_bytes() == 0
                    && comp.optical().scratch_capacity_bytes() == 0;
                let _ = comp
                    .optical_mut()
                    .record_shader_fault(pn_render::OpticalPipelineError::DeviceExecutionFault, 12);
                let breaker_ok = comp.optical().breaker().is_tripped()
                    && comp
                        .optical()
                        .effective_clamp_mask()
                        .contains(FidelityClampMask::SHADER_BREAKER)
                    && comp.apply_optical_modal_blur(
                        &unsealed,
                        &intent,
                        modal,
                        0x4000_0000,
                        85,
                        13,
                    ) == pn_render::OpticalPassOutcome::Skipped(
                        pn_render::OpticalSkipReason::BreakerTripped,
                    );
                wgsl_ok && exec_ok && sealed_ok && dormant_ok && breaker_ok
            }
            Err(_) => false,
        }
    };

    let gfx_m1_opacity_ok = {
        let unopted = pn_core::graphics::resolve_effective_graphics(
            pn_core::graphics::GraphicsConfig {
                chrome_opacity: pn_core::Bps::new(8_500),
                content_opacity: pn_core::Bps::new(8_000),
                ..pn_core::graphics::GraphicsConfig::default()
            },
            pn_core::graphics::SurfaceBackdropCap::MacVibrancy,
            60,
            false,
            false,
            false,
            None,
        );
        let opted = pn_core::graphics::resolve_effective_graphics(
            pn_core::graphics::GraphicsConfig {
                chrome_opacity: pn_core::Bps::new(8_500),
                content_opacity: pn_core::Bps::new(3_000),
                low_contrast_opt_in: true,
                ..pn_core::graphics::GraphicsConfig::default()
            },
            pn_core::graphics::SurfaceBackdropCap::MacVibrancy,
            60,
            false,
            false,
            false,
            None,
        );
        let locked = pn_core::graphics::resolve_effective_graphics(
            pn_core::graphics::GraphicsConfig {
                chrome_opacity: pn_core::Bps::new(8_500),
                content_opacity: pn_core::Bps::new(6_000),
                low_contrast_opt_in: true,
                ..pn_core::graphics::GraphicsConfig::default()
            },
            pn_core::graphics::SurfaceBackdropCap::MacVibrancy,
            60,
            false,
            true,
            false,
            None,
        );
        unopted.content_opacity == pn_core::Bps::OPAQUE
            && unopted.clamp_reason == pn_core::graphics::ClampReason::LinearLightContrastFloor
            && opted.content_opacity
                == pn_core::Bps::new(pn_core::graphics::CONTENT_OPACITY_HARD_FLOOR_BPS)
            && opted.clamp_reason == pn_core::graphics::ClampReason::OptInHardFloor
            && opted.contrast_warning
            && locked.content_opacity == pn_core::Bps::OPAQUE
            && locked.clamp_reason == pn_core::graphics::ClampReason::HighContrastTheme
            && !locked.contrast_warning
    };

    GateResult {
        id: "G18-optical-safety",
        passed: scrim_ok && cards_ok && opaque_ok && web_ok && phase_b_ok && gfx_m1_opacity_ok,
        detail: "24-theme/48-state APCA scrims, SealedSafety zero-blur, OpaqueOccluded, pn-web failover, Phase-B F5 DualKawase/breaker/Dormant0Hz, and Gfx-M1 opacity guardrails verified".to_owned(),
    }
}
