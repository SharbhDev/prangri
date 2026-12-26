//! `ADR-0012` / `specs/renderer.md` Section 21 Band 2 hit-test, scrim absorption,
//! occlusion ordering, and deterministic `SoftwareCompositor` + `pn-diff` contract suite.

use pn_core::{OverlayEntry, OverlayLayer, Rect, SafetyDecision};
use pn_diff::{PixelDiffConfig, diff_surfaces};
use pn_platform::{KeyAction, KeyChord};
use pn_sbc::{KeyEvent, PaneId, RiskTier, SbcThemeId, WorkspaceKind};
use pn_seam::AirgapReceiptPrompt;
use pn_shell::{
    PrangriWorkbench, SnapshotCaps, WorkbenchClickResult, WorkbenchError, dump_workbench_state_json,
};

fn build_settled_workbench() -> Result<PrangriWorkbench, WorkbenchError> {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::High,
        false,
    )?;
    wb.set_pane_text(PaneId::Rail, "EXPLORER");
    wb.set_pane_text(PaneId::Editor, "fn main() {}");
    wb.set_pane_text(PaneId::Diff, "+ok");
    wb.set_pane_text(PaneId::Terminal, "$ ready");
    let _ = wb.step_frame(0)?;
    Ok(wb)
}

fn rect_center(rect: Rect) -> (i32, i32) {
    (
        rect.x + (rect.width / 2) as i32,
        rect.y + (rect.height / 2) as i32,
    )
}

fn assert_rect_within(inner: Rect, outer: Rect) {
    assert!(
        inner.x >= outer.x,
        "bbox x {} < outer x {}",
        inner.x,
        outer.x
    );
    assert!(
        inner.y >= outer.y,
        "bbox y {} < outer y {}",
        inner.y,
        outer.y
    );
    let inner_x1 = inner.x as i64 + inner.width as i64;
    let inner_y1 = inner.y as i64 + inner.height as i64;
    let outer_x1 = outer.x as i64 + outer.width as i64;
    let outer_y1 = outer.y as i64 + outer.height as i64;
    assert!(
        inner_x1 <= outer_x1,
        "bbox x1 {inner_x1} > outer x1 {outer_x1}"
    );
    assert!(
        inner_y1 <= outer_y1,
        "bbox y1 {inner_y1} > outer y1 {outer_y1}"
    );
}

#[test]
fn modal_card_clicks_stop_propagation_and_scrim_absorbs_outside_clicks()
-> Result<(), WorkbenchError> {
    let mut wb = build_settled_workbench()?;
    let editor_rect = wb
        .pane_rect(PaneId::Editor)
        .unwrap_or_else(|| panic!("editor pane rect missing"));
    let term_rect = wb
        .pane_rect(PaneId::Terminal)
        .unwrap_or_else(|| panic!("terminal pane rect missing"));
    let (term_x, term_y) = rect_center(term_rect);
    let (editor_x, editor_y) = rect_center(editor_rect);

    assert_eq!(
        wb.handle_pointer_click(term_x, term_y),
        WorkbenchClickResult::PaneFocused(PaneId::Terminal)
    );
    assert_eq!(wb.focused(), PaneId::Terminal);
    assert_eq!(
        wb.handle_pointer_click(editor_x, editor_y),
        WorkbenchClickResult::PaneFocused(PaneId::Editor)
    );
    assert_eq!(wb.focused(), PaneId::Editor);

    // CommandPalette card click stops propagation; scrim click dismisses without leaking focus.
    let palette_bounds = Rect::new(160, 80, 240, 120);
    wb.open_overlay(OverlayEntry {
        id: 100,
        layer: OverlayLayer::CommandPalette,
        title: "Command Palette".to_owned(),
        bounds: palette_bounds,
        traps_focus: true,
    })?;
    let (pal_x, pal_y) = rect_center(palette_bounds);
    assert_eq!(
        wb.handle_pointer_click(pal_x, pal_y),
        WorkbenchClickResult::OverlayCard {
            id: 100,
            layer: OverlayLayer::CommandPalette,
        }
    );
    assert!(wb.overlays().contains_layer(OverlayLayer::CommandPalette));
    assert_eq!(wb.focused(), PaneId::Editor);

    assert_eq!(
        wb.handle_pointer_click(term_x, term_y),
        WorkbenchClickResult::OverlayScrimDismissed {
            id: 100,
            layer: OverlayLayer::CommandPalette,
        }
    );
    assert!(!wb.overlays().contains_layer(OverlayLayer::CommandPalette));
    assert_eq!(wb.focused(), PaneId::Editor);
    let _ = wb.step_frame(16_666)?;

    // SafetyModal card click stops propagation; scrim click never dismisses or mutates state.
    wb.open_airgap_receipt_modal(AirgapReceiptPrompt {
        receipt_id: "rcpt-001".to_owned(),
        issuer_key_id: "issuer-key-1".to_owned(),
        org_mdm_authorized: true,
        expires_in_secs: 300,
    })?;
    let _ = wb.step_frame(33_333)?;
    let modal = wb
        .overlays()
        .top()
        .cloned()
        .unwrap_or_else(|| panic!("SafetyModal missing"));
    assert_eq!(modal.layer, OverlayLayer::SafetyModal);
    let modal_surface = wb.compositor().surface().clone();
    let modal_fnv = wb.fnv1a64();
    let modal_json = dump_workbench_state_json(&wb, SnapshotCaps::default());
    let (modal_x, modal_y) = rect_center(modal.bounds);

    assert_eq!(
        wb.handle_pointer_click(modal_x, modal_y),
        WorkbenchClickResult::OverlayCard {
            id: modal.id,
            layer: OverlayLayer::SafetyModal,
        }
    );
    assert_eq!(wb.overlays().active_focus_owner(), Some(modal.id));

    assert_eq!(
        wb.handle_pointer_click(term_x, term_y),
        WorkbenchClickResult::SafetyModalScrimAbsorbed { id: modal.id }
    );
    assert!(wb.overlays().contains_layer(OverlayLayer::SafetyModal));
    assert_eq!(wb.overlays().active_focus_owner(), Some(modal.id));
    assert_eq!(wb.focused(), PaneId::Editor);

    let after_scrim = wb.step_frame(50_000)?;
    assert!(!after_scrim.painted);
    let report = diff_surfaces(
        &modal_surface,
        wb.compositor().surface(),
        PixelDiffConfig::default(),
    )
    .unwrap_or_else(|e| panic!("diff failed: {e}"));
    assert!(report.passed);
    assert_eq!(report.diff_pixels, 0);
    assert_eq!(wb.fnv1a64(), modal_fnv);
    assert_eq!(
        dump_workbench_state_json(&wb, SnapshotCaps::default()),
        modal_json
    );
    Ok(())
}

