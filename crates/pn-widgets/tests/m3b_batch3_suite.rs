//! Verification suite for `M3B` Batch 3 ADE/HMI widgets (`ADR-0010`).

#![forbid(unsafe_code)]

use pn_core::{
    A11yRole, A11yStateFlags, AriaMirrorBuilder, DisplayOp, KeyModifiers, Rect, RenderBackend,
    RenderBand, SrxDisplayList, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12,
};
use pn_render::DisplayListCellBackend;
use pn_sbc::{SbcThemeId, build_theme_palette};
use pn_widgets::{
    ChipGroup, ChipItem, ContextMenu, HitMap, LogEntry, LogLevel, LogStreamViewer, MAX_LOG_ENTRIES,
    MenuItem, NumericStepper, PaintContext, RenderContext, ShortcutEntry, ShortcutHelpSheet,
    SurfaceMetrics, SurfaceProfile, WIDGET_CATALOG, WidgetAction,
};

fn key_ev(key: WidgetKey) -> WidgetEvent {
    WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 10,
    }
}

#[test]
fn numeric_stepper_normalizes_inverted_bounds_and_respects_disabled_read_only()
-> Result<(), pn_core::DisplayListError> {
    let mut stepper = NumericStepper::new(WidgetId(201), "Timeout\x1b[31m", 100, 10, 0, 50)
        .with_unit("ms")
        .with_page_step(25);
    assert_eq!(stepper.bounds_range(), (10, 100));
    assert_eq!(stepper.step(), 1);
    assert_eq!(stepper.value(), 50);

    assert_eq!(
        stepper.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(201)),
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        stepper.handle_event(&key_ev(WidgetKey::Up)),
        WidgetAction::Redraw
    );
    assert_eq!(stepper.value(), 51);
    assert_eq!(
        stepper.handle_event(&key_ev(WidgetKey::PageUp)),
        WidgetAction::Redraw
    );
    assert_eq!(stepper.value(), 76);
    assert_eq!(
        stepper.handle_event(&key_ev(WidgetKey::End)),
        WidgetAction::Redraw
    );
    assert_eq!(stepper.value(), 100);
    assert_eq!(
        stepper.handle_event(&key_ev(WidgetKey::Up)),
        WidgetAction::None
    );
    assert_eq!(
        stepper.handle_event(&key_ev(WidgetKey::Home)),
        WidgetAction::Redraw
    );
    assert_eq!(stepper.value(), 10);
    assert_eq!(
        stepper.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: WidgetId(201),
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
        stepper.paint(&mut ctx, Rect::new(0, 0, 240, 24))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Slider));
    assert!(
        snap.nodes
            .iter()
            .all(|n| n.label == scrub_k_inv_12(&n.label))
    );

    let mut ro = stepper.clone().with_read_only(true);
    assert_eq!(ro.handle_event(&key_ev(WidgetKey::Up)), WidgetAction::None);
    assert_eq!(ro.handle_event(&key_ev(WidgetKey::End)), WidgetAction::None);
    assert!(ro.format_readout().contains("[RO]"));

    let mut dis = stepper.with_disabled(true);
    assert_eq!(dis.handle_event(&key_ev(WidgetKey::Up)), WidgetAction::None);
    assert_eq!(
        dis.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::None
    );
    assert!(dis.format_readout().contains("[DIS]"));
    Ok(())
}

#[test]
fn chip_group_supports_single_multi_select_and_backspace_removal()
-> Result<(), pn_core::DisplayListError> {
    let mut single = ChipGroup::new(
        WidgetId(202),
        "Filters",
        vec![
            ChipItem::new(1, "All").with_selected(true),
            ChipItem::new(2, "Locked").with_disabled(true),
            ChipItem::new(3, "Pass").with_removable(true),
        ],
        false,
    );
    assert_eq!(
        single.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(202)),
        }),
        WidgetAction::Redraw
    );
    // Skips disabled index 1.
    assert_eq!(
        single.handle_event(&key_ev(WidgetKey::Right)),
        WidgetAction::Redraw
    );
    assert_eq!(single.active_index(), Some(2));
    assert_eq!(
        single.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: WidgetId(202),
            item_index: 2,
        }
    );
    assert!(!single.chips()[0].selected);
    assert!(single.chips()[2].selected);
    assert_eq!(
        single.handle_event(&key_ev(WidgetKey::Backspace)),
        WidgetAction::Redraw
    );
    assert_eq!(single.chips().len(), 2);

    let mut multi = ChipGroup::new(
        WidgetId(203),
        "Tags",
        vec![
            ChipItem::new(1, "SBC").with_selected(true),
            ChipItem::new(2, "Web"),
        ],
        true,
    );
    let _ = multi.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(203)),
    });
    let _ = multi.handle_event(&key_ev(WidgetKey::Right));
    let _ = multi.handle_event(&key_ev(WidgetKey::Char(' ')));
    assert!(multi.chips()[0].selected);
    assert!(multi.chips()[1].selected);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        multi.paint(&mut ctx, Rect::new(0, 0, 260, 24))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Region));
    assert!(
        snap.nodes
            .iter()
            .filter(|n| n.role == A11yRole::Button)
            .all(|n| n.flags.contains(A11yStateFlags::PRESSED))
    );
    Ok(())
}

