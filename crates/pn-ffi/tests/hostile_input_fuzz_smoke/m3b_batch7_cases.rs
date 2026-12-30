// Test cases, included so that test names do not change.

#[test]
fn hostile_m3b_batch7_widgets_enforce_bounds_sanitization_and_seal() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        CalendarDate, CalendarGrid, ColorSwatch, ColorSwatchPicker, DrawerEdge, DrawerSheet,
        HitMap, KanbanBoard, KanbanCard, KanbanColumn, KanbanPriority, MAX_COLOR_SWATCHES,
        MAX_DRAWER_LINES, MAX_KANBAN_CARDS, MAX_KANBAN_COLUMNS, MAX_TERMINAL_LINES, PaintContext,
        RenderContext, SurfaceProfile, TerminalLine, TerminalLineKind, TerminalPane,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let cal = CalendarGrid::new(WidgetId(701), evil, CalendarDate::new(9999, 99, 99));
    assert_eq!(cal.selected(), CalendarDate::new(2100, 12, 31));

    let picker = ColorSwatchPicker::new(
        WidgetId(702),
        evil,
        (0..(MAX_COLOR_SWATCHES + 4))
            .map(|i| ColorSwatch::new(i as u64 + 1, evil, 0xFF00_0000))
            .collect(),
        0,
    );
    assert_eq!(picker.swatches().len(), MAX_COLOR_SWATCHES);
    assert_eq!(picker.columns(), 1);

    let mut drawer = DrawerSheet::new(
        WidgetId(703),
        DrawerEdge::Bottom,
        evil,
        (0..(MAX_DRAWER_LINES + 5))
            .map(|_| evil.to_owned())
            .collect(),
        u32::MAX,
        true,
    );
    assert_eq!(drawer.lines().len(), MAX_DRAWER_LINES);

    let mut term = TerminalPane::new(WidgetId(704), evil, 0, 64);
    for i in 0..(MAX_TERMINAL_LINES + 5) {
        term.push_line(TerminalLine::new(i as u64, TerminalLineKind::Error, evil));
    }
    assert_eq!(term.lines().len(), MAX_TERMINAL_LINES);

    let board = KanbanBoard::new(
        WidgetId(705),
        evil,
        (0..(MAX_KANBAN_COLUMNS + 3))
            .map(|c| {
                KanbanColumn::new(
                    c as u64 + 1,
                    evil,
                    (0..(MAX_KANBAN_CARDS + 5))
                        .map(|r| KanbanCard::new(r as u64 + 1, evil, KanbanPriority::P1))
                        .collect(),
                )
            })
            .collect(),
    );
    assert_eq!(board.columns().len(), MAX_KANBAN_COLUMNS);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 0);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(0, 0, 3, 3),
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
        assert!(cal.paint(&mut ctx, rect).is_ok());
        assert!(picker.paint(&mut ctx, rect).is_ok());
        assert!(drawer.paint(&mut ctx, rect).is_ok());
        assert!(term.paint(&mut ctx, rect).is_ok());
        assert!(board.paint(&mut ctx, rect).is_ok());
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

    // Safety seal suppresses DrawerSheet completely.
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
            &render,
        );
        assert!(drawer.paint(&mut ctx, Rect::new(0, 0, 200, 100)).is_ok());
    }
    assert!(sealed.ops().is_empty());
    assert!(saria.finish().nodes.is_empty());
}

