//! Verification suite for `M3B` Batch 7 controls and composites (`ADR-0010`).

use pn_core::{
    A11yNodeSpec, A11yRole, A11yStateFlags, AriaMirrorBuilder, DisplayOp, KeyModifiers, Rect,
    RenderBackend, RenderBand, SrxDisplayList, WidgetEvent, WidgetId, WidgetKey,
};
use pn_render::DisplayListCellBackend;
use pn_sbc::{SbcThemeId, build_theme_palette};
use pn_widgets::{
    CalendarDate, CalendarGrid, ColorSwatch, ColorSwatchPicker, DrawerEdge, DrawerSheet, HitMap,
    KanbanBoard, KanbanCard, KanbanColumn, KanbanPriority, MAX_COLOR_SWATCHES, MAX_DRAWER_LINES,
    MAX_KANBAN_CARDS, MAX_KANBAN_COLUMNS, MAX_TERMINAL_LINES, PaintContext, RenderContext,
    SurfaceMetrics, SurfaceProfile, TerminalLine, TerminalLineKind, TerminalPane, WIDGET_CATALOG,
    WidgetAction, days_in_month, is_leap_year, weekday_sun0,
};

fn key_event(key: WidgetKey) -> WidgetEvent {
    WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 100,
    }
}

fn ctrl_key_event(key: WidgetKey) -> WidgetEvent {
    WidgetEvent::Key {
        key,
        modifiers: KeyModifiers {
            ctrl: true,
            ..KeyModifiers::default()
        },
        now_ms: 100,
    }
}

#[test]
fn calendar_grid_handles_leap_years_bounds_and_keyboard_navigation()
-> Result<(), Box<dyn std::error::Error>> {
    assert!(is_leap_year(2000));
    assert!(is_leap_year(2024));
    assert!(!is_leap_year(1900));
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(2025, 2), 28);
    // 2024-02-29 was Thursday (4).
    assert_eq!(weekday_sun0(2024, 2, 29), 4);

    let id = WidgetId(7001);
    let mut cal = CalendarGrid::new(
        id,
        "Release sk-1234567890abcdef",
        CalendarDate::new(2024, 2, 28),
    )
    .with_bounds(
        Some(CalendarDate::new(2024, 2, 25)),
        Some(CalendarDate::new(2024, 3, 5)),
    );
    assert_eq!(cal.a11y_role(), A11yRole::ListBox);
    assert!(!cal.a11y_label().contains("sk-1234567890abcdef"));

    let _ = cal.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    assert_eq!(
        cal.handle_event(&key_event(WidgetKey::Right)),
        WidgetAction::Redraw
    );
    assert_eq!(cal.focused_date(), CalendarDate::new(2024, 2, 29));
    assert_eq!(
        cal.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 29,
        }
    );
    assert_eq!(cal.selected(), CalendarDate::new(2024, 2, 29));

    // Jump to start of month (out of range) -> Enter ignored.
    let _ = cal.handle_event(&key_event(WidgetKey::Home));
    assert_eq!(cal.focused_date(), CalendarDate::new(2024, 2, 1));
    assert!(!cal.is_in_range(cal.focused_date()));
    assert_eq!(
        cal.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::None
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
        cal.paint(&mut ctx, Rect::new(0, 0, 200, 128))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("2024-02") && g.contains("*29"));
    assert!(
        aria.finish()
            .nodes
            .iter()
            .any(|n| n.role == A11yRole::Option && n.flags.contains(A11yStateFlags::DISABLED))
    );
    Ok(())
}

