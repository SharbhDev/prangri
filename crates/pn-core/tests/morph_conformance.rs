//! Bit-exact conformance test against the 20 canonical `srx-kit::morph` YAML golden vectors.

use pn_core::morph::{
    DisplayColorSpace, EFFECT_MIX_FULL_BPS, EffectIntent, FidelityProfile, MIN_MODAL_BLUR_APCA_LC,
    OffscreenTargetBudget, ShaderFaultBreaker, ShaderPassId, VrrTearingMode,
    canonical_golden_vectors_yaml, evaluate_phase_b_shader_pass, resolve_vrr_tearing_mode,
};

#[test]
fn canonical_20_morph_vectors_match_sharbh_fixture() {
    let actual = canonical_golden_vectors_yaml();
    let expected = include_str!("fixtures/morph_golden_vectors.yaml");
    assert_eq!(actual, expected);
}

#[test]
fn phase_b_shader_breaker_and_offscreen_budget_behave_deterministically() {
    let mut breaker = ShaderFaultBreaker::new();
    let layered = EffectIntent {
        profile: FidelityProfile::Layered,
        effect_mix_bps: FidelityProfile::Layered.default_effect_mix_bps(),
        blur_enabled: true,
        shadow_enabled: true,
        motion_horizon_ms: 250,
        shader_pass: ShaderPassId::None,
        color_space: DisplayColorSpace::DisplayP3,
    };
    assert_eq!(
        evaluate_phase_b_shader_pass(&layered, true, MIN_MODAL_BLUR_APCA_LC, &breaker),
        ShaderPassId::None
    );

    let optical = EffectIntent {
        profile: FidelityProfile::Optical,
        effect_mix_bps: EFFECT_MIX_FULL_BPS,
        blur_enabled: true,
        shadow_enabled: true,
        motion_horizon_ms: 300,
        shader_pass: ShaderPassId::None,
        color_space: DisplayColorSpace::HdrEdr,
    };
    assert_eq!(
        evaluate_phase_b_shader_pass(&optical, true, MIN_MODAL_BLUR_APCA_LC, &breaker),
        ShaderPassId::DualKawaseModalBlurQuarterRes
    );
    assert_eq!(
        evaluate_phase_b_shader_pass(&optical, true, MIN_MODAL_BLUR_APCA_LC - 1, &breaker),
        ShaderPassId::None
    );
    breaker.record_fault(ShaderPassId::DualKawaseModalBlurQuarterRes, 100);
    assert_eq!(
        evaluate_phase_b_shader_pass(&optical, true, 90, &breaker),
        ShaderPassId::None
    );

    let mut budget = OffscreenTargetBudget::new();
    budget.allocate(4_194_304);
    assert_eq!(budget.on_dormant_0hz(), 4_194_304);
    assert_eq!(budget.allocated_bytes(), 0);
    assert_eq!(budget.reclaim_count(), 1);

    assert_eq!(
        resolve_vrr_tearing_mode(VrrTearingMode::DxgiAllowTearing, 240_000, true, false),
        VrrTearingMode::DxgiAllowTearing
    );
    assert_eq!(
        resolve_vrr_tearing_mode(VrrTearingMode::DxgiAllowTearing, 240_000, true, true),
        VrrTearingMode::Disabled
    );
}
