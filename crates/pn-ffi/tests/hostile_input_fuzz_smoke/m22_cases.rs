// Test cases, included so that test names do not change.

#[test]
fn m22_aria_inert_disabled_invariant_and_text_field_live_scrub_fuzz_smoke() {
    use pn_core::{
        A11yLivePoliteness, A11yRole, A11yStateFlags, AriaMirrorBuilder, AriaMirrorNode,
        AriaMirrorSnapshot, ImeClauseRange, KeyModifiers, WidgetEvent, WidgetId, WidgetKey,
    };
    use pn_sbc::SbcThemeId;
    use pn_web::{WebDomBridge, validate_no_inline_style_attr};
    use pn_widgets::{
        CalendarDate, CalendarGrid, HitMap, PaintContext, RenderContext, SurfaceProfile, TagInput,
        TextField, ToggleControl, ToggleKind,
    };

    // 1. Structural AriaMirrorBuilder invariant: zero focus rejected, DISABLED/INERT strip FOCUSED.
    let mut builder = AriaMirrorBuilder::new();
    builder.set_focus(Some(0));
    assert_eq!(builder.snapshot().focus_node_id, None);
    builder.set_focus(Some(9));
    assert_eq!(builder.snapshot().focus_node_id, Some(9));
    assert!(
        builder.push_node(
            1,
            None,
            A11yRole::Button,
            Rect::new(0, 0, 40, 20),
            A11yStateFlags::default()
                .with(A11yStateFlags::DISABLED)
                .with(A11yStateFlags::FOCUSED),
            A11yLivePoliteness::Off,
            "Locked",
            "",
            "",
        )
    );
    builder.set_safety_modal_active(true);
    assert!(builder.push_node(
        2,
        None,
        A11yRole::TextInput,
        Rect::new(0, 0, 40, 20),
        A11yStateFlags::default().with(A11yStateFlags::FOCUSED),
        A11yLivePoliteness::Off,
        "Bg",
        "",
        "",
    ));
    assert!(
        builder.push_node(
            3,
            None,
            A11yRole::ModalDialog,
            Rect::new(0, 0, 100, 80),
            A11yStateFlags::default()
                .with(A11yStateFlags::MODAL)
                .with(A11yStateFlags::FOCUSED),
            A11yLivePoliteness::Assertive,
            "Modal",
            "",
            "",
        )
    );
    let bsnap = builder.finish();
    assert!(!bsnap.nodes[0].flags.contains(A11yStateFlags::FOCUSED));
    assert!(bsnap.nodes[1].flags.contains(A11yStateFlags::INERT));
    assert!(!bsnap.nodes[1].flags.contains(A11yStateFlags::FOCUSED));
    assert!(!bsnap.nodes[2].flags.contains(A11yStateFlags::INERT));
    assert!(bsnap.nodes[2].flags.contains(A11yStateFlags::FOCUSED));

    // 2. WebDomBridge sync_aria_mirror + render_aria_mirror_html enforce no-FOCUSED on DISABLED/INERT.
    let mut dom = WebDomBridge::new();
    let mut overlays = OverlayDispatcher::new();
    let raw_dis = AriaMirrorSnapshot {
        focus_node_id: Some(1),
        safety_modal_active: false,
        nodes: vec![AriaMirrorNode {
            id: 1,
            parent_id: None,
            role: A11yRole::Button,
            bounds: Rect::new(0, 0, 40, 20),
            flags: A11yStateFlags::default()
                .with(A11yStateFlags::DISABLED)
                .with(A11yStateFlags::FOCUSED),
            live: A11yLivePoliteness::Off,
            label: "Locked".to_owned(),
            value_text: String::new(),
            description: String::new(),
            mount_generation: 0,
        }],
        dropped_nodes: 0,
    };
    let _ = dom.sync_aria_mirror(&raw_dis, &overlays);
    assert_eq!(dom.mirror_focus_id(), None);
    let dis_html = dom.render_aria_mirror_html();
    assert!(validate_no_inline_style_attr(&dis_html));
    assert!(!dis_html.contains("data-focused=\"true\""));

    assert!(
        overlays
            .push_safety_modal(
                OverlayEntry {
                    id: 220,
                    layer: OverlayLayer::SafetyModal,
                    title: "Approve".to_owned(),
                    bounds: Rect::new(0, 0, 120, 80),
                    traps_focus: true,
                },
                SafetyModalMeta {
                    summary: "Confirm".to_owned(),
                    risk_tier_code: 2,
                    cvd_safe: false,
                },
            )
            .is_ok()
    );
    let _ = dom.sync_aria_mirror(&bsnap, &overlays);
    let modal_html = dom.render_aria_mirror_html();
    assert!(validate_no_inline_style_attr(&modal_html));
    assert!(
        !modal_html.contains("id=\"pn-a11y-2\" role=\"textbox\" aria-label=\"Bg\" data-focused")
    );
    assert!(modal_html.contains("id=\"pn-a11y-3\" role=\"alertdialog\""));
    assert!(modal_html.contains("data-focused=\"true\""));

    // 3. Live typed + IME preedit secret in TextField never leaks across hostile rects.
    let secret = "sk-1234567890abcdef";
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 10);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(0, 0, 260, 40),
    ];
    let tf_id = WidgetId(22_101);
    let mut tf = TextField::new(tf_id, "Token", "Type...", 128);
    let _ = tf.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(tf_id),
    });
    for ch in secret.chars() {
        let _ = tf.handle_event(&WidgetEvent::Key {
            key: WidgetKey::Char(ch),
            modifiers: KeyModifiers::none(),
            now_ms: 10,
        });
    }
    let _ = tf.handle_event(&WidgetEvent::ImePreedit {
        text: format!(" {secret}"),
        clauses: vec![ImeClauseRange {
            start: 0,
            end: secret.len() + 1,
            selected: true,
        }],
        cursor_byte: secret.len() + 1,
    });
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
        assert!(tf.paint(&mut ctx, rect).is_ok());
    }
    let tsnap = taria.finish();
    for forbidden in [secret, "\x1b", "\u{202E}", "\u{200B}"] {
        assert!(
            !tg.contains(forbidden),
            "TextField glyph leaked {forbidden:?}"
        );
        for node in &tsnap.nodes {
            assert!(
                !node.value_text.contains(forbidden),
                "TextField ARIA leaked {forbidden:?}"
            );
        }
    }

    // 4. Focused + disabled TextField, CalendarGrid, ToggleControl, and TagInput emit zero FOCUSED.
    let dis_tf_id = WidgetId(22_102);
    let mut dis_tf = TextField::new(dis_tf_id, "Locked", "Type", 64);
    dis_tf.set_disabled(true);
    let _ = dis_tf.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(dis_tf_id),
    });

    let dis_cal_id = WidgetId(22_103);
    let mut dis_cal =
        CalendarGrid::new(dis_cal_id, "Date", CalendarDate::new(2026, 12, 29)).with_disabled(true);
    let _ = dis_cal.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(dis_cal_id),
    });

    let dis_tog_id = WidgetId(22_104);
    let mut dis_tog =
        ToggleControl::new(dis_tog_id, ToggleKind::default(), "Opt", true).with_disabled(true);
    let _ = dis_tog.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(dis_tog_id),
    });

    let dis_tag_id = WidgetId(22_105);
    let mut dis_tag = TagInput::new(dis_tag_id, "Tags", vec!["a".to_owned()]).with_disabled(true);
    let _ = dis_tag.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(dis_tag_id),
    });

    let paint_rect = Rect::new(0, 0, 260, 80);
    for (name, case) in [
        ("TextField", 0u8),
        ("CalendarGrid", 1u8),
        ("ToggleControl", 2u8),
        ("TagInput", 3u8),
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
                0 => assert!(dis_tf.paint(&mut ctx, paint_rect).is_ok()),
                1 => assert!(dis_cal.paint(&mut ctx, paint_rect).is_ok()),
                2 => assert!(dis_tog.paint(&mut ctx, paint_rect).is_ok()),
                _ => assert!(dis_tag.paint(&mut ctx, paint_rect).is_ok()),
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        let snap = aria.finish();
        assert!(!snap.nodes.is_empty(), "{name} emitted no ARIA nodes");
        for node in snap.nodes {
            assert_ne!(node.id, 0, "{name} emitted zero ARIA id");
            assert!(seen.insert(node.id), "{name} duplicate ARIA id {}", node.id);
            assert!(
                !node.flags.contains(A11yStateFlags::FOCUSED),
                "{name} node {} unexpectedly FOCUSED while disabled",
                node.id
            );
        }
    }
}