#[test]
fn context_menu_skips_separators_clamps_bounds_flattens_shadows_and_seals()
-> Result<(), pn_core::DisplayListError> {
    let mut menu = ContextMenu::new(
        WidgetId(204),
        "File Menu",
        vec![
            MenuItem::action(1, "Open").with_shortcut("Enter"),
            MenuItem::separator(2),
            MenuItem::action(3, "Disabled").with_disabled(true),
            MenuItem::action(4, "Rename\x1b[32m").with_shortcut("F2"),
        ],
        500,
        500,
        true,
    );
    let bounds = Rect::new(10, 10, 160, 100);
    let popup = menu.menu_rect(
        bounds,
        &SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark),
    );
    assert!(popup.x >= bounds.x);
    assert!(popup.y >= bounds.y);
    assert!(popup.x + popup.width as i32 <= bounds.x + bounds.width as i32);
    assert!(popup.y + popup.height as i32 <= bounds.y + bounds.height as i32);

    assert_eq!(
        menu.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(204)),
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        menu.handle_event(&key_ev(WidgetKey::Down)),
        WidgetAction::Redraw
    );
    assert_eq!(menu.active_index(), Some(3));

    // Unsealed desktop emits chrome shadow.
    let desktop = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 1);
    let mut list_d = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list_d,
            &mut g,
            &mut s,
            &mut h,
            Some(&mut aria),
            &desktop,
        );
        menu.paint(&mut ctx, bounds)?;
    }
    assert_eq!(list_d.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(
        list_d
            .ops()
            .iter()
            .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
    );
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::ListBox));
    assert!(
        snap.nodes
            .iter()
            .all(|n| n.label == scrub_k_inv_12(&n.label))
    );

    // SBC flattens shadows (`DEG-SHADOW-FLAT`).
    let sbc = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 1);
    let mut list_s = SrxDisplayList::new();
    let mut g2 = String::new();
    let mut s2 = Vec::new();
    let mut h2 = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut list_s, &mut g2, &mut s2, &mut h2, None, &sbc);
        menu.paint(&mut ctx, bounds)?;
    }
    assert!(
        !list_s
            .ops()
            .iter()
            .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
    );

    // Safety seal suppresses menu fail-closed.
    let mut list_sealed = SrxDisplayList::new();
    list_sealed.begin_sealed_safety();
    let mut g3 = String::new();
    let mut s3 = Vec::new();
    let mut h3 = HitMap::new();
    let mut aria3 = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list_sealed,
            &mut g3,
            &mut s3,
            &mut h3,
            Some(&mut aria3),
            &desktop,
        );
        menu.paint(&mut ctx, bounds)?;
    }
    assert!(list_sealed.is_empty());
    assert!(aria3.finish().nodes.is_empty());

    assert_eq!(
        menu.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: WidgetId(204),
            item_index: 3,
        }
    );
    assert!(!menu.is_open());
    Ok(())
}

#[test]
fn log_stream_viewer_virtualizes_500_entries_filters_and_pauses_follow_tail()
-> Result<(), pn_core::DisplayListError> {
    let mut viewer = LogStreamViewer::new(WidgetId(205), "Logs", 16, 48);
    for i in 0..500u64 {
        let level = if i % 10 == 0 {
            LogLevel::Error
        } else {
            LogLevel::Info
        };
        viewer.push_entry(LogEntry::new(
            i,
            i * 10,
            level,
            "pn-shell",
            format!("event #{i} \x1b[31mOK"),
        ));
    }
    assert_eq!(viewer.entries().len(), 500);
    assert!(viewer.follow_tail());

    // Scroll up pauses follow_tail; End resumes.
    let _ = viewer.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(205)),
    });
    assert_eq!(
        viewer.handle_event(&key_ev(WidgetKey::Up)),
        WidgetAction::Redraw
    );
    assert!(!viewer.follow_tail());
    assert_eq!(
        viewer.handle_event(&key_ev(WidgetKey::End)),
        WidgetAction::Redraw
    );
    assert!(viewer.follow_tail());

    // Severity + folded search filter.
    viewer.set_min_level(LogLevel::Error);
    assert_eq!(viewer.filtered_indices().len(), 50);
    viewer.set_filter_query("EVENT #100");
    assert_eq!(viewer.filtered_indices().len(), 1);
    viewer.set_filter_query("");
    viewer.set_min_level(LogLevel::Trace);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        viewer.paint(&mut ctx, Rect::new(0, 0, 320, 64))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    let glyph_ops = list
        .ops()
        .iter()
        .filter(|t| matches!(t.op, DisplayOp::GlyphSlab { .. }))
        .count();
    assert!(
        glyph_ops <= 6,
        "expected O(visible) glyph ops, got {glyph_ops}"
    );
    assert!(!g.contains('\x1b'));
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Terminal));
    Ok(())
}

