use super::*;

#[test]
fn refresh_rate_bounds_and_default() {
    assert_eq!(RefreshRate::from_millihertz(0).millihertz(), 60_000);
    assert_eq!(RefreshRate::from_millihertz(500).millihertz(), 1_000);
    assert_eq!(
        RefreshRate::from_millihertz(2_000_000).millihertz(),
        1_000_000
    );
    assert_eq!(RefreshRate::from_hz(120).interval_us(), 8_333);
    assert_eq!(RefreshRate::from_hz(480).interval_ns(), 2_083_333);
    assert_eq!(RefreshRate::from_hz(480).interval_us(), 2_083);
    assert!(!RefreshRate::from_hz(144).is_high_rate_opaque());
    assert!(RefreshRate::from_hz(145).is_high_rate_opaque());
}

#[test]
#[allow(deprecated)]
fn deprecated_uncapped_interval_matches_clamped_path_in_range() {
    // The deprecation note names `RefreshRate::from_millihertz(mhz).interval_us()` as the
    // replacement. Both paths agree for `0` and every in-range millihertz value.
    for mhz in [0u32, 1_000, 60_000, 120_000, 144_000, 540_000, 1_000_000] {
        assert_eq!(
            uncapped_interval_us(mhz),
            RefreshRate::from_millihertz(mhz).interval_us(),
            "mhz={mhz}"
        );
    }
    // Out-of-range inputs diverge: the clamped path bounds them to `1..=1_000 Hz`.
    assert_eq!(uncapped_interval_us(1), 1_000_000_000);
    assert_eq!(RefreshRate::from_millihertz(1).interval_us(), 1_000_000);
    assert_eq!(uncapped_interval_us(2_000_000), 500);
    assert_eq!(RefreshRate::from_millihertz(2_000_000).interval_us(), 1_000);
}

#[test]
fn inverted_tier_range_normalizes_fail_closed() {
    let range = TierRange::new(FidelityProfile::F4, FidelityProfile::F2);
    assert_eq!(range.min, FidelityProfile::F2);
    assert_eq!(range.max, FidelityProfile::F2);
    assert_eq!(range.clamp(FidelityProfile::F4), FidelityProfile::F2);
    assert_eq!(range.clamp(FidelityProfile::F0), FidelityProfile::F2);
}

#[test]
fn histogram_handles_1000hz_and_initializes_ewma_directly() {
    let snap = FidelityHostSnapshot {
        refresh_rate: RefreshRate::from_hz(1_000),
        ..FidelityHostSnapshot::default()
    };
    let mut engine = FidelityPolicyKernel::new(snap, 0);

    for i in 1u64..=750 {
        let _ = engine.record_frame(1_000, i);
    }
    assert!(engine.ewma_p95_us() >= 1_000);
    assert!(engine.ewma_p95_us() <= 1_100);
}

#[test]
fn host_policy_bypasses_rate_limit_without_advancing_oscillation() {
    let mut engine = FidelityPolicyKernel::new(FidelityHostSnapshot::default(), 1_000);
    assert_eq!(engine.state().effective, FidelityProfile::F5);

    let st = engine.apply_external_pressure(
        FidelityPressureEvent {
            host_ceiling: Some(HostPolicyCeiling {
                max_tier: FidelityProfile::F3,
                domain_id: 1,
                reason_code: 42,
            }),
            pressure_active: true,
            ..FidelityPressureEvent::default()
        },
        1_050,
    );
    assert_eq!(st.effective, FidelityProfile::F3);
    assert!(st.clamp_mask.contains(FidelityClampMask::HOST_POLICY));
    assert_eq!(st.oscillation_level, 0);
    assert!(!st.session_latched);
    assert_eq!(engine.transition_len(), 1);
}

