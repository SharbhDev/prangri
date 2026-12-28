//! Integration tests verifying `srx-gui` shadow host cutover behind `SRX_CORE_BACKEND`.

#![cfg(feature = "link-wave3")]
#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use pn_core::{OverlayDispatcher, OverlayEntry, OverlayLayer, Rect, SafetyDecision};
use pn_ffi::rollback::RuntimeBackend;
use pn_ffi::wave3::{
    SrxDtnSpoolHudPod, SrxKeyChordPod, core as sn_core, platform as sn_platform, seam as sn_seam,
    shell as sn_shell,
};
use pn_platform::{KeyAction, KeyChord, KeyContext, KeybindingResolver};
use pn_sbc::{KeyEvent, RiskTier, SbcThemeId, WorkspaceKind};
use pn_seam::{AirgapBadgeState, AirgapViewModel, ProximityViewModel, RadioAdvisory};
use pn_shell::{
    DtnSpoolHudView, DtnTransportMode, PrangriWorkbench, SnapshotCaps, dump_workbench_state_json,
    run_all_gates,
};

#[test]
fn gui_gates_shadow_cutover_parity() {
    let report = run_all_gates();
    assert!(report.all_passed);
    assert!(report.tier0_pass);
    assert!(!report.hard_fail_breached);

    let rust_passed = report.gates.iter().filter(|g| g.passed).count() as u32;
    let rust_total = report.gates.len().min(31) as u32;
    let mut suite = sn_shell::gate_suite_new(rust_total);
    for (idx, g) in report.gates.iter().take(rust_total as usize).enumerate() {
        assert!(sn_shell::gate_suite_record(
            &mut suite, idx as u32, g.passed, !g.passed
        ));
    }
    let verdict = sn_shell::gate_suite_verdict(&suite);
    assert_eq!(verdict.passed_count, rust_passed);
    assert_eq!(verdict.failed_count, 0);
    assert_eq!(verdict.tier0_pass != 0, report.tier0_pass);
    assert_eq!(verdict.hard_fail_breached != 0, report.hard_fail_breached);
    assert_eq!(verdict.all_passed != 0, report.all_passed);

    // Synthetic hard-fail gate must latch hard_fail_breached and clear all_passed.
    let mut fail_suite = sn_shell::gate_suite_new(2);
    assert!(sn_shell::gate_suite_record(&mut fail_suite, 0, true, false));
    assert!(sn_shell::gate_suite_record(&mut fail_suite, 1, false, true));
    let fv = sn_shell::gate_suite_verdict(&fail_suite);
    assert_eq!(fv.passed_count, 1);
    assert_eq!(fv.failed_count, 1);
    assert_eq!(fv.hard_fail_breached, 1);
    assert_eq!(fv.all_passed, 0);

    for backend in [
        RuntimeBackend::RustOracle,
        RuntimeBackend::ShulniWave3,
        RuntimeBackend::DualVerify,
    ] {
        assert!(matches!(backend.as_str(), "rust" | "shulni" | "dual"));
    }
}

