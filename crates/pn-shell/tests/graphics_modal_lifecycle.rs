//! Live overlay and display changes must update the advertised render plan.

use pn_core::SafetyDecision;
use pn_core::graphics::{GraphicsConfig, SurfaceBackdropCap};
use pn_core::sentinel::SentinelStatus;
use pn_platform::KeyChord;
use pn_render::optical::{RenderGraphPlan, RenderPassId};
use pn_sbc::{KeyEvent, RiskTier, SbcThemeId, WorkspaceKind};
use pn_shell::PrangriWorkbench;

fn workbench() -> PrangriWorkbench {
    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        true,
    ) else {
        panic!("workbench must initialize");
    };
    assert!(!wb.init_graphics_boot_sentinel(None, 0));
    let manifest = r#"{
        "schema_ver":1, "compiler_ver":"sn-shader 0.1.0", "profile_tier":"Layer0BgV1",
        "target":"wgsl", "no_fast_math":true,
        "source_blake3":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        "payload_blake3":"fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210",
        "cost_receipt":{"source_bytes":128,"weighted_ir_ops":32,"texture_samples":0,
        "uniform_bytes":64,"local_bytes":64,"payload_bytes":512,"max_loop_trip":4}
    }"#;
    assert!(wb.install_shader_manifest_json(manifest).is_ok());
    wb.rebuild_render_graph(false, true, true);
    wb
}

fn assert_sealed(plan: &RenderGraphPlan) {
    assert!(plan.sealed_safety_active());
    let bg = plan.pass(RenderPassId::BackgroundPass);
    assert!(bg.clear_to_bg_canvas && bg.opaque_forced && !bg.allows_user_shader);
    assert!(!plan.pass(RenderPassId::ChromePass).dual_kawase_enabled);
}

#[test]
fn active_dialog_overrides_host_until_minimized_or_resolved() {
    let mut wb = workbench();
    let normal = *wb.active_render_graph();
    assert!(normal.pass(RenderPassId::BackgroundPass).allows_user_shader);
    assert!(wb.open_lane_b_quarantine_diff("review", "diff", 10).is_ok());
    assert_sealed(wb.active_render_graph());
    assert_sealed(wb.rebuild_render_graph(false, true, true));
    wb.handle_key_chord(KeyChord::alt(KeyEvent::Char('a')), 20);
    assert_eq!(wb.active_render_graph(), &normal);
    assert!(wb.reopen_minimized_safety_modal().is_some());
    assert_sealed(wb.active_render_graph());
    assert!(
        wb.resolve_active_safety_modal(SafetyDecision::Deny)
            .is_some()
    );
    assert_eq!(wb.active_render_graph(), &normal);
}

#[test]
fn refresh_change_rechecks_blur_without_clearing_host_seal() {
    let mut wb = workbench();
    for (hz, blur) in [(240, false), (120, true)] {
        wb.resolve_graphics_policy(
            GraphicsConfig::default(),
            SurfaceBackdropCap::OpaqueOnly,
            hz,
            false,
            None,
            1,
        );
        let plan = wb.active_render_graph();
        assert_eq!(plan.refresh_hz(), hz);
        assert_eq!(
            plan.pass(RenderPassId::ChromePass).dual_kawase_enabled,
            blur
        );
    }
    wb.rebuild_render_graph(true, true, true);
    assert!(wb.open_lane_b_quarantine_diff("review", "diff", 10).is_ok());
    wb.resolve_graphics_policy(
        GraphicsConfig::default(),
        SurfaceBackdropCap::OpaqueOnly,
        60,
        false,
        None,
        11,
    );
    assert!(
        wb.resolve_active_safety_modal(SafetyDecision::Deny)
            .is_some()
    );
    assert_sealed(wb.active_render_graph());
    assert_eq!(wb.active_render_graph().refresh_hz(), 60);
}

#[test]
fn quarantine_transition_does_not_remove_a_live_seal() {
    let mut wb = workbench();
    assert!(wb.open_lane_b_quarantine_diff("review", "diff", 10).is_ok());
    assert!(wb.init_graphics_boot_sentinel(Some(SentinelStatus::Armed { boot_seq: 1 }), 20));
    assert_sealed(wb.active_render_graph());
    wb.reset_graphics_quarantine();
    assert_sealed(wb.active_render_graph());
    assert!(
        wb.resolve_active_safety_modal(SafetyDecision::Deny)
            .is_some()
    );
    let plan = wb.active_render_graph();
    assert!(!plan.sealed_safety_active());
    assert!(!plan.pass(RenderPassId::BackgroundPass).allows_user_shader);
    assert!(!plan.pass(RenderPassId::ChromePass).dual_kawase_enabled);
}
