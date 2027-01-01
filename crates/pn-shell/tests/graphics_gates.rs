//! Gate count and `Gfx-M1` shell integration verification tests.

use pn_core::Bps;
use pn_core::graphics::{ClampReason, GraphicsConfig, PresentationRegime, SurfaceBackdropCap};
use pn_sbc::{RiskTier, SbcThemeId, WorkspaceKind};
use pn_shell::gates::GATE_IDS;
use pn_shell::{PrangriWorkbench, run_all_gates};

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