#[test]
fn color_swatch_picker_navigates_2d_skips_disabled_and_emits_hex_markers()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(7010);
    let swatches: Vec<ColorSwatch> = (0..(MAX_COLOR_SWATCHES + 4))
        .map(|i| {
            ColorSwatch::new(i as u64 + 1, format!("C{i}"), 0xFF10_2030 + (i as u32) * 5)
                .with_disabled(i == 1)
        })
        .collect();
    let mut picker = ColorSwatchPicker::new(id, "Palette", swatches, 4).with_selected(0);
    assert_eq!(picker.swatches().len(), MAX_COLOR_SWATCHES);
    assert_eq!(picker.columns(), 4);

    let _ = picker.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    // Right skips disabled index 1 -> lands on 2.
    assert_eq!(
        picker.handle_event(&key_event(WidgetKey::Right)),
        WidgetAction::Redraw
    );
    assert_eq!(picker.active_index(), 2);
    // Down moves by columns (4) -> lands on 6.
    assert_eq!(
        picker.handle_event(&key_event(WidgetKey::Down)),
        WidgetAction::Redraw
    );
    assert_eq!(picker.active_index(), 6);
    assert_eq!(
        picker.handle_event(&key_event(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 6,
        }
    );
    assert_eq!(picker.selected_index(), Some(6));

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        picker.paint(&mut ctx, Rect::new(0, 0, 280, 96))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[-]") && g.contains("[*#"));
    assert!(
        aria.finish()
            .nodes
            .iter()
            .any(|n| n.role == A11yRole::Option && n.flags.contains(A11yStateFlags::SELECTED))
    );
    Ok(())
}

#[test]
fn drawer_sheet_scrolls_honors_shadow_flat_and_suppresses_when_sealed()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(7020);
    let bounds = Rect::new(0, 0, 320, 160);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark);
    let lines: Vec<String> = (0..(MAX_DRAWER_LINES + 10))
        .map(|i| format!("entry-{i}"))
        .collect();
    let mut drawer =
        DrawerSheet::new(id, DrawerEdge::Right, "Details", lines, 120, true).with_action("Apply");
    assert_eq!(drawer.lines().len(), MAX_DRAWER_LINES);

    let _ = drawer.handle_event(
        &WidgetEvent::FocusChanged { focused: Some(id) },
        bounds,
        metrics,
    );
    assert_eq!(
        drawer.handle_event(&key_event(WidgetKey::PageDown), bounds, metrics),
        WidgetAction::Redraw
    );
    assert!(drawer.viewport().scroll_y_px() > 0);
    assert_eq!(
        drawer.handle_event(&key_event(WidgetKey::Enter), bounds, metrics),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 0,
        }
    );

    // Desktop emits shadow; SBC flattens shadows.
    let desktop = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut dlist = SrxDisplayList::new();
    let mut dg = String::new();
    let mut ds = Vec::new();
    let mut dh = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut dlist, &mut dg, &mut ds, &mut dh, None, &desktop);
        drawer.paint(&mut ctx, bounds)?;
    }
    assert!(
        dlist
            .ops()
            .iter()
            .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
    );

    // Sealed safety suppresses both ops and ARIA nodes completely.
    let mut sealed = SrxDisplayList::new();
    sealed.begin_sealed_safety();
    let mut sg = String::new();
    let mut ss = Vec::new();
    let mut sh = HitMap::new();
    let mut saria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut sealed,
            &mut sg,
            &mut ss,
            &mut sh,
            Some(&mut saria),
            &desktop,
        );
        drawer.paint(&mut ctx, bounds)?;
    }
    assert!(sealed.ops().is_empty());
    assert!(saria.finish().nodes.is_empty());

    // Escape closes dismissible drawer.
    assert_eq!(
        drawer.handle_event(&key_event(WidgetKey::Escape), bounds, metrics),
        WidgetAction::Redraw
    );
    assert!(!drawer.is_open());
    Ok(())
}

#[test]
fn terminal_pane_evicts_ring_toggles_follow_tail_and_projects_sbc_cells()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(7030);
    let bounds = Rect::new(0, 0, 240, 80);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Sbc512MiB, SbcThemeId::PrangriDark);
    let mut term = TerminalPane::new(id, "Shell", 16, 62);
    for i in 0..(MAX_TERMINAL_LINES + 10) {
        let kind = match i % 3 {
            0 => TerminalLineKind::Command,
            1 => TerminalLineKind::Output,
            _ => TerminalLineKind::Error,
        };
        term.push_line(TerminalLine::new(i as u64, kind, format!("row-{i}")));
    }
    assert_eq!(term.lines().len(), MAX_TERMINAL_LINES);
    assert!(term.follow_tail());

    let _ = term.handle_event(
        &WidgetEvent::FocusChanged { focused: Some(id) },
        bounds,
        metrics,
    );
    let _ = term.handle_event(&key_event(WidgetKey::Home), bounds, metrics);
    assert!(!term.follow_tail());
    assert_eq!(term.viewport().scroll_y_px(), 0);
    let _ = term.handle_event(&key_event(WidgetKey::End), bounds, metrics);
    assert!(term.follow_tail());

    let sbc = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &sbc);
        term.paint(&mut ctx, bounds)?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[TAIL]"));
    let mut cell =
        DisplayListCellBackend::new(32, 10, build_theme_palette(SbcThemeId::PrangriDark))?;
    cell.set_glyph_buffer(g);
    cell.submit_frame(&list, &[bounds])?;
    assert!(
        aria.finish()
            .nodes
            .iter()
            .any(|n| n.role == A11yRole::Terminal)
    );
    Ok(())
}

#[test]
fn kanban_board_moves_cards_across_columns_and_enforces_caps()
-> Result<(), Box<dyn std::error::Error>> {
    let id = WidgetId(7040);
    let cols: Vec<KanbanColumn> = (0..(MAX_KANBAN_COLUMNS + 2))
        .map(|c| {
            let cards = if c == 0 {
                (0..(MAX_KANBAN_CARDS + 5))
                    .map(|r| KanbanCard::new(r as u64 + 1, format!("Task {r}"), KanbanPriority::P0))
                    .collect()
            } else {
                vec![KanbanCard::new(900 + c as u64, "Next", KanbanPriority::P2)]
            };
            KanbanColumn::new(c as u64 + 1, format!("Col{c}"), cards)
        })
        .collect();
    let mut board = KanbanBoard::new(id, "Board", cols);
    assert_eq!(board.columns().len(), MAX_KANBAN_COLUMNS);
    assert_eq!(board.columns()[0].cards.len(), MAX_KANBAN_CARDS);

    let _ = board.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    assert_eq!(
        board.handle_event(&ctrl_key_event(WidgetKey::Right)),
        WidgetAction::Activated {
            widget_id: id,
            item_index: 1,
        }
    );
    assert_eq!(board.active_column(), 1);
    assert_eq!(board.columns()[0].cards.len(), MAX_KANBAN_CARDS - 1);
    assert_eq!(board.columns()[1].cards.len(), 2);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        board.paint(&mut ctx, Rect::new(0, 0, 320, 120))?;
    }
    assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
    assert!(g.contains("[P0]"));
    let snap = aria.finish();
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::ListBox));
    assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Option));
    Ok(())
}

