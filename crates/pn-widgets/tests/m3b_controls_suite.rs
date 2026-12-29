//! Integration test suite for Milestone `M3B` demand-driven controls and composites.

use pn_core::{
    A11yLivePoliteness, A11yRole, A11yStateFlags, AriaMirrorBuilder, DisplayOp, KeyModifiers, Rect,
    RenderBackend, RenderBand, SrxDisplayList, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12,
};
use pn_render::DisplayListCellBackend;
use pn_sbc::{ALL_THEMES, SbcThemeId, build_theme_palette};
use pn_widgets::{
    ActionItem, HitMap, MAX_TOASTS, MAX_TREE_DEPTH, PaintContext, RenderContext, SelectControl,
    StatusSegment, StatusToastBar, SurfaceProfile, ThemeCvdPicker, ToastItem, ToastSeverity,
    ToggleControl, TreeNode, TreeView, WIDGET_CATALOG, WidgetAction,
};

fn key_ev(key: WidgetKey) -> WidgetEvent {
    WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 10,
    }
}

fn count_shadow_ops(list: &SrxDisplayList) -> usize {
    list.ops()
        .iter()
        .filter(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
        .count()
}

fn count_band2_ops(list: &SrxDisplayList) -> usize {
    list.ops()
        .iter()
        .filter(|t| t.band == RenderBand::Overlay)
        .count()
}

#[test]
fn toggle_control_keyboard_pointer_disabled_and_aria() -> Result<(), pn_core::DisplayListError> {
    let mut cb = ToggleControl::checkbox(WidgetId(10), "Enable token=sk-1234567890abcdef", false)
        .with_invalid(true);
    assert_eq!(cb.label(), scrub_k_inv_12(cb.label()));
    assert_eq!(
        cb.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(10)),
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        cb.handle_event(&key_ev(WidgetKey::Char(' '))),
        WidgetAction::Activated {
            widget_id: WidgetId(10),
            item_index: 1,
        }
    );
    assert!(cb.is_checked());

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let bounds = Rect::new(0, 0, 240, 28);
    assert_eq!(
        cb.handle_pointer_up(10, 10, bounds, &render.metrics),
        WidgetAction::Activated {
            widget_id: WidgetId(10),
            item_index: 0,
        }
    );
    assert!(!cb.is_checked());

    let mut disabled = ToggleControl::switch(WidgetId(11), "Locked", true).with_disabled(true);
    assert_eq!(
        disabled.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(11)),
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        disabled.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::None
    );
    assert!(disabled.is_checked());

    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hits = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hits,
            Some(&mut aria),
            &render,
        );
        cb.paint(&mut ctx, bounds)?;
        disabled.paint(&mut ctx, Rect::new(0, 32, 240, 28))?;
    }
    assert_eq!(count_band2_ops(&list), 0);
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.id == 10
        && n.role == A11yRole::Button
        && n.flags.contains(A11yStateFlags::INVALID)));
    assert!(snap.nodes.iter().any(|n| n.id == 11
        && n.flags.contains(A11yStateFlags::DISABLED)
        && n.flags.contains(A11yStateFlags::PRESSED)));
    Ok(())
}

