//! Integration test suite for Milestone `M3B` Batch 2 controls and composites.

use pn_core::{
    A11yLivePoliteness, A11yRole, A11yStateFlags, AriaMirrorBuilder, DisplayOp, KeyModifiers, Rect,
    RenderBackend, RenderBand, SrxDisplayList, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12,
};
use pn_render::DisplayListCellBackend;
use pn_sbc::{SbcThemeId, build_theme_palette};
use pn_widgets::{
    AccordionGroup, AccordionSection, ActionItem, BreadcrumbSegment, BreadcrumbTrail, DataTable,
    DialogSheet, HitMap, MAX_PROGRESS_BPS, MAX_SPARKLINE_SAMPLES, PaintContext, ProgressMeter,
    RenderContext, SortOrder, SurfaceProfile, TableColumn, TableRow, WIDGET_CATALOG, WidgetAction,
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
fn progress_meter_clamps_fifo_sparkline_and_emits_status_aria()
-> Result<(), pn_core::DisplayListError> {
    let mut meter = ProgressMeter::new(WidgetId(70), "Build token=sk-abcdef1234567890", 15_000);
    assert_eq!(meter.label(), scrub_k_inv_12(meter.label()));
    assert_eq!(meter.value_bps(), MAX_PROGRESS_BPS);
    assert_eq!(meter.percent(), 100);
    assert!(meter.format_ascii_bar().contains("[########] 100%"));

    for i in 0..(MAX_SPARKLINE_SAMPLES + 5) {
        meter.push_sample((i as u16) * 300);
    }
    assert_eq!(meter.samples().len(), MAX_SPARKLINE_SAMPLES);
    meter.set_value_bps(6_200);
    assert_eq!(meter.percent(), 62);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut a = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut a), &render);
        meter.paint(&mut ctx, Rect::new(0, 0, 240, 48))?;
    }
    assert_eq!(count_band2_ops(&list), 0);
    let snap = a.finish();
    assert!(snap.nodes.iter().any(|n| n.id == 70
        && n.role == A11yRole::Status
        && n.live == A11yLivePoliteness::Polite
        && n.value_text == "62%"));
    Ok(())
}

#[test]
fn breadcrumb_trail_folds_middle_and_skips_disabled_segments()
-> Result<(), pn_core::DisplayListError> {
    let mut trail = BreadcrumbTrail::new(
        WidgetId(71),
        "Path",
        vec![
            BreadcrumbSegment::new(711, "workspace"),
            BreadcrumbSegment::new(712, "crates").with_disabled(true),
            BreadcrumbSegment::new(713, "pn-widgets"),
            BreadcrumbSegment::new(714, "src"),
        ],
    );
    assert_eq!(trail.format_folded(24), "workspace / ... / src");
    assert_eq!(
        trail.format_folded(80),
        "workspace / crates / pn-widgets / src"
    );
    assert_eq!(
        trail.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(71)),
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        trail.handle_event(&key_ev(WidgetKey::Right)),
        WidgetAction::Redraw
    );
    // Skips disabled segment 1 -> lands on segment 2.
    assert_eq!(trail.active_index(), Some(2));
    assert_eq!(
        trail.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: WidgetId(71),
            item_index: 2,
        }
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut a = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut a), &render);
        trail.paint(&mut ctx, Rect::new(0, 0, 260, 24))?;
    }
    assert_eq!(count_band2_ops(&list), 0);
    let snap = a.finish();
    assert!(
        snap.nodes
            .iter()
            .any(|n| n.id == 71 && n.role == A11yRole::Region)
    );
    assert!(
        snap.nodes
            .iter()
            .any(|n| n.id == 712 && n.flags.contains(A11yStateFlags::DISABLED))
    );
    Ok(())
}

#[test]
fn accordion_group_enforces_single_vs_multiple_expand() -> Result<(), pn_core::DisplayListError> {
    let sections = vec![
        AccordionSection::new(801, "General", "Basic prefs", true),
        AccordionSection::new(802, "Locked", "Hidden", false).with_disabled(true),
        AccordionSection::new(803, "Display", "VRR 120Hz", false),
    ];
    let mut single = AccordionGroup::new(WidgetId(80), "Settings", sections.clone(), false);
    assert_eq!(
        single.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(80)),
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        single.handle_event(&key_ev(WidgetKey::Down)),
        WidgetAction::Redraw
    );
    assert_eq!(single.active_index(), Some(2));
    assert_eq!(
        single.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: WidgetId(80),
            item_index: 2,
        }
    );
    assert!(!single.sections()[0].expanded);
    assert!(single.sections()[2].expanded);

    let mut multi = AccordionGroup::new(WidgetId(81), "Multi", sections, true);
    let _ = multi.toggle_section(2);
    assert!(multi.sections()[0].expanded);
    assert!(multi.sections()[2].expanded);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut a = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut a), &render);
        multi.paint(&mut ctx, Rect::new(0, 0, 260, 96))?;
    }
    assert_eq!(count_band2_ops(&list), 0);
    let snap = a.finish();
    assert!(
        snap.nodes
            .iter()
            .any(|n| n.id == 801 && n.flags.contains(A11yStateFlags::EXPANDED))
    );
    Ok(())
}