#[test]
fn widget_catalog_reaches_53_including_m3b_batch7() {
    assert!(WIDGET_CATALOG.len() >= 53);
    for required in [
        "controls.calendar_grid",
        "controls.color_swatch_picker",
        "composites.drawer_sheet",
        "composites.terminal_pane",
        "composites.kanban_board",
    ] {
        assert!(
            WIDGET_CATALOG
                .iter()
                .any(|spec| spec.id == required && spec.milestone == "M3B"),
            "missing M3B Batch 7 catalog entry: {required}"
        );
    }
}

#[test]
fn m17_batch7_normalizes_dates_checks_kanban_delta_and_shifts_terminal_selection() {
    let raw = CalendarDate {
        year: 0,
        month: 0,
        day: 99,
    };
    let shifted_min = raw.add_days(i32::MIN);
    assert_eq!(shifted_min, CalendarDate::new(1970, 1, 1));
    let shifted_max = raw.add_days(i32::MAX);
    assert_eq!(shifted_max, CalendarDate::new(2100, 12, 31));
    let months = raw.add_months(1);
    assert_eq!(months, CalendarDate::new(1970, 2, 28));

    let mut cal = CalendarGrid::new(WidgetId(7901), "Cal", raw).with_bounds(
        Some(CalendarDate {
            year: 9999,
            month: 99,
            day: 99,
        }),
        Some(raw),
    );
    assert_eq!(cal.selected(), CalendarDate::new(1970, 1, 31));
    assert!(!cal.select_date(CalendarDate::new(1970, 1, 1)));
    assert!(cal.select_date(CalendarDate::new(2025, 1, 1)));
    assert_eq!(cal.selected(), CalendarDate::new(2025, 1, 1));
    assert!(cal.select_date(CalendarDate {
        year: 2025,
        month: 2,
        day: 99,
    }));
    assert_eq!(cal.selected(), CalendarDate::new(2025, 2, 28));

    let mut board = KanbanBoard::new(
        WidgetId(7902),
        "Board",
        vec![
            KanbanColumn::new(
                1,
                "Todo",
                vec![KanbanCard::new(10, "Task", KanbanPriority::P1)],
            ),
            KanbanColumn::new(2, "Done", Vec::new()),
        ],
    );
    assert!(!board.move_active_card(isize::MAX));
    assert!(!board.move_active_card(isize::MIN));
    assert_eq!(board.active_column(), 0);

    let mut term = TerminalPane::new(WidgetId(7903), "Term", 16, 64);
    for i in 0..MAX_TERMINAL_LINES {
        term.push_line(TerminalLine::new(
            i as u64,
            TerminalLineKind::Output,
            format!("L{i}"),
        ));
    }
    let bounds = Rect::new(0, 0, 200, 80);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark);
    let _ = term.handle_event(
        &WidgetEvent::FocusChanged {
            focused: Some(WidgetId(7903)),
        },
        bounds,
        metrics,
    );
    let _ = term.handle_event(&key_event(WidgetKey::Home), bounds, metrics);
    assert_eq!(term.selected_line(), Some(0));
    term.push_line(TerminalLine::new(
        9999,
        TerminalLineKind::Output,
        "overflow",
    ));
    assert_eq!(term.selected_line(), None);
}

#[test]
fn m19_batch7_guards_all_disabled_color_swatch_focus_aria() -> Result<(), Box<dyn std::error::Error>>
{
    let id = WidgetId(7904);
    let mut picker = ColorSwatchPicker::new(
        id,
        "Palette",
        vec![
            ColorSwatch::new(1, "Red", 0xFFFF_0000).with_disabled(true),
            ColorSwatch::new(2, "Blue", 0xFF00_00FF).with_disabled(true),
        ],
        2,
    );
    let _ = picker.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let mut list = SrxDisplayList::new();
    let mut g = String::new();
    let mut s = Vec::new();
    let mut h = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
        picker.paint(&mut ctx, Rect::new(0, 0, 220, 60))?;
    }
    for node in aria.finish().nodes {
        if node.parent_id == Some(id.0) {
            assert!(!node.flags.contains(A11yStateFlags::FOCUSED));
        }
    }
    Ok(())
}
