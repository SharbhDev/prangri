//! Integration tests for Phase-B `F5 Optical` Dual Kawase modal blur,
//! one-strike `ShaderFaultBreaker`, `Dormant0Hz` purge, and `SealedSafety`.

use pn_core::{
    DisplayColorSpace, EFFECT_MIX_FULL_BPS, EffectIntent, FidelityClampMask, FidelityProfile,
    MIN_MODAL_BLUR_APCA_LC, Rect, ShaderPassId, SrxDisplayList,
};
use pn_render::{
    MAX_OPTICAL_SCRATCH_BYTES, MAX_OPTICAL_WGSL_BYTES, OPTICAL_DOWNSAMPLE_WGSL,
    OPTICAL_UPSAMPLE_WGSL, OpticalPassOutcome, OpticalPipelineError, OpticalScratchTargets,
    OpticalSkipReason, PacingMode, SoftwareCompositor, validate_optical_wgsl_contract,
};

fn optical_intent() -> EffectIntent {
    EffectIntent {
        profile: FidelityProfile::Optical,
        effect_mix_bps: EFFECT_MIX_FULL_BPS,
        blur_enabled: true,
        shadow_enabled: true,
        motion_horizon_ms: 280,
        shader_pass: ShaderPassId::None,
        color_space: DisplayColorSpace::DisplayP3,
    }
}

fn fill_checkerboard(comp: &mut SoftwareCompositor) {
    let w = comp.surface().width();
    let h = comp.surface().height();
    for y in 0..h {
        for x in 0..w {
            let bright = ((x / 2) + (y / 2)).is_multiple_of(2);
            let (r, g, b) = if bright {
                (240, 240, 240)
            } else {
                (16, 20, 28)
            };
            assert!(comp.surface_mut().set_pixel_opaque(x, y, r, g, b));
        }
    }
}

#[test]
fn wgsl_contract_accepts_optical_shaders_and_rejects_adversarial_inputs() {
    assert!(validate_optical_wgsl_contract(OPTICAL_DOWNSAMPLE_WGSL).is_ok());
    assert!(validate_optical_wgsl_contract(OPTICAL_UPSAMPLE_WGSL).is_ok());

    let with_compute = format!("{OPTICAL_DOWNSAMPLE_WGSL}\n@compute fn cs() {{}}");
    assert_eq!(
        validate_optical_wgsl_contract(&with_compute),
        Err(OpticalPipelineError::InvalidWgsl)
    );
    let with_spaced_compute = format!("{OPTICAL_DOWNSAMPLE_WGSL}\n@   compute fn cs() {{}}");
    assert_eq!(
        validate_optical_wgsl_contract(&with_spaced_compute),
        Err(OpticalPipelineError::InvalidWgsl)
    );
    let with_nul = format!("{OPTICAL_UPSAMPLE_WGSL}\0");
    assert_eq!(
        validate_optical_wgsl_contract(&with_nul),
        Err(OpticalPipelineError::InvalidWgsl)
    );
    let with_loop = format!("{OPTICAL_DOWNSAMPLE_WGSL}\n// loop forever\n");
    assert_eq!(
        validate_optical_wgsl_contract(&with_loop),
        Err(OpticalPipelineError::InvalidWgsl)
    );
    let oversized = "x".repeat(MAX_OPTICAL_WGSL_BYTES + 1);
    assert_eq!(
        validate_optical_wgsl_contract(&oversized),
        Err(OpticalPipelineError::InvalidWgsl)
    );
    for bad_ch in ['\u{202E}', '\u{200B}', '\u{E0041}'] {
        let smuggled = format!("{OPTICAL_DOWNSAMPLE_WGSL}\n// {bad_ch}\n");
        assert_eq!(
            validate_optical_wgsl_contract(&smuggled),
            Err(OpticalPipelineError::InvalidWgsl)
        );
    }
}