#[test]
fn frame_budget_oscillation_escalates_and_latches_session() {
    let snap = FidelityHostSnapshot {
        refresh_rate: RefreshRate::from_hz(60),
        ..FidelityHostSnapshot::default()
    };
    let mut engine = FidelityPolicyKernel::new(snap, 0);
    let mut now_ms = 0u64;

    for _ in 0..4 {
        now_ms += WINDOW_DURATION_MS;
        let _ = engine.record_frame(40_000, now_ms);
    }
    let st = engine.state();
    assert_eq!(st.effective, FidelityProfile::F2);
    assert_eq!(st.oscillation_level, 4);
    assert!(st.session_latched);
}

#[test]
fn dormant_wake_and_clean_active_step_up_require_both_counters() {
    let snap = FidelityHostSnapshot {
        refresh_rate: RefreshRate::from_hz(60),
        ..FidelityHostSnapshot::default()
    };
    let mut engine = FidelityPolicyKernel::new(snap, 0);
    let _ = engine.record_frame(40_000, WINDOW_DURATION_MS);
    assert_eq!(engine.state().effective, FidelityProfile::F4);
    assert_eq!(engine.state().oscillation_level, 1);

    let mut now = WINDOW_DURATION_MS + 40_000;
    let _ = engine.record_frame(8_000, now);
    assert_eq!(engine.state().effective, FidelityProfile::F4);

    for _ in 0..35 {
        now += 200;
        let _ = engine.record_frame(8_000, now);
    }
    assert_eq!(engine.state().effective, FidelityProfile::F5);
}

#[test]
fn clock_regression_does_not_corrupt_state() {
    let mut engine = FidelityPolicyKernel::new(FidelityHostSnapshot::default(), 50_000);
    let st = engine.record_frame(8_000, 1_000);
    assert_eq!(st.effective, FidelityProfile::F5);
}

#[test]
fn theme_scrim_table_snaps_high_values_to_opaque() {
    assert_eq!(theme_scrim_min_bps(6), Bps::OPAQUE);
    assert_eq!(theme_scrim_min_bps(22), Bps::OPAQUE);
    assert_eq!(theme_scrim_min_bps(23), Bps::OPAQUE);
    assert_eq!(theme_scrim_min_bps(99), Bps::OPAQUE);
}

#[test]
fn histogram_is_64_byte_pod_and_morph_ring_wraps_cleanly() {
    assert_eq!(core::mem::size_of::<TumblingHistogram>(), 64);
    let mut engine = MorphPolicyEngine::new(TierRange::new(
        FidelityProfile::Flat,
        FidelityProfile::Optical,
    ));
    let snap = HostCapabilitySnapshot::default();
    let slider_flat = MorphSliderState {
        auto: false,
        level_pct: FidelityProfile::Flat.default_level_pct(),
        preferred_profile: Some(FidelityProfile::Flat),
        ..MorphSliderState::default()
    };
    let slider_optical = MorphSliderState {
        auto: false,
        level_pct: FidelityProfile::Optical.default_level_pct(),
        preferred_profile: Some(FidelityProfile::Optical),
        ..MorphSliderState::default()
    };
    for i in 0..15u64 {
        let s = if i % 2 == 0 {
            &slider_flat
        } else {
            &slider_optical
        };
        let _ = engine.evaluate(&snap, s, &[], i * 10_000);
    }
    assert!(engine.transition_count() <= MAX_MORPH_TRANSITION_RECORDS);
    let drained = engine.drain_transitions();
    assert!(drained.len() <= MAX_MORPH_TRANSITION_RECORDS);
    assert_eq!(engine.transition_count(), 0);
}

#[test]
fn fidelity_profile_radii_follow_concentric_scale() {
    assert_eq!(FidelityProfile::Plain.card_radius_px(), 0);
    assert_eq!(FidelityProfile::Plain.control_radius_px(), 0);
    assert_eq!(FidelityProfile::Plain.inner_radius_px(), 0);
    assert_eq!(FidelityProfile::Plain.badge_radius_px(), 0);

    assert_eq!(FidelityProfile::Balanced.card_radius_px(), 12);
    assert_eq!(FidelityProfile::Balanced.control_radius_px(), 10);
    assert_eq!(FidelityProfile::Balanced.inner_radius_px(), 7);
    assert_eq!(FidelityProfile::Balanced.badge_radius_px(), 6);
    assert_eq!(FidelityProfile::Plain.pill_radius_px(), 0);
    assert_eq!(FidelityProfile::Solid.pill_radius_px(), 4);
    assert_eq!(FidelityProfile::Balanced.pill_radius_px(), 999);

    for tier in [
        FidelityProfile::Flat,
        FidelityProfile::Balanced,
        FidelityProfile::Layered,
        FidelityProfile::Optical,
    ] {
        assert_eq!(tier.inner_radius_px() + 3, tier.control_radius_px());
        assert_eq!(tier.pill_radius_px(), 999);
    }
}

