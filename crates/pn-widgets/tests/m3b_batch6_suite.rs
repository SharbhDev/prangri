//! Verification suite for `M3B` Batch 6 controls and composites (`ADR-0010`).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, AriaMirrorBuilder, DisplayOp,
    KeyModifiers, PointerButton, Rect, RenderBackend, RenderBand, SrxDisplayList, WidgetEvent,
    WidgetId, WidgetKey,
};
use pn_layout::FlexDirection;
use pn_render::DisplayListCellBackend;
use pn_sbc::{SbcThemeId, build_theme_palette};
use pn_widgets::{
    EmptyStateCard, HitMap, MAX_PANEL_LINES, MAX_TAB_PANELS, MAX_WIZARD_STEPS, PaintContext,
    RenderContext, SearchFilterBar, SplitDivider, SplitRatioKernel, StepperWizard, SurfaceMetrics,
    SurfaceProfile, TabPanelContainer, TabPanelPage, ToastSeverity, WIDGET_CATALOG, WidgetAction,
    WizardOrientation, WizardStep, WizardStepStatus,
};

fn key_event(key: WidgetKey) -> WidgetEvent {
    WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 100,
    }
}

fn ctrl_key_event(ch: u8) -> WidgetEvent {
    WidgetEvent::Key {
        key: WidgetKey::Ctrl(ch),
        modifiers: KeyModifiers {
            ctrl: true,
            ..KeyModifiers::default()
        },
        now_ms: 100,
    }
}

#[test]
fn split_divider_supports_keyboard_drag_revert_and_splitter_aria()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(6001);
    let container = Rect::new(0, 0, 200, 100);
    let mut div = SplitDivider::new(
        id,
        "Main Split sk-1234567890abcdef",
        FlexDirection::Row,
        5_000,
        4,
    )
    .with_step_bp(500);
    assert_eq!(div.a11y_role(), A11yRole::Splitter);
    assert!(!div.a11y_label().contains("sk-1234567890abcdef"));
    assert_eq!(div.ratio_bp(), 5_000);

    // Focus and adjust via keyboard.
    assert_eq!(
        div.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) }, container),
        WidgetAction::Redraw
    );
    assert_eq!(
        div.handle_event(&key_event(WidgetKey::Right), container),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 5_500
        }
    );
    assert_eq!(div.ratio_bp(), 5_500);
    assert_eq!(
        div.handle_event(&key_event(WidgetKey::Home), container),
        WidgetAction::Activated {
            widget_id: id,
            item_index: usize::from(SplitRatioKernel::MIN_RATIO_BP)
        }
    );
    assert_eq!(
        div.handle_event(&key_event(WidgetKey::End), container),
        WidgetAction::Activated {
            widget_id: id,
            item_index: usize::from(SplitRatioKernel::MAX_RATIO_BP)
        }
    );

    // Pointer drag previews then reverts on Escape.
    div.set_ratio_bp(5_000);
    let handle = div.divider_rect(container);
    assert!(handle.width >= 4);
    assert_eq!(
        div.handle_event(
            &WidgetEvent::PointerDown {
                x: handle.x,
                y: handle.y,
                button: PointerButton::Primary,
                now_ms: 101,
            },
            container
        ),
        WidgetAction::Redraw
    );
    assert!(div.is_dragging());
    let _ = div.handle_event(
        &WidgetEvent::PointerMove {
            x: 150,
            y: 50,
            now_ms: 102,
        },
        container,
    );
    assert_eq!(div.ratio_bp(), 5_000);
    assert_eq!(div.effective_ratio_bp(), 7_500);
    assert_eq!(
        div.handle_event(&key_event(WidgetKey::Escape), container),
        WidgetAction::Redraw
    );
    assert!(!div.is_dragging());
    assert_eq!(div.effective_ratio_bp(), 5_000);

    // Pointer drag commits on PointerUp.
    let _ = div.handle_event(
        &WidgetEvent::PointerDown {
            x: handle.x,
            y: handle.y,
            button: PointerButton::Primary,
            now_ms: 103,
        },
        container,
    );
    assert_eq!(
        div.handle_event(
            &WidgetEvent::PointerUp {
                x: 60,
                y: 50,
                button: PointerButton::Primary,
                now_ms: 104,
            },
            container
        ),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 3_000
        }
    );
    assert_eq!(div.ratio_bp(), 3_000);

    // Paint emits 0 Band 2 ops and Splitter ARIA node.
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        div.paint(&mut ctx, div.divider_rect(container))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    let snap = aria.finish();
    assert!(
        snap.nodes
            .iter()
            .any(|n| n.role == A11yRole::Splitter && n.flags.contains(A11yStateFlags::FOCUSED))
    );
    assert!(g.contains("|||"));
    Ok(())
}

