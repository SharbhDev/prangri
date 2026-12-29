//! Verification suite for `M3B` Batch 5 controls and composites (`ADR-0010`).

#![forbid(unsafe_code)]

use pn_core::{
    A11yLivePoliteness, A11yRole, A11yStateFlags, AriaMirrorBuilder, DisplayOp, KeyModifiers, Rect,
    RenderBackend, RenderBand, SrxDisplayList, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12,
};
use pn_render::DisplayListCellBackend;
use pn_sbc::{SbcThemeId, build_theme_palette};
use pn_widgets::{
    ActionItem, Combobox, HitMap, KpiStatCard, MAX_STAT_SAMPLES, MAX_TEXT_AREA_LINES, PaintContext,
    RenderContext, SegmentItem, SegmentedControl, SurfaceMetrics, SurfaceProfile, TextArea,
    ToastSeverity, TooltipPopover, WIDGET_CATALOG, WidgetAction,
};

fn key_ev(key: WidgetKey) -> WidgetEvent {
    WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 10,
    }
}

#[test]
fn text_area_edits_multiline_caps_lines_and_respects_read_only()
-> Result<(), pn_core::DisplayListError> {
    let mut area = TextArea::new(WidgetId(501), "Notes\x1b[31m", "Type here", 16, 48);
    assert_eq!(area.line_count(), 1);
    assert_eq!(
        area.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(501)),
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        area.handle_event(&key_ev(WidgetKey::Char('a'))),
        WidgetAction::Redraw
    );
    assert_eq!(
        area.handle_event(&key_ev(WidgetKey::Char('b'))),
        WidgetAction::Redraw
    );
    assert_eq!(
        area.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Redraw
    );
    assert_eq!(
        area.handle_event(&key_ev(WidgetKey::Char('c'))),
        WidgetAction::Redraw
    );
    assert_eq!(area.text(), "ab\nc");
    assert_eq!(area.cursor(), (1, 1));
    assert_eq!(
        area.handle_event(&key_ev(WidgetKey::Backspace)),
        WidgetAction::Redraw
    );
    assert_eq!(
        area.handle_event(&key_ev(WidgetKey::Backspace)),
        WidgetAction::Redraw
    );
    assert_eq!(area.text(), "ab");

    let many: String = (0..(MAX_TEXT_AREA_LINES + 25))
        .map(|i| format!("L{i}\n"))
        .collect();
    area.set_text(&many);
    assert_eq!(area.line_count(), MAX_TEXT_AREA_LINES);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        area.paint(&mut ctx, Rect::new(0, 0, 240, 64))?;
        area.paint(&mut ctx, Rect::new(0, 0, 3, 16))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(list.ops().iter().all(|t| match t.op {
        DisplayOp::GlyphSlab { rect, .. } => rect.width > 0 && rect.height > 0,
        _ => true,
    }));
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::TextInput));
    assert!(
        snap.nodes
            .iter()
            .all(|n| n.label == scrub_k_inv_12(&n.label))
    );

    let mut ro = TextArea::new(WidgetId(502), "RO", "", 16, 48)
        .with_text("keep")
        .with_read_only(true);
    let _ = ro.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(502)),
    });
    assert_eq!(
        ro.handle_event(&key_ev(WidgetKey::Char('x'))),
        WidgetAction::None
    );
    assert_eq!(ro.text(), "keep");
    Ok(())
}