#[test]
fn gui_workbench_safety_modal_and_posture_shadow_cutover_parity()
-> Result<(), Box<dyn std::error::Error>> {
    // Posture & AirgapLocal DTN override parity.
    let mut r_wb = PrangriWorkbench::new(
        1280,
        720,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    let mut s_posture = sn_shell::posture_new();

    r_wb.set_proximity_view(ProximityViewModel::active(60, None));
    assert!(!r_wb.proximity_view().radio_active);
    assert!(!sn_shell::posture_set_radio(&mut s_posture, true));

    r_wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Active,
    ));
    let _ = sn_shell::posture_set_egress(&mut s_posture, 1);
    r_wb.set_proximity_view(ProximityViewModel::active(60, None));
    assert!(sn_shell::posture_set_radio(&mut s_posture, true));
    r_wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::Gatt,
        queued_bundles: 1,
        control_bundles: 2,
        bulk_bundles: 3,
        tombstones: 4,
    });
    let s_dtn = sn_shell::posture_set_dtn(
        &mut s_posture,
        SrxDtnSpoolHudPod {
            queued_bundles: 1,
            control_bundles: 2,
            bulk_bundles: 3,
            tombstones: 4,
            transport: 1,
        },
    );
    assert_eq!(s_dtn.queued_bundles, r_wb.dtn_spool_hud().queued_bundles);
    assert_eq!(s_dtn.transport, 1);

    r_wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::AirgapLocal,
        RadioAdvisory::Partial,
    ));
    let _ = sn_shell::posture_set_egress(&mut s_posture, 0);
    assert_eq!(s_posture.radio_active, 0);
    assert_eq!(s_posture.dtn.transport, 0);
    assert_eq!(r_wb.dtn_spool_hud(), DtnSpoolHudView::disabled());

    // SafetyModal INV-GUI-08 occlusion, Escape block, Alt+A minimize/restore, explicit resolve.
    let bounds = Rect::new(0, 0, 1280, 720);
    let mut r_ov = OverlayDispatcher::new();
    let mut s_ov = sn_core::overlay_stack_new();
    r_ov.push(OverlayEntry {
        id: 10,
        layer: OverlayLayer::EmbeddedWebView,
        title: "webview".into(),
        bounds,
        traps_focus: false,
    })?;
    assert!(sn_core::overlay_push(&mut s_ov, 10, 0, false).is_ok());
    r_ov.push(OverlayEntry {
        id: 20,
        layer: OverlayLayer::CommandPalette,
        title: "palette".into(),
        bounds,
        traps_focus: true,
    })?;
    assert!(sn_core::overlay_push(&mut s_ov, 20, 3, true).is_ok());
    r_ov.push(OverlayEntry {
        id: 30,
        layer: OverlayLayer::SafetyModal,
        title: "safety".into(),
        bounds,
        traps_focus: true,
    })?;
    assert!(sn_core::overlay_push(&mut s_ov, 30, 4, true).is_ok());

    let r_km = KeybindingResolver::with_defaults();
    let s_km = sn_platform::keymap_with_defaults();
    let r_alt_a = KeyChord::alt(KeyEvent::Char('a'));
    let s_alt_a = SrxKeyChordPod {
        key_code: 256 + u32::from(b'a'),
        ctrl: 0,
        alt: 1,
        shift: 0,
        meta: 0,
    };
    assert_eq!(
        r_km.resolve(KeyContext::Global, r_alt_a),
        Some(KeyAction::MinimizeSafetyModal)
    );
    assert_eq!(sn_platform::keymap_resolve(&s_km, 0, s_alt_a), 8);
    assert_eq!(
        r_km.resolve(KeyContext::SafetyModal, r_alt_a),
        Some(KeyAction::MinimizeSafetyModal)
    );
    assert_eq!(sn_platform::keymap_resolve(&s_km, 3, s_alt_a), 8);

    assert_eq!(r_ov.dismiss(30), None);
    assert!(sn_core::overlay_dismiss(&mut s_ov, 30).is_err());
    assert_eq!(r_ov.pop_protected(), None);
    assert!(sn_core::overlay_pop_protected(&mut s_ov).is_err());

    assert!(r_ov.set_minimized(30, true));
    assert!(sn_core::overlay_set_minimized(&mut s_ov, 30, true));
    assert_eq!(
        r_ov.is_webview_occluded(),
        sn_core::overlay_is_webview_occluded(&s_ov)
    );
    assert_eq!(r_ov.active_focus_owner(), Some(20));
    assert_eq!(sn_core::overlay_active_focus_owner(&s_ov), Ok(20));
    assert_eq!(r_ov.restore_minimized_safety_modal(), Some(30));
    assert_eq!(
        sn_core::overlay_restore_minimized_safety_modal(&mut s_ov),
        Ok(30)
    );
    assert!(
        r_ov.resolve_safety_modal(30, SafetyDecision::Allow)
            .is_some()
    );
    assert!(sn_core::overlay_resolve_safety_modal(&mut s_ov, 30).is_ok());

    // 50-morph cycle with clean dormancy and observer reclamation.
    let mut s_wb = sn_shell::workbench_new(1280, 720, 0);
    let mut s_tbl = sn_seam::observer_table_new(0);
    let mut now_us = 1_000u64;
    let _ = r_wb.step_frame(now_us)?;
    let _ = sn_shell::workbench_step_frame(&mut s_wb);
    for step in 0..50u32 {
        let next_ws = if step.is_multiple_of(2) {
            WorkspaceKind::ThreadFirst
        } else {
            WorkspaceKind::IdeFull
        };
        let next_code = if step.is_multiple_of(2) { 1u32 } else { 0u32 };
        let _ = sn_seam::observer_register(&mut s_tbl, 1);
        r_wb.morph_workspace(next_ws);
        let _ = sn_shell::workbench_morph_workspace(&mut s_wb, next_code as u8);
        let _ = sn_seam::observer_morph_workspace(&mut s_tbl, next_code);
        now_us += 16_667;
        let _ = r_wb.step_frame(now_us)?;
        let _ = sn_shell::workbench_step_frame(&mut s_wb);
    }
    now_us += 16_667;
    assert_eq!(r_wb.step_frame(now_us)?.ops_submitted, 0);
    assert_eq!(sn_shell::workbench_step_frame(&mut s_wb).painted, 0);
    Ok(())
}