#[test]
fn m23_ui_state_encode_bounds_and_roundtrip_safety() {
    use pn_platform::{
        StateDecodeError, UI_STATE_SCHEMA_VERSION, UiStateRecord, encode_ui_state_json,
    };

    let mut ratios = Vec::with_capacity(128);
    for i in 0..128usize {
        let val = match i % 8 {
            0 => f32::NAN,
            1 => f32::INFINITY,
            2 => f32::NEG_INFINITY,
            3 => -1.0,
            4 => 0.0,
            5 => 0.5,
            6 => 1.0,
            _ => 99.0,
        };
        ratios.push(val);
    }
    let adversarial = UiStateRecord {
        schema_ver: UI_STATE_SCHEMA_VERSION,
        repo_root_hash: "🦀".repeat(100),
        mode: WorkspaceKind::IdeFull,
        left_rail_open: true,
        split_ratios: ratios,
    };
    let encoded = encode_ui_state_json(&adversarial);
    let Ok(decoded) = decode_ui_state_json(&encoded) else {
        panic!("bounded encode_ui_state_json output failed decode_ui_state_json");
    };
    assert_eq!(decoded.split_ratios.len(), 64);
    assert!(
        decoded
            .split_ratios
            .iter()
            .all(|r| r.is_finite() && (0.05..=0.95).contains(r))
    );
    assert_eq!(decoded.repo_root_hash.len(), 256);

    let raw_too_many_ratios = format!(
        r#"{{"schema_ver":1,"repo_root_hash":"ok","mode":"ide_full","left_rail_open":true,"split_ratios":[{}]}}"#,
        vec!["0.5"; 65].join(",")
    );
    assert_eq!(
        decode_ui_state_json(&raw_too_many_ratios),
        Err(StateDecodeError::InvalidValue("split_ratios"))
    );

    let raw_oversized_hash = format!(
        r#"{{"schema_ver":1,"repo_root_hash":"{}","mode":"ide_full","left_rail_open":true,"split_ratios":[0.5]}}"#,
        "x".repeat(257)
    );
    assert_eq!(
        decode_ui_state_json(&raw_oversized_hash),
        Err(StateDecodeError::InvalidValue("repo_root_hash"))
    );
}

