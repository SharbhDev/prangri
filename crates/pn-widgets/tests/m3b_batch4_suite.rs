//! Verification suite for `M3B` Batch 4 Form, Inspector, and ADE controls (`ADR-0010`).

#![forbid(unsafe_code)]

use pn_core::{
    A11yLivePoliteness, A11yRole, A11yStateFlags, AriaMirrorBuilder, DisplayOp, KeyModifiers, Rect,
    RenderBackend, RenderBand, SrxDisplayList, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12,
};
use pn_render::DisplayListCellBackend;
use pn_sbc::{SbcThemeId, build_theme_palette};
use pn_widgets::{
    AlertBanner, HitMap, MAX_INSPECTOR_ROWS, MAX_PAGINATION_PAGES, PaginationBar, PaintContext,
    PropertyEntry, PropertyInspector, RadioGroup, RadioOption, RadioOrientation, RangeSlider,
    RenderContext, SliderThumb, SurfaceProfile, ToastSeverity, WIDGET_CATALOG, WidgetAction,
};

fn key_ev(key: WidgetKey) -> WidgetEvent {
    WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 10,
    }
}

#[test]
fn range_slider_handles_extreme_i64_spans_dual_thumbs_and_read_only()
-> Result<(), pn_core::DisplayListError> {
    let mut slider = RangeSlider::range(
        WidgetId(401),
        "Window\x1b[31m",
        i64::MAX,
        i64::MIN,
        5,
        10,
        -10,
    )
    .with_unit("ms")
    .with_page_step(20);
    assert_eq!(slider.bounds_range(), (i64::MIN, i64::MAX));
    assert_eq!((slider.low(), slider.high()), (-10, 10));
    assert_eq!(slider.active_thumb(), SliderThumb::Low);

    assert_eq!(
        slider.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(401)),
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        slider.handle_event(&key_ev(WidgetKey::Right)),
        WidgetAction::Redraw
    );
    assert_eq!(slider.low(), -5);
    assert_eq!(
        slider.handle_event(&key_ev(WidgetKey::End)),
        WidgetAction::Redraw
    );
    assert_eq!(slider.low(), 10);
    assert_eq!(
        slider.handle_event(&key_ev(WidgetKey::Char(' '))),
        WidgetAction::Redraw
    );
    assert_eq!(slider.active_thumb(), SliderThumb::High);
    assert_eq!(
        slider.handle_event(&key_ev(WidgetKey::PageUp)),
        WidgetAction::Redraw
    );
    assert_eq!(slider.high(), 30);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        slider.paint(&mut ctx, Rect::new(0, 0, 240, 32))?;
        slider.paint(&mut ctx, Rect::new(0, 0, 3, 16))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(list.ops().iter().all(|t| match t.op {
        DisplayOp::GlyphSlab { rect, .. } => rect.width > 0 && rect.height > 0,
        _ => true,
    }));
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Slider));
    assert!(
        snap.nodes
            .iter()
            .all(|n| n.label == scrub_k_inv_12(&n.label))
    );

    let mut ro = RangeSlider::single(WidgetId(402), "Gain", 0, 100, 5, 50).with_read_only(true);
    let _ = ro.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(402)),
    });
    assert_eq!(
        ro.handle_event(&key_ev(WidgetKey::Right)),
        WidgetAction::None
    );
    assert!(ro.format_readout().contains("[RO]"));
    Ok(())
}