#[test]
fn gui_dump_state_shadow_cutover_parity() -> Result<(), Box<dyn std::error::Error>> {
    for with_modal in [false, true] {
        let mut r_wb = PrangriWorkbench::new(
            1280,
            720,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )?;
        let mut s_ov = sn_core::overlay_stack_new();
        if with_modal {
            r_wb.open_overlay(OverlayEntry {
                id: 9_001,
                layer: OverlayLayer::SafetyModal,
                title: "Confirm production action".into(),
                bounds: Rect::new(320, 180, 640, 360),
                traps_focus: true,
            })?;
            assert!(sn_core::overlay_push(&mut s_ov, 9_001, 4, true).is_ok());
        }
        let _ = r_wb.step_frame(1_000)?;
        let mut s_wb = sn_shell::workbench_new(1280, 720, 0);
        let _ = sn_shell::workbench_step_frame(&mut s_wb);

        assert_eq!(
            sn_core::overlay_is_webview_occluded(&s_ov),
            r_wb.overlays().is_webview_occluded()
        );
        assert_eq!(
            sn_core::overlay_active_focus_owner(&s_ov).ok(),
            r_wb.overlays().active_focus_owner()
        );
        assert!(sn_shell::workbench_pane_rect(1280, 720, 0, 1).w > 0);

        let a = dump_workbench_state_json(&r_wb, SnapshotCaps::default());
        let b = dump_workbench_state_json(&r_wb, SnapshotCaps::default());
        assert_eq!(a, b);
        assert!(a.contains("\"schema_version\":1"));
    }
    Ok(())
}