#[test]
fn f5_optical_blur_smooths_modal_scissor_keeps_outside_identical_and_alpha_opaque() {
    let Ok(mut comp) = SoftwareCompositor::new(64, 48, 0xFF00_0000) else {
        panic!("compositor init failed");
    };
    fill_checkerboard(&mut comp);
    let before = comp.surface().pixels().to_vec();
    let list = SrxDisplayList::new();
    let modal = Rect::new(16, 12, 32, 24);
    comp.optical_mut().set_phase_b_enabled(true);

    let outcome = comp.apply_optical_modal_blur(
        &list,
        &optical_intent(),
        modal,
        0x4010_1824,
        MIN_MODAL_BLUR_APCA_LC,
        10,
    );
    let OpticalPassOutcome::Executed {
        pass,
        scissor,
        half_dims,
        quarter_dims,
        scratch_bytes,
        pixels_composited,
    } = outcome
    else {
        panic!("expected Executed outcome, got {outcome:?}");
    };
    assert_eq!(pass, ShaderPassId::DualKawaseModalBlurQuarterRes);
    assert_eq!(scissor, modal);
    assert_eq!(half_dims, (16, 12));
    assert_eq!(quarter_dims, (8, 6));
    assert_eq!(scratch_bytes, (16 * 12 + 8 * 6) * 4);
    assert_eq!(pixels_composited, 32 * 24);
    assert_eq!(comp.optical().budget().allocated_bytes(), scratch_bytes);

    let after = comp.surface().pixels();
    let mut changed_inside = 0usize;
    for y in 0..48u32 {
        for x in 0..64u32 {
            let idx = ((y * 64 + x) * 4) as usize;
            let inside = modal.contains(x as i32, y as i32);
            assert_eq!(after[idx + 3], 255, "root surface must remain opaque");
            if inside {
                if after[idx..idx + 3] != before[idx..idx + 3] {
                    changed_inside += 1;
                }
            } else {
                assert_eq!(&after[idx..idx + 4], &before[idx..idx + 4]);
            }
        }
    }
    assert!(
        changed_inside > 0,
        "modal region must be blurred and scrim-composited"
    );
}

#[test]
fn sealed_safety_f4_apca_and_disabled_skip_without_allocating_scratch() {
    let Ok(mut comp) = SoftwareCompositor::new(48, 32, 0xFF10_2030) else {
        panic!("compositor init failed");
    };
    fill_checkerboard(&mut comp);
    let before = comp.surface().pixels().to_vec();
    let modal = Rect::new(8, 8, 24, 16);

    // Phase-B disabled by default.
    let list = SrxDisplayList::new();
    assert_eq!(
        comp.apply_optical_modal_blur(&list, &optical_intent(), modal, 0x4000_0000, 90, 1),
        OpticalPassOutcome::Skipped(OpticalSkipReason::PhaseBDisabled)
    );

    comp.optical_mut().set_phase_b_enabled(true);

    // SealedSafety list must never execute blur.
    let mut sealed = SrxDisplayList::new();
    sealed.begin_sealed_safety();
    assert_eq!(
        comp.apply_optical_modal_blur(&sealed, &optical_intent(), modal, 0x4000_0000, 90, 2),
        OpticalPassOutcome::Skipped(OpticalSkipReason::SealedSafety)
    );

    // F4 Layered skips.
    let mut layered = optical_intent();
    layered.profile = FidelityProfile::Layered;
    assert_eq!(
        comp.apply_optical_modal_blur(&list, &layered, modal, 0x4000_0000, 90, 3),
        OpticalPassOutcome::Skipped(OpticalSkipReason::ProfileBelowOptical)
    );

    // APCA below 75 skips.
    assert_eq!(
        comp.apply_optical_modal_blur(
            &list,
            &optical_intent(),
            modal,
            0x4000_0000,
            MIN_MODAL_BLUR_APCA_LC - 1,
            4,
        ),
        OpticalPassOutcome::Skipped(OpticalSkipReason::ApcaBelowFloor { lc: 74, min_lc: 75 })
    );

    assert_eq!(comp.optical().budget().allocated_bytes(), 0);
    assert_eq!(comp.optical().scratch_capacity_bytes(), 0);
    assert_eq!(comp.surface().pixels(), before.as_slice());
}