#[test]
fn data_table_virtualizes_500_rows_sorts_deterministically_and_searches()
-> Result<(), Box<dyn std::error::Error>> {
    let cols = vec![
        TableColumn::new(901, "Gate", 12),
        TableColumn::new(902, "State", 8),
    ];
    let mut rows = Vec::with_capacity(500);
    for i in 0..500usize {
        let name = format!("gate_{:03}", 499 - i);
        rows.push(TableRow::new(910 + i as u64, vec![name, "PASS".to_owned()]));
    }
    let mut table = DataTable::new(WidgetId(90), "Gates", cols, rows, 16, 80);
    table.sort_by_column(0, SortOrder::Ascending);
    assert_eq!(table.display_order()[0], 499);
    assert_eq!(table.active_raw_row_index(), Some(499));

    let mut matches = Vec::new();
    table.matching_row_indices("GATE_000", &mut matches);
    assert_eq!(matches, vec![499]);

    let sbc = RenderContext::new(SbcThemeId::HcDark, SurfaceProfile::Sbc512MiB, true, 0);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut a = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut a), &sbc);
        table.paint(&mut ctx, Rect::new(0, 0, 260, 80))?;
    }
    assert_eq!(count_band2_ops(&list), 0);
    let mut cell = DisplayListCellBackend::new(40, 8, build_theme_palette(SbcThemeId::HcDark))?;
    cell.set_glyph_buffer(g);
    cell.submit_frame(&list, &[Rect::new(0, 0, 260, 80)])?;
    let snap = a.finish();
    // 1 ListBox + 4 visible rows (`(80 - 16) / 16`).
    assert_eq!(snap.nodes.len(), 5);
    Ok(())
}

#[test]
fn dialog_sheet_esc_confirm_mobile_layout_and_band2_seal_suppression()
-> Result<(), pn_core::DisplayListError> {
    let mut dlg = DialogSheet::new(
        WidgetId(100),
        "Reset Layout",
        "Restore defaults?",
        vec![
            ActionItem::new(1001, "Apply"),
            ActionItem::new(1002, "Cancel"),
        ],
        true,
    );
    let bounds = Rect::new(0, 0, 320, 180);
    let mob = dlg.sheet_rect(bounds, SurfaceProfile::MobileTablet);
    let desk = dlg.sheet_rect(bounds, SurfaceProfile::Desktop);
    assert_eq!(mob.width, bounds.width);
    assert!(mob.y > 0);
    assert!(desk.width < bounds.width);

    // Band 2 safety seal suppresses everything cleanly (0 ops, 0 ARIA).
    let desk_ctx = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let mut sealed = SrxDisplayList::new();
    sealed.begin_sealed_safety();
    let mut g1 = String::new();
    let mut s1 = Vec::new();
    let mut h1 = HitMap::new();
    let mut a1 = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut sealed,
            &mut g1,
            &mut s1,
            &mut h1,
            Some(&mut a1),
            &desk_ctx,
        );
        dlg.paint(&mut ctx, bounds)?;
    }
    assert_eq!(sealed.len(), 0);
    assert!(a1.finish().nodes.is_empty());

    // Unsealed desktop emits shadow, 0 Band 2 ops, Region + buttons.
    let mut open_list = SrxDisplayList::new();
    let mut g2 = String::new();
    let mut s2 = Vec::new();
    let mut h2 = HitMap::new();
    let mut a2 = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut open_list,
            &mut g2,
            &mut s2,
            &mut h2,
            Some(&mut a2),
            &desk_ctx,
        );
        dlg.paint(&mut ctx, bounds)?;
    }
    assert_eq!(count_band2_ops(&open_list), 0);
    assert!(count_shadow_ops(&open_list) > 0);
    assert!(
        a2.finish()
            .nodes
            .iter()
            .any(|n| n.id == 100 && n.role == A11yRole::Region)
    );

    // Esc closes dialog.
    assert_eq!(
        dlg.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(100)),
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        dlg.handle_event(&key_ev(WidgetKey::Escape)),
        WidgetAction::Redraw
    );
    assert!(!dlg.is_open());

    // Re-open and confirm button closes dialog and returns Activated.
    dlg.set_open(true);
    assert_eq!(
        dlg.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: WidgetId(100),
            item_index: 0,
        }
    );
    assert!(!dlg.is_open());
    Ok(())
}

#[test]
fn widget_catalog_contains_all_28_entries_including_m3b_batch2() {
    assert_eq!(WIDGET_CATALOG.len(), 28);
    for required in [
        "controls.progress_meter",
        "controls.breadcrumb_trail",
        "composites.accordion_group",
        "composites.data_table",
        "composites.dialog_sheet",
    ] {
        assert!(
            WIDGET_CATALOG
                .iter()
                .any(|spec| spec.id == required && spec.milestone == "M3B"),
            "missing M3B Batch 2 catalog entry: {required}"
        );
    }
}