#[test]
fn gui_morph_probe_shadow_cutover_parity() -> Result<(), Box<dyn std::error::Error>> {
    use pn_core::{
        EffectiveBackdropPresentation, FidelityAdapterKind, FidelityBackdropMode,
        FidelityHostSnapshot, FidelityPolicyKernel, FidelityPowerSource, FidelityProbeHealthMap,
        FidelityProfile, FidelityRemoteKind, FidelityThermalLevel, RefreshRate, TierRange,
        apply_vram_pressure_to_control_state,
    };
    use pn_ffi::os_fidelity::{
        OsFidelityProbeInput, build_os_fidelity_probe_report, probe_live_os_fidelity,
    };

    let assert_dual_parity = |pod: pn_ffi::wave3::SrxFidelitySnapshotPod,
                              vram: pn_ffi::wave3::SrxVramHeadroomPod,
                              label: &str| {
        let min_tier = FidelityProfile::from_u8(pod.min_tier).ok_or("bad min_tier")?;
        let max_tier = FidelityProfile::from_u8(pod.max_tier).ok_or("bad max_tier")?;
        let snap = FidelityHostSnapshot {
            surface_range: TierRange::new(min_tier, max_tier),
            refresh_rate: RefreshRate::from_millihertz(pod.refresh_mhz),
            adapter_kind: match pod.adapter_kind {
                0 => FidelityAdapterKind::HardwareDiscrete,
                1 => FidelityAdapterKind::HardwareIntegrated,
                2 => FidelityAdapterKind::Software,
                _ => FidelityAdapterKind::Headless,
            },
            power_source: match pod.power_source {
                0 => FidelityPowerSource::Ac,
                1 => FidelityPowerSource::Battery,
                2 => FidelityPowerSource::LowPowerBattery,
                _ => FidelityPowerSource::Unknown,
            },
            thermal_level: match pod.thermal_level {
                0 => FidelityThermalLevel::Nominal,
                1 => FidelityThermalLevel::Fair,
                2 => FidelityThermalLevel::Serious,
                _ => FidelityThermalLevel::Critical,
            },
            remote_kind: match pod.remote_kind {
                0 => FidelityRemoteKind::Local,
                1 => FidelityRemoteKind::Rdp,
                2 => FidelityRemoteKind::Vnc,
                3 => FidelityRemoteKind::Ssh,
                _ => FidelityRemoteKind::Headless,
            },
            probe_health: if pod.probe_ok != 0 {
                FidelityProbeHealthMap::all_ok()
            } else {
                FidelityProbeHealthMap::headless_unsupported()
            },
            backdrop_mode: match pod.backdrop_mode {
                0 => FidelityBackdropMode::Auto,
                1 => FidelityBackdropMode::Opaque,
                2 => FidelityBackdropMode::ScrimOnly,
                _ => FidelityBackdropMode::Vibrancy,
            },
            theme_index: pod.theme_index,
            reduced_motion: pod.reduced_motion != 0,
            reduced_transparency: pod.reduced_transparency != 0,
            high_contrast: pod.high_contrast != 0,
            true_black_oled: pod.true_black_oled != 0,
            memory_pressure: pod.memory_pressure != 0,
            software_fallback: pod.software_fallback != 0,
        };
        let budget = (vram.has_budget != 0).then_some(vram.budget_bytes);
        let usage = (vram.has_usage != 0).then_some(vram.usage_bytes);
        let r_st = apply_vram_pressure_to_control_state(
            FidelityPolicyKernel::new(snap, 0).state(),
            budget,
            usage,
        );
        let s_eng = sn_core::fidelity_engine_new(pod, 0);
        let s_st = sn_core::fidelity_apply_vram_to_state(sn_core::fidelity_state(&s_eng), vram);
        assert_eq!(s_st.effective, r_st.effective.as_u8(), "{label}: effective");
        assert_eq!(s_st.requested, r_st.requested.as_u8(), "{label}: requested");
        assert_eq!(
            s_st.clamp_mask,
            r_st.clamp_mask.bits(),
            "{label}: clamp_mask"
        );
        let (r_opaque, r_scrim) = match r_st.backdrop {
            EffectiveBackdropPresentation::OpaqueOccluded => (1u8, 10_000u16),
            EffectiveBackdropPresentation::TranslucentWithScrim { scrim_min_bps } => {
                (0u8, scrim_min_bps.value())
            }
        };
        assert_eq!(s_st.backdrop_opaque, r_opaque, "{label}: backdrop_opaque");
        assert_eq!(s_st.scrim_min_bps, r_scrim, "{label}: scrim_min_bps");
        Ok::<(), Box<dyn std::error::Error>>(())
    };

    for theme in [0u8, 6, 20, 21, 22, 23] {
        for backdrop in [0u8, 1, 2, 3] {
            let report = probe_live_os_fidelity(theme, backdrop);
            let json = report.to_json();
            assert!(json.contains("\"health\":{"), "missing health in {json}");
            assert!(!json.chars().any(char::is_control));
            assert_dual_parity(report.snapshot, report.vram, report.source)?;
        }
    }

    let gib = 1_024 * 1_024 * 1_024u64;
    for report in [
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                gpu_adapter_name: Some("AMD Radeon RX 7900 XTX"),
                gpu_is_discrete: Some(true),
                refresh_hz: Some(240),
                on_ac_power: Some(true),
                thermal_temp_milli_c: Some(55_000),
                psi_some_avg10_bps: Some(100),
                reduced_motion: Some(false),
                vram_budget_bytes: Some(12 * gib),
                vram_usage_bytes: Some(2 * gib),
                ..OsFidelityProbeInput::default()
            },
            "full-240hz",
        ),
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                gpu_adapter_name: Some("AMD Radeon RX 7900 XTX"),
                gpu_is_discrete: Some(true),
                refresh_hz: Some(120),
                on_ac_power: Some(true),
                thermal_temp_milli_c: Some(55_000),
                psi_some_avg10_bps: Some(100),
                reduced_motion: Some(false),
                vram_budget_bytes: Some(10 * gib),
                vram_usage_bytes: Some(8 * gib),
                ..OsFidelityProbeInput::default()
            },
            "vram-elevated",
        ),
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                gpu_adapter_name: Some("AMD Radeon RX 7900 XTX"),
                gpu_is_discrete: Some(true),
                refresh_hz: Some(120),
                on_ac_power: Some(true),
                thermal_temp_milli_c: Some(55_000),
                psi_some_avg10_bps: Some(100),
                reduced_motion: Some(false),
                vram_budget_bytes: Some(10 * gib),
                vram_usage_bytes: Some(9 * gib),
                ..OsFidelityProbeInput::default()
            },
            "vram-critical",
        ),
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                gpu_adapter_name: Some("llvmpipe"),
                refresh_hz: Some(60),
                on_ac_power: Some(true),
                thermal_temp_milli_c: Some(50_000),
                psi_some_avg10_bps: Some(0),
                reduced_motion: Some(false),
                ..OsFidelityProbeInput::default()
            },
            "software-llvmpipe",
        ),
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                ssh_connection: true,
                ..OsFidelityProbeInput::default()
            },
            "ssh",
        ),
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                rdp_session: true,
                ..OsFidelityProbeInput::default()
            },
            "rdp",
        ),
        build_os_fidelity_probe_report(&OsFidelityProbeInput::default(), "unprobed"),
    ] {
        let json = report.to_json();
        assert!(json.contains("\"health\":{"));
        assert!(!json.chars().any(char::is_control));
        assert_dual_parity(report.snapshot, report.vram, report.source)?;
    }
    Ok(())
}