#[test]
fn shortcut_help_sheet_filters_seals_and_handles_tiny_bounds()
-> Result<(), Box<dyn std::error::Error>> {
    let mut sheet = ShortcutHelpSheet::new(
        WidgetId(206),
        "Shortcuts",
        vec![
            ShortcutEntry::new(1, "Nav", "Ctrl+P", "Open Palette"),
            ShortcutEntry::new(2, "Safety", "Esc", "Close Modal\x1b[33m"),
            ShortcutEntry::new(3, "Logs", "End", "Follow Tail"),
        ],
        16,
        48,
        true,
    );
    sheet.set_filter_query("palette");
    assert_eq!(sheet.filtered_indices(), vec![0]);
    sheet.set_filter_query("");

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 1);
    // Tiny and zero bounds do not panic or emit invalid rects.
    for bounds in [Rect::new(0, 0, 0, 0), Rect::new(0, 0, 12, 12)] {
        let mut list = SrxDisplayList::new();
        let mut g = String::new();
        let mut s = Vec::new();
        let mut h = HitMap::new();
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, None, &render);
        sheet.paint(&mut ctx, bounds)?;
    }

    // Safety seal suppresses rendering and ARIA fail-closed.
    let mut list_sealed = SrxDisplayList::new();
    list_sealed.begin_sealed_safety();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list_sealed,
            &mut g,
            &mut s,
            &mut h,
            Some(&mut aria),
            &render,
        );
        sheet.paint(&mut ctx, Rect::new(0, 0, 240, 120))?;
    }
    assert!(list_sealed.is_empty());
    assert!(aria.finish().nodes.is_empty());

    // SBC 0 B DisplayListCellBackend projection.
    let sbc = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g2 = String::new();
    let mut s2 = Vec::new();
    let mut h2 = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g2, &mut s2, &mut h2, None, &sbc);
        sheet.paint(&mut ctx, Rect::new(0, 0, 240, 120))?;
    }
    list.finalize()?;
    let mut backend =
        DisplayListCellBackend::new(30, 8, build_theme_palette(SbcThemeId::PrangriDark))?;
    backend.set_glyph_buffer(g2);
    backend.submit_frame(&list, &[Rect::new(0, 0, 240, 120)])?;

    let _ = sheet.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(206)),
    });
    assert_eq!(
        sheet.handle_event(&key_ev(WidgetKey::Escape)),
        WidgetAction::Redraw
    );
    assert!(!sheet.is_open());
    Ok(())
}

#[test]
fn widget_catalog_contains_all_33_entries_including_m3b_batch3() {
    assert_eq!(WIDGET_CATALOG.len(), 33);
    for required in [
        "controls.numeric_stepper",
        "controls.chip_group",
        "composites.context_menu",
        "composites.log_stream_viewer",
        "composites.shortcut_help_sheet",
    ] {
        assert!(
            WIDGET_CATALOG
                .iter()
                .any(|spec| spec.id == required && spec.milestone == "M3B"),
            "missing M3B Batch 3 catalog entry: {required}"
        );
    }
}