#[test]
fn combobox_filters_folded_skips_disabled_flattens_shadows_and_seals()
-> Result<(), pn_core::DisplayListError> {
    let mut combo = Combobox::new(
        WidgetId(503),
        "Theme",
        "Pick...",
        vec![
            ActionItem::new(1, "Café"),
            ActionItem::new(2, "Locked").with_disabled(true),
            ActionItem::new(3, "PrangriDark"),
        ],
    );
    assert_eq!(
        combo.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(WidgetId(503)),
        }),
        WidgetAction::Redraw
    );
    assert_eq!(
        combo.handle_event(&key_ev(WidgetKey::Char('c'))),
        WidgetAction::Redraw
    );
    assert_eq!(
        combo.handle_event(&key_ev(WidgetKey::Char('a'))),
        WidgetAction::Redraw
    );
    assert_eq!(
        combo.handle_event(&key_ev(WidgetKey::Char('f'))),
        WidgetAction::Redraw
    );
    assert_eq!(
        combo.handle_event(&key_ev(WidgetKey::Char('e'))),
        WidgetAction::Redraw
    );
    assert_eq!(combo.filtered_indices(), &[0]);
    assert_eq!(
        combo.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: WidgetId(503),
            item_index: 0,
        }
    );
    assert!(!combo.is_open());
    assert_eq!(combo.selected_index(), Some(0));

    combo.set_query("");
    combo.open();
    let sbc = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 1);
    let mut list_s = SrxDisplayList::new();
    let mut gs = String::new();
    let mut ss = Vec::new();
    let mut hs = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut list_s, &mut gs, &mut ss, &mut hs, None, &sbc);
        combo.paint(&mut ctx, Rect::new(0, 0, 220, 80))?;
    }
    assert!(
        !list_s
            .ops()
            .iter()
            .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
    );

    // Safety seal hides popup options and EXPANDED flag.
    let desk = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 1);
    let mut sealed = SrxDisplayList::new();
    sealed.begin_sealed_safety();
    let mut g2 = String::new();
    let mut s2 = Vec::new();
    let mut h2 = HitMap::new();
    let mut a2 = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut sealed, &mut g2, &mut s2, &mut h2, Some(&mut a2), &desk);
        combo.paint(&mut ctx, Rect::new(0, 0, 220, 80))?;
    }
    assert!(sealed.is_empty());
    assert!(!a2.finish().nodes.iter().any(|n| n.role == A11yRole::Option));
    Ok(())
}

#[test]
fn segmented_control_skips_disabled_and_emits_tablist_aria() -> Result<(), pn_core::DisplayListError>
{
    let mut seg = SegmentedControl::new(
        WidgetId(504),
        "View",
        vec![
            SegmentItem::new(1, "Code"),
            SegmentItem::new(2, "Locked").with_disabled(true),
            SegmentItem::new(3, "Diff"),
        ],
    )
    .with_selected(0);
    let _ = seg.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(504)),
    });
    assert_eq!(
        seg.handle_event(&key_ev(WidgetKey::Right)),
        WidgetAction::Redraw
    );
    assert_eq!(seg.active_index(), Some(2));
    assert_eq!(
        seg.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: WidgetId(504),
            item_index: 2,
        }
    );
    assert_eq!(seg.selected_index(), Some(2));

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        seg.paint(&mut ctx, Rect::new(0, 0, u32::MAX, 24))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::TabList));
    assert!(snap.nodes.iter().any(|n| n.id == 3
        && n.role == A11yRole::Tab
        && n.flags.contains(A11yStateFlags::SELECTED)));
    Ok(())
}

#[test]
fn tooltip_popover_clamps_bounds_and_suppresses_when_sealed()
-> Result<(), pn_core::DisplayListError> {
    let mut tip = TooltipPopover::new(WidgetId(505), "Hint", "0 Hz idle\x1b[32m", 999, 999, true);
    let bounds = Rect::new(10, 10, 180, 90);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark);
    let rect = tip.popover_rect(bounds, &metrics);
    assert!(rect.x >= bounds.x && rect.y >= bounds.y);
    assert!(rect.x + rect.width as i32 <= bounds.x + bounds.width as i32);
    assert!(rect.y + rect.height as i32 <= bounds.y + bounds.height as i32);

    let huge = tip.popover_rect(Rect::new(0, 0, u32::MAX, u32::MAX), &metrics);
    assert_eq!((huge.x, huge.y), (999, 999));

    let desk = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 1);
    let mut sealed = SrxDisplayList::new();
    sealed.begin_sealed_safety();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut sealed, &mut g, &mut s, &mut h, Some(&mut aria), &desk);
        tip.paint(&mut ctx, bounds)?;
    }
    assert!(sealed.is_empty());
    assert!(aria.finish().nodes.is_empty());

    let _ = tip.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(505)),
    });
    assert_eq!(
        tip.handle_event(&key_ev(WidgetKey::Escape)),
        WidgetAction::Redraw
    );
    assert!(!tip.is_open());
    Ok(())
}

