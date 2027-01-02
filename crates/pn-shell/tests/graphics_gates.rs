//! Gate count and `Gfx-M1` shell integration verification tests.

use pn_core::graphics::{ClampReason, GraphicsConfig, PresentationRegime, SurfaceBackdropCap};
use pn_core::sentinel::SentinelStatus;
use pn_core::shader_pack::{ShaderPackError, ShaderProfileTier, ShaderTargetKind};
use pn_core::{Bps, FidelityMode, FidelityProfile};
use pn_render::optical::RenderPassId;
use pn_sbc::{RiskTier, SbcThemeId, WorkspaceKind};
use pn_shell::gates::GATE_IDS;
use pn_shell::{PrangriWorkbench, run_all_gates};

const SOURCE_HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const PAYLOAD_HEX: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

fn valid_layer0_envelope() -> String {
    format!(
        r#"{{
  "schema_ver": 1,
  "compiler_ver": "sn-shader 0.1.0",
  "profile_tier": "Layer0BgV1",
  "target": "wgsl",
  "no_fast_math": true,
  "source_blake3": "{SOURCE_HEX}",
  "payload_blake3": "{PAYLOAD_HEX}",
  "cost_receipt": {{
    "source_bytes": 128,
    "weighted_ir_ops": 32,
    "texture_samples": 0,
    "uniform_bytes": 64,
    "local_bytes": 64,
    "payload_bytes": 512,
    "max_loop_trip": 4
  }}
}}"#
    )
}

#[test]
fn g17_g18_preserve_top_level_gate_count() {
    assert_eq!(GATE_IDS.len(), 23);
    let report = run_all_gates();
    assert_eq!(report.gates.len(), 23);
    assert!(
        report.all_passed,
        "failing gates: {:?}",
        report
            .gates
            .iter()
            .filter(|g| !g.passed)
            .map(|g| (g.id, g.detail.as_str()))
            .collect::<Vec<_>>()
    );
    let g17 = report
        .gates
        .iter()
        .find(|g| g.id == "G17-adaptive-fidelity");
    let g18 = report.gates.iter().find(|g| g.id == "G18-optical-safety");
    assert!(g17.is_some_and(|g| g.passed));
    assert!(g18.is_some_and(|g| g.passed));

    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        true,
    ) else {
        panic!("expected workbench init");
    };
    let state = wb.resolve_graphics_policy(
        GraphicsConfig {
            chrome_opacity: Bps::new(8_500),
            content_opacity: Bps::new(8_000),
            ..GraphicsConfig::default()
        },
        SurfaceBackdropCap::MacVibrancy,
        60,
        false,
        None,
        50,
    );
    assert_eq!(state.regime, PresentationRegime::WindowedBackdrop);
    assert_eq!(state.content_opacity, Bps::OPAQUE);
    assert_eq!(state.clamp_reason, ClampReason::LinearLightContrastFloor);
    assert_eq!(wb.effective_graphics(), state);

    // Switching to true-black OLED forces opaque direct scanout at once.
    wb.set_theme(SbcThemeId::ShunyaDark, 60);
    let oled = wb.effective_graphics();
    assert_eq!(oled.regime, PresentationRegime::DirectScanout);
    assert_eq!(oled.chrome_opacity, Bps::OPAQUE);
    assert_eq!(oled.content_opacity, Bps::OPAQUE);
    assert_eq!(oled.clamp_reason, ClampReason::TrueBlackOled);

    // set_theme preserves refresh_hz, is_fullscreen, and host_min_opacity locks.
    let locked_initial = wb.resolve_graphics_policy(
        GraphicsConfig {
            chrome_opacity: Bps::new(7_000),
            content_opacity: Bps::new(8_500),
            low_contrast_opt_in: true,
            ..GraphicsConfig::default()
        },
        SurfaceBackdropCap::MacVibrancy,
        240,
        true,
        Some(Bps::new(9_000)),
        70,
    );
    assert_eq!(locked_initial.regime, PresentationRegime::DirectScanout);
    assert_eq!(locked_initial.chrome_opacity, Bps::OPAQUE);
    assert_eq!(locked_initial.content_opacity, Bps::OPAQUE);

    wb.set_theme(SbcThemeId::PrangriDark, 80);
    let after_theme_switch = wb.effective_graphics();
    assert_eq!(after_theme_switch.regime, PresentationRegime::DirectScanout);
    assert_eq!(after_theme_switch.chrome_opacity, Bps::OPAQUE);
    assert_eq!(after_theme_switch.content_opacity, Bps::OPAQUE);
    assert_eq!(
        after_theme_switch.clamp_reason,
        ClampReason::HostPolicyCeiling
    );
}