#[test]
fn m16_web_csp_optical_card_and_m3b_chrome_hostile_fuzz_smoke() {
    use pn_core::{KeyModifiers, PointerButton, WidgetEvent, WidgetKey};
    use pn_sbc::SbcThemeId;
    use pn_shell::{
        M3B_CONTEXT_MENU_ID, M3B_SEARCH_BAR_ID, M3B_SHORTCUT_SHEET_ID, M3B_TOGGLE_ID,
        WorkbenchM3bChrome,
    };
    use pn_web::host::{WebSessionState, WebSurfaceHost};
    use pn_web::security::{
        BrowserCapabilities, decode_optical_frontier_qr_frame, render_optical_frontier_card_html,
        validate_no_inline_style_attr,
    };
    use pn_widgets::{HitMap, PaintContext, RenderContext, SurfaceProfile, WidgetAction};

    // 1. HTML comment-quote smuggling and unterminated constructs fail closed.
    assert!(!validate_no_inline_style_attr(
        "<!-- don't --><div style=\"color:red\">x</div>"
    ));
    assert!(!validate_no_inline_style_attr("<!-- unterminated"));
    assert!(!validate_no_inline_style_attr("<div class=\"unclosed"));
    assert!(!validate_no_inline_style_attr("<div class=\"ok\""));
    assert!(validate_no_inline_style_attr(
        "<!-- don't --><div class=\"pn-sr-only\">ok</div>"
    ));

    let seed_html = "<!-- don't --><div style=\"color:red\">x</div>";
    let mut state = 0x16C0_FFEE_u64;
    for _ in 0..ITERS_PER_BOUNDARY {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let cut = (state as usize) % (seed_html.len() + 1);
        let _ = validate_no_inline_style_attr(&seed_html[..cut]);
    }

    // 2. Optical frontier card rejects untrimmed whitespace, controls, bidi, HTML, and bad frame counts.
    for (ws, head, frames) in [
        (" ws-01", "deadbeef", 1),
        ("ws-01\n", "deadbeef", 1),
        ("ws-01\u{202E}", "deadbeef", 1),
        ("ws-01<script>", "deadbeef", 1),
        ("ws-01", " deadbeef", 1),
        ("ws-01", "deadbeef\t", 1),
        ("ws-01", "deadbeef", 0),
        ("ws-01", "deadbeef", 9),
    ] {
        assert!(render_optical_frontier_card_html(ws, head, frames, true, true).is_err());
    }

    // 3. WebSurfaceHost enforces air-gap DTN HUD silence and rejects corrupted optical QR frames.
    let caps = BrowserCapabilities {
        cross_origin_isolated: true,
        web_crypto: true,
        has_navigator_gpu: true,
        airgap_local: true,
    };
    let session = WebSessionState {
        auth_token_hash: 1,
        manifest_id: 2,
        tv_mode: false,
    };
    let Ok(mut host) = WebSurfaceHost::init(&caps, 320, 180, session, 0) else {
        panic!("WebSurfaceHost::init failed");
    };
    assert!(
        host.render_dtn_spool_hud_html(true, Some("L2CAP"), 3, 1, 2, 0)
            .is_empty()
    );
    assert!(host.camera_mut().request_track(1, true, true).is_ok());
    assert!(
        host.ingest_optical_qr_frame("SRX-FRONTIER-V1:1/1:ZZZ")
            .is_err()
    );
    assert_eq!(host.camera().active_track_count(), 0);
    assert!(decode_optical_frontier_qr_frame("SRX-FRONTIER-V1:1/2:ZZZ").is_err());

    // 4. WorkbenchM3bChrome short-circuits open popups and survives extreme paint viewports.
    let mut chrome = WorkbenchM3bChrome::demo(SbcThemeId::PrangriDark, false);
    let _ = chrome.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(M3B_SEARCH_BAR_ID),
    });
    let _ = chrome.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Char('k'),
        modifiers: KeyModifiers::default(),
        now_ms: 1,
    });
    let strict_before = chrome.strict_toggle.is_checked();
    let _ = chrome.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(M3B_CONTEXT_MENU_ID),
    });
    chrome.context_menu.set_open(true);
    let _ = chrome.search_bar.handle_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_SEARCH_BAR_ID),
        },
        Rect::new(0, 0, 180, 20),
    );
    let _ = chrome.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Escape,
        modifiers: KeyModifiers::default(),
        now_ms: 2,
    });
    assert!(!chrome.context_menu.is_open());
    assert_eq!(chrome.search_bar.query(), "k");

    let _ = chrome.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(M3B_SHORTCUT_SHEET_ID),
    });
    chrome.shortcut_sheet.set_open(true);
    let _ = chrome
        .strict_toggle
        .handle_event(&WidgetEvent::FocusChanged {
            focused: Some(M3B_TOGGLE_ID),
        });
    let _ = chrome.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Escape,
        modifiers: KeyModifiers::default(),
        now_ms: 3,
    });
    assert!(!chrome.shortcut_sheet.is_open());
    assert_eq!(chrome.strict_toggle.is_checked(), strict_before);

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
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped,
            &mut hit_map,
            None,
            &render,
        );
        assert!(chrome.paint(&mut ctx, w, h, hdr, None, false).is_ok());
        assert!(ctx.finalize().is_ok());
        assert_eq!(
            chrome.handle_event(&WidgetEvent::PointerDown {
                x: 10,
                y: 10,
                button: PointerButton::Primary,
                now_ms: 4,
            }),
            WidgetAction::None
        );
    }
}

