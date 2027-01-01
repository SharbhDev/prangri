use super::*;

#[test]
fn workbench_morph_level_steps_and_syncs_uncapped_240hz_pacer() {
    let mut wb = PrangriWorkbench::new(
        640,
        400,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("init workbench: {e}"));
    let snap = HostCapabilitySnapshot {
        display_refresh_mhz: 240_000,
        gpu_kind: pn_core::GpuAdapterKind::Discrete,
        power_source: pn_core::PowerSource::Ac,
        thermal_state: pn_core::ThermalLevel::Nominal,
        remote_session: pn_core::RemoteKind::Local,
        health: pn_core::ProbeHealthMap::all_live(),
        ..HostCapabilitySnapshot::default()
    };

    let _ = wb.update_morph_snapshot(snap, 0);
    assert_eq!(
        wb.pacer().mode(),
        PacingMode::InteractiveNative {
            refresh_mhz: 240_000
        }
    );
    assert_eq!(wb.pacer().interval_us(), Some(4_166));

    let flat = wb.set_morph_level(false, 0, 1_000);
    assert_eq!(flat.profile, FidelityProfile::Flat);
    assert_eq!(wb.morph_profile(), FidelityProfile::Flat);

    let _ = wb.set_morph_level(false, 50, 2_000);
    let balanced = wb.set_morph_level(false, 50, 7_500);
    assert_eq!(balanced.profile, FidelityProfile::Balanced);

    let _ = wb.set_morph_level(false, 100, 8_000);
    let _ = wb.set_morph_level(false, 100, 14_000);
    let _ = wb.set_morph_level(false, 100, 15_000);
    let optical = wb.set_morph_level(false, 100, 21_000);
    assert_eq!(optical.profile, FidelityProfile::Optical);
    assert_eq!(wb.morph_intent().effect_mix_bps, 10_000);
}

#[test]
fn workbench_pressure_popover_theme_sync_and_sealed_safety() {
    let mut wb = PrangriWorkbench::new(
        640,
        400,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::High,
        true,
    )
    .unwrap_or_else(|e| panic!("init failed: {e}"));
    let st = wb.apply_external_pressure(
        FidelityPressureEvent {
            host_ceiling: Some(pn_core::HostPolicyCeiling {
                max_tier: FidelityProfile::F3,
                domain_id: 1,
                reason_code: 9,
            }),
            pressure_active: true,
            ..FidelityPressureEvent::default()
        },
        "token=sk-1234567890abcdef1234567890",
        20,
    );
    assert_eq!(st.effective, FidelityProfile::F3);
    assert!(
        st.clamp_mask
            .contains(pn_core::FidelityClampMask::HOST_POLICY)
    );
    assert_eq!(st.oscillation_level, 0);
    assert!(!st.session_latched);
    assert!(
        !wb.telemetry()
            .events()
            .iter()
            .any(|e| e.note.contains("sk-123456"))
    );

    let pinned = wb.set_fidelity_mode(FidelityMode::Pinned(FidelityProfile::F2), 40);
    assert_eq!(pinned.effective, FidelityProfile::F2);
    assert!(wb.open_fidelity_popover(Rect::new(20, 20, 260, 64)).is_ok());
    assert!(wb.overlays().contains_layer(OverlayLayer::ContextMenu));
    assert!(wb.step_frame(50_000).is_ok());
    assert!(wb.close_fidelity_popover());

    wb.set_theme(SbcThemeId::ShunyaDark, 60);
    assert_eq!(
        wb.fidelity_state().backdrop,
        pn_core::EffectiveBackdropPresentation::OpaqueOccluded
    );
    assert!(
        wb.open_overlay(OverlayEntry {
            id: 777,
            layer: OverlayLayer::SafetyModal,
            title: "Approval".to_owned(),
            bounds: Rect::new(40, 40, 320, 120),
            traps_focus: true,
        })
        .is_ok()
    );
    assert!(wb.step_frame(80_000).is_ok());
}