#[test]
fn tab_panel_skips_disabled_tabs_scrolls_viewport_and_emits_tabpanel_aria()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(6010);
    let bounds = Rect::new(0, 0, 240, 80);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark);
    let many_lines: Vec<String> = (0..(MAX_PANEL_LINES + 25))
        .map(|i| format!("line-{i}"))
        .collect();
    let pages: Vec<TabPanelPage> = (0..(MAX_TAB_PANELS + 4))
        .map(|i| {
            TabPanelPage::new(i as u64 + 1, format!("T{i}"), many_lines.clone())
                .with_disabled(i == 1)
        })
        .collect();
    let mut tabs = TabPanelContainer::new(id, "Inspector Tabs", pages);
    assert_eq!(tabs.pages().len(), MAX_TAB_PANELS);
    assert_eq!(
        tabs.active_page().map(|p| p.lines.len()),
        Some(MAX_PANEL_LINES)
    );
    assert_eq!(tabs.a11y_role(), A11yRole::TabPanel);
    assert_eq!(tabs.active_index(), 0);

    // Focus and step right -> skips disabled tab 1, lands on 2.
    let _ = tabs.handle_event(
        &WidgetEvent::FocusChanged { focused: Some(id) },
        bounds,
        metrics,
    );
    assert_eq!(
        tabs.handle_event(&key_event(WidgetKey::Right), bounds, metrics),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 2
        }
    );
    assert!(!tabs.set_active(1));

    // Scroll active panel body down via PageDown.
    assert_eq!(tabs.viewport().scroll_y_px(), 0);
    assert_eq!(
        tabs.handle_event(&key_event(WidgetKey::PageDown), bounds, metrics),
        WidgetAction::Redraw
    );
    assert!(tabs.viewport().scroll_y_px() > 0);
    assert!(tabs.viewport().line_count() == MAX_PANEL_LINES);

    // Paint and verify TabPanel + TabList + Tab ARIA hierarchy and 0 Band 2 ops.
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        tabs.paint(&mut ctx, bounds)?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::TabPanel));
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::TabList));
    assert!(
        snap.nodes
            .iter()
            .any(|n| n.role == A11yRole::Tab && n.flags.contains(A11yStateFlags::DISABLED))
    );
    assert!(g.contains("[*T2*]"));
    Ok(())
}

#[test]
fn stepper_wizard_tracks_status_markers_skips_disabled_and_bounds_steps()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(6020);
    let bounds = Rect::new(0, 0, 280, 96);
    let mut steps: Vec<WizardStep> = (0..(MAX_WIZARD_STEPS + 5))
        .map(|i| {
            WizardStep::new(i as u64 + 1, format!("S{i}"), format!("Detail {i}"))
                .with_disabled(i == 1)
                .with_status(if i == 0 {
                    WizardStepStatus::Active
                } else if i == 2 {
                    WizardStepStatus::Error
                } else {
                    WizardStepStatus::Pending
                })
        })
        .collect();
    steps.truncate(MAX_WIZARD_STEPS + 5);
    let mut wiz = StepperWizard::new(id, "Airgap Setup", steps)
        .with_orientation(WizardOrientation::Horizontal);
    assert_eq!(wiz.steps().len(), MAX_WIZARD_STEPS);
    assert_eq!(wiz.active_index(), 0);
    assert!(wiz.advance());
    assert_eq!(wiz.active_index(), 2);
    assert_eq!(wiz.steps()[0].status, WizardStepStatus::Completed);
    assert_eq!(wiz.steps()[2].status, WizardStepStatus::Active);
    assert!(wiz.retreat());
    assert_eq!(wiz.active_index(), 0);
    wiz.set_step_status(2, WizardStepStatus::Error);

    let _ = wiz.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) }, bounds);
    assert_eq!(
        wiz.handle_event(&key_event(WidgetKey::Enter), bounds),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 0
        }
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        wiz.paint(&mut ctx, bounds)?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Region));
    assert!(
        snap.nodes
            .iter()
            .any(|n| n.role == A11yRole::Option && n.flags.contains(A11yStateFlags::INVALID))
    );
    Ok(())
}