#[test]
fn vram_pressure_clamp_elevated_critical_none_and_override() {
    let gib = 1_073_741_824u64;
    let full = TierRange::new(FidelityProfile::Plain, FidelityProfile::Optical);
    let healthy = HostCapabilitySnapshot {
        display_refresh_mhz: 144_000,
        vrr_capable: Some(true),
        oled_panel_hint: Some(false),
        gpu_kind: GpuAdapterKind::Discrete,
        supports_verified_backdrop_blur: true,
        total_ram_bytes: Some(32 * gib),
        available_ram_bytes: Some(24 * gib),
        vram_budget_bytes: Some(12 * gib),
        vram_usage_bytes: Some(2 * gib),
        power_source: PowerSource::Ac,
        thermal_state: ThermalLevel::Nominal,
        psi_some_avg10_bps: 0,
        remote_session: RemoteKind::Local,
        os_reduced_motion: false,
        os_reduced_transparency: false,
        high_contrast: false,
        true_black_oled: false,
        backdrop_mode: BackdropMode::Auto,
        display_color_space: DisplayColorSpace::Srgb,
        max_refresh_hz: None,
        org_mdm_max_fidelity: None,
        health: ProbeHealthMap::all_live(),
    };
    let slider = MorphSliderState {
        auto: false,
        level_pct: FidelityProfile::Optical.default_level_pct(),
        preferred_profile: Some(FidelityProfile::Optical),
        ..MorphSliderState::default()
    };

    // 1. Unknown usage does not clamp.
    let mut no_usage = healthy.clone();
    no_usage.vram_usage_bytes = None;
    let mut eng = MorphPolicyEngine::new(full);
    assert_eq!(
        eng.evaluate(&no_usage, &slider, &[], 0).profile,
        FidelityProfile::Balanced
    );
    eng.evaluate(&no_usage, &slider, &[], 5_500);
    assert!(!eng.clamp_mask().contains(FidelityClampMask::VRAM_PRESSURE));

    // 2. Elevated (85% used) caps to Balanced with VramPressure (rate-limited).
    let mut elevated = healthy.clone();
    elevated.vram_usage_bytes = Some((12 * gib * 85) / 100);
    let mut eng_elev = MorphPolicyEngine::new(full);
    for t in [0u64, 5_500, 6_000, 11_500] {
        eng_elev.evaluate(&healthy, &slider, &[], t);
    }
    assert_eq!(eng_elev.active_profile(), FidelityProfile::Optical);
    assert_eq!(
        eng_elev.evaluate(&elevated, &slider, &[], 11_600).profile,
        FidelityProfile::Optical
    );
    let elev_intent = eng_elev.evaluate(&elevated, &slider, &[], 12_000);
    assert_eq!(elev_intent.profile, FidelityProfile::Balanced);
    assert!(
        eng_elev
            .clamp_mask()
            .contains(FidelityClampMask::VRAM_PRESSURE)
    );
    let last_elev_reason = eng_elev
        .transition_at(eng_elev.transition_count() - 1)
        .and_then(|t| t.reason);
    assert_eq!(last_elev_reason, Some(ClampReason::VramPressure));

    // 3. Critical (92% used) drops immediately to Flat.
    let mut crit = healthy.clone();
    crit.vram_usage_bytes = Some((12 * gib * 92) / 100);
    let crit_intent = eng_elev.evaluate(&crit, &slider, &[], 12_050);
    assert_eq!(crit_intent.profile, FidelityProfile::Flat);
    assert!(
        eng_elev
            .clamp_mask()
            .contains(FidelityClampMask::VRAM_PRESSURE)
    );
    let last_crit_reason = eng_elev
        .transition_at(eng_elev.transition_count() - 1)
        .and_then(|t| t.reason);
    assert_eq!(last_crit_reason, Some(ClampReason::VramPressure));

    // 4. ExternalPressureEvent VRAM overrides healthy HostCapabilitySnapshot VRAM.
    let mut eng_ov = MorphPolicyEngine::new(full);
    let ev = [ExternalPressureEvent {
        seq: 1,
        psi_some_avg10_bps: 0,
        available_bytes: 24 * gib,
        llm_active: false,
        vram_budget_bytes: Some(8 * gib),
        vram_usage_bytes: Some(8 * gib - 256 * 1024 * 1024),
    }];
    let ov_intent = eng_ov.evaluate(&healthy, &slider, &ev, 0);
    assert_eq!(ov_intent.profile, FidelityProfile::Flat);
    assert!(
        eng_ov
            .clamp_mask()
            .contains(FidelityClampMask::VRAM_PRESSURE)
    );
    let last_ov_reason = eng_ov
        .transition_at(eng_ov.transition_count() - 1)
        .and_then(|t| t.reason);
    assert_eq!(last_ov_reason, Some(ClampReason::VramPressure));
}

