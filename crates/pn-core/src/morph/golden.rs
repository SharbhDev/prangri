//! Golden YAML conformance vectors for `MorphPolicyEngine`.

use super::{
    BackdropMode, DisplayColorSpace, EffectIntent, ExternalPressureEvent, FidelityProfile,
    GpuAdapterKind, HostCapabilitySnapshot, MorphPolicyEngine, MorphSliderState, PowerSource,
    ProbeHealth, ProbeHealthMap, RemoteKind, STABILITY_STEP_UP_MS, ThermalLevel, TierRange,
    target_budget_us,
};

fn append_vector_yaml(
    out: &mut String,
    name: &str,
    snapshot: &HostCapabilitySnapshot,
    intent: EffectIntent,
) {
    let pacing_us = target_budget_us(snapshot.display_refresh_mhz);
    out.push_str(&format!(
        "  - name: {name}\n\
         \x20   profile: {}\n\
         \x20   effect_mix_bps: {}\n\
         \x20   blur_enabled: {}\n\
         \x20   shadow_enabled: {}\n\
         \x20   motion_horizon_ms: {}\n\
         \x20   pacing_us: {pacing_us}\n",
        intent.profile.as_str(),
        intent.effect_mix_bps,
        intent.blur_enabled,
        intent.shadow_enabled,
        intent.motion_horizon_ms
    ));
}

/// Formats deterministic YAML conformance vectors matching `srx-kit::morph`.
pub fn format_golden_vectors_yaml(
    cases: &[(
        &str,
        &HostCapabilitySnapshot,
        &MorphSliderState,
        &[ExternalPressureEvent],
        u64,
    )],
) -> String {
    let mut out = String::from("vectors:\n");
    for (name, snapshot, slider, pressure, now_ms) in cases {
        let mut engine = MorphPolicyEngine::new(TierRange::new(
            FidelityProfile::Flat,
            FidelityProfile::Optical,
        ));
        let intent = engine.evaluate(snapshot, slider, pressure, *now_ms);
        append_vector_yaml(&mut out, name, snapshot, intent);
    }
    out
}