#[test]
fn band2_occlusion_order_blocks_priority_inversion_and_respects_alt_a_minimize()
-> Result<(), WorkbenchError> {
    let mut wb = build_settled_workbench()?;
    let webview_bounds = Rect::new(20, 40, 260, 200);
    let modal_bounds = Rect::new(220, 90, 200, 120);
    let tooltip_bounds = Rect::new(450, 50, 140, 60);
    let menu_bounds = Rect::new(450, 130, 140, 80);

    wb.open_overlay(OverlayEntry {
        id: 10,
        layer: OverlayLayer::EmbeddedWebView,
        title: "Docs".to_owned(),
        bounds: webview_bounds,
        traps_focus: false,
    })?;
    wb.open_overlay(OverlayEntry {
        id: 20,
        layer: OverlayLayer::SafetyModal,
        title: "Approve Action".to_owned(),
        bounds: modal_bounds,
        traps_focus: true,
    })?;
    // Push lower-layer overlays after SafetyModal to verify priority inversion is blocked.
    wb.open_overlay(OverlayEntry {
        id: 30,
        layer: OverlayLayer::Tooltip,
        title: "Hint".to_owned(),
        bounds: tooltip_bounds,
        traps_focus: false,
    })?;
    wb.open_overlay(OverlayEntry {
        id: 31,
        layer: OverlayLayer::ContextMenu,
        title: "Actions".to_owned(),
        bounds: menu_bounds,
        traps_focus: false,
    })?;

    assert_eq!(wb.overlays().top().map(|e| e.id), Some(20));
    assert_eq!(wb.overlays().active_focus_owner(), Some(20));
    assert!(wb.overlays().is_webview_occluded());

    assert_eq!(
        wb.handle_pointer_click(500, 70),
        WorkbenchClickResult::SafetyModalScrimAbsorbed { id: 20 }
    );
    assert_eq!(
        wb.handle_pointer_click(500, 160),
        WorkbenchClickResult::SafetyModalScrimAbsorbed { id: 20 }
    );
    assert_eq!(
        wb.handle_pointer_click(50, 80),
        WorkbenchClickResult::SafetyModalScrimAbsorbed { id: 20 }
    );

    // Alt+A minimizes SafetyModal while keeping INV-GUI-08 WebView occlusion active.
    assert_eq!(
        wb.handle_key_chord(KeyChord::alt(KeyEvent::Char('a')), 100),
        Some(KeyAction::MinimizeSafetyModal)
    );
    assert!(wb.overlays().has_minimized_safety_modal());
    assert!(wb.overlays().is_webview_occluded());

    let webview_click = wb.handle_pointer_click(50, 80);
    assert!(matches!(
        webview_click,
        WorkbenchClickResult::PaneFocused(_)
    ));
    assert_eq!(
        wb.handle_pointer_click(500, 160),
        WorkbenchClickResult::OverlayCard {
            id: 31,
            layer: OverlayLayer::ContextMenu,
        }
    );

    // Reopening restores Band 2 hit-test ownership to SafetyModal.
    assert_eq!(wb.reopen_minimized_safety_modal(), Some(20));
    assert_eq!(wb.overlays().top().map(|e| e.id), Some(20));
    assert_eq!(
        wb.handle_pointer_click(500, 160),
        WorkbenchClickResult::SafetyModalScrimAbsorbed { id: 20 }
    );

    // After explicit SafetyModal resolution and lower overlay dismissal, WebView receives clicks.
    assert!(wb.resolve_safety_modal(20, SafetyDecision::Deny).is_some());
    assert_eq!(wb.handle_escape().map(|e| e.id), Some(31));
    assert_eq!(wb.handle_escape().map(|e| e.id), Some(30));
    assert!(!wb.overlays().is_webview_occluded());
    assert_eq!(
        wb.handle_pointer_click(50, 80),
        WorkbenchClickResult::OverlayCard {
            id: 10,
            layer: OverlayLayer::EmbeddedWebView,
        }
    );
    Ok(())
}

