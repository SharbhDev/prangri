// Dual-run parity tests for `wave3/pn_render/src/optical.sn`.

#[test]
fn pn_render_optical_dual_run_bit_exact() {
    use pn_core::{
        DisplayColorSpace, EFFECT_MIX_FULL_BPS, EffectIntent, FidelityProfile, Rect, ShaderPassId,
    };
    use pn_render::{
        MAX_OPTICAL_SCRATCH_BYTES, OpticalBlurPipeline, OpticalPassOutcome, OpticalPipelineError,
        OpticalSkipReason, PacingMode, RgbaSurface, compute_quarter_res_footprint,
    };

    const OUTCOME_EXECUTED: u8 = 0;
    const OUTCOME_SKIPPED: u8 = 1;
    const OUTCOME_FAULT_FALLBACK: u8 = 2;
    const SKIP_SEALED_SAFETY: u8 = 1;
    const SKIP_PHASE_B_DISABLED: u8 = 2;
    const SKIP_PROFILE_BELOW_OPTICAL: u8 = 3;
    const SKIP_EFFECT_MIX_NOT_FULL: u8 = 4;
    const SKIP_APCA_BELOW_FLOOR: u8 = 5;
    const SKIP_BREAKER_TRIPPED: u8 = 6;
    const SKIP_EMPTY_SCISSOR: u8 = 7;
    const ERR_SCRATCH_BUDGET_EXCEEDED: u8 = 2;
    const ERR_DEVICE_EXECUTION_FAULT: u8 = 4;
    const MODE_DORMANT_0HZ: u8 = 3;

    assert_eq!(sn_render::optical_verify(), 1);

    // 1. Footprint parity across zero, odd/even, 1080p, > 16 MiB, and u32::MAX overflow.
    for &(w, h) in &[
        (0u32, 0u32),
        (0, 100),
        (1, 1),
        (13, 17),
        (320, 200),
        (1_920, 1_080),
        (2_600, 1_600),
        (4_096, 4_096),
        (u32::MAX, u32::MAX),
    ] {
        let r_fp = compute_quarter_res_footprint(Rect::new(0, 0, w, h));
        let s_fp = sn_render::optical_quarter_res_footprint(w, h);
        match r_fp {
            Ok(fp) => {
                assert_eq!(s_fp.ok, 1);
                assert_eq!((s_fp.half_w, s_fp.half_h), fp.half_dims);
                assert_eq!((s_fp.quarter_w, s_fp.quarter_h), fp.quarter_dims);
                assert_eq!(s_fp.total_bytes, fp.total_bytes);
            }
            Err(OpticalPipelineError::ScratchBudgetExceeded { requested, max }) => {
                assert_eq!(s_fp.ok, 0);
                assert_eq!(max, MAX_OPTICAL_SCRATCH_BYTES);
                assert_eq!(s_fp.total_bytes, requested);
            }
            Err(other) => panic!("unexpected footprint error: {other:?}"),
        }
    }

    // 2. Kawase downsample/upsample and opaque scrim composite channel math.
    for &(c, tl, tr, bl, br) in &[
        (0u8, 0, 0, 0, 0),
        (255, 255, 255, 255, 255),
        (120, 40, 80, 160, 200),
    ] {
        let exp = ((u32::from(c) * 4
            + u32::from(tl)
            + u32::from(tr)
            + u32::from(bl)
            + u32::from(br)
            + 4)
            / 8) as u8;
        assert_eq!(
            sn_render::optical_kawase_down_channel(c, tl, tr, bl, br),
            exp
        );
    }
    let up_got = sn_render::optical_kawase_up_channel(10, 20, 30, 40, 50, 60, 70, 80);
    let up_exp = ((10u32 + 20 * 2 + 30 + 40 * 2 + 50 + 60 * 2 + 70 + 80 * 2 + 6) / 12) as u8;
    assert_eq!(up_got, up_exp);
    let rgba = sn_render::optical_scrim_composite_rgba(100, 150, 200, 0x8020_4060);
    assert_eq!(rgba >> 24, 255);
    assert_eq!(
        ((rgba >> 16) & 0xFF) as u8,
        ((0x20u32 * 0x80 + 100 * (255 - 0x80) + 127) / 255) as u8
    );

    // 3. Full lock-step state machine parity.
    let assert_state = |r: &OpticalBlurPipeline, s: &pn_ffi::wave3::SrxOpticalPipelineState| {
        let rs = r.stats();
        assert_eq!(s.allocated_bytes, r.budget().allocated_bytes());
        assert_eq!(s.peak_bytes, r.budget().peak_bytes());
        assert_eq!(s.reclaim_count, r.budget().reclaim_count());
        assert_eq!(s.breaker_tripped != 0, r.breaker().is_tripped());
        assert_eq!(s.breaker_fault_count, r.breaker().fault_count());
        assert_eq!(s.passes_executed, rs.passes_executed);
        assert_eq!(
            s.passes_skipped_sealed_safety,
            rs.passes_skipped_sealed_safety
        );
        assert_eq!(s.passes_skipped_policy, rs.passes_skipped_policy);
        assert_eq!(s.passes_skipped_apca, rs.passes_skipped_apca);
        assert_eq!(s.passes_skipped_breaker, rs.passes_skipped_breaker);
        assert_eq!(s.faults_recorded, rs.faults_recorded);
        assert_eq!(s.dormant_purges, rs.dormant_purges);
        assert_eq!(s.vram_yield_purges, rs.vram_yield_purges);
        assert_eq!(s.bytes_reclaimed_total, rs.bytes_reclaimed_total);
        assert_eq!(
            sn_render::optical_pipeline_effective_clamp_mask(s),
            r.effective_clamp_mask().bits()
        );
    };

    let Ok(mut surf) = RgbaSurface::new(320, 200) else {
        panic!("surface init");
    };
    surf.clear(0xFF20_3040);
    let mut r = OpticalBlurPipeline::new();
    let mut s = sn_render::optical_pipeline_new();
    assert_state(&r, &s);

    let step = |r: &mut OpticalBlurPipeline,
                s: &mut pn_ffi::wave3::SrxOpticalPipelineState,
                surf: &mut RgbaSurface,
                rect: Rect,
                profile: FidelityProfile,
                mix_bps: u16,
                apca_lc: u8,
                sealed: bool,
                now_ms: u64| {
        let intent = EffectIntent {
            profile,
            effect_mix_bps: mix_bps,
            blur_enabled: true,
            shadow_enabled: true,
            motion_horizon_ms: 0,
            shader_pass: ShaderPassId::None,
            color_space: DisplayColorSpace::Srgb,
        };
        let r_out =
            r.execute_modal_blur_pass(surf, &intent, rect, 0x8010_2030, apca_lc, sealed, now_ms);
        let s_out = sn_render::optical_pipeline_plan_pass(
            s,
            surf.width(),
            surf.height(),
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            profile as u8,
            mix_bps,
            apca_lc,
            sealed,
            true,
            now_ms,
        );
        match r_out {
            OpticalPassOutcome::Executed {
                pass,
                scissor,
                half_dims,
                quarter_dims,
                scratch_bytes,
                ..
            } => {
                assert_eq!(pass, ShaderPassId::DualKawaseModalBlurQuarterRes);
                assert_eq!(s_out.outcome, OUTCOME_EXECUTED);
                assert_eq!(s_out.pass_id, 1);
                assert_eq!(s_out.scissor_x, scissor.x);
                assert_eq!(s_out.scissor_y, scissor.y);
                assert_eq!(s_out.scissor_w, scissor.width);
                assert_eq!(s_out.scissor_h, scissor.height);
                assert_eq!((s_out.half_w, s_out.half_h), half_dims);
                assert_eq!((s_out.quarter_w, s_out.quarter_h), quarter_dims);
                assert_eq!(s_out.scratch_bytes, scratch_bytes);
            }
            OpticalPassOutcome::Skipped(reason) => {
                assert_eq!(s_out.outcome, OUTCOME_SKIPPED);
                let exp_reason = match reason {
                    OpticalSkipReason::SealedSafety => SKIP_SEALED_SAFETY,
                    OpticalSkipReason::PhaseBDisabled => SKIP_PHASE_B_DISABLED,
                    OpticalSkipReason::ProfileBelowOptical => SKIP_PROFILE_BELOW_OPTICAL,
                    OpticalSkipReason::EffectMixNotFull => SKIP_EFFECT_MIX_NOT_FULL,
                    OpticalSkipReason::ApcaBelowFloor { lc, .. } => {
                        assert_eq!(s_out.apca_lc, lc);
                        SKIP_APCA_BELOW_FLOOR
                    }
                    OpticalSkipReason::BreakerTripped => SKIP_BREAKER_TRIPPED,
                    OpticalSkipReason::EmptyScissor => SKIP_EMPTY_SCISSOR,
                };
                assert_eq!(s_out.skip_reason, exp_reason);
            }
            OpticalPassOutcome::FaultFallback {
                error: OpticalPipelineError::ScratchBudgetExceeded { requested, .. },
                fallback_profile,
                reclaimed_bytes,
            } => {
                assert_eq!(s_out.outcome, OUTCOME_FAULT_FALLBACK);
                assert_eq!(s_out.error_code, ERR_SCRATCH_BUDGET_EXCEEDED);
                assert_eq!(s_out.scratch_bytes, requested);
                assert_eq!(s_out.fallback_profile, fallback_profile as u8);
                assert_eq!(s_out.reclaimed_bytes, reclaimed_bytes);
            }
            OpticalPassOutcome::FaultFallback { .. } => panic!("unexpected fault fallback"),
        }
        assert_state(r, s);
    };

    let modal = Rect::new(-10, 10, 120, 80);
    step(
        &mut r,
        &mut s,
        &mut surf,
        modal,
        FidelityProfile::Optical,
        EFFECT_MIX_FULL_BPS,
        80,
        true,
        1,
    );
    step(
        &mut r,
        &mut s,
        &mut surf,
        modal,
        FidelityProfile::Optical,
        EFFECT_MIX_FULL_BPS,
        80,
        false,
        2,
    );
    r.set_phase_b_enabled(true);
    assert_eq!(
        sn_render::optical_pipeline_set_phase_b_enabled(&mut s, true),
        0
    );
    assert_state(&r, &s);

    step(
        &mut r,
        &mut s,
        &mut surf,
        modal,
        FidelityProfile::Layered,
        EFFECT_MIX_FULL_BPS,
        80,
        false,
        3,
    );
    step(
        &mut r,
        &mut s,
        &mut surf,
        modal,
        FidelityProfile::Optical,
        5_000,
        80,
        false,
        4,
    );
    step(
        &mut r,
        &mut s,
        &mut surf,
        modal,
        FidelityProfile::Optical,
        EFFECT_MIX_FULL_BPS,
        74,
        false,
        5,
    );
    step(
        &mut r,
        &mut s,
        &mut surf,
        Rect::new(500, 0, 10, 10),
        FidelityProfile::Optical,
        EFFECT_MIX_FULL_BPS,
        80,
        false,
        6,
    );
    step(
        &mut r,
        &mut s,
        &mut surf,
        modal,
        FidelityProfile::Optical,
        EFFECT_MIX_FULL_BPS,
        75,
        false,
        7,
    );
    // Resize reallocates budget without bumping bytes_reclaimed_total.
    step(
        &mut r,
        &mut s,
        &mut surf,
        Rect::new(0, 0, 200, 150),
        FidelityProfile::Optical,
        EFFECT_MIX_FULL_BPS,
        80,
        false,
        8,
    );
    // Non-dormant mode change is a no-op; Dormant0Hz purges.
    assert_eq!(
        sn_render::optical_pipeline_on_pacing_mode_change(&mut s, 0),
        r.on_pacing_mode_change(PacingMode::Interactive120Hz)
    );
    assert_eq!(
        sn_render::optical_pipeline_on_pacing_mode_change(&mut s, MODE_DORMANT_0HZ),
        r.on_pacing_mode_change(PacingMode::Dormant0Hz)
    );
    assert_state(&r, &s);

    // Execute again, then VRAM pressure yield and clear.
    step(
        &mut r,
        &mut s,
        &mut surf,
        modal,
        FidelityProfile::Optical,
        EFFECT_MIX_FULL_BPS,
        80,
        false,
        9,
    );
    assert_eq!(
        sn_render::optical_pipeline_on_vram_pressure_yield(&mut s),
        r.on_vram_pressure_yield()
    );
    assert_state(&r, &s);
    step(
        &mut r,
        &mut s,
        &mut surf,
        modal,
        FidelityProfile::Optical,
        EFFECT_MIX_FULL_BPS,
        80,
        false,
        10,
    );
    r.clear_vram_pressure_yield();
    sn_render::optical_pipeline_clear_vram_pressure_yield(&mut s);
    assert_state(&r, &s);

    // One-strike fault trips breaker, skips subsequent passes, and reset clears it.
    let r_flt = r.record_shader_fault(OpticalPipelineError::DeviceExecutionFault, 42);
    let s_flt =
        sn_render::optical_pipeline_record_shader_fault(&mut s, ERR_DEVICE_EXECUTION_FAULT, 42);
    assert!(matches!(r_flt, OpticalPassOutcome::FaultFallback { .. }));
    assert_eq!(s_flt.outcome, OUTCOME_FAULT_FALLBACK);
    assert_eq!(s_flt.error_code, ERR_DEVICE_EXECUTION_FAULT);
    assert_state(&r, &s);
    step(
        &mut r,
        &mut s,
        &mut surf,
        modal,
        FidelityProfile::Optical,
        EFFECT_MIX_FULL_BPS,
        80,
        false,
        43,
    );
    r.reset_breaker();
    sn_render::optical_pipeline_reset_breaker(&mut s);
    assert_state(&r, &s);
}