#[test]
fn classify_and_apply_vram_pressure_thresholds() {
    let gib = 1_024 * 1_024 * 1_024u64;
    assert_eq!(
        classify_vram_pressure(None, Some(100)),
        VramPressureLevel::None
    );
    assert_eq!(
        classify_vram_pressure(Some(0), Some(100)),
        VramPressureLevel::None
    );
    assert_eq!(
        classify_vram_pressure(Some(8 * gib), None),
        VramPressureLevel::None
    );
    assert_eq!(
        classify_vram_pressure(Some(12 * gib), Some(4 * gib)),
        VramPressureLevel::None
    );
    // 80% used -> Elevated
    assert_eq!(
        classify_vram_pressure(Some(10 * gib), Some(8 * gib)),
        VramPressureLevel::Elevated
    );
    // < 1 GiB free on large GPU (even < 80% used if huge budget)
    assert_eq!(
        classify_vram_pressure(Some(2 * gib), Some(gib + 1)),
        VramPressureLevel::Elevated
    );
    // 90% used -> Critical
    assert_eq!(
        classify_vram_pressure(Some(10 * gib), Some(9 * gib)),
        VramPressureLevel::Critical
    );
    // < 512 MiB free -> Critical
    assert_eq!(
        classify_vram_pressure(Some(2 * gib), Some(2 * gib - 256 * 1_024 * 1_024)),
        VramPressureLevel::Critical
    );
    // Usage > budget -> Critical
    assert_eq!(
        classify_vram_pressure(Some(8 * gib), Some(9 * gib)),
        VramPressureLevel::Critical
    );
    assert_eq!(VramPressureLevel::from_u8(0), VramPressureLevel::None);
    assert_eq!(VramPressureLevel::from_u8(1), VramPressureLevel::Elevated);
    assert_eq!(VramPressureLevel::from_u8(99), VramPressureLevel::Critical);

    let snap = FidelityHostSnapshot {
        surface_range: TierRange::new(FidelityProfile::Flat, FidelityProfile::Optical),
        refresh_rate: RefreshRate::from_millihertz(120_000),
        adapter_kind: FidelityAdapterKind::HardwareDiscrete,
        power_source: FidelityPowerSource::Ac,
        thermal_level: FidelityThermalLevel::Nominal,
        remote_kind: FidelityRemoteKind::Local,
        probe_health: FidelityProbeHealthMap::all_ok(),
        backdrop_mode: FidelityBackdropMode::Auto,
        theme_index: 0,
        ..FidelityHostSnapshot::default()
    };
    let base = FidelityPolicyKernel::new(snap, 0).state();
    assert_eq!(base.effective, FidelityProfile::Optical);

    let none_st = apply_vram_pressure_to_control_state(base, Some(12 * gib), Some(2 * gib));
    assert_eq!(none_st, base);

    let elev_st = apply_vram_pressure_to_control_state(base, Some(10 * gib), Some(8 * gib));
    assert_eq!(elev_st.effective, FidelityProfile::Balanced);
    assert!(
        elev_st
            .clamp_mask
            .contains(FidelityClampMask::VRAM_PRESSURE)
    );
    assert_eq!(elev_st.backdrop, base.backdrop);

    let crit_st = apply_vram_pressure_to_control_state(base, Some(10 * gib), Some(9 * gib));
    assert_eq!(crit_st.effective, FidelityProfile::Flat);
    assert!(
        crit_st
            .clamp_mask
            .contains(FidelityClampMask::VRAM_PRESSURE)
    );
    assert_eq!(
        crit_st.backdrop,
        EffectiveBackdropPresentation::OpaqueOccluded
    );
}