#[test]
fn m25_os_leaf_and_rollback_pn_assure_03_hardening() {
    use pn_ffi::rollback::{GuiBackend, RuntimeBackend};

    let bad_chars = [
        '\u{034F}', '\u{115F}', '\u{17B4}', '\u{206A}', '\u{3164}', '\u{FE0F}', '\u{FFA0}',
        '\u{FFF9}',
    ];
    for ch in bad_chars {
        let disp = format!("wayland{ch}0");
        assert_eq!(
            resolve_wayland_socket_path(Some("/run/user/1000"), Some(&disp)),
            Err(OsLeafError::InvalidSocketPath)
        );
        let dir = format!("/run/user/1000{ch}");
        assert_eq!(
            resolve_wayland_socket_path(Some(&dir), Some("wayland-0")),
            Err(OsLeafError::InvalidSocketPath)
        );
    }

    let mixed_label = "o\u{034F}\u{115F}\u{17B4}\u{206A}\u{3164}\u{FE0F}\u{FFA0}\u{FFF9}k";
    let mut mixed_throttle = EditableA11yThrottle::new(1, mixed_label);
    let mixed_snap = mixed_throttle.build_snapshot(1_000, true, "hi", 1, false);
    assert_eq!(mixed_snap.as_ref().map(|s| s.label.as_str()), Some("ok"));

    let oversized_label = format!("{}ok", "\u{206A}".repeat(3_000));
    let mut oversized_throttle = EditableA11yThrottle::new(2, oversized_label);
    assert!(
        oversized_throttle
            .build_snapshot(1_000, true, "hi", 1, false)
            .is_none()
    );

    let rollback_forbidden = ['\u{206A}', '\u{FE00}', '\u{FE0F}', '\u{FFF9}', '\u{E0100}'];
    let mixed_backend = "a\u{206A}\u{FE00}\u{FE0F}\u{FFF9}\u{E0100}b";
    let oversized_backend = format!("{}ok", "\u{206A}".repeat(3_000));

    let Err(rt_mixed_err) = RuntimeBackend::parse(mixed_backend) else {
        panic!("expected RuntimeBackend::parse to reject mixed hostile string");
    };
    let rt_mixed_msg = rt_mixed_err.to_string();
    assert!(rt_mixed_msg.contains("ab"), "got {rt_mixed_msg:?}");
    for ch in rollback_forbidden {
        assert!(!rt_mixed_msg.contains(ch), "leaked U+{:04X}", ch as u32);
    }

    let Err(gui_mixed_err) = GuiBackend::parse(mixed_backend) else {
        panic!("expected GuiBackend::parse to reject mixed hostile string");
    };
    let gui_mixed_msg = gui_mixed_err.to_string();
    assert!(gui_mixed_msg.contains("ab"), "got {gui_mixed_msg:?}");
    for ch in rollback_forbidden {
        assert!(!gui_mixed_msg.contains(ch), "leaked U+{:04X}", ch as u32);
    }

    let Err(rt_big_err) = RuntimeBackend::parse(&oversized_backend) else {
        panic!("expected RuntimeBackend::parse to reject oversized hostile string");
    };
    let rt_big_msg = rt_big_err.to_string();
    assert!(rt_big_msg.len() < 160, "got {} bytes", rt_big_msg.len());
    for ch in rollback_forbidden {
        assert!(!rt_big_msg.contains(ch), "leaked U+{:04X}", ch as u32);
    }

    let Err(gui_big_err) = GuiBackend::parse(&oversized_backend) else {
        panic!("expected GuiBackend::parse to reject oversized hostile string");
    };
    let gui_big_msg = gui_big_err.to_string();
    assert!(gui_big_msg.len() < 160, "got {} bytes", gui_big_msg.len());
    for ch in rollback_forbidden {
        assert!(!gui_big_msg.contains(ch), "leaked U+{:04X}", ch as u32);
    }
}

