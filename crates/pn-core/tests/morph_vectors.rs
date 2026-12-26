//! Curated static conformance vector suite for `pn_core::morph::FidelityPolicyKernel`.

use pn_core::{
    EffectiveBackdropPresentation, FidelityAdapterKind, FidelityBackdropMode, FidelityClampMask,
    FidelityHostSnapshot, FidelityMode, FidelityPolicyKernel, FidelityPowerSource,
    FidelityPressureEvent, FidelityProbeHealthMap, FidelityProfile, FidelityRemoteKind,
    FidelityThermalLevel, HostPolicyCeiling, RefreshRate, TierRange,
};

const VECTORS_TXT: &str = include_str!("../../../.srx/morph-vectors-v1.txt");

fn parse_tier(raw: &str) -> FidelityProfile {
    match raw {
        "0" => FidelityProfile::F0,
        "1" => FidelityProfile::F1,
        "2" => FidelityProfile::F2,
        "3" => FidelityProfile::F3,
        "4" => FidelityProfile::F4,
        "5" => FidelityProfile::F5,
        other => panic!("invalid tier '{other}'"),
    }
}

fn parse_bool(raw: &str) -> bool {
    match raw {
        "0" => false,
        "1" => true,
        other => panic!("invalid bool '{other}'"),
    }
}

fn parse_hex_u16(raw: &str) -> u16 {
    let trimmed = raw
        .strip_prefix("0x")
        .unwrap_or_else(|| panic!("expected 0x prefix in '{raw}'"));
    u16::from_str_radix(trimmed, 16).unwrap_or_else(|e| panic!("bad hex '{raw}': {e}"))
}

