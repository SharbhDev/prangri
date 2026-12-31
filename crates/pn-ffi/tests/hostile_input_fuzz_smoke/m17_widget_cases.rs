// Test cases, included so that test names do not change.

#[test]
fn m17_batch7_batch8_calendar_time_hotkey_kanban_terminal_fuzz_smoke() {
    use pn_core::{
        AriaMirrorBuilder, KeyModifiers, PointerButton, WidgetEvent, WidgetId, WidgetKey,
    };
    use pn_sbc::SbcThemeId;
    use pn_shell::{
        M3B_DRAWER_SHEET_ID, M3B_HOTKEY_RECORDER_ID, M3B_KANBAN_BOARD_ID, M3B_METRIC_CHART_ID,
        M3B_NOTIFICATIONS_ID, M3B_TERMINAL_PANE_ID, WorkbenchM3bChrome,
    };
    use pn_widgets::{
        CalendarDate, CalendarGrid, HitMap, HotkeyRecorder, KanbanBoard, KanbanCard, KanbanColumn,
        KanbanPriority, KeyBinding, MAX_TERMINAL_LINES, PaintContext, RenderContext,
        SurfaceMetrics, SurfaceProfile, TerminalLine, TerminalLineKind, TerminalPane, TimeInput,
        TimeValue, WidgetAction,
    };

    let key_ev = |key| WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 1,
    };

    // 1. CalendarDate extreme shifts and unnormalized literals + CalendarGrid inverted bounds.
    let raw_dates = [
        CalendarDate {
            year: 0,
            month: 0,
            day: 255,
        },
        CalendarDate {
            year: u16::MAX,
            month: u8::MAX,
            day: 0,
        },
        CalendarDate::new(1970, 1, 1),
        CalendarDate::new(2100, 12, 31),
    ];
    for date in raw_dates {
        for delta in [i32::MIN, i32::MAX, -1, 0, 1] {
            let shifted = date.add_days(delta);
            assert!((1970..=2100).contains(&shifted.year));
            assert!((1..=12).contains(&shifted.month));
            assert!((1..=31).contains(&shifted.day));
        }
        for delta in [i32::MIN, i32::MAX] {
            let shifted = date.add_months(delta);
            assert!((1970..=2100).contains(&shifted.year));
            assert!((1..=12).contains(&shifted.month));
            assert!((1..=31).contains(&shifted.day));
        }
    }
    let mut cal = CalendarGrid::new(WidgetId(9001), "Cal", raw_dates[0]).with_bounds(
        Some(CalendarDate {
            year: u16::MAX,
            month: u8::MAX,
            day: u8::MAX,
        }),
        Some(raw_dates[0]),
    );
    assert_eq!(cal.selected(), CalendarDate::new(1970, 1, 31));
    assert!(!cal.select_date(CalendarDate::new(1970, 1, 1)));
    assert!(cal.select_date(CalendarDate {
        year: 2025,
        month: 2,
        day: 99,
    }));
    assert_eq!(cal.selected(), CalendarDate::new(2025, 2, 28));

    // 2. TimeInput with unnormalized struct-literal TimeValue across navigation/adjustment keys.
    let mut ti = TimeInput::new(
        WidgetId(9002),
        "Alarm",
        TimeValue {
            hour: 127,
            minute: 255,
            second: 255,
        },
    );
    assert_eq!(ti.value(), TimeValue::new(23, 59, 59));
    ti.set_value(TimeValue {
        hour: 127,
        minute: 255,
        second: 255,
    });
    assert_eq!(ti.value(), TimeValue::new(23, 59, 59));
    let _ = ti.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(9002)),
    });
    for key in [
        WidgetKey::Up,
        WidgetKey::Down,
        WidgetKey::Left,
        WidgetKey::Right,
        WidgetKey::Home,
        WidgetKey::End,
    ] {
        let _ = ti.handle_event(&key_ev(key));
        let v = ti.value();
        assert!(v.hour < 24 && v.minute < 60 && v.second < 60);
    }

    // 3. HotkeyRecorder sanitizes struct-literal binding and rejects hostile keys while recording.
    let mut hr = HotkeyRecorder::new(
        WidgetId(9003),
        "Bind",
        Some(KeyBinding {
            ctrl: true,
            alt: false,
            shift: false,
            meta: false,
            key_label: "sk-1234567890abcdef\u{202E}X".to_owned(),
        }),
    );
    let sanitized = hr.binding().map_or("", |b| b.key_label.as_str());
    assert!(!sanitized.contains("sk-1234567890abcdef"));
    assert!(!sanitized.contains('\u{202E}'));
    let _ = hr.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(9003)),
    });
    hr.start_recording();
    for hostile in [
        WidgetKey::Char('\x1b'),
        WidgetKey::Char('\u{202E}'),
        WidgetKey::Ctrl(0),
        WidgetKey::Ctrl(0xFF),
    ] {
        assert_eq!(hr.handle_event(&key_ev(hostile)), WidgetAction::None);
        assert!(hr.is_recording());
    }

    // 4. KanbanBoard checked delta on extreme offsets.
    let mut board = KanbanBoard::new(
        WidgetId(9004),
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
    for delta in [isize::MIN, isize::MAX, -100, 100] {
        assert!(!board.move_active_card(delta));
        assert_eq!(board.active_column(), 0);
    }

    // 5. TerminalPane ring eviction tracks and clears selected_line.
    let mut term = TerminalPane::new(WidgetId(9005), "Term", 16, 64);
    for i in 0..MAX_TERMINAL_LINES {
        term.push_line(TerminalLine::new(
            i as u64,
            TerminalLineKind::Output,
            format!("line-{i}"),
        ));
    }
    let bounds = Rect::new(0, 0, 220, 80);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark);
    let _ = term.handle_event(
        &WidgetEvent::FocusChanged {
            focused: Some(WidgetId(9005)),
        },
        bounds,
        metrics,
    );
    let _ = term.handle_event(&key_ev(WidgetKey::Home), bounds, metrics);
    assert_eq!(term.selected_line(), Some(0));
    for extra in 0..16 {
        term.push_line(TerminalLine::new(
            (MAX_TERMINAL_LINES + extra) as u64,
            TerminalLineKind::Output,
            format!("evict-{extra}"),
        ));
        assert_eq!(term.selected_line(), None);
    }
    assert_eq!(
        term.handle_event(&key_ev(WidgetKey::Enter), bounds, metrics),
        WidgetAction::None
    );

    // 6. WorkbenchM3bChrome Batch 7-8 controls across close_popups() and extreme viewports.
    let mut chrome = WorkbenchM3bChrome::demo(SbcThemeId::PrangriDark, false);
    chrome.drawer_sheet.set_open(true);
    chrome.hotkey_recorder.start_recording();
    chrome.close_popups();
    assert!(!chrome.drawer_sheet.is_open());
    for id in [
        M3B_DRAWER_SHEET_ID,
        M3B_TERMINAL_PANE_ID,
        M3B_NOTIFICATIONS_ID,
        M3B_METRIC_CHART_ID,
        M3B_HOTKEY_RECORDER_ID,
        M3B_KANBAN_BOARD_ID,
    ] {
        let _ = chrome.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) });
        let _ = chrome.handle_event(&key_ev(WidgetKey::Down));
        let _ = chrome.handle_event(&key_ev(WidgetKey::Enter));
    }
    let _ = chrome.terminal_pane.selected_line();
    let _ = chrome.notifications.unread_count();
    let _ = chrome.metric_chart.active_index();
    let _ = chrome.kanban_board.active_column();
    let _ = chrome.hotkey_recorder.is_recording();

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 0);
    for (w, h, hdr) in [
        (0u32, 0u32, 0u32),
        (1, 1, 0),
        (64, 64, 16),
        (u32::MAX, u32::MAX, u32::MAX),
    ] {
        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::new();
        let mut shaped = Vec::new();
        let mut hit_map = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        assert!(chrome.paint(&mut ctx, w, h, hdr, None, false).is_ok());
        assert!(ctx.finalize().is_ok());
        let mut seen = std::collections::BTreeSet::new();
        for node in aria.finish().nodes {
            assert_ne!(node.id, 0);
            assert!(seen.insert(node.id), "duplicate ARIA id {}", node.id);
        }
        assert_eq!(
            chrome.handle_event(&WidgetEvent::PointerDown {
                x: 10,
                y: 10,
                button: PointerButton::Primary,
                now_ms: 2,
            }),
            WidgetAction::None
        );
    }
}

