//! Morph probe command.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct MorphProbeShadowSummary {
    pub(super) effective: u8,
    pub(super) requested: u8,
    pub(super) clamp_mask: u16,
    pub(super) backdrop_opaque: bool,
    pub(super) scrim_min_bps: u16,
    pub(super) mismatches: u32,
}

pub(super) fn pod_to_host_snapshot(
    pod: &SrxFidelitySnapshotPod,
) -> Result<FidelityHostSnapshot, &'static str> {
    let min_tier = FidelityProfile::from_u8(pod.min_tier).ok_or("bad min_tier")?;
    let max_tier = FidelityProfile::from_u8(pod.max_tier).ok_or("bad max_tier")?;
    let adapter_kind = match pod.adapter_kind {
        0 => FidelityAdapterKind::HardwareDiscrete,
        1 => FidelityAdapterKind::HardwareIntegrated,
        2 => FidelityAdapterKind::Software,
        3 => FidelityAdapterKind::Headless,
        _ => return Err("bad adapter_kind"),
    };
    let power_source = match pod.power_source {
        0 => FidelityPowerSource::Ac,
        1 => FidelityPowerSource::Battery,
        2 => FidelityPowerSource::LowPowerBattery,
        _ => FidelityPowerSource::Unknown,
    };
    let thermal_level = match pod.thermal_level {
        0 => FidelityThermalLevel::Nominal,
        1 => FidelityThermalLevel::Fair,
        2 => FidelityThermalLevel::Serious,
        _ => FidelityThermalLevel::Critical,
    };
    let remote_kind = match pod.remote_kind {
        0 => FidelityRemoteKind::Local,
        1 => FidelityRemoteKind::Rdp,
        2 => FidelityRemoteKind::Vnc,
        3 => FidelityRemoteKind::Ssh,
        _ => FidelityRemoteKind::Headless,
    };
    let backdrop_mode = match pod.backdrop_mode {
        0 => FidelityBackdropMode::Auto,
        1 => FidelityBackdropMode::Opaque,
        2 => FidelityBackdropMode::ScrimOnly,
        _ => FidelityBackdropMode::Vibrancy,
    };

    Ok(FidelityHostSnapshot {
        surface_range: TierRange::new(min_tier, max_tier),
        refresh_rate: RefreshRate::from_millihertz(pod.refresh_mhz),
        adapter_kind,
        power_source,
        thermal_level,
        remote_kind,
        probe_health: if pod.probe_ok != 0 {
            FidelityProbeHealthMap::all_ok()
        } else {
            FidelityProbeHealthMap::headless_unsupported()
        },
        backdrop_mode,
        theme_index: pod.theme_index,
        reduced_motion: pod.reduced_motion != 0,
        reduced_transparency: pod.reduced_transparency != 0,
        high_contrast: pod.high_contrast != 0,
        true_black_oled: pod.true_black_oled != 0,
        memory_pressure: pod.memory_pressure != 0,
        software_fallback: pod.software_fallback != 0,
    })
}