#[test]
fn radio_group_skips_disabled_and_paints_both_orientations() -> Result<(), pn_core::DisplayListError>
{
    let mut group = RadioGroup::new(
        WidgetId(403),
        "Mode",
        vec![
            RadioOption::new(1, "Fast"),
            RadioOption::new(2, "Locked").with_disabled(true),
            RadioOption::new(3, "Safe"),
        ],
        RadioOrientation::Vertical,
    )
    .with_selected(0);
    assert_eq!(group.selected_index(), Some(0));
    assert_eq!(
        group.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(403)),
        }),
        WidgetAction::Redraw
    );
    // Skips disabled index 1.
    assert_eq!(
        group.handle_event(&key_ev(WidgetKey::Down)),
        WidgetAction::Redraw
    );
    assert_eq!(group.active_index(), Some(2));
    assert_eq!(
        group.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: WidgetId(403),
            item_index: 2,
        }
    );
    assert_eq!(group.selected_index(), Some(2));

    let horiz = RadioGroup::new(
        WidgetId(404),
        "Axis",
        vec![RadioOption::new(11, "X"), RadioOption::new(12, "Y")],
        RadioOrientation::Horizontal,
    )
    .with_selected(1);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        group.paint(&mut ctx, Rect::new(0, 0, 200, 64))?;
        horiz.paint(&mut ctx, Rect::new(0, 70, u32::MAX, 24))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("(o) Safe"));
    assert!(g.contains("(-) Locked"));
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::ListBox));
    assert!(
        snap.nodes
            .iter()
            .any(|n| n.id == 3 && n.flags.contains(A11yStateFlags::SELECTED))
    );
    Ok(())
}

#[test]
fn pagination_bar_clamps_bounds_and_folds_narrow_widths() -> Result<(), pn_core::DisplayListError> {
    let mut bar = PaginationBar::new(WidgetId(405), "Pages", 0, 0);
    assert_eq!((bar.current_page(), bar.total_pages()), (1, 1));
    bar.set_total_pages(u32::MAX);
    assert_eq!(bar.total_pages(), MAX_PAGINATION_PAGES);
    bar.set_total_pages(20);
    assert!(bar.format_bar(16).contains("[<] 1/20 [>]"));
    assert!(bar.format_bar(60).contains("[Prev]"));

    let _ = bar.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(405)),
    });
    assert_eq!(
        bar.handle_event(&key_ev(WidgetKey::Right)),
        WidgetAction::Redraw
    );
    assert_eq!(bar.current_page(), 2);
    assert_eq!(
        bar.handle_event(&key_ev(WidgetKey::PageUp)),
        WidgetAction::Redraw
    );
    assert_eq!(bar.current_page(), 7);
    assert_eq!(
        bar.handle_event(&key_ev(WidgetKey::End)),
        WidgetAction::Redraw
    );
    assert_eq!(bar.current_page(), 20);
    assert_eq!(
        bar.handle_event(&key_ev(WidgetKey::Right)),
        WidgetAction::None
    );
    assert_eq!(
        bar.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: WidgetId(405),
            item_index: 20,
        }
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        bar.paint(&mut ctx, Rect::new(0, 0, 260, 24))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Region));
    assert!(
        snap.nodes
            .iter()
            .any(|n| n.label == "Next" && n.flags.contains(A11yStateFlags::DISABLED))
    );
    Ok(())
}

#[test]
fn property_inspector_virtualizes_filters_and_guards_read_only()
-> Result<(), Box<dyn std::error::Error>> {
    let mut insp = PropertyInspector::new(WidgetId(406), "Props", Vec::new(), 16, 48);
    for i in 0..(MAX_INSPECTOR_ROWS + 10) {
        let entry = PropertyEntry::new(
            i as u64 + 1,
            if i % 2 == 0 { "Theme" } else { "Pacer" },
            format!("key_{i}"),
            format!("val_{i}"),
        )
        .with_read_only(i == 0);
        let _ = insp.push_entry(entry);
    }
    assert_eq!(insp.entries().len(), MAX_INSPECTOR_ROWS);
    assert_eq!(insp.viewport().line_count(), MAX_INSPECTOR_ROWS);

    let _ = insp.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(406)),
    });
    // Row 0 is read-only.
    assert_eq!(
        insp.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::None
    );
    assert_eq!(
        insp.handle_event(&key_ev(WidgetKey::Down)),
        WidgetAction::Redraw
    );
    assert_eq!(
        insp.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: WidgetId(406),
            item_index: 1,
        }
    );

    insp.set_filter_query("THEME");
    assert_eq!(insp.filtered_indices().len(), MAX_INSPECTOR_ROWS / 2);

    let sbc = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &sbc);
        insp.paint(&mut ctx, Rect::new(0, 0, 260, 64))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    let mut cell =
        DisplayListCellBackend::new(34, 8, build_theme_palette(SbcThemeId::PrangriDark))?;
    cell.set_glyph_buffer(g);
    cell.submit_frame(&list, &[Rect::new(0, 0, 260, 64)])?;
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::ListBox));
    assert!(
        snap.nodes.len() <= 5,
        "expected O(visible) ARIA rows, got {}",
        snap.nodes.len()
    );
    Ok(())
}