/// Emits the canonical 20-scenario conformance fixture covering `F0`-`F5` constraints.
pub fn canonical_golden_vectors_yaml() -> String {
    let base = HostCapabilitySnapshot {
        display_refresh_mhz: 144_000,
        vrr_capable: Some(true),
        oled_panel_hint: Some(true),
        gpu_kind: GpuAdapterKind::Discrete,
        supports_verified_backdrop_blur: true,
        total_ram_bytes: Some(32 * 1024 * 1024 * 1024),
        available_ram_bytes: Some(24 * 1024 * 1024 * 1024),
        vram_budget_bytes: Some(12 * 1024 * 1024 * 1024),
        vram_usage_bytes: Some(1024 * 1024 * 1024),
        power_source: PowerSource::Ac,
        thermal_state: ThermalLevel::Nominal,
        psi_some_avg10_bps: 0,
        remote_session: RemoteKind::Local,
        os_reduced_motion: false,
        os_reduced_transparency: false,
        high_contrast: false,
        true_black_oled: false,
        backdrop_mode: BackdropMode::Auto,
        display_color_space: DisplayColorSpace::DisplayP3,
        max_refresh_hz: None,
        org_mdm_max_fidelity: None,
        health: ProbeHealthMap::all_live(),
    };
    let manual_layered = MorphSliderState {
        auto: false,
        level_pct: FidelityProfile::Layered.default_level_pct(),
        preferred_profile: Some(FidelityProfile::Layered),
        ..MorphSliderState::default()
    };
    let manual_optical = MorphSliderState {
        auto: false,
        level_pct: FidelityProfile::Optical.default_level_pct(),
        preferred_profile: Some(FidelityProfile::Optical),
        ..MorphSliderState::default()
    };
    let auto_slider = MorphSliderState::default();
    let llm_pressure = [ExternalPressureEvent {
        seq: 1,
        psi_some_avg10_bps: 0,
        available_bytes: 24 * 1024 * 1024 * 1024,
        llm_active: true,
        vram_budget_bytes: None,
        vram_usage_bytes: None,
    }];

    let mut hz480 = base.clone();
    hz480.display_refresh_mhz = 480_000;

    let mut sw = base.clone();
    sw.gpu_kind = GpuAdapterKind::Software;
    sw.supports_verified_backdrop_blur = false;

    let mut battery = base.clone();
    battery.power_source = PowerSource::Battery;

    let mut hc = base.clone();
    hc.high_contrast = true;

    let mut oled = base.clone();
    oled.true_black_oled = true;

    let mut unknown_gpu = base.clone();
    unknown_gpu.health.gpu = ProbeHealth::Unsupported;

    let mut ssh = base.clone();
    ssh.remote_session = RemoteKind::Ssh;

    let mut hz240 = base.clone();
    hz240.display_refresh_mhz = 240_000;

    let mut hz240_vibrancy = hz240.clone();
    hz240_vibrancy.backdrop_mode = BackdropMode::Vibrancy;

    let mut hz360 = base.clone();
    hz360.display_refresh_mhz = 360_000;

    let mut hz540 = base.clone();
    hz540.display_refresh_mhz = 540_000;

    let mut hz0 = base.clone();
    hz0.display_refresh_mhz = 0;

    let mut mdm_flat = base.clone();
    mdm_flat.org_mdm_max_fidelity = Some(FidelityProfile::Flat);

    let mut thermal_critical = base.clone();
    thermal_critical.thermal_state = ThermalLevel::Critical;

    let mut reduced_a11y = base.clone();
    reduced_a11y.os_reduced_motion = true;
    reduced_a11y.os_reduced_transparency = true;

    let cases: [(
        &str,
        &HostCapabilitySnapshot,
        &MorphSliderState,
        &[ExternalPressureEvent],
        bool,
    ); 20] = [
        (
            "auto_live_144hz_starts_balanced",
            &base,
            &auto_slider,
            &[],
            false,
        ),
        (
            "manual_144hz_layered_vibrancy",
            &base,
            &manual_layered,
            &[],
            true,
        ),
        (
            "manual_480hz_layered_opaque",
            &hz480,
            &manual_layered,
            &[],
            true,
        ),
        ("sw_raster_flat", &sw, &manual_layered, &[], true),
        (
            "laptop_battery_saver_balanced",
            &battery,
            &manual_layered,
            &[],
            true,
        ),
        (
            "llm_active_yield",
            &base,
            &manual_layered,
            &llm_pressure,
            true,
        ),
        ("high_contrast_flat", &hc, &manual_layered, &[], true),
        (
            "true_black_oled_balanced",
            &oled,
            &manual_layered,
            &[],
            true,
        ),
        (
            "unknown_gpu_probe_fail_closed",
            &unknown_gpu,
            &manual_layered,
            &[],
            true,
        ),
        ("remote_ssh_terminal_flat", &ssh, &manual_layered, &[], true),
        (
            "manual_240hz_layered_opaque",
            &hz240,
            &manual_layered,
            &[],
            true,
        ),
        (
            "manual_240hz_explicit_vibrancy",
            &hz240_vibrancy,
            &manual_layered,
            &[],
            true,
        ),
        (
            "manual_360hz_layered_opaque",
            &hz360,
            &manual_layered,
            &[],
            true,
        ),
        (
            "manual_540hz_layered_opaque",
            &hz540,
            &manual_layered,
            &[],
            true,
        ),
        (
            "zero_refresh_fallback_60hz",
            &hz0,
            &manual_layered,
            &[],
            true,
        ),
        (
            "org_mdm_tighten_only_flat",
            &mdm_flat,
            &manual_layered,
            &[],
            true,
        ),
        (
            "thermal_critical_clamp",
            &thermal_critical,
            &manual_layered,
            &[],
            true,
        ),
        (
            "os_reduced_motion_and_transparency",
            &reduced_a11y,
            &manual_layered,
            &[],
            true,
        ),
        (
            "manual_144hz_optical_workstation",
            &base,
            &manual_optical,
            &[],
            true,
        ),
        (
            "manual_480hz_optical_opaque",
            &hz480,
            &manual_optical,
            &[],
            true,
        ),
    ];

    let mut out = String::from("vectors:\n");
    for (name, snapshot, slider, pressure, settle) in cases {
        let mut engine = MorphPolicyEngine::new(TierRange::new(
            FidelityProfile::Flat,
            FidelityProfile::Optical,
        ));
        let intent = if settle {
            let _ = engine.evaluate(snapshot, slider, pressure, 0);
            let _ = engine.evaluate(snapshot, slider, pressure, STABILITY_STEP_UP_MS + 1_000);
            let _ = engine.evaluate(snapshot, slider, pressure, STABILITY_STEP_UP_MS + 2_000);
            engine.evaluate(snapshot, slider, pressure, 2 * STABILITY_STEP_UP_MS + 3_000)
        } else {
            engine.evaluate(snapshot, slider, pressure, 1_000)
        };
        append_vector_yaml(&mut out, name, snapshot, intent);
    }
    out
}