#[test]
fn search_filter_bar_edits_toggles_steps_matches_and_escapes()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(6030);
    let bounds = Rect::new(0, 0, 280, 28);
    let mut bar = SearchFilterBar::new(id, "Find", "Search...")
        .with_query("pn")
        .with_matches(1, 3);
    assert_eq!(bar.query(), "pn");
    assert_eq!(bar.match_index(), 1);
    assert_eq!(bar.match_count(), 3);

    let _ = bar.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) }, bounds);
    assert_eq!(
        bar.handle_event(&key_event(WidgetKey::Char('!')), bounds),
        WidgetAction::Redraw
    );
    assert_eq!(bar.query(), "pn!");
    assert_eq!(
        bar.handle_event(&ctrl_key_event(b'i'), bounds),
        WidgetAction::Redraw
    );
    assert!(bar.case_sensitive());
    assert_eq!(
        bar.handle_event(&ctrl_key_event(b'w'), bounds),
        WidgetAction::Redraw
    );
    assert!(bar.whole_word());
    assert_eq!(
        bar.handle_event(&key_event(WidgetKey::Enter), bounds),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 2
        }
    );
    assert_eq!(
        bar.handle_event(&key_event(WidgetKey::Up), bounds),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 1
        }
    );
    // First Escape clears non-empty query; second Escape dismisses.
    assert_eq!(
        bar.handle_event(&key_event(WidgetKey::Escape), bounds),
        WidgetAction::Redraw
    );
    assert!(bar.query().is_empty());
    assert!(!bar.is_dismissed());
    assert_eq!(
        bar.handle_event(&key_event(WidgetKey::Escape), bounds),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 0
        }
    );
    assert!(bar.is_dismissed());

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        bar.paint(&mut ctx, bounds)?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[Aa]") && g.contains("[W]"));
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::TextInput));
    assert!(
        snap.nodes
            .iter()
            .any(|n| n.role == A11yRole::Status && n.live == A11yLivePoliteness::Polite)
    );
    Ok(())
}

#[test]
fn empty_state_card_honors_deg_shadow_flat_cta_activation_and_sbc_projection()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(6040);
    let bounds = Rect::new(8, 8, 200, 96);
    let mut card = EmptyStateCard::new(
        id,
        ToastSeverity::Warn,
        "Offline Mode",
        "No relay connected",
    )
    .with_action("Retry");

    let _ = card.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) }, bounds);
    assert_eq!(
        card.handle_event(&key_event(WidgetKey::Enter), bounds),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 0
        }
    );

    // Desktop emits shadow when not flattened; SBC flattens shadows and projects cleanly.
    let desktop = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut dlist = SrxDisplayList::new();
    let mut dg = String::new();
    let mut ds = Vec::new();
    let mut dh = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut dlist, &mut dg, &mut ds, &mut dh, None, &desktop);
        card.paint(&mut ctx, bounds)?;
    }
    assert!(
        dlist
            .ops()
            .iter()
            .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
    );

    let sbc = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 1);
    let mut slist = SrxDisplayList::new();
    let mut sg = String::new();
    let mut ss = Vec::new();
    let mut sh = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut slist, &mut sg, &mut ss, &mut sh, Some(&mut aria), &sbc);
        card.paint(&mut ctx, bounds)?;
    }
    assert_eq!(slist.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(
        !slist
            .ops()
            .iter()
            .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
    );
    assert!(sg.contains("[!] Offline Mode") && sg.contains("Retry"));
    let mut cell =
        DisplayListCellBackend::new(32, 12, build_theme_palette(SbcThemeId::PrangriDark))?;
    cell.set_glyph_buffer(sg);
    cell.submit_frame(&slist, &[bounds])?;
    assert!(
        aria.finish()
            .nodes
            .iter()
            .any(|n| n.role == A11yRole::Button)
    );
    Ok(())
}