#[test]
fn kpi_stat_card_formats_delta_clips_sparkline_and_projects_sbc()
-> Result<(), Box<dyn std::error::Error>> {
    let mut card = KpiStatCard::new(WidgetId(506), "p99", "28", ToastSeverity::Pass)
        .with_unit("us")
        .with_delta_bps(-125);
    assert!(card.format_summary().contains("[-1.2%]"));
    for i in 0..(MAX_STAT_SAMPLES + 10) {
        card.push_sample(((i as u16) * 500).min(10_000));
    }
    assert_eq!(card.samples().len(), MAX_STAT_SAMPLES);

    let bounds = Rect::new(10, 10, 30, 56);
    let sbc = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &sbc);
        card.paint(&mut ctx, bounds)?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    for tagged in list.ops() {
        if let DisplayOp::FillRect { rect, .. } = tagged.op {
            assert!(
                rect.x >= bounds.x
                    && rect.x.saturating_add(rect.width as i32)
                        <= bounds.x.saturating_add(bounds.width as i32)
            );
        }
    }
    let mut cell =
        DisplayListCellBackend::new(16, 8, build_theme_palette(SbcThemeId::PrangriDark))?;
    cell.set_glyph_buffer(g);
    cell.submit_frame(&list, &[bounds])?;
    assert!(
        aria.finish()
            .nodes
            .iter()
            .any(|n| n.role == A11yRole::Status && n.live == A11yLivePoliteness::Polite)
    );
    Ok(())
}

#[test]
fn widget_catalog_contains_all_43_entries_including_m3b_batch5() {
    assert!(WIDGET_CATALOG.len() >= 43);
    for required in [
        "controls.text_area",
        "controls.combobox",
        "controls.segmented_control",
        "composites.tooltip_popover",
        "composites.kpi_stat_card",
    ] {
        assert!(
            WIDGET_CATALOG
                .iter()
                .any(|spec| spec.id == required && spec.milestone == "M3B"),
            "missing M3B Batch 5 catalog entry: {required}"
        );
    }
}

#[test]
fn m20_batch5_scrubs_live_textarea_and_combobox_and_guards_disabled_combo_aria()
-> Result<(), Box<dyn std::error::Error>> {
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let bounds = Rect::new(0, 0, 260, 80);

    // 1. Live char-by-char typed secret in TextArea does not leak into glyphs or ARIA.
    let ta_id = WidgetId(20_003);
    let mut ta = TextArea::new(ta_id, "Notes", "Type...", 16, 64);
    let _ = ta.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(ta_id),
    });
    for ch in "sk-1234567890abcdef".chars() {
        let _ = ta.handle_event(&key_ev(WidgetKey::Char(ch)));
    }
    let mut tlist = SrxDisplayList::new();
    let mut tg = String::new();
    let mut ts = Vec::new();
    let mut th = HitMap::new();
    let mut taria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut tlist,
            &mut tg,
            &mut ts,
            &mut th,
            Some(&mut taria),
            &render,
        );
        ta.paint(&mut ctx, bounds)?;
    }
    assert!(!tg.contains("sk-1234567890abcdef"));
    for node in taria.finish().nodes {
        assert!(!node.value_text.contains("sk-1234567890abcdef"));
    }

    // 2. Open all-disabled Combobox emits zero child FOCUSED flags while options are visible.
    let cb_id = WidgetId(20_004);
    let mut cb = Combobox::new(
        cb_id,
        "Model",
        "Pick...",
        vec![
            ActionItem::new(1, "Locked A").with_disabled(true),
            ActionItem::new(2, "Locked B").with_disabled(true),
        ],
    );
    let _ = cb.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(cb_id),
    });
    cb.open();
    let mut olist = SrxDisplayList::new();
    let mut og = String::new();
    let mut os = Vec::new();
    let mut oh = HitMap::new();
    let mut oaria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut olist,
            &mut og,
            &mut os,
            &mut oh,
            Some(&mut oaria),
            &render,
        );
        cb.paint(&mut ctx, bounds)?;
    }
    let mut child_count = 0usize;
    for node in oaria.finish().nodes {
        if node.parent_id == Some(cb_id.0) {
            child_count += 1;
            assert!(!node.flags.contains(A11yStateFlags::FOCUSED));
        }
    }
    assert_eq!(child_count, 2);

    // 3. Live char-by-char typed secret in Combobox does not leak into glyphs or ARIA.
    for ch in "sk-1234567890abcdef".chars() {
        let _ = cb.handle_event(&key_ev(WidgetKey::Char(ch)));
    }
    let mut clist = SrxDisplayList::new();
    let mut cg = String::new();
    let mut cs = Vec::new();
    let mut ch_map = HitMap::new();
    let mut caria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut clist,
            &mut cg,
            &mut cs,
            &mut ch_map,
            Some(&mut caria),
            &render,
        );
        cb.paint(&mut ctx, bounds)?;
    }
    assert!(!cg.contains("sk-1234567890abcdef"));
    for node in caria.finish().nodes {
        assert!(!node.value_text.contains("sk-1234567890abcdef"));
    }
    Ok(())
}