#[test]
fn hostile_m3b_batch8_widgets_enforce_bounds_and_sanitization() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        ChartBar, HitMap, HotkeyRecorder, KeyBinding, MAX_CHART_BARS, MAX_NOTIFICATIONS,
        MAX_RATING_STARS, MetricBarChart, NotificationCenter, NotificationEntry, PaintContext,
        RatingControl, RenderContext, SurfaceProfile, TimeInput, TimeValue, ToastSeverity,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let ti = TimeInput::new(
        WidgetId(801),
        evil,
        TimeValue::new(u8::MAX, u8::MAX, u8::MAX),
    );
    assert_eq!(ti.value(), TimeValue::new(23, 59, 59));

    let rc = RatingControl::new(WidgetId(802), evil, u8::MAX, u8::MAX);
    assert_eq!(rc.max_stars(), MAX_RATING_STARS);
    assert_eq!(rc.value(), MAX_RATING_STARS);

    let hr = HotkeyRecorder::new(
        WidgetId(803),
        evil,
        Some(KeyBinding::new(true, true, true, true, evil)),
    );

    let mut nc = NotificationCenter::new(WidgetId(804), evil, 0, 48);
    for i in 0..(MAX_NOTIFICATIONS + 8) {
        nc.push(NotificationEntry::new(
            i as u64,
            ToastSeverity::Fail,
            evil,
            evil,
            u64::MAX,
        ));
    }
    assert_eq!(nc.entries().len(), MAX_NOTIFICATIONS);
    assert_eq!(nc.unread_count(), MAX_NOTIFICATIONS);

    let chart = MetricBarChart::new(
        WidgetId(805),
        evil,
        (0..(MAX_CHART_BARS + 8))
            .map(|i| ChartBar::new(i as u64 + 1, evil, u64::MAX, ToastSeverity::Warn))
            .collect(),
    )
    .with_unit(evil)
    .with_max_value(0);
    assert_eq!(chart.bars().len(), MAX_CHART_BARS);
    assert_eq!(chart.effective_max_value(), 1);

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
        assert!(ti.paint(&mut ctx, rect).is_ok());
        assert!(rc.paint(&mut ctx, rect).is_ok());
        assert!(hr.paint(&mut ctx, rect).is_ok());
        assert!(nc.paint(&mut ctx, rect).is_ok());
        assert!(chart.paint(&mut ctx, rect).is_ok());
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

    // u64::MAX WidgetIds must still emit distinct, non-zero synthetic ARIA child IDs.
    let mut max_nc = NotificationCenter::new(WidgetId(u64::MAX), "Inbox", 16, 48);
    max_nc.push(NotificationEntry::new(1, ToastSeverity::Info, "A", "b", 0));
    max_nc.push(NotificationEntry::new(2, ToastSeverity::Warn, "C", "d", 1));
    let max_chart = MetricBarChart::new(
        WidgetId(u64::MAX),
        "Ops",
        vec![
            ChartBar::new(1, "X", 10, ToastSeverity::Pass),
            ChartBar::new(2, "Y", 20, ToastSeverity::Fail),
        ],
    );
    let mut nc_list = SrxDisplayList::new();
    let mut nc_g = String::new();
    let mut nc_s = Vec::new();
    let mut nc_h = HitMap::new();
    let mut nc_aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut nc_list,
            &mut nc_g,
            &mut nc_s,
            &mut nc_h,
            Some(&mut nc_aria),
            &render,
        );
        assert!(max_nc.paint(&mut ctx, Rect::new(0, 0, 220, 80)).is_ok());
    }
    let mut ch_list = SrxDisplayList::new();
    let mut ch_g = String::new();
    let mut ch_s = Vec::new();
    let mut ch_h = HitMap::new();
    let mut ch_aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut ch_list,
            &mut ch_g,
            &mut ch_s,
            &mut ch_h,
            Some(&mut ch_aria),
            &render,
        );
        assert!(max_chart.paint(&mut ctx, Rect::new(0, 0, 220, 80)).is_ok());
    }
    for (widget_name, snap) in [
        ("NotificationCenter", nc_aria.finish()),
        ("MetricBarChart", ch_aria.finish()),
    ] {
        let mut seen = std::collections::BTreeSet::new();
        for node in snap.nodes {
            assert_ne!(node.id, 0, "{widget_name} emitted zero ARIA id");
            assert!(
                seen.insert(node.id),
                "{widget_name} emitted duplicate ARIA id {}",
                node.id
            );
        }
    }
}