fn healthy_auto_snapshot() -> HostCapabilitySnapshot {
    HostCapabilitySnapshot {
        gpu_kind: GpuAdapterKind::Discrete,
        power_source: PowerSource::Ac,
        thermal_state: ThermalLevel::Nominal,
        health: ProbeHealthMap::all_live(),
        ..HostCapabilitySnapshot::default()
    }
}

#[test]
fn sustained_miss_steps_down_the_full_mobile_ladder_without_latch() {
    let snapshot = healthy_auto_snapshot();
    let slider = MorphSliderState::default();
    let mut engine = MorphPolicyEngine::new(TierRange::MOBILE);
    assert_eq!(
        engine.evaluate(&snapshot, &slider, &[], 0).profile,
        FidelityProfile::Balanced
    );

    // Record one 30 ms frame and evaluate once per 10 ms for 3 s at 60 Hz.
    for step in 1..=300u64 {
        let now_ms = step * 10;
        engine.record_frame_time_us(30_000, now_ms);
        let _ = engine.evaluate(&snapshot, &slider, &[], now_ms);
    }

    assert_eq!(engine.active_profile(), FidelityProfile::Solid);
    assert_eq!(engine.transition_count(), 2);
    assert_eq!(
        engine
            .transition_at(0)
            .map(|t| (t.from, t.to, t.reason, t.cooldown_ms)),
        Some((
            FidelityProfile::Balanced,
            FidelityProfile::Flat,
            Some(ClampReason::FrameDeadlineMiss),
            BASE_COOLDOWN_MS
        ))
    );
    assert_eq!(
        engine
            .transition_at(1)
            .map(|t| (t.from, t.to, t.reason, t.cooldown_ms)),
        Some((
            FidelityProfile::Flat,
            FidelityProfile::Solid,
            Some(ClampReason::FrameDeadlineMiss),
            120_000
        ))
    );
    assert!(!engine.is_session_latched());
}

#[test]
fn lifted_mdm_cap_steps_up_from_solid_inside_full_range() {
    let slider = MorphSliderState::default();
    let mut capped = healthy_auto_snapshot();
    capped.org_mdm_max_fidelity = Some(FidelityProfile::Solid);
    let mut engine = MorphPolicyEngine::new(TierRange::FULL);
    assert_eq!(
        engine.evaluate(&capped, &slider, &[], 0).profile,
        FidelityProfile::Solid
    );
    assert_eq!(engine.transition_count(), 1);

    let lifted = healthy_auto_snapshot();
    assert_eq!(
        engine.evaluate(&lifted, &slider, &[], 1_000).profile,
        FidelityProfile::Solid
    );
    let climbed = engine.evaluate(&lifted, &slider, &[], 1_000 + STABILITY_STEP_UP_MS);
    assert_eq!(climbed.profile, FidelityProfile::Flat);
    assert_eq!(engine.transition_count(), 2);
    assert_eq!(
        engine.transition_at(1).map(|t| (t.from, t.to)),
        Some((FidelityProfile::Solid, FidelityProfile::Flat))
    );
}