#[test]
fn one_strike_breaker_dormant_purge_and_vram_yield_reclaim_targets() {
    let Ok(mut comp) = SoftwareCompositor::new(64, 48, 0xFF00_0000) else {
        panic!("compositor init failed");
    };
    let list = SrxDisplayList::new();
    let modal = Rect::new(8, 8, 32, 24);
    comp.optical_mut().set_phase_b_enabled(true);

    // First execute allocates scratch.
    let ok = comp.apply_optical_modal_blur(&list, &optical_intent(), modal, 0x4000_0000, 85, 10);
    assert!(matches!(ok, OpticalPassOutcome::Executed { .. }));
    assert!(comp.optical().budget().allocated_bytes() > 0);
    assert!(comp.optical().scratch_capacity_bytes() > 0);

    // Dormant0Hz purges physical scratch targets and budget.
    let freed_dormant = comp.on_pacing_mode_change(PacingMode::Dormant0Hz);
    assert!(freed_dormant > 0);
    assert_eq!(comp.optical().budget().allocated_bytes(), 0);
    assert_eq!(comp.optical().scratch_capacity_bytes(), 0);
    assert_eq!(comp.optical().stats().dormant_purges, 1);
    assert!(comp.optical().budget().reclaim_count() >= 1);

    // Re-execute, then trigger VRAM pressure yield.
    let ok2 = comp.apply_optical_modal_blur(&list, &optical_intent(), modal, 0x4000_0000, 85, 20);
    assert!(matches!(ok2, OpticalPassOutcome::Executed { .. }));
    let freed_vram = comp.optical_mut().on_vram_pressure_yield();
    assert!(freed_vram > 0);
    assert!(
        comp.optical()
            .effective_clamp_mask()
            .contains(FidelityClampMask::VRAM_PRESSURE)
    );
    assert_eq!(
        comp.apply_optical_modal_blur(&list, &optical_intent(), modal, 0x4000_0000, 85, 21),
        OpticalPassOutcome::Skipped(OpticalSkipReason::PhaseBDisabled)
    );
    comp.optical_mut().clear_vram_pressure_yield();

    // Re-execute, then trip one-strike ShaderFaultBreaker.
    let ok3 = comp.apply_optical_modal_blur(&list, &optical_intent(), modal, 0x4000_0000, 85, 30);
    assert!(matches!(ok3, OpticalPassOutcome::Executed { .. }));
    let fallback = comp
        .optical_mut()
        .record_shader_fault(OpticalPipelineError::DeviceExecutionFault, 31);
    assert!(matches!(
        fallback,
        OpticalPassOutcome::FaultFallback {
            error: OpticalPipelineError::DeviceExecutionFault,
            fallback_profile: FidelityProfile::Layered,
            reclaimed_bytes,
        } if reclaimed_bytes > 0
    ));
    assert!(comp.optical().breaker().is_tripped());
    assert!(
        comp.optical()
            .effective_clamp_mask()
            .contains(FidelityClampMask::SHADER_BREAKER)
    );
    assert_eq!(comp.optical().budget().allocated_bytes(), 0);
    assert_eq!(comp.optical().scratch_capacity_bytes(), 0);
    assert_eq!(
        comp.apply_optical_modal_blur(&list, &optical_intent(), modal, 0x4000_0000, 95, 32),
        OpticalPassOutcome::Skipped(OpticalSkipReason::BreakerTripped)
    );

    // Explicit reset re-arms the breaker.
    comp.optical_mut().reset_breaker();
    assert!(!comp.optical().breaker().is_tripped());
    let ok4 = comp.apply_optical_modal_blur(&list, &optical_intent(), modal, 0x4000_0000, 85, 40);
    assert!(matches!(ok4, OpticalPassOutcome::Executed { .. }));
}

#[test]
fn scratch_budget_overflow_fails_closed() {
    let mut targets = OpticalScratchTargets::new();
    let mut budget = pn_core::OffscreenTargetBudget::new();
    let huge = Rect::new(0, 0, 8_192, 4_096);
    let err = targets.ensure_for_scissor(huge, &mut budget);
    assert!(matches!(
        err,
        Err(OpticalPipelineError::ScratchBudgetExceeded { requested, max })
            if requested > MAX_OPTICAL_SCRATCH_BYTES && max == MAX_OPTICAL_SCRATCH_BYTES
    ));
    assert_eq!(budget.allocated_bytes(), 0);
    assert_eq!(targets.allocated_capacity_bytes(), 0);
}

#[test]
fn optical_scratch_shrinks_heap_and_handles_zero_area_scissor() {
    let mut targets = OpticalScratchTargets::new();
    let mut budget = pn_core::OffscreenTargetBudget::new();
    assert!(
        targets
            .ensure_for_scissor(Rect::new(0, 0, 1_024, 512), &mut budget)
            .is_ok()
    );
    let large_cap = targets.allocated_capacity_bytes();
    assert!(large_cap > 0);

    let Ok(fp_small) = targets.ensure_for_scissor(Rect::new(0, 0, 64, 32), &mut budget) else {
        panic!("expected valid small scissor footprint");
    };
    assert!(targets.allocated_capacity_bytes() < large_cap);
    assert_eq!(budget.allocated_bytes(), fp_small.total_bytes);

    let Ok(fp_zero) = targets.ensure_for_scissor(Rect::new(0, 0, 0, 0), &mut budget) else {
        panic!("expected zero-area scissor footprint");
    };
    assert_eq!(fp_zero.total_bytes, 0);
    assert_eq!(budget.allocated_bytes(), 0);
    assert_eq!(targets.allocated_capacity_bytes(), 0);
}
