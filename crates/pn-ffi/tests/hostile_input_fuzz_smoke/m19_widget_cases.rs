// Test cases, included so that test names do not change.

#[test]
fn m19_assure03_vs_search_bar_notif_wizard_swatch_fuzz_smoke() {
    use pn_core::{
        A11yStateFlags, AriaMirrorBuilder, KeyModifiers, UnicodeTextMode, WidgetEvent, WidgetId,
        WidgetKey, is_unsafe_ui_char, is_unsafe_ui_char_for_mode, sanitize_ui_text_for_mode,
        strip_unsafe_ui_chars,
    };
    use pn_platform::QuarantineError;
    use pn_sbc::{InputError, KeyEvent, SbcThemeId};
    use pn_widgets::{
        ColorSwatch, ColorSwatchPicker, HitMap, MAX_NOTIFICATIONS, NotificationCenter,
        NotificationEntry, PaintContext, RenderContext, SearchFilterBar, StepperWizard,
        SurfaceMetrics, SurfaceProfile, ToastSeverity, WidgetAction, WizardStep,
    };

    let key_ev = |key| WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 1,
    };
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 0);

    // 1. PN-ASSURE-03 non-VS16 Variation Selectors, interlinear annotations & deprecated format controls across all 3 crates.
    for ch in ('\u{FE00}'..='\u{FE0E}')
        .chain('\u{E0100}'..='\u{E01EF}')
        .chain('\u{206A}'..='\u{206F}')
        .chain('\u{FFF9}'..='\u{FFFB}')
    {
        assert!(is_unsafe_ui_char(ch), "expected unsafe U+{:04X}", ch as u32);
        let s = format!("a{ch}b");
        assert_eq!(strip_unsafe_ui_chars(&s), "ab");
        assert_eq!(
            sanitize_paste_bytes(s.as_bytes()),
            Err(InputError::ControlInjection)
        );
        assert_eq!(
            quarantine_clipboard(ClipboardPayload::PlainText(s.as_bytes().to_vec())),
            Err(QuarantineError::ControlInjection)
        );
        assert_eq!(
            decode_ansi_keys(s.as_bytes()),
            vec![KeyEvent::Char('a'), KeyEvent::Char('b')]
        );
    }
    assert!(is_unsafe_ui_char('\u{FE0F}'));
    assert!(!is_unsafe_ui_char_for_mode(
        '\u{FE0F}',
        UnicodeTextMode::ContentBuffer
    ));
    assert_eq!(
        sanitize_ui_text_for_mode(
            "a\u{FE0F}\u{FE00}\u{E0100}b",
            UnicodeTextMode::ContentBuffer
        ),
        ("a\u{FE0F}b".to_owned(), 2)
    );
    assert_eq!(
        sanitize_paste_bytes("a\u{FE0F}b".as_bytes()),
        Ok("a\u{FE0F}b".to_owned())
    );
    assert_eq!(
        quarantine_clipboard(ClipboardPayload::PlainText(
            "a\u{FE0F}b".as_bytes().to_vec()
        )),
        Ok(SanitizedClipboard::Text("a\u{FE0F}b".to_owned()))
    );
    assert_eq!(
        decode_ansi_keys("a\u{FE0F}b".as_bytes()),
        vec![
            KeyEvent::Char('a'),
            KeyEvent::Char('\u{FE0F}'),
            KeyEvent::Char('b')
        ]
    );

    // 2. SearchFilterBar scrubs live uncommitted secret + non-VS16 variation selector.
    let sbar_id = WidgetId(19_001);
    let sbar_bounds = Rect::new(0, 0, 320, 30);
    let mut sbar = SearchFilterBar::new(sbar_id, "Search", "Filter...");
    let _ = sbar.handle_event(
        &WidgetEvent::FocusChanged {
            focused: Some(sbar_id),
        },
        sbar_bounds,
    );
    for ch in "sk-1234567890abcdef\u{FE00}\u{E0100}".chars() {
        let _ = sbar.handle_event(&key_ev(WidgetKey::Char(ch)), sbar_bounds);
    }
    let mut slist = SrxDisplayList::new();
    let mut sg = String::new();
    let mut ss = Vec::new();
    let mut sh = HitMap::new();
    let mut saria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut slist,
            &mut sg,
            &mut ss,
            &mut sh,
            Some(&mut saria),
            &render,
        );
        assert!(sbar.paint(&mut ctx, sbar_bounds).is_ok());
    }
    let ssnap = saria.finish();
    for forbidden in ["sk-1234567890abcdef", "\u{FE00}", "\u{E0100}"] {
        assert!(!sg.contains(forbidden));
        for node in &ssnap.nodes {
            assert!(!node.value_text.contains(forbidden));
        }
    }

    // 3. NotificationCenter ring eviction across MAX_NOTIFICATIONS + 16 pushes (unfiltered & unread_only).
    let nbounds = Rect::new(0, 0, 260, 80);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark);
    for unread_only in [false, true] {
        let nid = WidgetId(if unread_only { 19_003 } else { 19_002 });
        let mut nc = NotificationCenter::new(nid, "Inbox", 16, 48);
        for i in 0..MAX_NOTIFICATIONS {
            nc.push(
                NotificationEntry::new(
                    i as u64,
                    ToastSeverity::Info,
                    format!("N{i}"),
                    "b",
                    i as u64,
                )
                .with_read(unread_only && i == 0),
            );
        }
        nc.set_unread_only(unread_only);
        let _ = nc.handle_event(
            &WidgetEvent::FocusChanged { focused: Some(nid) },
            nbounds,
            metrics,
        );
        let _ = nc.handle_event(&key_ev(WidgetKey::Down), nbounds, metrics);
        for extra in 0..16usize {
            nc.push(NotificationEntry::new(
                (MAX_NOTIFICATIONS + extra) as u64,
                ToastSeverity::Warn,
                format!("X{extra}"),
                "b",
                (MAX_NOTIFICATIONS + extra) as u64,
            ));
            assert_eq!(nc.entries().len(), MAX_NOTIFICATIONS);
        }
        assert_eq!(
            nc.handle_event(&key_ev(WidgetKey::Enter), nbounds, metrics),
            WidgetAction::Activated {
                widget_id: nid,
                item_index: 16,
            }
        );
    }

    // 4. All-disabled focused StepperWizard and ColorSwatchPicker emit zero child FOCUSED ARIA & unique IDs.
    let wiz_id = WidgetId(19_004);
    let wiz_bounds = Rect::new(0, 0, 260, 80);
    let mut wiz = StepperWizard::new(
        wiz_id,
        "Wizard",
        vec![
            WizardStep::new(1, "S1", "d1").with_disabled(true),
            WizardStep::new(2, "S2", "d2").with_disabled(true),
        ],
    );
    let _ = wiz.handle_event(
        &WidgetEvent::FocusChanged {
            focused: Some(wiz_id),
        },
        wiz_bounds,
    );
    let sw_id = WidgetId(19_005);
    let sw_bounds = Rect::new(0, 0, 220, 60);
    let mut picker = ColorSwatchPicker::new(
        sw_id,
        "Swatches",
        vec![
            ColorSwatch::new(1, "R", 0xFFFF_0000).with_disabled(true),
            ColorSwatch::new(2, "B", 0xFF00_00FF).with_disabled(true),
        ],
        2,
    );
    let _ = picker.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(sw_id),
    });

    for is_wizard in [true, false] {
        let parent_id = if is_wizard { wiz_id.0 } else { sw_id.0 };
        let mut list = SrxDisplayList::new();
        let mut g = String::new();
        let mut s = Vec::new();
        let mut h = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        {
            let mut ctx =
                PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
            if is_wizard {
                assert!(wiz.paint(&mut ctx, wiz_bounds).is_ok());
            } else {
                assert!(picker.paint(&mut ctx, sw_bounds).is_ok());
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        for node in aria.finish().nodes {
            assert_ne!(node.id, 0);
            assert!(seen.insert(node.id), "duplicate ARIA id {}", node.id);
            if node.parent_id == Some(parent_id) {
                assert!(!node.flags.contains(A11yStateFlags::FOCUSED));
                if is_wizard {
                    assert!(!node.flags.contains(A11yStateFlags::SELECTED));
                }
            }
        }
    }
}

#[test]
fn hostile_m3b_batch11_widgets_enforce_bounds_sanitization_and_unique_aria() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        CopyableCodeChip, DualRangeSlider, HitMap, JsonTreeInspector, JsonTreeNode, JsonValueKind,
        LinkButton, LinkTargetKind, MAX_JSON_DEPTH, MAX_JSON_NODES, MAX_TRANSFER_ITEMS,
        PaintContext, RenderContext, SurfaceProfile, TransferItem, TransferList,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let slider = DualRangeSlider::new(
        WidgetId(u64::MAX),
        evil,
        i64::MAX,
        i64::MIN,
        i64::MAX,
        i64::MIN,
        0,
    )
    .with_unit(evil);
    assert_eq!(slider.min(), i64::MIN);
    assert_eq!(slider.max(), i64::MAX);
    assert_eq!(slider.low(), i64::MIN);
    assert_eq!(slider.high(), i64::MAX);

    let chip = CopyableCodeChip::new(WidgetId(11_101), evil, evil).with_masked(true);
    let link = LinkButton::new(
        WidgetId(11_102),
        evil,
        "javascript:alert(1)",
        LinkTargetKind::External,
    );
    assert!(!link.is_valid());
    assert!(link.is_disabled());

    let avail: Vec<TransferItem> = (0..(MAX_TRANSFER_ITEMS + 8))
        .map(|i| TransferItem::new(i as u64, evil))
        .collect();
    let tl = TransferList::new(
        WidgetId(u64::MAX),
        evil,
        avail,
        vec![TransferItem::new(999, evil)],
    );
    assert_eq!(
        tl.available().len() + tl.selected().len(),
        MAX_TRANSFER_ITEMS
    );

    let mut nodes: Vec<JsonTreeNode> = (0..(MAX_JSON_NODES + 8))
        .map(|i| {
            let parent = if i == 0 {
                Some(1)
            } else if i == 1 {
                Some(0)
            } else {
                Some(i)
            };
            JsonTreeNode::leaf(i as u64, parent, 99, evil, JsonValueKind::String, evil)
        })
        .collect();
    nodes[2] = JsonTreeNode::container(2, None, 0, evil, JsonValueKind::Object, true);
    let mut json = JsonTreeInspector::new(WidgetId(u64::MAX), evil, nodes, 0, 64);
    assert_eq!(json.nodes().len(), MAX_JSON_NODES);
    assert!(json.nodes().iter().all(|n| n.depth <= MAX_JSON_DEPTH));
    assert_eq!(json.visible_indices(), vec![2]);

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
        assert!(slider.paint(&mut ctx, rect).is_ok());
        assert!(chip.paint(&mut ctx, rect).is_ok());
        assert!(link.paint(&mut ctx, rect).is_ok());
        assert!(tl.paint(&mut ctx, rect).is_ok());
        assert!(json.paint(&mut ctx, rect).is_ok());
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

    // Verify WidgetId(u64::MAX) emits unique non-zero ARIA IDs per widget.
    for (name, case) in [
        ("DualRangeSlider", 0u8),
        ("TransferList", 1),
        ("JsonTreeInspector", 2),
    ] {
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
                0 => assert!(slider.paint(&mut ctx, rect).is_ok()),
                1 => assert!(tl.paint(&mut ctx, rect).is_ok()),
                _ => assert!(json.paint(&mut ctx, rect).is_ok()),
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
fn m20_fault_ring_telemetry_and_batch2_4_5_hardening_fuzz_smoke() {
    use pn_core::{
        A11yStateFlags, AriaMirrorBuilder, KeyModifiers, WidgetEvent, WidgetId, WidgetKey,
    };
    use pn_ffi::fault_ring::{FfiFaultKind, FfiFaultRing, LEAF_GLYPH, MAX_TELEMETRY_TAIL_BYTES};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        AccordionGroup, AccordionSection, ActionItem, Combobox, HitMap, PaintContext,
        PropertyEntry, PropertyInspector, RenderContext, SurfaceProfile, TextArea,
    };

    // 1. FfiFaultRing 4 KiB telemetry tail retention & strict JSON validation.
    let mut ring = FfiFaultRing::new();
    for i in 0..64u64 {
        ring.record(
            LEAF_GLYPH,
            FfiFaultKind::HostError,
            u32::MAX,
            u32::MAX,
            u64::MAX - 64 + i,
        );
    }
    let tail = ring.format_telemetry_tail(64);
    assert!(!tail.is_empty());
    assert!(tail.len() < 64);
    let total_bytes: usize = tail.iter().map(String::len).sum();
    assert!(total_bytes <= MAX_TELEMETRY_TAIL_BYTES);
    let newest = tail.last().map(String::as_str).unwrap_or("");
    assert!(newest.contains("seq=64"), "expected seq=64 in {newest}");
    let expected_ts = format!("ts={}", u64::MAX - 1);
    assert!(
        newest.contains(&expected_ts),
        "expected {expected_ts} in {newest}"
    );
    let seqs: Vec<u64> = tail
        .iter()
        .filter_map(|line| {
            line.strip_prefix("seq=")
                .and_then(|rest| rest.split(' ').next())
                .and_then(|s| s.parse::<u64>().ok())
        })
        .collect();
    assert_eq!(seqs.len(), tail.len());
    assert!(seqs.windows(2).all(|w| w[0] < w[1]));

    assert!(
        ring.encode_client_telemetry_push_json("peer-1.local", 0, 0, 0)
            .is_ok()
    );
    for (bad_peer, bad_ns) in [
        ("peer-1", -1),
        ("peer-1", i64::MIN),
        ("../escape", 0),
        ("peer..1", 0),
    ] {
        assert!(
            ring.encode_client_telemetry_push_json(bad_peer, 0, 0, bad_ns)
                .is_err(),
            "expected error for peer={bad_peer:?} ns={bad_ns}"
        );
    }

    let key_ev = |key: WidgetKey| WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 10,
    };
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(0, 0, 260, 80),
    ];

    // 2. Live char-by-char typed secret in TextArea and Combobox never leaks across rects.
    let secret = "sk-1234567890abcdef";
    let ta_id = WidgetId(20_101);
    let mut ta = TextArea::new(ta_id, "Notes", "Type...", 16, 64);
    let _ = ta.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(ta_id),
    });
    for ch in secret.chars() {
        let _ = ta.handle_event(&key_ev(WidgetKey::Char(ch)));
    }
    let cb_live_id = WidgetId(20_102);
    let mut cb_live = Combobox::new(
        cb_live_id,
        "Model",
        "Pick...",
        vec![ActionItem::new(1, "Option A")],
    );
    let _ = cb_live.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(cb_live_id),
    });
    cb_live.open();
    for ch in secret.chars() {
        let _ = cb_live.handle_event(&key_ev(WidgetKey::Char(ch)));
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
        assert!(ta.paint(&mut ctx, rect).is_ok());
        assert!(cb_live.paint(&mut ctx, rect).is_ok());
    }
    let snap = taria.finish();
    for forbidden in [secret, "\x1b", "\u{202E}", "\u{200B}"] {
        assert!(!tg.contains(forbidden), "glyph buf leaked {forbidden:?}");
        for node in &snap.nodes {
            assert!(
                !node.value_text.contains(forbidden),
                "ARIA value_text leaked {forbidden:?}"
            );
        }
    }

    // 3. Focused all-disabled AccordionGroup & open all-disabled Combobox emit zero child FOCUSED,
    //    unfocused PropertyInspector emits zero FOCUSED/SELECTED, and all IDs are unique & non-zero.
    let acc_id = WidgetId(20_103);
    let mut acc = AccordionGroup::new(
        acc_id,
        "Disabled Acc",
        vec![
            AccordionSection::new(1, "S1", "b1", false).with_disabled(true),
            AccordionSection::new(2, "S2", "b2", false).with_disabled(true),
        ],
        false,
    );
    let _ = acc.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(acc_id),
    });

    let cb_dis_id = WidgetId(20_104);
    let mut cb_dis = Combobox::new(
        cb_dis_id,
        "Locked Model",
        "Pick...",
        vec![
            ActionItem::new(1, "Locked A").with_disabled(true),
            ActionItem::new(2, "Locked B").with_disabled(true),
        ],
    );
    let _ = cb_dis.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(cb_dis_id),
    });
    cb_dis.open();

    let insp_id = WidgetId(20_105);
    let insp = PropertyInspector::new(
        insp_id,
        "Props",
        vec![
            PropertyEntry::new(1, "core", "mode", "fast"),
            PropertyEntry::new(2, "core", "theme", "dark"),
        ],
        16,
        64,
    );

    let paint_rect = Rect::new(0, 0, 260, 80);
    for (name, widget_id, case) in [
        ("AccordionGroup", acc_id, 0u8),
        ("Combobox", cb_dis_id, 1u8),
        ("PropertyInspector", insp_id, 2u8),
    ] {
        let mut list = SrxDisplayList::new();
        let mut g = String::new();
        let mut s = Vec::new();
        let mut h = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        {
            let mut ctx =
                PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
            match case {
                0 => assert!(acc.paint(&mut ctx, paint_rect).is_ok()),
                1 => assert!(cb_dis.paint(&mut ctx, paint_rect).is_ok()),
                _ => assert!(insp.paint(&mut ctx, paint_rect).is_ok()),
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut child_count = 0usize;
        for node in aria.finish().nodes {
            assert_ne!(node.id, 0, "{name} emitted zero ARIA id");
            assert!(seen.insert(node.id), "{name} duplicate ARIA id {}", node.id);
            if node.parent_id == Some(widget_id.0) {
                child_count += 1;
                assert!(
                    !node.flags.contains(A11yStateFlags::FOCUSED),
                    "{name} child {} unexpectedly FOCUSED",
                    node.id
                );
                if case == 2 {
                    assert!(
                        !node.flags.contains(A11yStateFlags::SELECTED),
                        "{name} unfocused row {} unexpectedly SELECTED",
                        node.id
                    );
                }
            }
        }
        if case == 0 || case == 1 {
            assert_eq!(child_count, 2, "{name} expected 2 children");
        }
    }
}
