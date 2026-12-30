// Test cases, included so that test names do not change.

#[test]
fn pn_shell_dual_run_matches_rust_oracle() -> Result<(), Box<dyn std::error::Error>> {
    use pn_seam::{
        AirgapBadgeState, AirgapViewModel, ProximityPairingSheet, ProximityViewModel, RadioAdvisory,
    };
    use pn_shell::workbench::{LaneBDecision, OpticalFrontierSheet};
    use pn_shell::{DtnSpoolHudView, DtnTransportMode, PrangriWorkbench};

    assert_eq!(sn_shell::posture_verify(), 1);
    assert_eq!(sn_shell::modals_verify(), 1);
    assert_eq!(sn_shell::workbench_verify(), 1);
    assert_eq!(sn_shell::gates_verify(), 1);

    // Posture and DTN spool HUD parity.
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
    assert_eq!(s_dtn.queued_bundles, 5);
    assert_eq!(s_dtn.transport, 1);
    let flags = sn_shell::posture_badges(&s_posture, true);
    assert_eq!(
        flags.show_proximity != 0,
        r_wb.proximity_view().radio_active
    );
    assert_eq!(
        flags.show_dtn_hud != 0,
        r_wb.dtn_spool_hud_summary().is_some()
    );

    // DTN u32 overflow, exact u32::MAX boundary, and invalid wire tags fail closed.
    r_wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::Gatt,
        queued_bundles: u32::MAX,
        control_bundles: u32::MAX,
        bulk_bundles: 1,
        tombstones: 0,
    });
    let s_ovf = sn_shell::posture_set_dtn(
        &mut s_posture,
        SrxDtnSpoolHudPod {
            queued_bundles: u32::MAX,
            control_bundles: u32::MAX,
            bulk_bundles: 1,
            tombstones: 0,
            transport: 1,
        },
    );
    assert_eq!(r_wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
    assert_eq!(s_ovf.transport, 0);
    assert_eq!(s_ovf.queued_bundles, 0);
    assert_eq!(s_ovf.control_bundles, 0);
    assert_eq!(s_ovf.bulk_bundles, 0);
    assert_eq!(s_ovf.tombstones, 0);
    assert_eq!(sn_shell::posture_badges(&s_posture, true).show_dtn_hud, 0);

    r_wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 1,
        control_bundles: u32::MAX - 5,
        bulk_bundles: 5,
        tombstones: 2,
    });
    let s_max = sn_shell::posture_set_dtn(
        &mut s_posture,
        SrxDtnSpoolHudPod {
            queued_bundles: 1,
            control_bundles: u32::MAX - 5,
            bulk_bundles: 5,
            tombstones: 2,
            transport: 2,
        },
    );
    assert_eq!(s_max.transport, 2);
    assert_eq!(s_max.queued_bundles, u32::MAX);
    assert_eq!(r_wb.dtn_spool_hud().queued_bundles, u32::MAX);
    assert_eq!(r_wb.dtn_spool_hud().transport, DtnTransportMode::L2capCoc);

    let s_bad_tx = sn_shell::posture_set_dtn(
        &mut s_posture,
        SrxDtnSpoolHudPod {
            queued_bundles: 5,
            control_bundles: 2,
            bulk_bundles: 3,
            tombstones: 0,
            transport: 99,
        },
    );
    assert_eq!(s_bad_tx.transport, 0);
    assert_eq!(s_bad_tx.queued_bundles, 0);
    assert_eq!(sn_shell::posture_set_egress(&mut s_posture, 99), 0);
    assert_eq!(s_posture.radio_active, 0);
    assert_eq!(s_posture.dtn.transport, 0);

    r_wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::AirgapLocal,
        RadioAdvisory::Partial,
    ));
    let _ = sn_shell::posture_set_egress(&mut s_posture, 0);
    assert_eq!(s_posture.radio_active, 0);
    assert_eq!(s_posture.dtn.transport, 0);
    assert_eq!(r_wb.dtn_spool_hud(), DtnSpoolHudView::disabled());

    // Modals parity (optical frontier, Lane B quarantine, proximity pairing).
    let mut s_modals = sn_shell::modals_new(1280, 720);
    assert!(!r_wb.open_optical_frontier_modal(
        OpticalFrontierSheet {
            workspace_id: "".to_owned(),
            repo_head_short: "abc1234".to_owned(),
            frame_count: 2,
            signature_verified: true,
            airgap_enforced: false,
        },
        10,
    )?);
    assert!(!sn_shell::modals_open_optical(
        &mut s_modals,
        false,
        true,
        2,
        true,
        true
    ));
    assert!(!r_wb.open_optical_frontier_modal(
        OpticalFrontierSheet {
            workspace_id: "ws-1".to_owned(),
            repo_head_short: "abc1234".to_owned(),
            frame_count: 9,
            signature_verified: true,
            airgap_enforced: false,
        },
        11,
    )?);
    assert!(!sn_shell::modals_open_optical(
        &mut s_modals,
        true,
        true,
        9,
        true,
        true
    ));
    assert!(r_wb.open_optical_frontier_modal(
        OpticalFrontierSheet {
            workspace_id: "ws-1".to_owned(),
            repo_head_short: "abc1234".to_owned(),
            frame_count: 3,
            signature_verified: true,
            airgap_enforced: false,
        },
        12,
    )?);
    assert!(sn_shell::modals_open_optical(
        &mut s_modals,
        true,
        true,
        3,
        true,
        true
    ));
    assert!(sn_shell::modals_is_safety_active(&s_modals));
    assert_eq!(s_modals.optical_airgap_enforced, 1);
    assert!(
        r_wb.optical_frontier_sheet()
            .ok_or("missing optical sheet")?
            .airgap_enforced
    );
    let r_top_bounds = r_wb.overlays().top().ok_or("missing top modal")?.bounds;
    let s_bounds = sn_shell::modal_safety_bounds(1280, 720);
    assert_eq!(
        (s_bounds.x, s_bounds.y, s_bounds.w, s_bounds.h),
        (
            r_top_bounds.x,
            r_top_bounds.y,
            r_top_bounds.width,
            r_top_bounds.height
        )
    );
    assert!(r_wb.dismiss_optical_frontier_modal().is_some());
    assert!(sn_shell::modals_dismiss_optical(&mut s_modals));
    assert!(!sn_shell::modals_is_safety_active(&s_modals));

    // Proximity pairing fails closed under AirgapLocal or non-manual.
    let pairing = ProximityPairingSheet {
        peer_short_fingerprint: "deadbeef".to_owned(),
        session_ttl_secs: 60,
        foreground_manual_only: true,
    };
    assert!(!r_wb.open_proximity_pairing_modal(pairing.clone())?);
    assert!(!sn_shell::modals_open_proximity_pairing(
        &mut s_modals,
        true,
        true
    ));
    assert!(!sn_shell::modals_open_proximity_pairing(
        &mut s_modals,
        false,
        false
    ));
    assert!(sn_shell::modals_open_proximity_pairing(
        &mut s_modals,
        false,
        true
    ));

    // Lane B quarantine blocks clipboard until resolved.
    let stripped = r_wb.open_lane_b_quarantine_diff("b-1", "ok\x1b[31m!", 20)?;
    assert!(sn_shell::modals_open_lane_b(&mut s_modals, stripped));
    assert!(!sn_shell::modals_clipboard_allowed(&s_modals));
    assert!(!r_wb.handle_clipboard(ClipboardPayload::PlainText(b"hi".to_vec()), 21)?);
    assert!(
        r_wb.resolve_lane_b_quarantine(LaneBDecision::Rejected)
            .is_some()
    );
    assert!(sn_shell::modals_resolve_lane_b(&mut s_modals, 1));
    assert!(sn_shell::modals_clipboard_allowed(&s_modals));

    // Pane geometry parity across resolutions and workspace modes.
    for &(w, h) in &[(1280u32, 720u32), (1024, 640), (1920, 1080), (800, 480)] {
        for &(r_ws, s_ws) in &[
            (WorkspaceKind::IdeFull, 1u8),
            (WorkspaceKind::ThreadFirst, 0u8),
        ] {
            let wb =
                PrangriWorkbench::new(w, h, SbcThemeId::SharbhDark, r_ws, RiskTier::Low, false)?;
            for &(r_pane, s_pane) in &[
                (PaneId::Rail, 0u8),
                (PaneId::Editor, 1u8),
                (PaneId::Diff, 2u8),
                (PaneId::Terminal, 3u8),
            ] {
                let rr = wb.pane_rect(r_pane);
                let sr = sn_shell::workbench_pane_rect(w, h, s_ws, s_pane);
                match rr {
                    None => assert_eq!(sr.visible, 0, "{w}x{h} ws={s_ws} pane={s_pane}"),
                    Some(rect) => {
                        assert_eq!(sr.visible, 1, "{w}x{h} ws={s_ws} pane={s_pane}");
                        assert_eq!(
                            (sr.x, sr.y, sr.w, sr.h),
                            (rect.x, rect.y, rect.width, rect.height),
                            "pane rect mismatch at {w}x{h} ws={s_ws} pane={s_pane}"
                        );
                    }
                }
            }
        }
    }

    // Workbench step_frame, IME preedit freeze/commit, and focus cycle parity.
    let mut r_w = PrangriWorkbench::new(
        1280,
        720,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    let mut s_w = sn_shell::workbench_new(1280, 720, 1);
    let rf0 = r_w.step_frame(1_000)?;
    let sf0 = sn_shell::workbench_step_frame(&mut s_w);
    assert_eq!(sf0.painted != 0, rf0.painted);
    assert_eq!(sf0.dirty_panes, rf0.dirty_panes);
    assert_eq!(sf0.untouched_panes, rf0.untouched_panes);

    r_w.set_ime_preedit(true);
    let _ = sn_shell::workbench_set_ime_preedit(&mut s_w, true);
    r_w.set_ime_preedit(false);
    let _ = sn_shell::workbench_set_ime_preedit(&mut s_w, false);
    assert_eq!(s_w.buffer_rev, r_w.render_guard().buffer_rev());

    r_w.set_pane_text(PaneId::Editor, "hi");
    let _ = sn_shell::workbench_mark_pane_dirty(&mut s_w, 1);
    let rf1 = r_w.step_frame(20_000)?;
    let sf1 = sn_shell::workbench_step_frame(&mut s_w);
    assert_eq!(sf1.painted != 0, rf1.painted);
    assert_eq!(sf1.dirty_panes, rf1.dirty_panes);
    assert_eq!(sf1.untouched_panes, rf1.untouched_panes);

    r_w.morph_workspace(WorkspaceKind::ThreadFirst);
    assert_eq!(sn_shell::workbench_morph_workspace(&mut s_w, 0), 2);
    let _ = sn_shell::workbench_step_frame(&mut s_w);
    let _ = r_w.step_frame(40_000)?;

    // Two-tick 0 Hz settle parity (max_ticks=0, insufficient budget, dirty, clean, post-edit).
    let mut r_s0 = PrangriWorkbench::new(
        1280,
        720,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    let mut s_s0 = sn_shell::workbench_new(1280, 720, 1);
    assert!(r_s0.settle(1_000, 0).is_err());
    let s_zero = sn_shell::workbench_settle(&mut s_s0, 0);
    assert_eq!(s_zero.settled, 0);
    assert_eq!(s_zero.ticks_executed, 0);
    assert_eq!(s_zero.frames_painted, 0);

    assert!(r_s0.settle(1_000, 2).is_err());
    let s_short = sn_shell::workbench_settle(&mut s_s0, 2);
    assert_eq!(s_short.settled, 0);
    assert_eq!(s_short.ticks_executed, 2);
    assert_eq!(s_short.frames_painted, 1);

    let r_clean = r_s0.settle(20_000, 8)?;
    let s_clean = sn_shell::workbench_settle(&mut s_s0, 8);
    assert_eq!(s_clean.settled, 1);
    assert_eq!(s_clean.ticks_executed, 2);
    assert_eq!(s_clean.frames_painted, 1);
    assert!(r_clean.ticks_executed >= 2);

    let mut r_sd = PrangriWorkbench::new(
        1280,
        720,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    let mut s_sd = sn_shell::workbench_new(1280, 720, 1);
    let r_dirty = r_sd.settle(1_000, 8)?;
    let s_dirty = sn_shell::workbench_settle(&mut s_sd, 8);
    assert_eq!(s_dirty.settled, 1);
    assert_eq!(s_dirty.ticks_executed, r_dirty.ticks_executed);
    assert_eq!(s_dirty.ticks_executed, 3);
    assert_eq!(s_dirty.frames_painted, 1);

    r_sd.set_pane_text(PaneId::Editor, "after-settle");
    let _ = sn_shell::workbench_record_edit(&mut s_sd, 1);
    let r_edit = r_sd.settle(r_dirty.final_now_us.saturating_add(20_000), 8)?;
    let s_edit = sn_shell::workbench_settle(&mut s_sd, 8);
    assert_eq!(s_edit.settled, 1);
    assert_eq!(s_edit.ticks_executed, r_edit.ticks_executed);
    assert_eq!(s_edit.ticks_executed, 3);
    assert_eq!(s_edit.frames_painted, 2);

    // Gate suite aggregator parity.
    let mut gs = sn_shell::gate_suite_new(22);
    for g in 0..22u32 {
        assert!(sn_shell::gate_suite_record(&mut gs, g, true, false));
    }
    let v_ok = sn_shell::gate_suite_verdict(&gs);
    assert_eq!(v_ok.all_passed, 1);
    assert_eq!(v_ok.passed_count, 22);
    assert!(sn_shell::gate_suite_record(&mut gs, 5, false, false));
    let v_soft = sn_shell::gate_suite_verdict(&gs);
    assert_eq!(v_soft.all_passed, 0);
    assert_eq!(v_soft.hard_fail_breached, 0);
    assert!(sn_shell::gate_suite_record(&mut gs, 5, false, true));
    let v_hard = sn_shell::gate_suite_verdict(&gs);
    assert_eq!(v_hard.all_passed, 0);
    assert_eq!(v_hard.hard_fail_breached, 1);
    let forged_gs = pn_ffi::wave3::SrxGateSuiteState {
        recorded_mask: 0x7FFF_FFFF,
        passed_mask: 0x7FFF_FFFF,
        hard_fail_mask: 1u32 << 31,
        total_gates: 99,
    };
    let v_forged = sn_shell::gate_suite_verdict(&forged_gs);
    assert_eq!(v_forged.total_gates, 31);
    assert_eq!(v_forged.passed_count, 31);
    assert_eq!(v_forged.failed_count, 0);
    assert_eq!(v_forged.hard_fail_breached, 0);
    assert_eq!(v_forged.all_passed, 1);
    Ok(())
}

#[test]
fn pn_core_fidelity_and_native_pacer_dual_run_parity() -> Result<(), Box<dyn std::error::Error>> {
    use pn_core::{
        EffectiveBackdropPresentation, FidelityAdapterKind, FidelityBackdropMode,
        FidelityHostSnapshot, FidelityMode, FidelityPolicyKernel, FidelityPowerSource,
        FidelityPressureEvent, FidelityProbeHealthMap, FidelityProfile, FidelityRemoteKind,
        FidelityThermalLevel, HostPolicyCeiling, RefreshRate, THEME_COUNT, TierRange,
        theme_scrim_min_bps,
    };
    use pn_ffi::wave3::{SrxFidelityPressurePod, SrxFidelitySnapshotPod};

    assert_eq!(sn_core::fidelity_verify(), 1);
    assert_eq!(sn_render::native_pacer_verify(), 1);

    // 24-theme APCA scrim LUT parity.
    for idx in 0..THEME_COUNT {
        assert_eq!(
            sn_core::fidelity_theme_scrim_min_bps(idx as u8),
            theme_scrim_min_bps(idx as u8).value()
        );
    }
    assert_eq!(sn_core::fidelity_theme_scrim_min_bps(99), 10_000);

    // 1..=1000 Hz VRR pacer and clock-regression parity.
    for hz in [1u32, 60, 120, 144, 240, 480, 1_000] {
        let rate = RefreshRate::from_hz(hz);
        let mut r_p = FramePacer::new(PacingMode::InteractiveNative {
            refresh_mhz: rate.millihertz(),
        });
        let mut s_p = sn_render::pacer_native_new(0, rate.millihertz());
        assert_eq!(
            sn_render::pacer_native_interval_ns(0, rate.millihertz()),
            r_p.interval_ns().unwrap_or(0)
        );
        assert_eq!(sn_render::pacer_native_idle_timers(&s_p), r_p.idle_timers());
        r_p.record_present_ns(10_000_000_000);
        let _ = sn_render::pacer_native_record_present_ns(&mut s_p, 10_000_000_000);
        for (now_ns, dirty) in [
            (10_000_500_000u64, true),
            (10_000_500_000, false),
            (100, true),
            (100, false),
        ] {
            let r_dl = r_p.next_deadline_ns(now_ns, dirty);
            let s_dl = sn_render::pacer_native_next_deadline_ns(&s_p, now_ns, dirty);
            assert_eq!(s_dl.has_deadline != 0, r_dl.is_some());
            assert_eq!(s_dl.deadline_ns, r_dl.unwrap_or(0));
        }
    }

    // All 28 curated conformance vectors bit-for-bit across Rust and Wave 3 .sn.
    let vectors = include_str!("../../../../.srx/morph-vectors-v1.txt");
    let mut checked = 0usize;
    for raw_line in vectors.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('|').collect();
        assert_eq!(cols.len(), 26);
        let id = cols[0];
        let min_u8: u8 = cols[1].parse()?;
        let max_u8: u8 = cols[2].parse()?;
        let mhz: u32 = cols[3].parse()?;
        let (adapter_r, adapter_s) = match cols[4] {
            "hw_d" => (FidelityAdapterKind::HardwareDiscrete, 0u8),
            "hw_i" => (FidelityAdapterKind::HardwareIntegrated, 1u8),
            "sw" => (FidelityAdapterKind::Software, 2u8),
            "headless" => (FidelityAdapterKind::Headless, 3u8),
            other => panic!("{id}: bad adapter {other}"),
        };
        let (power_r, power_s) = match cols[5] {
            "ac" => (FidelityPowerSource::Ac, 0u8),
            "bat" => (FidelityPowerSource::Battery, 1u8),
            "low" => (FidelityPowerSource::LowPowerBattery, 2u8),
            "unk" => (FidelityPowerSource::Unknown, 3u8),
            other => panic!("{id}: bad power {other}"),
        };
        let (thermal_r, thermal_s) = match cols[6] {
            "nom" => (FidelityThermalLevel::Nominal, 0u8),
            "fair" => (FidelityThermalLevel::Fair, 1u8),
            "ser" => (FidelityThermalLevel::Serious, 2u8),
            "crit" => (FidelityThermalLevel::Critical, 3u8),
            other => panic!("{id}: bad thermal {other}"),
        };
        let (remote_r, remote_s) = match cols[7] {
            "local" => (FidelityRemoteKind::Local, 0u8),
            "rdp" => (FidelityRemoteKind::Rdp, 1u8),
            "vnc" => (FidelityRemoteKind::Vnc, 2u8),
            "ssh" => (FidelityRemoteKind::Ssh, 3u8),
            "headless" => (FidelityRemoteKind::Headless, 4u8),
            other => panic!("{id}: bad remote {other}"),
        };
        let probe_ok = cols[8] == "1";
        let (bm_r, bm_s) = match cols[9] {
            "auto" => (FidelityBackdropMode::Auto, 0u8),
            "opaque" => (FidelityBackdropMode::Opaque, 1u8),
            "scrim" => (FidelityBackdropMode::ScrimOnly, 2u8),
            "vib" => (FidelityBackdropMode::Vibrancy, 3u8),
            other => panic!("{id}: bad backdrop {other}"),
        };
        let theme_idx: u8 = cols[10].parse()?;
        let rm = cols[11] == "1";
        let rt = cols[12] == "1";
        let hc = cols[13] == "1";
        let oled = cols[14] == "1";
        let mem = cols[15] == "1";
        let sw_fb = cols[16] == "1";

        let r_snap = FidelityHostSnapshot {
            surface_range: TierRange::new(
                FidelityProfile::from_u8(min_u8).ok_or("bad min tier")?,
                FidelityProfile::from_u8(max_u8).ok_or("bad max tier")?,
            ),
            refresh_rate: RefreshRate::from_millihertz(mhz),
            adapter_kind: adapter_r,
            power_source: power_r,
            thermal_level: thermal_r,
            remote_kind: remote_r,
            probe_health: if probe_ok {
                FidelityProbeHealthMap::all_ok()
            } else {
                FidelityProbeHealthMap::headless_unsupported()
            },
            backdrop_mode: bm_r,
            theme_index: theme_idx,
            reduced_motion: rm,
            reduced_transparency: rt,
            high_contrast: hc,
            true_black_oled: oled,
            memory_pressure: mem,
            software_fallback: sw_fb,
        };
        let s_snap = SrxFidelitySnapshotPod {
            min_tier: min_u8,
            max_tier: max_u8,
            refresh_mhz: mhz,
            adapter_kind: adapter_s,
            power_source: power_s,
            thermal_level: thermal_s,
            remote_kind: remote_s,
            probe_ok: u8::from(probe_ok),
            backdrop_mode: bm_s,
            theme_index: theme_idx,
            reduced_motion: u8::from(rm),
            reduced_transparency: u8::from(rt),
            high_contrast: u8::from(hc),
            true_black_oled: u8::from(oled),
            memory_pressure: u8::from(mem),
            software_fallback: u8::from(sw_fb),
        };
        let mut r_eng = FidelityPolicyKernel::new(r_snap, 0);
        let mut s_eng = sn_core::fidelity_engine_new(s_snap, 0);

        let (req_mode_r, req_mode_s, req_pin_s) = match cols[17] {
            "auto" => (FidelityMode::Auto, 0u8, 0u8),
            "p0" => (FidelityMode::Pinned(FidelityProfile::F0), 1, 0),
            "p1" => (FidelityMode::Pinned(FidelityProfile::F1), 1, 1),
            "p2" => (FidelityMode::Pinned(FidelityProfile::F2), 1, 2),
            "p3" => (FidelityMode::Pinned(FidelityProfile::F3), 1, 3),
            "p4" => (FidelityMode::Pinned(FidelityProfile::F4), 1, 4),
            "p5" => (FidelityMode::Pinned(FidelityProfile::F5), 1, 5),
            other => panic!("{id}: bad req_mode {other}"),
        };
        let _ = r_eng.set_mode(req_mode_r, 0);
        let _ = sn_core::fidelity_set_mode(&mut s_eng, req_mode_s, req_pin_s, 0);

        if cols[18] != "none" {
            let max_c: u8 = cols[18].parse()?;
            let _ = r_eng.apply_external_pressure(
                FidelityPressureEvent {
                    host_ceiling: Some(HostPolicyCeiling {
                        max_tier: FidelityProfile::from_u8(max_c).ok_or("bad host ceil")?,
                        domain_id: 1,
                        reason_code: 1,
                    }),
                    pressure_active: true,
                    ..FidelityPressureEvent::default()
                },
                10,
            );
            let _ = sn_core::fidelity_apply_pressure(
                &mut s_eng,
                SrxFidelityPressurePod {
                    has_host_ceiling: 1,
                    host_max_tier: max_c,
                    software_fallback: 0,
                    memory_pressure: 0,
                    has_thermal: 0,
                    thermal_level: 0,
                    has_power: 0,
                    power_source: 0,
                    pressure_active: 1,
                },
                10,
            );
        }

        if cols[19] != "none" {
            let mut now_ms = 0u64;
            for stage in cols[19].split(';') {
                let parts: Vec<&str> = stage.split(':').collect();
                let count: u32 = parts[0].parse()?;
                let frame_us: u64 = parts[1].parse()?;
                let step_ms: u64 = parts[2].parse()?;
                for _ in 0..count {
                    now_ms = now_ms.saturating_add(step_ms);
                    let _ = r_eng.record_frame(frame_us, now_ms);
                    let _ = sn_core::fidelity_record_frame(&mut s_eng, frame_us, now_ms);
                }
            }
        }

        let r_st = r_eng.state();
        let s_st = sn_core::fidelity_state(&s_eng);
        assert_eq!(s_st.effective, r_st.effective.as_u8(), "{id}: effective");
        assert_eq!(s_st.clamp_mask, r_st.clamp_mask.bits(), "{id}: clamp_mask");
        let (r_opaque, r_scrim) = match r_st.backdrop {
            EffectiveBackdropPresentation::OpaqueOccluded => (1u8, 10_000u16),
            EffectiveBackdropPresentation::TranslucentWithScrim { scrim_min_bps } => {
                (0u8, scrim_min_bps.value())
            }
        };
        assert_eq!(s_st.backdrop_opaque, r_opaque, "{id}: backdrop_opaque");
        assert_eq!(s_st.scrim_min_bps, r_scrim, "{id}: scrim_min_bps");
        assert_eq!(
            s_st.oscillation_level, r_st.oscillation_level,
            "{id}: oscillation_level"
        );
        assert_eq!(
            s_st.session_latched != 0,
            r_st.session_latched,
            "{id}: session_latched"
        );
        assert_eq!(s_st.ewma_p95_us, r_st.ewma_p95_us, "{id}: ewma_p95_us");
        checked += 1;
    }
    assert!(checked >= 30, "expected >= 30 vectors, got {checked}");
    Ok(())
}