#[test]
fn workbench_dormant_0hz_purges_phase_b_optical_scratch() {
    let Ok(mut wb) = PrangriWorkbench::new(
        64,
        48,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        panic!("workbench init failed");
    };
    wb.compositor_mut().optical_mut().set_phase_b_enabled(true);
    let list = SrxDisplayList::new();
    let intent = pn_core::EffectIntent {
        profile: FidelityProfile::Optical,
        effect_mix_bps: pn_core::EFFECT_MIX_FULL_BPS,
        blur_enabled: true,
        shadow_enabled: true,
        motion_horizon_ms: 280,
        shader_pass: pn_core::ShaderPassId::None,
        color_space: pn_core::DisplayColorSpace::DisplayP3,
    };
    let outcome = wb.compositor_mut().apply_optical_modal_blur(
        &list,
        &intent,
        Rect::new(8, 8, 32, 24),
        0x4010_1824,
        85,
        10,
    );
    assert!(matches!(
        outcome,
        pn_render::OpticalPassOutcome::Executed { .. }
    ));
    assert!(wb.compositor().optical().budget().allocated_bytes() > 0);
    assert!(wb.compositor().optical().scratch_capacity_bytes() > 0);

    let freed = wb.set_pacing_mode(PacingMode::Dormant0Hz);
    assert!(freed > 0);
    assert_eq!(wb.pacer().mode(), PacingMode::Dormant0Hz);
    assert_eq!(wb.compositor().optical().budget().allocated_bytes(), 0);
    assert_eq!(wb.compositor().optical().scratch_capacity_bytes(), 0);
}

#[test]
fn step_frame_resets_frame_arena_after_paint_and_rejects_undersized_arena() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    wb.frame_arena = FrameArena::new(8);
    let rep = wb
        .step_frame(16_667)
        .unwrap_or_else(|e| panic!("step_frame failed: {e}"));
    assert!(rep.painted);
    assert_eq!(rep.frame_arena_used_after_reset, 0);
    assert_eq!(wb.frame_arena.used(), 0);

    wb.set_pane_text(PaneId::Editor, "dirty");
    wb.frame_arena = FrameArena::new(4);
    assert_eq!(
        wb.step_frame(33_334),
        Err(WorkbenchError::Seam(SeamError::OutOfMemory))
    );
    assert_eq!(wb.frame_arena.used(), 0);
}

#[test]
fn m3a_workbench_wires_paint_context_glyph_grid_ime_hit_map_and_dirty_reason() {
    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        panic!("workbench init failed");
    };
    wb.set_ime_preedit(true);
    assert!(wb.step_frame(1_000).is_ok());
    assert!(
        wb.last_display_ops()
            .iter()
            .any(|t| t.band == RenderBand::GlyphGrid
                && matches!(t.op, DisplayOp::ImeUnderline { .. }))
    );
    assert!(
        !wb.last_display_ops().iter().any(
            |t| t.band == RenderBand::Overlay && matches!(t.op, DisplayOp::ImeUnderline { .. })
        )
    );
    assert!(!wb.hit_map().is_empty());
    assert_eq!(
        wb.focus_scope().focused(),
        Some(WidgetId(PaneId::Editor as u64 + 1))
    );

    wb.set_theme(SbcThemeId::ShunyaDark, 50);
    assert_eq!(wb.telemetry().last_dirty_reason(), DirtyReason::Theme);

    assert!(
        wb.open_overlay(OverlayEntry {
            id: 999,
            layer: OverlayLayer::SafetyModal,
            title: "Confirm M3A".to_owned(),
            bounds: Rect::new(20, 20, 300, 120),
            traps_focus: true,
        })
        .is_ok()
    );
    assert_eq!(wb.telemetry().last_dirty_reason(), DirtyReason::Overlay);
    assert!(wb.pointer_capture().modal_cooldown_until_ms().is_some());
    assert!(!wb.allow_modal_confirm(ModalConfirmInput::KeyConfirm, 100));
    assert!(wb.allow_modal_confirm(ModalConfirmInput::KeyConfirm, 300));
    assert!(wb.step_frame(20_000).is_ok());
    assert!(wb.last_aria_snapshot().safety_modal_active);
    assert!(!wb.last_aria_snapshot().nodes.is_empty());
}

#[test]
fn settle_enforces_two_clean_ticks_zero_limit_and_oscillating_dirty_rejection() {
    let Ok(mut wb) = PrangriWorkbench::new(
        320,
        240,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        panic!("workbench init");
    };
    assert_eq!(
        wb.settle(0, 0),
        Err(WorkbenchError::FailedToSettle { max_ticks: 0 })
    );
    let settled = wb.settle(0, 6);
    assert!(matches!(settled, Ok(r) if r.ticks_executed == 3 && r.final_now_us == 16_666));

    let err = wb.settle_with(100_000, 6, |w, tick| {
        if tick % 2 == 0 {
            w.chrome_dirty = true;
        }
    });
    assert_eq!(err, Err(WorkbenchError::FailedToSettle { max_ticks: 6 }));
}