#[test]
fn hostile_m3b_batch10_widgets_enforce_bounds_sanitization_and_unique_aria() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        CollapsibleSection, CommandBar, CommandBarItem, HitMap, MAX_COLLAPSIBLE_LINES,
        MAX_COMMAND_BAR_ITEMS, MAX_TAG_ITEMS, MAX_TIMELINE_EVENTS, MeterGauge, PaintContext,
        RenderContext, SurfaceProfile, TagInput, TimelineEvent, TimelineFeed, ToastSeverity,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let meter = MeterGauge::new(WidgetId(1001), evil, i64::MAX, i64::MIN, i64::MIN).with_unit(evil);
    assert_eq!(meter.min(), i64::MIN);
    assert_eq!(meter.max(), i64::MAX);
    assert_eq!(meter.ratio_bps(), 0);

    let mut tag_in = TagInput::new(WidgetId(u64::MAX), evil, Vec::new());
    for i in 0..(MAX_TAG_ITEMS + 6) {
        let _ = tag_in.try_push_tag(&format!("tag-{i} {evil}"));
    }
    assert_eq!(tag_in.tags().len(), MAX_TAG_ITEMS);

    let many_lines: Vec<String> = (0..(MAX_COLLAPSIBLE_LINES + 10))
        .map(|_| evil.to_owned())
        .collect();
    let sec = CollapsibleSection::new(WidgetId(1002), evil, many_lines, true);
    assert_eq!(sec.lines().len(), MAX_COLLAPSIBLE_LINES);

    let items: Vec<CommandBarItem> = (0..(MAX_COMMAND_BAR_ITEMS + 8))
        .map(|i| CommandBarItem::button(i as u64, evil).with_shortcut(evil))
        .collect();
    let bar = CommandBar::new(WidgetId(u64::MAX), evil, items);
    assert_eq!(bar.items().len(), MAX_COMMAND_BAR_ITEMS);

    let events: Vec<TimelineEvent> = (0..(MAX_TIMELINE_EVENTS + 10))
        .map(|i| TimelineEvent::new(i as u64, ToastSeverity::Warn, evil, evil, evil))
        .collect();
    let mut feed = TimelineFeed::new(WidgetId(u64::MAX), evil, events, 0, 64);
    assert_eq!(feed.events().len(), MAX_TIMELINE_EVENTS);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 0);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(0, 0, 1, 1),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(0, 0, u32::MAX, 24),
        Rect::new(0, 0, 260, 120),
    ];
    let mut wlist = SrxDisplayList::new();
    let mut wg = String::new();
    let mut ws = Vec::new();
    let mut wh = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    for rect in rects {
        let mut ctx = PaintContext::new(
            &mut wlist,
            &mut wg,
            &mut ws,
            &mut wh,
            Some(&mut aria),
            &render,
        );
        assert!(meter.paint(&mut ctx, rect).is_ok());
        assert!(tag_in.paint(&mut ctx, rect).is_ok());
        assert!(sec.paint(&mut ctx, rect).is_ok());
        assert!(bar.paint(&mut ctx, rect).is_ok());
        assert!(feed.paint(&mut ctx, rect).is_ok());
    }
    let snap = aria.finish();
    for forbidden in [
        "sk-1234567890abcdef",
        "\x1b",
        "\u{202E}",
        "\u{200B}",
        "\u{206A}",
    ] {
        assert!(!wg.contains(forbidden), "glyph buf leaked {forbidden:?}");
        for node in &snap.nodes {
            assert!(
                !node.label.contains(forbidden)
                    && !node.value_text.contains(forbidden)
                    && !node.description.contains(forbidden),
                "ARIA node leaked {forbidden:?}"
            );
        }
    }

    // Verify WidgetId(u64::MAX) emits strictly unique non-zero ARIA IDs per widget.
    for (name, case) in [("TagInput", 0u8), ("CommandBar", 1), ("TimelineFeed", 2)] {
        let mut blist = SrxDisplayList::new();
        let mut bg = String::new();
        let mut bs = Vec::new();
        let mut bh = HitMap::new();
        let mut baria = AriaMirrorBuilder::new();
        {
            let mut ctx = PaintContext::new(
                &mut blist,
                &mut bg,
                &mut bs,
                &mut bh,
                Some(&mut baria),
                &render,
            );
            let rect = Rect::new(0, 0, 260, 120);
            match case {
                0 => assert!(tag_in.paint(&mut ctx, rect).is_ok()),
                1 => assert!(bar.paint(&mut ctx, rect).is_ok()),
                _ => assert!(feed.paint(&mut ctx, rect).is_ok()),
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        for node in baria.finish().nodes {
            assert_ne!(node.id, 0, "{name} emitted zero ARIA id");
            assert!(seen.insert(node.id), "{name} duplicate ARIA id {}", node.id);
        }
    }
}

#[test]
fn m18_batch10_and_tv_overscan_hostile_fuzz_smoke() {
    use pn_core::{
        A11yStateFlags, AriaMirrorBuilder, KeyModifiers, WidgetEvent, WidgetId, WidgetKey,
    };
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        CommandBar, CommandBarItem, GaugeZone, HitMap, MAX_TIMELINE_EVENTS, MeterGauge,
        PaintContext, RenderContext, SurfaceMetrics, SurfaceProfile, TagInput, TimelineEvent,
        TimelineFeed, ToastSeverity,
    };

    let key_ev = |key| WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 1,
    };
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 0);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(0, 0, 220, 38),
    ];

    // 1. TagInput uncommitted draft containing secret, ANSI, and bidi chars never leaks.
    let tag_id = WidgetId(18_001);
    let mut tags = TagInput::new(tag_id, "Tags", Vec::new());
    let _ = tags.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(tag_id),
    });
    for ch in "sk-1234567890abcdef\x1b\u{202E}".chars() {
        let _ = tags.handle_event(&key_ev(WidgetKey::Char(ch)));
    }
    let mut tlist = SrxDisplayList::new();
    let mut tg = String::new();
    let mut ts = Vec::new();
    let mut th = HitMap::new();
    let mut taria = AriaMirrorBuilder::new();
    for rect in rects {
        let mut ctx = PaintContext::new(
            &mut tlist,
            &mut tg,
            &mut ts,
            &mut th,
            Some(&mut taria),
            &render,
        );
        assert!(tags.paint(&mut ctx, rect).is_ok());
    }
    let tsnap = taria.finish();
    for forbidden in ["sk-1234567890abcdef", "\x1b", "\u{202E}"] {
        assert!(!tg.contains(forbidden));
        for node in &tsnap.nodes {
            assert!(!node.description.contains(forbidden));
        }
    }

    // 2. MeterGauge with extreme and out-of-range thresholds across extreme rects.
    let meters = [
        MeterGauge::new(WidgetId(18_002), "M1", i64::MIN, i64::MAX, 0).with_thresholds(
            i64::MIN,
            i64::MAX,
            i64::MAX,
        ),
        MeterGauge::new(WidgetId(18_003), "M2", i64::MAX, i64::MIN, i64::MIN).with_thresholds(
            i64::MAX,
            i64::MIN,
            i64::MIN,
        ),
        MeterGauge::new(WidgetId(18_004), "M3", 0, 100, 100).with_thresholds(10, 50, 999),
    ];
    assert_eq!(meters[2].zone(), GaugeZone::Optimum);
    for meter in &meters {
        for rect in rects {
            let mut mlist = SrxDisplayList::new();
            let mut mg = String::new();
            let mut ms = Vec::new();
            let mut mh = HitMap::new();
            let mut maria = AriaMirrorBuilder::new();
            let mut ctx = PaintContext::new(
                &mut mlist,
                &mut mg,
                &mut ms,
                &mut mh,
                Some(&mut maria),
                &render,
            );
            assert!(meter.paint(&mut ctx, rect).is_ok());
        }
    }

    // 3. TimelineFeed ring eviction across MAX_TIMELINE_EVENTS + 32 pushes.
    let feed_id = WidgetId(18_005);
    let bounds = Rect::new(0, 0, 260, 80);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark);
    let initial: Vec<TimelineEvent> = (0..MAX_TIMELINE_EVENTS)
        .map(|i| {
            TimelineEvent::new(
                i as u64,
                ToastSeverity::Info,
                "12:00",
                "bot",
                format!("e{i}"),
            )
        })
        .collect();
    let mut feed = TimelineFeed::new(feed_id, "Feed", initial, 16, 62);
    assert!(!feed.viewport().visible_range().is_empty());
    let _ = feed.handle_event(
        &WidgetEvent::FocusChanged {
            focused: Some(feed_id),
        },
        bounds,
        metrics,
    );
    let _ = feed.handle_event(&key_ev(WidgetKey::Down), bounds, metrics);
    let _ = feed.handle_event(&key_ev(WidgetKey::Down), bounds, metrics);
    for extra in 0..32usize {
        feed.push_event(TimelineEvent::new(
            (MAX_TIMELINE_EVENTS + extra) as u64,
            ToastSeverity::Warn,
            "12:01",
            "bot",
            format!("x{extra}"),
        ));
        assert_eq!(feed.events().len(), MAX_TIMELINE_EVENTS);
        assert!(feed.active_index() < MAX_TIMELINE_EVENTS);
    }
    assert_eq!(feed.active_index(), 0);
    for rect in rects {
        let mut flist = SrxDisplayList::new();
        let mut fg = String::new();
        let mut fs = Vec::new();
        let mut fh = HitMap::new();
        let mut faria = AriaMirrorBuilder::new();
        let mut ctx = PaintContext::new(
            &mut flist,
            &mut fg,
            &mut fs,
            &mut fh,
            Some(&mut faria),
            &render,
        );
        assert!(feed.paint(&mut ctx, rect).is_ok());
    }

    // 4. All-disabled CommandBar while focused emits zero FOCUSED child ARIA and unique IDs.
    let bar_id = WidgetId(18_006);
    let mut bar = CommandBar::new(
        bar_id,
        "Disabled",
        vec![
            CommandBarItem::button(1, "A").with_disabled(true),
            CommandBarItem::separator(2),
            CommandBarItem::button(3, "B").with_disabled(true),
        ],
    );
    let _ = bar.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(bar_id),
    });
    let mut blist = SrxDisplayList::new();
    let mut bg = String::new();
    let mut bs = Vec::new();
    let mut bh = HitMap::new();
    let mut baria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut blist,
            &mut bg,
            &mut bs,
            &mut bh,
            Some(&mut baria),
            &render,
        );
        assert!(bar.paint(&mut ctx, Rect::new(0, 0, 220, 26)).is_ok());
    }
    let mut seen = std::collections::BTreeSet::new();
    for node in baria.finish().nodes {
        assert_ne!(node.id, 0);
        assert!(seen.insert(node.id), "duplicate ARIA id {}", node.id);
        if node.parent_id == Some(bar_id.0) {
            assert!(!node.flags.contains(A11yStateFlags::FOCUSED));
        }
    }

    // 5. TV 5% ceiling overscan invariants across extreme dimensions.
    #[cfg(feature = "surface-leaves")]
    {
        use pn_ffi::surfaces::tv::tv_min_overscan_insets;
        for (w, h, expected) in [
            (0u32, 0u32, [0u16; 4]),
            (1, 1, [1, 1, 1, 1]),
            (19, 19, [1, 1, 1, 1]),
            (1366, 768, [39, 69, 39, 69]),
            (1920, 1080, [54, 96, 54, 96]),
            (u32::MAX, u32::MAX, [u16::MAX; 4]),
        ] {
            let insets = tv_min_overscan_insets(w, h);
            assert_eq!(insets, expected);
            assert_eq!(insets[0], insets[2]);
            assert_eq!(insets[1], insets[3]);
            if w <= 1_310_700 {
                assert!(u64::from(insets[1]) * 100 >= u64::from(w) * 5);
            }
            if h <= 1_310_700 {
                assert!(u64::from(insets[0]) * 100 >= u64::from(h) * 5);
            }
        }
    }
}