#[test]
fn compositor_and_pn_diff_bounds_are_deterministic_across_modal_lifecycle()
-> Result<(), WorkbenchError> {
    let run_lifecycle = || -> Result<(PrangriWorkbench, String), WorkbenchError> {
        let mut wb = build_settled_workbench()?;
        let surf_t0 = wb.compositor().surface().clone();
        let fnv_t0 = wb.fnv1a64();

        let palette_bounds = Rect::new(160, 80, 240, 120);
        wb.open_overlay(OverlayEntry {
            id: 100,
            layer: OverlayLayer::CommandPalette,
            title: "Command Palette".to_owned(),
            bounds: palette_bounds,
            traps_focus: true,
        })?;
        let _ = wb.step_frame(16_666)?;
        let surf_t1 = wb.compositor().surface().clone();
        let open_diff = diff_surfaces(&surf_t0, &surf_t1, PixelDiffConfig::default())
            .unwrap_or_else(|e| panic!("open diff failed: {e}"));
        assert!(open_diff.diff_pixels > 0);
        let bbox = open_diff
            .diff_bbox
            .unwrap_or_else(|| panic!("expected diff_bbox after opening modal"));
        assert_rect_within(bbox, palette_bounds);

        assert_eq!(
            wb.handle_pointer_click(220, 120),
            WorkbenchClickResult::OverlayCard {
                id: 100,
                layer: OverlayLayer::CommandPalette,
            }
        );
        let _ = wb.step_frame(33_333)?;
        let surf_t2 = wb.compositor().surface().clone();
        let card_diff = diff_surfaces(&surf_t1, &surf_t2, PixelDiffConfig::default())
            .unwrap_or_else(|e| panic!("card click diff failed: {e}"));
        assert!(card_diff.passed);
        assert_eq!(card_diff.diff_pixels, 0);

        let snap_open = dump_workbench_state_json(&wb, SnapshotCaps::default());

        assert_eq!(
            wb.handle_pointer_click(40, 40),
            WorkbenchClickResult::OverlayScrimDismissed {
                id: 100,
                layer: OverlayLayer::CommandPalette,
            }
        );
        let _ = wb.step_frame(50_000)?;
        let surf_t3 = wb.compositor().surface().clone();
        let close_diff = diff_surfaces(&surf_t0, &surf_t3, PixelDiffConfig::default())
            .unwrap_or_else(|e| panic!("close diff failed: {e}"));
        assert!(close_diff.passed);
        assert_eq!(close_diff.diff_pixels, 0);
        assert_eq!(wb.fnv1a64(), fnv_t0);

        Ok((wb, snap_open))
    };

    let (wb_a, snap_a) = run_lifecycle()?;
    let (wb_b, snap_b) = run_lifecycle()?;
    let replay_diff = diff_surfaces(
        wb_a.compositor().surface(),
        wb_b.compositor().surface(),
        PixelDiffConfig::default(),
    )
    .unwrap_or_else(|e| panic!("replay diff failed: {e}"));
    assert!(replay_diff.passed);
    assert_eq!(replay_diff.diff_pixels, 0);
    assert_eq!(snap_a, snap_b);
    Ok(())
}
