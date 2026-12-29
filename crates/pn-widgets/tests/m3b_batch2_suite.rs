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
    assert!(WIDGET_CATALOG.len() >= 28);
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

#[test]
fn dialog_sheet_rect_handles_u32_max_and_zero_bounds_without_overflow() {
    let dlg = DialogSheet::new(WidgetId(110), "Sheet", "Body", vec![], true);
    let huge = Rect::new(0, 0, u32::MAX, u32::MAX);
    let mobile = dlg.sheet_rect(huge, SurfaceProfile::MobileTablet);
    assert_eq!(mobile.height, ((u64::from(u32::MAX) * 2) / 3) as u32);
    assert_eq!(
        mobile.y as u64 + u64::from(mobile.height),
        u64::from(u32::MAX)
    );

    let zero = Rect::new(4, 8, 0, 0);
    for profile in [
        SurfaceProfile::MobileTablet,
        SurfaceProfile::Desktop,
        SurfaceProfile::WebCanvas,
        SurfaceProfile::WebAria,
        SurfaceProfile::Sbc512MiB,
        SurfaceProfile::Tv10Foot,
    ] {
        let r = dlg.sheet_rect(zero, profile);
        assert_eq!(r.width, 0, "expected zero width for {profile:?}");
        assert_eq!(r.height, 0, "expected zero height for {profile:?}");
    }
}

#[test]
fn progress_meter_clips_sparkline_bars_inside_narrow_bounds()
-> Result<(), pn_core::DisplayListError> {
    let mut meter = ProgressMeter::new(WidgetId(111), "Narrow", 5_000);
    for i in 0..MAX_SPARKLINE_SAMPLES {
        meter.push_sample(((i as u16) * 250).min(MAX_PROGRESS_BPS));
    }
    let bounds = Rect::new(10, 10, 20, 48);
    let inner_right = bounds.x + (bounds.width.saturating_sub(4) as i32) + 2;
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, None, &render);
        meter.paint(&mut ctx, bounds)?;
    }
    for tagged in list.ops() {
        if let DisplayOp::FillRect { rect, .. } = tagged.op {
            assert!(
                rect.x >= bounds.x && rect.x.saturating_add(rect.width as i32) <= inner_right + 2,
                "sparkline/fill rect {rect:?} escaped bounds {bounds:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn breadcrumb_trail_highlights_exact_active_duplicate_empty_and_folded_segment()
-> Result<(), pn_core::DisplayListError> {
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);

    // Duplicate labels: activating index 2 brackets only the third "pkg".
    let mut dup = BreadcrumbTrail::new(
        WidgetId(112),
        "Dup",
        vec![
            BreadcrumbSegment::new(1, "pkg"),
            BreadcrumbSegment::new(2, "src"),
            BreadcrumbSegment::new(3, "pkg"),
        ],
    );
    let _ = dup.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(112)),
    });
    let _ = dup.handle_event(&key_ev(WidgetKey::Right));
    let _ = dup.handle_event(&key_ev(WidgetKey::Right));
    assert_eq!(dup.active_index(), Some(2));
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, None, &render);
        dup.paint(&mut ctx, Rect::new(0, 0, 320, 24))?;
    }
    assert_eq!(g, "pkg / src / [pkg]");

    // Empty sanitized label produces no empty brackets "[]".
    let mut empty = BreadcrumbTrail::new(
        WidgetId(113),
        "Empty",
        vec![
            BreadcrumbSegment::new(1, "\u{202E}\u{200B}"),
            BreadcrumbSegment::new(2, "end"),
        ],
    );
    let _ = empty.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(113)),
    });
    let mut list2 = SrxDisplayList::new();
    let mut g2 = String::new();
    let mut s2 = Vec::new();
    let mut h2 = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut list2, &mut g2, &mut s2, &mut h2, None, &render);
        empty.paint(&mut ctx, Rect::new(0, 0, 320, 24))?;
    }
    assert!(!g2.contains("[]"), "unexpected empty brackets in {g2:?}");

    // Folded middle active segment leaves first and last unbracketed.
    let mut folded = BreadcrumbTrail::new(
        WidgetId(114),
        "Folded",
        vec![
            BreadcrumbSegment::new(1, "alpha_root"),
            BreadcrumbSegment::new(2, "beta_middle"),
            BreadcrumbSegment::new(3, "gamma_leaf"),
        ],
    );
    let _ = folded.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(114)),
    });
    let _ = folded.handle_event(&key_ev(WidgetKey::Right));
    assert_eq!(folded.active_index(), Some(1));
    let mut list3 = SrxDisplayList::new();
    let mut g3 = String::new();
    let mut s3 = Vec::new();
    let mut h3 = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut list3, &mut g3, &mut s3, &mut h3, None, &render);
        // Narrow width forces folding (`cols = (160 - 4) / 8 = 19 < len("alpha_root / beta_middle / gamma_leaf")`).
        folded.paint(&mut ctx, Rect::new(0, 0, 160, 24))?;
    }
    assert_eq!(g3, "alpha_root / ... / gamma_leaf");
    Ok(())
}

#[test]
fn data_table_precomputed_folded_sort_preserves_tie_breakers() {
    let cols = vec![TableColumn::new(1201, "Name", 16)];
    let rows = vec![
        TableRow::new(1, vec!["café".to_owned()]),
        TableRow::new(2, vec!["ALPHA".to_owned()]),
        TableRow::new(3, vec!["cafe".to_owned()]),
        TableRow::new(4, vec!["alpha".to_owned()]),
    ];
    let mut table = DataTable::new(WidgetId(120), "Tie", cols, rows, 16, 80);
    table.sort_by_column(0, SortOrder::Ascending);
    assert_eq!(table.display_order(), &[1, 3, 0, 2]);
    table.sort_by_column(0, SortOrder::Descending);
    assert_eq!(table.display_order(), &[0, 2, 1, 3]);
}

#[test]
fn m20_batch2_guards_all_disabled_accordion_focus_aria() -> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(20_001);
    let mut acc = AccordionGroup::new(
        id,
        "Disabled Acc",
        vec![
            AccordionSection::new(1, "S1", "b1", false).with_disabled(true),
            AccordionSection::new(2, "S2", "b2", false).with_disabled(true),
        ],
        false,
    );
    let _ = acc.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        acc.paint(&mut ctx, Rect::new(0, 0, 240, 80))?;
    }
    let mut child_count = 0usize;
    for node in aria.finish().nodes {
        if node.parent_id == Some(id.0) {
            child_count += 1;
            assert!(!node.flags.contains(A11yStateFlags::FOCUSED));
        }
    }
    assert_eq!(child_count, 2);
    Ok(())
}