#[test]
fn morph_vectors_v1_all_pass_exact() {
    let mut executed = 0usize;
    for raw_line in VECTORS_TXT.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('|').collect();
        assert_eq!(cols.len(), 26, "vector line column count mismatch: {line}");

        let id = cols[0];
        let min_tier = parse_tier(cols[1]);
        let max_tier = parse_tier(cols[2]);
        let refresh_mhz: u32 = cols[3]
            .parse()
            .unwrap_or_else(|e| panic!("{id}: bad refresh_mhz: {e}"));
        let adapter_kind = match cols[4] {
            "hw_d" => FidelityAdapterKind::HardwareDiscrete,
            "hw_i" => FidelityAdapterKind::HardwareIntegrated,
            "sw" => FidelityAdapterKind::Software,
            "headless" => FidelityAdapterKind::Headless,
            other => panic!("{id}: bad adapter '{other}'"),
        };
        let power_source = match cols[5] {
            "ac" => FidelityPowerSource::Ac,
            "bat" => FidelityPowerSource::Battery,
            "low" => FidelityPowerSource::LowPowerBattery,
            "unk" => FidelityPowerSource::Unknown,
            other => panic!("{id}: bad power '{other}'"),
        };
        let thermal_level = match cols[6] {
            "nom" => FidelityThermalLevel::Nominal,
            "fair" => FidelityThermalLevel::Fair,
            "ser" => FidelityThermalLevel::Serious,
            "crit" => FidelityThermalLevel::Critical,
            other => panic!("{id}: bad thermal '{other}'"),
        };
        let remote_kind = match cols[7] {
            "local" => FidelityRemoteKind::Local,
            "rdp" => FidelityRemoteKind::Rdp,
            "vnc" => FidelityRemoteKind::Vnc,
            "ssh" => FidelityRemoteKind::Ssh,
            "headless" => FidelityRemoteKind::Headless,
            other => panic!("{id}: bad remote '{other}'"),
        };
        let probe_health = if parse_bool(cols[8]) {
            FidelityProbeHealthMap::all_ok()
        } else {
            FidelityProbeHealthMap::headless_unsupported()
        };
        let backdrop_mode = match cols[9] {
            "auto" => FidelityBackdropMode::Auto,
            "opaque" => FidelityBackdropMode::Opaque,
            "scrim" => FidelityBackdropMode::ScrimOnly,
            "vib" => FidelityBackdropMode::Vibrancy,
            other => panic!("{id}: bad backdrop_mode '{other}'"),
        };
        let theme_index: u8 = cols[10]
            .parse()
            .unwrap_or_else(|e| panic!("{id}: bad theme_idx: {e}"));
        let snap = FidelityHostSnapshot {
            surface_range: TierRange::new(min_tier, max_tier),
            refresh_rate: RefreshRate::from_millihertz(refresh_mhz),
            adapter_kind,
            power_source,
            thermal_level,
            remote_kind,
            probe_health,
            backdrop_mode,
            theme_index,
            reduced_motion: parse_bool(cols[11]),
            reduced_transparency: parse_bool(cols[12]),
            high_contrast: parse_bool(cols[13]),
            true_black_oled: parse_bool(cols[14]),
            memory_pressure: parse_bool(cols[15]),
            software_fallback: parse_bool(cols[16]),
        };

        let mut engine = FidelityPolicyKernel::new(snap, 0);
        let req_mode = match cols[17] {
            "auto" => FidelityMode::Auto,
            "p0" => FidelityMode::Pinned(FidelityProfile::F0),
            "p1" => FidelityMode::Pinned(FidelityProfile::F1),
            "p2" => FidelityMode::Pinned(FidelityProfile::F2),
            "p3" => FidelityMode::Pinned(FidelityProfile::F3),
            "p4" => FidelityMode::Pinned(FidelityProfile::F4),
            "p5" => FidelityMode::Pinned(FidelityProfile::F5),
            other => panic!("{id}: bad req_mode '{other}'"),
        };
        let _ = engine.set_mode(req_mode, 0);

        if cols[18] != "none" {
            let max_ceil = parse_tier(cols[18]);
            let _ = engine.apply_external_pressure(
                FidelityPressureEvent {
                    host_ceiling: Some(HostPolicyCeiling {
                        max_tier: max_ceil,
                        domain_id: 1,
                        reason_code: 1,
                    }),
                    pressure_active: true,
                    ..FidelityPressureEvent::default()
                },
                10,
            );
        }

        if cols[19] != "none" {
            let mut now_ms = 0u64;
            for stage in cols[19].split(';') {
                let parts: Vec<&str> = stage.split(':').collect();
                assert_eq!(parts.len(), 3, "{id}: bad stage '{stage}'");
                let count: u32 = parts[0]
                    .parse()
                    .unwrap_or_else(|e| panic!("{id}: bad count: {e}"));
                let frame_us: u64 = parts[1]
                    .parse()
                    .unwrap_or_else(|e| panic!("{id}: bad frame_us: {e}"));
                let step_ms: u64 = parts[2]
                    .parse()
                    .unwrap_or_else(|e| panic!("{id}: bad step_ms: {e}"));
                for _ in 0..count {
                    now_ms = now_ms.saturating_add(step_ms);
                    let _ = engine.record_frame(frame_us, now_ms);
                }
            }
        }

        let exp_tier = parse_tier(cols[20]);
        let exp_mask = FidelityClampMask::from_bits(parse_hex_u16(cols[21]));
        let exp_opaque = parse_bool(cols[22]);
        let exp_osc: u8 = cols[23]
            .parse()
            .unwrap_or_else(|e| panic!("{id}: bad exp_osc: {e}"));
        let exp_latched = parse_bool(cols[24]);
        let exp_ewma_min: u64 = cols[25]
            .parse()
            .unwrap_or_else(|e| panic!("{id}: bad exp_ewma_min: {e}"));

        let st = engine.state();
        assert_eq!(st.effective, exp_tier, "{id}: effective tier mismatch");
        assert_eq!(
            st.clamp_mask,
            exp_mask,
            "{id}: clamp_mask mismatch (got 0x{:04x}, exp 0x{:04x})",
            st.clamp_mask.bits(),
            exp_mask.bits()
        );
        let is_opaque = st.backdrop == EffectiveBackdropPresentation::OpaqueOccluded;
        assert_eq!(is_opaque, exp_opaque, "{id}: backdrop opacity mismatch");
        assert_eq!(st.oscillation_level, exp_osc, "{id}: oscillation mismatch");
        assert_eq!(
            st.session_latched, exp_latched,
            "{id}: session_latched mismatch"
        );
        assert!(
            st.ewma_p95_us >= exp_ewma_min,
            "{id}: ewma_p95_us {} < expected min {exp_ewma_min}",
            st.ewma_p95_us
        );
        executed += 1;
    }
    assert!(executed >= 30, "expected >= 30 vectors, got {executed}");
}