#[test]
fn boot_sentinel_quarantine_forces_flat_opaque_pins_fault_and_blocks_shader() {
    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        true,
    ) else {
        panic!("expected workbench init");
    };

    // Start translucent before simulating crash recovery.
    let _ = wb.resolve_graphics_policy(
        GraphicsConfig {
            chrome_opacity: Bps::new(8_500),
            content_opacity: Bps::new(9_500),
            ..GraphicsConfig::default()
        },
        SurfaceBackdropCap::MacVibrancy,
        60,
        false,
        None,
        10,
    );
    assert!(wb.init_graphics_boot_sentinel(Some(SentinelStatus::Armed { boot_seq: 3 }), 20));
    assert_eq!(
        wb.boot_sentinel_status(),
        SentinelStatus::Quarantined { failed_boot_seq: 3 }
    );
    assert_eq!(
        wb.fidelity_state().mode,
        FidelityMode::Pinned(FidelityProfile::Flat)
    );
    let eff = wb.effective_graphics();
    assert_eq!(eff.regime, PresentationRegime::DirectScanout);
    assert_eq!(eff.chrome_opacity, Bps::OPAQUE);
    assert_eq!(eff.content_opacity, Bps::OPAQUE);
    assert_eq!(eff.backdrop_cap, SurfaceBackdropCap::OpaqueOnly);

    let Some(fault) = wb.telemetry().pinned_fault() else {
        panic!("expected pinned_fault after quarantine");
    };
    assert!(fault.is_software_fallback);
    assert_eq!(fault.note, "graphics-boot-sentinel fault");

    let envelope = valid_layer0_envelope();
    assert_eq!(
        wb.install_shader_manifest_json(&envelope),
        Err(ShaderPackError::BootSentinelQuarantined)
    );
    assert!(wb.active_shader_manifest().is_none());

    let quarantined_plan = wb.rebuild_render_graph(false, true, true);
    assert!(
        !quarantined_plan
            .pass(RenderPassId::BackgroundPass)
            .allows_user_shader
    );
    assert!(
        quarantined_plan
            .pass(RenderPassId::BackgroundPass)
            .clear_to_bg_canvas
    );
    assert!(
        !quarantined_plan
            .pass(RenderPassId::ChromePass)
            .dual_kawase_enabled
    );

    // Explicit theme switch while quarantined must stay opaque.
    wb.set_theme(SbcThemeId::PrangriLight, 30);
    assert_eq!(
        wb.effective_graphics().regime,
        PresentationRegime::DirectScanout
    );
    assert_eq!(wb.effective_graphics().chrome_opacity, Bps::OPAQUE);
    assert_eq!(wb.morph_profile(), FidelityProfile::Flat);
    assert_eq!(wb.morph_intent().profile, FidelityProfile::Flat);
    assert!(!wb.morph_intent().blur_enabled);
    assert!(!wb.morph_intent().shadow_enabled);

    // Calling init_graphics_boot_sentinel(None, ...) while quarantined keeps quarantine latched.
    assert!(wb.init_graphics_boot_sentinel(None, 31));
    assert_eq!(
        wb.boot_sentinel_status(),
        SentinelStatus::Quarantined { failed_boot_seq: 3 }
    );

    // Fidelity and morph setters cannot bypass active quarantine.
    let pinned = wb.set_fidelity_mode(FidelityMode::Pinned(FidelityProfile::Optical), 32);
    assert_eq!(pinned.mode, FidelityMode::Pinned(FidelityProfile::Flat));
    assert_eq!(
        wb.fidelity_state().mode,
        FidelityMode::Pinned(FidelityProfile::Flat)
    );
    let morph = wb.set_morph_level(false, 100, 33);
    assert_eq!(morph.profile, FidelityProfile::Flat);
    assert_eq!(wb.morph_profile(), FidelityProfile::Flat);
    let snap_intent = wb.update_morph_snapshot(pn_core::HostCapabilitySnapshot::default(), 34);
    assert_eq!(snap_intent.profile, FidelityProfile::Flat);
    assert_eq!(wb.morph_profile(), FidelityProfile::Flat);

    // Recovery unlocks shader installation and background pass execution.
    wb.reset_graphics_quarantine();
    assert_eq!(wb.boot_sentinel_status(), SentinelStatus::Disarmed);
    assert!(!wb.init_graphics_boot_sentinel(Some(SentinelStatus::Disarmed), 40));
    wb.on_frame0_fence_complete();
    assert_eq!(wb.boot_sentinel_status(), SentinelStatus::Disarmed);

    let Ok(manifest) = wb.install_shader_manifest_json(&envelope) else {
        panic!("expected valid EnvelopeV1 install");
    };
    assert_eq!(manifest.profile_tier, ShaderProfileTier::Layer0BgV1);
    assert_eq!(manifest.target_kind, ShaderTargetKind::Wgsl);

    let nominal = wb.rebuild_render_graph(false, true, true);
    assert!(
        nominal
            .pass(RenderPassId::BackgroundPass)
            .allows_user_shader
    );
    assert!(
        !nominal
            .pass(RenderPassId::BackgroundPass)
            .clear_to_bg_canvas
    );

    let sealed = wb.rebuild_render_graph(true, true, true);
    assert!(!sealed.pass(RenderPassId::BackgroundPass).allows_user_shader);
    assert!(sealed.pass(RenderPassId::BackgroundPass).clear_to_bg_canvas);
}