#[test]
fn widget_catalog_reaches_48_and_closes_splitter_and_tabpanel_roles() {
    assert!(WIDGET_CATALOG.len() >= 48);
    for required in [
        "controls.split_divider",
        "composites.tab_panel",
        "composites.stepper_wizard",
        "composites.search_filter_bar",
        "composites.empty_state_card",
    ] {
        assert!(
            WIDGET_CATALOG
                .iter()
                .any(|spec| spec.id == required && spec.milestone == "M3B"),
            "missing M3B Batch 6 catalog entry: {required}"
        );
    }
    assert!(
        WIDGET_CATALOG
            .iter()
            .any(|spec| spec.primary_role == A11yRole::Splitter),
        "A11yRole::Splitter must be covered in WIDGET_CATALOG"
    );
    assert!(
        WIDGET_CATALOG
            .iter()
            .any(|spec| spec.primary_role == A11yRole::TabPanel),
        "A11yRole::TabPanel must be covered in WIDGET_CATALOG"
    );
}

#[test]
fn m19_batch6_scrubs_live_search_query_and_guards_disabled_wizard_aria()
-> Result<(), Box<dyn std::error::Error>> {
    // 1. Live SearchFilterBar query scrubs secret before glyph and ARIA emission.
    let bar_id = WidgetId(6901);
    let bar_bounds = Rect::new(0, 0, 320, 30);
    let mut bar = SearchFilterBar::new(bar_id, "Search", "Filter...");
    let _ = bar.handle_event(
        &WidgetEvent::FocusChanged {
            focused: Some(bar_id),
        },
        bar_bounds,
    );
    for ch in "sk-1234567890abcdef".chars() {
        let _ = bar.handle_event(&key_event(WidgetKey::Char(ch)), bar_bounds);
    }
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        bar.paint(&mut ctx, bar_bounds)?;
    }
    assert!(!g.contains("sk-1234567890abcdef"));
    for node in aria.finish().nodes {
        assert!(!node.value_text.contains("sk-1234567890abcdef"));
    }

    // 2. All-disabled focused StepperWizard emits zero child FOCUSED or SELECTED ARIA flags.
    let wiz_id = WidgetId(6902);
    let wiz_bounds = Rect::new(0, 0, 260, 80);
    let mut wiz = StepperWizard::new(
        wiz_id,
        "Wizard",
        vec![
            WizardStep::new(1, "Step 1", "d1").with_disabled(true),
            WizardStep::new(2, "Step 2", "d2").with_disabled(true),
        ],
    );
    let _ = wiz.handle_event(
        &WidgetEvent::FocusChanged {
            focused: Some(wiz_id),
        },
        wiz_bounds,
    );
    let mut wlist = SrxDisplayList::new();
    let mut wg = String::new();
    let mut ws = Vec::new();
    let mut wh = HitMap::new();
    let mut waria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut wlist,
            &mut wg,
            &mut ws,
            &mut wh,
            Some(&mut waria),
            &render,
        );
        wiz.paint(&mut ctx, wiz_bounds)?;
    }
    for node in waria.finish().nodes {
        if node.parent_id == Some(wiz_id.0) {
            assert!(!node.flags.contains(A11yStateFlags::FOCUSED));
            assert!(!node.flags.contains(A11yStateFlags::SELECTED));
        }
    }
    Ok(())
}