#[test]
fn alert_banner_sets_assertive_live_region_dismisses_and_drops_empty_action()
-> Result<(), pn_core::DisplayListError> {
    let mut banner = AlertBanner::new(
        WidgetId(407),
        ToastSeverity::Fail,
        "Gate Error",
        "Mismatch\x1b[31m",
    )
    .with_action_label("\u{202E}\u{200B}")
    .with_dismissible(true);
    assert!(!banner.format_banner().contains("[]"));

    let mut action_banner = AlertBanner::new(
        WidgetId(408),
        ToastSeverity::Warn,
        "Update",
        "Restart pending",
    )
    .with_action_label("Apply");
    let _ = action_banner.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(408)),
    });
    assert_eq!(
        action_banner.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: WidgetId(408),
            item_index: 0,
        }
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        banner.paint(&mut ctx, Rect::new(0, 0, 260, 24))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(!g.contains('\x1b'));
    let snap = aria.finish();
    assert!(
        snap.nodes
            .iter()
            .any(|n| { n.role == A11yRole::Status && n.live == A11yLivePoliteness::Assertive })
    );

    let _ = banner.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(407)),
    });
    assert_eq!(
        banner.handle_event(&key_ev(WidgetKey::Escape)),
        WidgetAction::Redraw
    );
    assert!(banner.is_dismissed());
    Ok(())
}

#[test]
fn widget_catalog_contains_all_38_entries_including_m3b_batch4() {
    assert!(WIDGET_CATALOG.len() >= 38);
    for required in [
        "controls.range_slider",
        "controls.radio_group",
        "controls.pagination_bar",
        "composites.property_inspector",
        "composites.alert_banner",
    ] {
        assert!(
            WIDGET_CATALOG
                .iter()
                .any(|spec| spec.id == required && spec.milestone == "M3B"),
            "missing M3B Batch 4 catalog entry: {required}"
        );
    }
}

#[test]
fn m20_batch4_guards_unfocused_property_inspector_row_aria()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(20_002);
    let mut insp = PropertyInspector::new(
        id,
        "Props",
        vec![
            PropertyEntry::new(1, "core", "mode", "fast"),
            PropertyEntry::new(2, "core", "theme", "dark"),
        ],
        16,
        64,
    );
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let bounds = Rect::new(0, 0, 260, 64);

    // Unfocused: row emits neither SELECTED nor FOCUSED.
    let mut list1 = SrxDisplayList::new();
    let mut g1 = String::new();
    let mut s1 = Vec::new();
    let mut h1 = HitMap::new();
    let mut aria1 = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list1,
            &mut g1,
            &mut s1,
            &mut h1,
            Some(&mut aria1),
            &render,
        );
        insp.paint(&mut ctx, bounds)?;
    }
    let row1 = aria1
        .finish()
        .nodes
        .into_iter()
        .find(|n| n.id == 1)
        .ok_or("missing row 1")?;
    assert!(!row1.flags.contains(A11yStateFlags::SELECTED));
    assert!(!row1.flags.contains(A11yStateFlags::FOCUSED));

    // Focused: active row emits both SELECTED and FOCUSED.
    let _ = insp.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    let mut list2 = SrxDisplayList::new();
    let mut g2 = String::new();
    let mut s2 = Vec::new();
    let mut h2 = HitMap::new();
    let mut aria2 = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list2,
            &mut g2,
            &mut s2,
            &mut h2,
            Some(&mut aria2),
            &render,
        );
        insp.paint(&mut ctx, bounds)?;
    }
    let row1_f = aria2
        .finish()
        .nodes
        .into_iter()
        .find(|n| n.id == 1)
        .ok_or("missing row 1 focused")?;
    assert!(row1_f.flags.contains(A11yStateFlags::SELECTED));
    assert!(row1_f.flags.contains(A11yStateFlags::FOCUSED));
    Ok(())
}