#[test]
fn install_shader_manifest_fails_before_boot_sentinel_init() {
    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        true,
    ) else {
        panic!("expected workbench init");
    };

    let envelope = valid_layer0_envelope();
    assert_eq!(
        wb.install_shader_manifest_json(&envelope),
        Err(ShaderPackError::BootSentinelQuarantined)
    );
    assert!(wb.active_shader_manifest().is_none());

    assert!(!wb.init_graphics_boot_sentinel(None, 10));
    wb.on_frame0_fence_complete();
    assert!(wb.install_shader_manifest_json(&envelope).is_ok());
}

#[test]
fn external_yield_reclaims_completed_fences_and_defers_pending() {
    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        true,
    ) else {
        panic!("expected workbench init");
    };

    let initial_acct = wb.vram_accounting();
    assert_eq!(initial_acct.reclaimable_offscreen_bytes, 0);

    let Ok(h1) = wb.offscreen_pool_mut().allocate(1024) else {
        panic!("allocate h1");
    };
    let Ok(h2) = wb.offscreen_pool_mut().allocate(2048) else {
        panic!("allocate h2");
    };
    assert_eq!(
        wb.offscreen_pool_mut().set_fence_pending(h1.id, true),
        Ok(())
    );
    assert_eq!(
        wb.offscreen_pool_mut().set_fence_pending(h2.id, true),
        Ok(())
    );

    assert_eq!(wb.vram_accounting().reclaimable_offscreen_bytes, 3072);

    let (freed_first, acct_after_first) = wb.handle_external_yield(&[h1.id]);
    assert_eq!(freed_first, 1024);
    assert_eq!(acct_after_first.reclaimable_offscreen_bytes, 2048);
    assert_eq!(
        acct_after_first.fixed_swapchain_bytes,
        initial_acct.fixed_swapchain_bytes
    );
    assert_eq!(wb.offscreen_pool().deferred_reclaim_ids(), &[h2.id]);

    let (freed_second, acct_after_second) = wb.handle_external_yield(&[h2.id]);
    assert_eq!(freed_second, 2048);
    assert_eq!(acct_after_second.reclaimable_offscreen_bytes, 0);
    assert!(wb.offscreen_pool().deferred_reclaim_ids().is_empty());
}

#[test]
fn background_requires_layer0_after_manifest_replacement_and_recovery() {
    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        true,
    ) else {
        panic!("expected workbench init");
    };
    let layer0 = valid_layer0_envelope();
    let post_fx = layer0.replace("Layer0BgV1", "BuiltinPostFxV1");
    let sampled = post_fx.replace("\"texture_samples\": 0", "\"texture_samples\": 8");
    let check = |wb: &PrangriWorkbench, allowed: bool| {
        let bg = wb.active_render_graph().pass(RenderPassId::BackgroundPass);
        assert_eq!(bg.allows_user_shader, allowed);
        assert_eq!(bg.clear_to_bg_canvas, !allowed);
    };

    assert!(!wb.init_graphics_boot_sentinel(None, 0));
    wb.rebuild_render_graph(false, true, true);
    check(&wb, false);
    assert!(wb.install_shader_manifest_json(&layer0).is_ok());
    check(&wb, true);
    for (manifest, samples) in [(&sampled, 8), (&post_fx, 0)] {
        let installed = wb.install_shader_manifest_json(manifest);
        assert!(installed.is_ok_and(|m| {
            m.profile_tier == ShaderProfileTier::BuiltinPostFxV1
                && m.cost.texture_samples == samples
        }));
        check(&wb, false);
        wb.rebuild_render_graph(false, true, true);
        check(&wb, false);
    }
    wb.rebuild_render_graph(true, true, true);
    assert!(wb.install_shader_manifest_json(&layer0).is_ok());
    check(&wb, false);
    wb.rebuild_render_graph(false, true, true);
    check(&wb, true);

    assert!(wb.init_graphics_boot_sentinel(Some(SentinelStatus::Armed { boot_seq: 1 }), 10));
    check(&wb, false);
    wb.reset_graphics_quarantine();
    assert!(!wb.init_graphics_boot_sentinel(None, 20));
    assert!(wb.install_shader_manifest_json(&sampled).is_ok());
    wb.rebuild_render_graph(false, true, true);
    check(&wb, false);
    assert!(wb.install_shader_manifest_json(&layer0).is_ok());
    check(&wb, true);
}