#[test]
fn batch3_widgets_harden_extreme_bounds_overflow_shortcuts_and_o1_ring()
-> Result<(), pn_core::DisplayListError> {
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 1);

    // NumericStepper: i64::MIN..=i64::MAX bounds and narrow 3x16 paint emit no zero-width slab.
    let mut stepper = NumericStepper::new(WidgetId(301), "Span", i64::MAX, i64::MIN, 5, 0);
    assert_eq!(stepper.bounds_range(), (i64::MIN, i64::MAX));
    let _ = stepper.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(301)),
    });
    assert_eq!(
        stepper.handle_event(&key_ev(WidgetKey::Up)),
        WidgetAction::Redraw
    );
    assert_eq!(stepper.value(), 5);
    let mut s_list = SrxDisplayList::new();
    let mut sg = String::new();
    let mut ss = Vec::new();
    let mut sh = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut s_list, &mut sg, &mut ss, &mut sh, None, &render);
        stepper.paint(&mut ctx, Rect::new(0, 0, 3, 16))?;
    }
    assert!(s_list.ops().iter().all(|t| match t.op {
        DisplayOp::GlyphSlab { rect, .. } => rect.width > 0 && rect.height > 0,
        _ => true,
    }));

    // ChipGroup: u32::MAX width advance does not stall and empty sanitized labels omit double space.
    let chips = ChipGroup::new(
        WidgetId(302),
        "Empty",
        vec![
            ChipItem::new(1, "\u{202E}\u{200B}"),
            ChipItem::new(2, "\u{202E}").with_removable(true),
            ChipItem::new(3, "OK"),
        ],
        true,
    );
    let mut c_list = SrxDisplayList::new();
    let mut cg = String::new();
    let mut cs = Vec::new();
    let mut ch = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut c_list, &mut cg, &mut cs, &mut ch, None, &render);
        chips.paint(&mut ctx, Rect::new(0, 0, u32::MAX, 24))?;
    }
    assert!(!cg.contains("[  ]"));
    assert!(!cg.contains("[   x]"));
    let fill_xs: Vec<i32> = c_list
        .ops()
        .iter()
        .skip(1)
        .filter_map(|t| match t.op {
            DisplayOp::FillRect { rect, .. } => Some(rect.x),
            _ => None,
        })
        .collect();
    assert!(
        fill_xs.windows(2).all(|w| w[1] > w[0]),
        "chips overlapped: {fill_xs:?}"
    );

    // ContextMenu: u32::MAX rect preserves anchor, 3x3 emits no inverted rule/zero slab, empty shortcut dropped.
    let menu = ContextMenu::new(
        WidgetId(303),
        "Menu",
        vec![
            MenuItem::action(1, "Run").with_shortcut("\u{202E}\u{200B}"),
            MenuItem::separator(2),
            MenuItem::action(3, "Stop"),
        ],
        500,
        400,
        true,
    );
    let huge = menu.menu_rect(
        Rect::new(0, 0, u32::MAX, u32::MAX),
        &SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark),
    );
    assert_eq!((huge.x, huge.y), (500, 400));
    assert!(menu.items()[0].shortcut.is_none());

    let mut m_list = SrxDisplayList::new();
    let mut mg = String::new();
    let mut ms = Vec::new();
    let mut mh = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut m_list, &mut mg, &mut ms, &mut mh, None, &render);
        menu.paint(&mut ctx, Rect::new(0, 0, 3, 3))?;
        menu.paint(&mut ctx, Rect::new(0, 0, 200, 100))?;
    }
    assert!(!mg.contains("()"));
    assert!(m_list.ops().iter().all(|t| match t.op {
        DisplayOp::HairlineRule { x0, x1, .. } => x1 >= x0,
        DisplayOp::GlyphSlab { rect, .. } => rect.width > 0 && rect.height > 0,
        _ => true,
    }));

    // LogStreamViewer: O(1) ring eviction above MAX_LOG_ENTRIES, u32::MAX bounded rows, 4px height clamp.
    let mut logs = LogStreamViewer::new(WidgetId(304), "Logs", 16, 64);
    for i in 0..(MAX_LOG_ENTRIES + 50) {
        logs.push_entry(LogEntry::new(
            i as u64,
            i as u64,
            LogLevel::Info,
            "src",
            "msg",
        ));
    }
    assert_eq!(logs.entries().len(), MAX_LOG_ENTRIES);
    assert_eq!(logs.viewport().line_count(), MAX_LOG_ENTRIES);
    logs.set_min_level(LogLevel::Error);
    assert_eq!(logs.viewport().line_count(), 0);
    logs.set_min_level(LogLevel::Trace);
    assert_eq!(logs.viewport().line_count(), MAX_LOG_ENTRIES);

    let mut l_list = SrxDisplayList::new();
    let mut lg = String::new();
    let mut ls = Vec::new();
    let mut lh = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut l_list, &mut lg, &mut ls, &mut lh, None, &render);
        logs.paint(&mut ctx, Rect::new(0, 0, 200, u32::MAX))?;
    }
    let glyph_ops = l_list
        .ops()
        .iter()
        .filter(|t| matches!(t.op, DisplayOp::GlyphSlab { .. }))
        .count();
    assert!(
        glyph_ops <= 256,
        "expected <= 256 capped rows, got {glyph_ops}"
    );

    let mut l_short = SrxDisplayList::new();
    let mut lsg = String::new();
    let mut lss = Vec::new();
    let mut lsh = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut l_short, &mut lsg, &mut lss, &mut lsh, None, &render);
        logs.paint(&mut ctx, Rect::new(0, 0, 200, 4))?;
    }
    assert!(l_short.ops().iter().all(|t| match t.op {
        DisplayOp::GlyphSlab { rect, .. } => rect.height <= 4,
        _ => true,
    }));
    Ok(())
}