#[test]
fn select_control_keyboard_seal_suppression_and_shadow_flat()
-> Result<(), pn_core::DisplayListError> {
    let options = vec![
        ActionItem::new(201, "Rust"),
        ActionItem::new(202, "Disabled").with_disabled(true),
        ActionItem::new(203, "Shulni"),
    ];
    let mut sel = SelectControl::new(WidgetId(20), "Backend", "Choose...", options);
    assert_eq!(
        sel.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(20)),
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        sel.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Redraw
    );
    assert!(sel.is_open());
    assert_eq!(
        sel.handle_event(&key_ev(WidgetKey::Down)),
        WidgetAction::Redraw
    );
    assert_eq!(sel.active_index(), Some(2));
    assert_eq!(
        sel.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: WidgetId(20),
            item_index: 2,
        }
    );
    assert!(!sel.is_open());
    assert_eq!(sel.selected_index(), Some(2));

    // Re-open to verify shadow and seal behavior.
    assert_eq!(
        sel.handle_event(&key_ev(WidgetKey::Down)),
        WidgetAction::Redraw
    );
    let bounds = Rect::new(0, 0, 240, 120);

    // Unsealed desktop emits ShadowRect and ListBox/Option ARIA nodes.
    let desktop = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let mut list_desk = SrxDisplayList::new();
    let mut g1 = String::new();
    let mut s1 = Vec::new();
    let mut h1 = HitMap::new();
    let mut a1 = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list_desk,
            &mut g1,
            &mut s1,
            &mut h1,
            Some(&mut a1),
            &desktop,
        );
        sel.paint(&mut ctx, bounds)?;
    }
    assert_eq!(count_band2_ops(&list_desk), 0);
    assert!(count_shadow_ops(&list_desk) > 0);
    let snap_open = a1.finish();
    assert!(snap_open.nodes.iter().any(|n| n.role == A11yRole::ListBox));
    assert!(
        snap_open
            .nodes
            .iter()
            .any(|n| n.id == 203 && n.flags.contains(A11yStateFlags::SELECTED))
    );

    // Sealed Band 2 suppresses popup rendering and EXPANDED flag.
    let mut list_sealed = SrxDisplayList::new();
    list_sealed.begin_sealed_safety();
    let mut g2 = String::new();
    let mut s2 = Vec::new();
    let mut h2 = HitMap::new();
    let mut a2 = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list_sealed,
            &mut g2,
            &mut s2,
            &mut h2,
            Some(&mut a2),
            &desktop,
        );
        sel.paint(&mut ctx, bounds)?;
    }
    assert!(list_sealed.is_empty());
    assert_eq!(count_band2_ops(&list_sealed), 0);
    let snap_sealed = a2.finish();
    assert!(
        !snap_sealed
            .nodes
            .iter()
            .any(|n| n.role == A11yRole::ListBox)
    );
    assert!(
        !snap_sealed
            .nodes
            .iter()
            .any(|n| n.id == 20 && n.flags.contains(A11yStateFlags::EXPANDED))
    );

    // High-contrast / SBC flattens shadows (`DEG-SHADOW-FLAT`).
    let hc = RenderContext::new(SbcThemeId::HcDark, SurfaceProfile::Sbc512MiB, false, 0);
    let mut list_hc = SrxDisplayList::new();
    let mut g3 = String::new();
    let mut s3 = Vec::new();
    let mut h3 = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut list_hc, &mut g3, &mut s3, &mut h3, None, &hc);
        sel.paint(&mut ctx, bounds)?;
    }
    assert_eq!(count_shadow_ops(&list_hc), 0);
    Ok(())
}

#[test]
fn tree_view_virtualizes_500_nodes_clamps_depth_and_guards_cycles()
-> Result<(), pn_core::DisplayListError> {
    let mut nodes = Vec::with_capacity(501);
    nodes.push(TreeNode::branch(301, None, 0, "Workspace", true));
    for i in 1..=500u64 {
        nodes.push(TreeNode::leaf(
            301 + i,
            Some(0),
            99, // intentionally exceeds MAX_TREE_DEPTH
            format!("caf\u{00E9}_{i}.rs"),
        ));
    }
    // Append a malicious self-referencing node to confirm iterative cycle rejection.
    nodes.push(TreeNode {
        id: 9999,
        parent_index: Some(nodes.len()),
        depth: 2,
        label: "cycle".to_owned(),
        is_branch: true,
        expanded: true,
        disabled: false,
    });

    let mut tree = TreeView::new(WidgetId(30), "Explorer", nodes, 16, 64);
    assert_eq!(tree.nodes()[1].depth, MAX_TREE_DEPTH);
    assert_eq!(tree.visible_indices().len(), 501); // cyclic node excluded

    let mut hits_query = Vec::new();
    tree.matching_node_indices("cafe_1", &mut hits_query);
    assert!(!hits_query.is_empty());

    assert_eq!(
        tree.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(30)),
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        tree.handle_event(&key_ev(WidgetKey::Left)),
        WidgetAction::Redraw
    );
    assert_eq!(tree.visible_indices().len(), 1);
    assert_eq!(
        tree.handle_event(&key_ev(WidgetKey::Right)),
        WidgetAction::Redraw
    );
    assert_eq!(tree.visible_indices().len(), 501);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut a = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut a), &render);
        tree.paint(&mut ctx, Rect::new(0, 0, 240, 64))?;
    }
    assert_eq!(count_band2_ops(&list), 0);
    let snap = a.finish();
    // 1 ListBox + only 4 visible rows (`64 / 16`) painted out of 501 nodes.
    assert_eq!(snap.nodes.len(), 5);
    Ok(())
}