pub(super) fn evaluate_morph_probe(
    backend: RuntimeBackend,
    report: &OsFidelityProbeReport,
) -> Result<MorphProbeShadowSummary, &'static str> {
    let run_rust = || -> Result<MorphProbeShadowSummary, &'static str> {
        let snap = pod_to_host_snapshot(&report.snapshot)?;
        let budget = (report.vram.has_budget != 0).then_some(report.vram.budget_bytes);
        let usage = (report.vram.has_usage != 0).then_some(report.vram.usage_bytes);
        let st = apply_vram_pressure_to_control_state(
            FidelityPolicyKernel::new(snap, 0).state(),
            budget,
            usage,
        );
        let (backdrop_opaque, scrim_min_bps) = match st.backdrop {
            EffectiveBackdropPresentation::OpaqueOccluded => (true, 10_000u16),
            EffectiveBackdropPresentation::TranslucentWithScrim { scrim_min_bps } => {
                (false, scrim_min_bps.value())
            }
        };
        Ok(MorphProbeShadowSummary {
            effective: st.effective.as_u8(),
            requested: st.requested.as_u8(),
            clamp_mask: st.clamp_mask.bits(),
            backdrop_opaque,
            scrim_min_bps,
            mismatches: 0,
        })
    };

    let run_shulni = || {
        let s_eng = sn_core::fidelity_engine_new(report.snapshot, 0);
        let s_st =
            sn_core::fidelity_apply_vram_to_state(sn_core::fidelity_state(&s_eng), report.vram);
        MorphProbeShadowSummary {
            effective: s_st.effective,
            requested: s_st.requested,
            clamp_mask: s_st.clamp_mask,
            backdrop_opaque: s_st.backdrop_opaque != 0,
            scrim_min_bps: s_st.scrim_min_bps,
            mismatches: 0,
        }
    };

    match backend {
        RuntimeBackend::RustOracle => run_rust(),
        RuntimeBackend::ShulniWave3 => Ok(run_shulni()),
        RuntimeBackend::DualVerify => {
            let r = run_rust()?;
            let s = run_shulni();
            let mut mismatches = 0u32;
            if r.effective != s.effective {
                mismatches = mismatches.saturating_add(1);
            }
            if r.requested != s.requested {
                mismatches = mismatches.saturating_add(1);
            }
            if r.clamp_mask != s.clamp_mask {
                mismatches = mismatches.saturating_add(1);
            }
            if r.backdrop_opaque != s.backdrop_opaque {
                mismatches = mismatches.saturating_add(1);
            }
            if r.scrim_min_bps != s.scrim_min_bps {
                mismatches = mismatches.saturating_add(1);
            }
            Ok(MorphProbeShadowSummary { mismatches, ..r })
        }
    }
}

pub(super) fn parse_next_u8(
    args: &[String],
    idx: &mut usize,
    flag: &str,
    max: u8,
) -> Result<u8, ExitCode> {
    *idx += 1;
    let Some(raw) = args.get(*idx) else {
        emit_err(&format!("missing value for {flag}"));
        return Err(ExitCode::FAILURE);
    };
    let val = raw.parse::<u8>().map_err(|err| {
        emit_err(&format!("invalid u8 for {flag}: {err}"));
        ExitCode::FAILURE
    })?;
    if val > max {
        emit_err(&format!("value for {flag} out of range 0..={max}: {val}"));
        return Err(ExitCode::FAILURE);
    }
    Ok(val)
}

pub(super) fn cmd_morph_probe(backend: RuntimeBackend, args: &[String]) -> ExitCode {
    let mut theme_index: u8 = 0;
    let mut backdrop_mode: u8 = 0;
    let mut json = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--theme" => match parse_next_u8(args, &mut i, "--theme", (THEME_COUNT - 1) as u8) {
                Ok(v) => theme_index = v,
                Err(code) => return code,
            },
            "--backdrop" => match parse_next_u8(args, &mut i, "--backdrop", 3) {
                Ok(v) => backdrop_mode = v,
                Err(code) => return code,
            },
            "--json" => json = true,
            other => {
                emit_err(&format!(
                    "unknown flag for morph-probe: {}",
                    clean_token(other)
                ));
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let report = probe_live_os_fidelity(theme_index, backdrop_mode);
    let summary = match evaluate_morph_probe(backend, &report) {
        Ok(s) => s,
        Err(err) => {
            emit_err(&format!("morph-probe failed: {err}"));
            return ExitCode::FAILURE;
        }
    };

    if json {
        println!(
            "{{\"backend\":\"{}\",\"effective\":\"F{}\",\"requested\":\"F{}\",\"clamp_mask\":{},\"backdrop_opaque\":{},\"scrim_min_bps\":{},\"mismatches\":{},\"probe\":{}}}",
            backend.as_str(),
            summary.effective,
            summary.requested,
            summary.clamp_mask,
            summary.backdrop_opaque,
            summary.scrim_min_bps,
            summary.mismatches,
            report.to_json()
        );
    } else {
        println!(
            "backend={} source={} effective=F{} requested=F{} clamp_mask=0x{:04x} backdrop_opaque={} scrim_min_bps={} mismatches={}",
            backend.as_str(),
            report.source,
            summary.effective,
            summary.requested,
            summary.clamp_mask,
            summary.backdrop_opaque,
            summary.scrim_min_bps,
            summary.mismatches
        );
    }

    if summary.mismatches > 0 {
        ExitCode::from(EXIT_PARITY_MISMATCH)
    } else {
        ExitCode::SUCCESS
    }
}