#[test]
fn hostile_m3b_batch9_widgets_enforce_bounds_sanitization_and_unique_aria() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        AvatarBadge, DropRejectReason, FileDropZone, HitMap, MAX_DROP_FILES, MAX_MARKDOWN_LINES,
        MAX_PIN_CELLS, MAX_SKELETON_ROWS, MarkdownViewer, PaintContext, PinCodeInput,
        PresenceStatus, RenderContext, SkeletonPlaceholder, SkeletonVariant, SurfaceProfile,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let pin = PinCodeInput::new(WidgetId(901), evil, usize::MAX);
    assert_eq!(pin.length(), MAX_PIN_CELLS);

    let badge = AvatarBadge::new(WidgetId(902), evil, PresenceStatus::Busy).with_subtitle(evil);
    let skel = SkeletonPlaceholder::new(WidgetId(903), evil, SkeletonVariant::Card, usize::MAX);
    assert_eq!(skel.rows(), MAX_SKELETON_ROWS);

    let mut big_md = String::new();
    for _ in 0..(MAX_MARKDOWN_LINES + 25) {
        big_md.push_str(evil);
        big_md.push('\n');
    }
    let mut md = MarkdownViewer::new(WidgetId(904), evil, &big_md, 0, 48);
    assert_eq!(md.lines().len(), MAX_MARKDOWN_LINES);

    let mut dz = FileDropZone::new(WidgetId(u64::MAX), evil).with_allowed_extensions(["toml"]);
    assert_eq!(
        dz.try_add_file(1, "../escape.toml", u64::MAX),
        Err(DropRejectReason::UnsafeName)
    );
    assert_eq!(
        dz.try_add_file(2, evil, u64::MAX),
        Err(DropRejectReason::UnsafeName)
    );
    for i in 0..MAX_DROP_FILES {
        assert!(dz.try_add_file(i as u64 + 1, "safe.toml", u64::MAX).is_ok());
    }
    assert_eq!(
        dz.try_add_file(999, "extra.toml", 1),
        Err(DropRejectReason::CapacityFull)
    );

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
        assert!(pin.paint(&mut ctx, rect).is_ok());
        assert!(badge.paint(&mut ctx, rect).is_ok());
        assert!(skel.paint(&mut ctx, rect).is_ok());
        assert!(md.paint(&mut ctx, rect).is_ok());
        assert!(dz.paint(&mut ctx, rect).is_ok());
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

    // Verify FileDropZone with WidgetId(u64::MAX) emits distinct non-zero ARIA IDs.
    let mut dlist = SrxDisplayList::new();
    let mut dg = String::new();
    let mut ds = Vec::new();
    let mut dh = HitMap::new();
    let mut daria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut dlist,
            &mut dg,
            &mut ds,
            &mut dh,
            Some(&mut daria),
            &render,
        );
        assert!(dz.paint(&mut ctx, Rect::new(0, 0, 260, 120)).is_ok());
    }
    let mut seen = std::collections::BTreeSet::new();
    for node in daria.finish().nodes {
        assert_ne!(node.id, 0);
        assert!(seen.insert(node.id), "duplicate ARIA id {}", node.id);
    }
}