#[test]
fn m26_pn_assure_03_alignment_and_replay_error_scrubbing() {
    use pn_layout::{LineRenderPath, display_cell_width};
    use pn_platform::QuarantineError;
    use pn_sbc::{InputError, KeyEvent};

    let m26_chars = [
        '\u{0600}',
        '\u{06DD}',
        '\u{070F}',
        '\u{0890}',
        '\u{08E2}',
        '\u{180B}',
        '\u{1BCA0}',
        '\u{1D173}',
    ];

    // pn-sbc: reject in paste, drop in ANSI decoder, keep VS16.
    for ch in m26_chars {
        let payload = format!("ok{ch}end");
        assert_eq!(
            sanitize_paste_bytes(payload.as_bytes()),
            Err(InputError::ControlInjection),
            "pn-sbc paste failed to reject U+{:04X}",
            ch as u32
        );
        let stream = format!("a{ch}b");
        assert_eq!(
            decode_ansi_keys(stream.as_bytes()),
            vec![KeyEvent::Char('a'), KeyEvent::Char('b')],
            "pn-sbc decoder failed to drop U+{:04X}",
            ch as u32
        );
    }
    assert_eq!(
        sanitize_paste_bytes("ok\u{FE0F}".as_bytes()),
        Ok("ok\u{FE0F}".to_owned())
    );

    // pn-platform: reject in PlainText and Image MIME, keep VS16 in PlainText.
    for ch in m26_chars {
        let text = format!("a{ch}b");
        assert_eq!(
            quarantine_clipboard(ClipboardPayload::PlainText(text.as_bytes().to_vec())),
            Err(QuarantineError::ControlInjection),
            "pn-platform PlainText failed to reject U+{:04X}",
            ch as u32
        );
        let mime = format!("image/png{ch}");
        assert_eq!(
            quarantine_clipboard(ClipboardPayload::Image {
                mime,
                bytes: b"\x89PNG\r\n\x1a\n1234".to_vec(),
            }),
            Err(QuarantineError::BlockedMime),
            "pn-platform Image MIME failed to reject U+{:04X}",
            ch as u32
        );
    }
    assert_eq!(
        quarantine_clipboard(ClipboardPayload::PlainText(
            "a\u{FE0F}b".as_bytes().to_vec()
        )),
        Ok(SanitizedClipboard::Text("a\u{FE0F}b".to_owned()))
    );

    // pn-layout: zero width and complex-shaping promotion (including U+FFF9).
    for ch in [
        '\u{0600}',
        '\u{06DD}',
        '\u{070F}',
        '\u{0890}',
        '\u{08E2}',
        '\u{180B}',
        '\u{FFF9}',
        '\u{1BCA0}',
        '\u{1D173}',
    ] {
        assert_eq!(display_cell_width(ch), 0, "width for U+{:04X}", ch as u32);
        let s = format!("a{ch}b");
        assert_eq!(
            classify_line(&s),
            LineRenderPath::ShapedComplex,
            "classify_line for U+{:04X}",
            ch as u32
        );
    }

    // pn-shell: scrub ANSI/BiDi/invisible chars and bound replay schema errors.
    let oversized = "x".repeat(8_192);
    let replay_cases = [
        r#"{"schema_version":1,"bad\u001b[31m\u202e\u061c\u200b\ufe00\ufff9\udb40\udc41key":1,"events":[]}"#
            .to_owned(),
        r#"{"schema_version":1,"theme":"dark\u001b[31m\u202e\u200b\ufe00\ufff9","events":[]}"#
            .to_owned(),
        r#"{"schema_version":1,"events":[{"kind":"set_pane_text","pane":"ed\u001b\u202e\u206a","text":"ok"}]}"#
            .to_owned(),
        r#"{"schema_version":1,"events":[{"kind":"ev\u001b[32m\u202e\u034f\u180b"}]}"#.to_owned(),
        format!(r#"{{"schema_version":1,"{oversized}":1,"events":[]}}"#),
        format!(r#"{{"schema_version":1,"theme":"{oversized}","events":[]}}"#),
        format!(
            r#"{{"schema_version":1,"events":[{{"kind":"set_pane_text","pane":"{oversized}","text":"ok"}}]}}"#
        ),
        format!(r#"{{"schema_version":1,"events":[{{"kind":"{oversized}"}}]}}"#),
    ];
    for raw in &replay_cases {
        let Err(ReplayError::Schema(msg)) = parse_replay_fixture(raw) else {
            panic!("expected ReplayError::Schema for hostile replay fixture");
        };
        assert!(
            msg.len() < 160,
            "unbounded schema error ({} bytes)",
            msg.len()
        );
        assert!(
            !msg.chars()
                .any(|c| c.is_control() || pn_core::is_unsafe_ui_char(c)),
            "unsafe char leaked into schema error: {msg:?}"
        );
    }
}

#[test]
fn m28_inert_aria_focus_snapshot_scrubbing_and_clipboard_ffi_cap() {
    use pn_core::{
        A11yLivePoliteness, A11yRole, A11yStateFlags, AriaMirrorNode, AriaMirrorSnapshot,
    };
    use pn_ffi::host_abi::MAX_HOST_CLIPBOARD_BYTES;
    use pn_platform::MAX_CLIPBOARD_TEXT_BYTES;
    use pn_sbc::PaneId;
    use pn_web::{AriaShadowPatch, MAX_ARIA_ANNOUNCEMENT_CHARS, WebDomBridge};

    assert_eq!(MAX_HOST_CLIPBOARD_BYTES, MAX_CLIPBOARD_TEXT_BYTES);

    let make_node = |id: u64, role: A11yRole, flags: A11yStateFlags| AriaMirrorNode {
        id,
        parent_id: None,
        role,
        bounds: Rect::new(0, 0, 40, 20),
        flags,
        live: A11yLivePoliteness::Off,
        label: "Item".to_owned(),
        value_text: String::new(),
        description: String::new(),
        mount_generation: 0,
    };

    let mut dom = WebDomBridge::new();
    let mut overlays = OverlayDispatcher::new();
    let inert_snap = AriaMirrorSnapshot {
        focus_node_id: Some(7),
        safety_modal_active: false,
        nodes: vec![make_node(
            7,
            A11yRole::Button,
            A11yStateFlags::default().with(A11yStateFlags::INERT),
        )],
        dropped_nodes: 0,
    };
    let p_inert = dom.sync_aria_mirror(&inert_snap, &overlays);
    assert_eq!(dom.mirror_focus_id(), None);
    assert!(
        !p_inert
            .iter()
            .any(|p| matches!(p, AriaShadowPatch::SetFocus { id: Some(7) }))
    );

    assert!(
        overlays
            .push_safety_modal(
                OverlayEntry {
                    id: 92,
                    layer: OverlayLayer::SafetyModal,
                    title: "Approve".to_owned(),
                    bounds: Rect::new(0, 0, 120, 80),
                    traps_focus: true,
                },
                SafetyModalMeta {
                    summary: "Review".to_owned(),
                    risk_tier_code: 2,
                    cvd_safe: false,
                },
            )
            .is_ok()
    );
    let occluded = AriaMirrorSnapshot {
        focus_node_id: Some(2),
        safety_modal_active: true,
        nodes: vec![make_node(2, A11yRole::TextInput, A11yStateFlags::default())],
        dropped_nodes: 0,
    };
    let p_occ = dom.sync_aria_mirror(&occluded, &overlays);
    assert_eq!(dom.mirror_focus_id(), None);
    assert!(
        !p_occ
            .iter()
            .any(|p| matches!(p, AriaShadowPatch::SetFocus { id: Some(2) }))
    );

    let flooded = format!("{}ok", "\u{200B}".repeat(22_000));
    assert_eq!(dom.announce_live(flooded).text, "");
    let mixed = format!(
        "hi\u{202E}\u{0600} token=sk-supersecret123456 {}",
        "a".repeat(1_000)
    );
    let cleaned = dom.announce_live(mixed).text;
    assert!(cleaned.chars().count() <= MAX_ARIA_ANNOUNCEMENT_CHARS);
    assert!(!cleaned.contains('\u{202E}'));
    assert!(!cleaned.contains('\u{0600}'));
    assert!(!cleaned.contains("sk-supersecret123456"));
    assert!(cleaned.contains("[REDACTED:secret]"));

    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::High,
        true,
    ) else {
        panic!("workbench init must succeed");
    };
    wb.set_pane_text(
        PaneId::Editor,
        "café\u{202E}\u{0600}\u{E0041} token=sk-supersecret123456",
    );
    let _ = wb.apply_external_pressure(
        pn_core::FidelityPressureEvent {
            host_ceiling: None,
            software_fallback: false,
            memory_pressure: false,
            thermal_level: None,
            power_source: None,
            pressure_active: false,
        },
        "note\u{202E}\u{0600}\u{E0041} Bearer sec999",
        1,
    );
    assert!(wb.step_frame(0).is_ok());
    let snap = dump_workbench_state_json(&wb, SnapshotCaps::default());
    assert!(snap.len() <= 65_536);
    assert!(!snap.contains('\u{202E}'));
    assert!(!snap.contains('\u{0600}'));
    assert!(!snap.contains('\u{E0041}'));
    assert!(!snap.contains("sk-supersecret123456"));
    assert!(!snap.contains("sec999"));
}