#[test]
fn status_toast_bar_expiry_eviction_clock_regression_and_seal()
-> Result<(), pn_core::DisplayListError> {
    let mut bar = StatusToastBar::new(
        WidgetId(40),
        "Status",
        vec![
            StatusSegment::new(401, "GATES 23/23", ToastSeverity::Pass),
            StatusSegment::new(402, "0 Hz", ToastSeverity::Info),
        ],
    );
    assert_eq!(bar.next_deadline_ms(), None);

    bar.push_toast(ToastItem::new(
        501,
        "First fail",
        ToastSeverity::Fail,
        100,
        0,
    ));
    for i in 0..MAX_TOASTS {
        bar.push_toast(ToastItem::new(
            600 + i as u64,
            format!("Info {i}"),
            ToastSeverity::Info,
            200,
            500,
        ));
    }
    assert_eq!(bar.toasts().len(), MAX_TOASTS);
    // Sticky Fail toast must survive eviction of older non-Fail toasts.
    assert!(bar.toasts().iter().any(|t| t.id == 501));
    assert_eq!(bar.next_deadline_ms(), Some(700));

    // Clock regression must not expire active toasts.
    assert!(!bar.prune_expired(50));
    assert_eq!(bar.toasts().len(), MAX_TOASTS);

    // Paint while safety-sealed suppresses toast cards.
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 300);
    let mut sealed = SrxDisplayList::new();
    sealed.begin_sealed_safety();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut a = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(&mut sealed, &mut g, &mut s, &mut h, Some(&mut a), &render);
        bar.paint(&mut ctx, Rect::new(0, 0, 320, 80))?;
    }
    assert!(sealed.is_empty());
    assert_eq!(count_band2_ops(&sealed), 0);
    let snap = a.finish();
    assert_eq!(snap.nodes.len(), 1); // status bar only; toasts suppressed

    // Monotonic expiry drops all TTL=500 toasts while keeping sticky Fail toast.
    assert!(bar.prune_expired(700));
    assert_eq!(bar.toasts().len(), 1);
    assert_eq!(bar.toasts()[0].id, 501);
    assert_eq!(
        bar.toasts()[0].severity.politeness(),
        A11yLivePoliteness::Assertive
    );
    assert_eq!(bar.next_deadline_ms(), None);
    Ok(())
}

#[test]
fn theme_cvd_picker_cycles_all_24_themes_and_projects_sbc_zero_tiles()
-> Result<(), Box<dyn std::error::Error>> {
    let mut picker = ThemeCvdPicker::new(WidgetId(50), "Theme", ALL_THEMES[0], false);
    assert_eq!(
        picker.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(50)),
        }),
        WidgetAction::Redraw
    );
    for expected_idx in 1..ALL_THEMES.len() {
        assert_eq!(
            picker.handle_event(&key_ev(WidgetKey::Down)),
            WidgetAction::Activated {
                widget_id: WidgetId(50),
                item_index: expected_idx,
            }
        );
    }
    assert_eq!(
        picker.handle_event(&key_ev(WidgetKey::Down)),
        WidgetAction::Activated {
            widget_id: WidgetId(50),
            item_index: 0,
        }
    );
    assert_eq!(
        picker.handle_event(&key_ev(WidgetKey::Char('c'))),
        WidgetAction::Redraw
    );
    assert!(picker.cvd_safe());

    let sbc = RenderContext::new(SbcThemeId::HcDark, SurfaceProfile::Sbc512MiB, true, 0);
    assert_eq!(sbc.metrics.vector_tile_budget_bytes, 0);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut a = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut a), &sbc);
        picker.paint(&mut ctx, Rect::new(0, 0, 240, 48))?;
    }
    assert_eq!(count_band2_ops(&list), 0);
    let mut cell = DisplayListCellBackend::new(40, 8, build_theme_palette(SbcThemeId::HcDark))?;
    cell.set_glyph_buffer(g);
    cell.submit_frame(&list, &[Rect::new(0, 0, 240, 48)])?;
    let snap = a.finish();
    assert!(
        snap.nodes
            .iter()
            .any(|n| n.role == A11yRole::Button && n.flags.contains(A11yStateFlags::PRESSED))
    );
    Ok(())
}

#[test]
fn widget_catalog_contains_all_23_entries_including_m3b() {
    assert!(WIDGET_CATALOG.len() >= 23);
    for required in [
        "controls.toggle",
        "controls.select",
        "composites.tree_view",
        "composites.status_toast_bar",
        "composites.theme_cvd_picker",
    ] {
        assert!(
            WIDGET_CATALOG
                .iter()
                .any(|spec| spec.id == required && spec.milestone == "M3B"),
            "missing M3B catalog entry: {required}"
        );
    }
}
