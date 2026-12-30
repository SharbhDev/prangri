// Test cases, included so that test names do not change.

#[test]
fn fuzz_smoke_wayland_ti3_and_windows_tsf() {
    let mut rng = SplitMix64(0x51A0_0001_0000_0001);
    for i in 0..ITERS_PER_BOUNDARY {
        let mut raw = rng.fill_bytes(96);
        if i % 3 == 0 && raw.len() >= 8 {
            let opcode = (rng.next_u64() % 8) as u16;
            let aligned_len = ((raw.len() & !3).max(8)) as u16;
            raw.truncate(usize::from(aligned_len));
            let word1 = u32::from(opcode) | (u32::from(aligned_len) << 16);
            raw[4..8].copy_from_slice(&word1.to_le_bytes());
        }
        if let Ok(ev) = decode_wayland_ti3_frame(&raw) {
            let mut enabled = WaylandTextInputV3::new(true, 10);
            let _ = enabled.apply_wire_event(&ev);
            let mut disabled = WaylandTextInputV3::new(false, 10);
            let committed = disabled.apply_wire_event(&ev);
            assert!(!committed, "disabled Wayland TI3 must never commit");
            assert_eq!(disabled.buffer_rev(), 0);
        }

        let mut units: Vec<u16> = raw
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&pair| u16::from_le_bytes(pair))
            .collect();
        if i % 4 == 0 {
            // Force unpaired surrogate edge cases.
            units.push(0xD83D);
        } else if i % 4 == 1 {
            // Force valid surrogate pair with mid-pair caret check.
            units = "A🚀日".encode_utf16().collect();
        }
        let caret = rng.next_usize(units.len() + 3);
        let mut tsf = WindowsTsfComposition::new(true);
        let res = tsf.update_composition_utf16(&units, caret);
        if i % 4 == 0 {
            assert_eq!(res, Err(OsLeafError::InvalidUtf8));
        } else if i % 4 == 1 && caret == 2 {
            assert_eq!(res, Err(OsLeafError::SplitSurrogate(2)));
        }
        let _ = tsf.commit_composition();
        let _ = tsf.caret_rect(8, 16);

        let text = rng.next_adversarial_text(16);
        let _ = utf16_to_utf8_offset(&text, caret);
        let _ = nstext_first_rect(&text, caret, rng.next_usize(4), 8, 16);

        let cur = (rng.next_usize(text.len() + 2)) as i32;
        if let Ok(req_frame) = encode_wayland_ti3_request(
            1 + (i as u32),
            &WaylandTi3WireRequest::SetSurroundingText {
                text: text.clone(),
                cursor: cur,
                anchor: 0,
            },
        ) {
            assert!(req_frame.len() >= 8 && req_frame.len().is_multiple_of(4));
        }
        if let Ok(rect_frame) = encode_wayland_ti3_request(
            1 + (i as u32),
            &WaylandTi3WireRequest::SetCursorRectangle {
                x: cur,
                y: i as i32,
                width: (i as i32) - 4,
                height: 16,
            },
        ) {
            assert_eq!(rect_frame.len(), 24);
        }
        let ct_hint = rng.next_u64() as u32;
        let ct_purpose = rng.next_u64() as u32;
        if encode_wayland_ti3_request(
            1,
            &WaylandTi3WireRequest::SetContentType {
                hint: ct_hint,
                purpose: ct_purpose,
            },
        )
        .is_ok()
        {
            assert_eq!(ct_hint & !0x03FF, 0);
            assert!(ct_purpose <= 13);
        }
        if let Ok(sock) = resolve_wayland_socket_path(Some("/run/user/1000"), Some(&text)) {
            assert!(sock.len() <= MAX_UNIX_SUN_PATH_BYTES);
            assert!(!sock.contains('\0'));
            assert!(
                !sock
                    .chars()
                    .any(|c| matches!(c, '\u{202E}' | '\u{200B}' | '\u{E0000}'..='\u{E007F}'))
            );
            assert!(!sock.split('/').any(|seg| seg == ".."));
        }
        let mut throttle = EditableA11yThrottle::new(1, text.clone());
        let ts = if i % 2 == 0 {
            10_000u64.saturating_add(i as u64)
        } else {
            (i as u64) % 50
        };
        if let Some(snap) = throttle.build_snapshot(ts, false, "ok", 2, false) {
            assert!(snap.label.len() <= MAX_A11Y_LABEL_BYTES);
            assert!(!snap.label.chars().any(|c| {
                c.is_control() || matches!(c, '\u{202E}' | '\u{200B}' | '\u{E0000}'..='\u{E007F}')
            }));
        }

        let mut frame_buf = WaylandWireFrameBuffer::new();
        let step = rng.next_usize(13) + 1;
        for chunk in raw.chunks(step) {
            if frame_buf.push_bytes(chunk).is_err() {
                break;
            }
            assert!(frame_buf.buffered_len() <= MAX_WIRE_BUFFER_BYTES);
            while let Ok(Some(frame)) = frame_buf.next_frame() {
                assert!(frame.len() >= 8 && frame.len().is_multiple_of(4));
            }
        }

        if let Ok(mut session) = WaylandTi3ClientSession::new(1, false, 10) {
            for chunk in raw.chunks(step) {
                if session.ingest_wire_bytes(chunk).is_err() {
                    break;
                }
                assert!(session.buffered_rx_len() <= MAX_WIRE_BUFFER_BYTES);
                assert!(!session.is_ime_enabled());
                assert_eq!(session.buffer_rev(), 0);
            }
        }

        let mut mac = MacOsTextInputClient::new(false);
        let range = NsRange {
            location: caret,
            length: rng.next_usize(4),
        };
        let _ = mac.set_marked_text(text.clone(), range);
        assert!(!mac.has_marked_text());
        assert!(!mac.insert_text(text.clone()));
        assert_eq!(mac.buffer_rev(), 0);
        let _ = mac.attributed_substring_for_proposed_range(range);
        let _ = mac.first_rect_for_character_range(range, 8, 16);

        let mut mac_bridge = OsLeafBridge::new(
            MacOsTextInputClient::new(true),
            1,
            "editor",
            if i % 2 == 0 { 1.0 } else { f32::NAN },
        );
        let _ = mac_bridge.leaf_mut().set_marked_text(text, range);
        let _ = mac_bridge.emit_a11y_snapshot(i as u64, i % 3 == 0);
        assert!(!mac_bridge.should_smooth_fonts());
    }
}

#[test]
fn fuzz_smoke_ansi_keys_and_paste_sanitizer() {
    let mut rng = SplitMix64(0x51A0_0002_0000_0002);
    for i in 0..ITERS_PER_BOUNDARY {
        let mut raw = if i % 2 == 0 {
            rng.fill_bytes(128)
        } else {
            rng.next_adversarial_text(24).into_bytes()
        };
        if i % 5 == 0 {
            raw.splice(0..0, b"\x1b[".iter().copied());
        } else if i % 5 == 1 {
            raw.splice(0..0, b"\x1b[200~".iter().copied());
        }
        let _ = decode_ansi_keys(&raw);
        if let Ok(clean) = sanitize_paste_bytes(&raw) {
            assert!(!clean.contains("\x1b[200~"));
            assert!(!clean.contains("\x1b[201~"));
            assert!(
                !clean.chars().any(is_disallowed_paste_char),
                "paste sanitizer allowed disallowed control char in {clean:?}"
            );
        }
    }
}

#[test]
fn fuzz_smoke_lane_b_and_posture_validators() {
    let mut rng = SplitMix64(0x51A0_0003_0000_0003);
    for i in 0..ITERS_PER_BOUNDARY {
        let text = rng.next_adversarial_text(24);
        let clean = sanitize_lane_b_text(&text);
        assert!(
            !clean.chars().any(is_disallowed_paste_char),
            "lane B sanitizer retained control char in {clean:?}"
        );
        assert!(
            !clean.chars().any(is_bidi_override_char),
            "lane B sanitizer retained BiDi override in {clean:?}"
        );

        let hud = DtnSpoolHudView::from_wire(
            Some(text.as_str()),
            i as u32,
            (i as u32) % 7,
            (i as u32) % 5,
            (i as u32) % 3,
        );
        assert!(hud.queued_bundles >= hud.control_bundles.saturating_add(hud.bulk_bundles));

        let receipt = AirgapReceiptPrompt {
            receipt_id: text.clone(),
            issuer_key_id: text.clone(),
            org_mdm_authorized: i % 2 == 0,
            expires_in_secs: (rng.next_u64() % 700_000),
        };
        if receipt.validate().is_ok() {
            assert!(
                (1..=AirgapReceiptPrompt::MAX_EXPIRES_IN_SECS).contains(&receipt.expires_in_secs)
            );
        }

        let sheet = ProximityPairingSheet {
            peer_short_fingerprint: text,
            session_ttl_secs: rng.next_u64() % 30_000,
            foreground_manual_only: i % 3 == 0,
        };
        if sheet.validate().is_ok() {
            assert!(sheet.foreground_manual_only);
        }
    }
}

#[test]
fn fuzz_smoke_web_policy_optical_qr_and_dtn_hud() {
    let mut rng = SplitMix64(0x51A0_0004_0000_0004);
    for i in 0..ITERS_PER_BOUNDARY {
        let text = rng.next_adversarial_text(20);
        let _ = validate_pairing_ticket(rng.next_u64() % 240, i % 5 == 0, i % 7 == 0, &text);
        let _ = validate_relay_dial(&text, &["https://relay.sharbh.dev"], i % 3 == 0);

        if let Ok(csp) = worker_csp(&[text.as_str()]) {
            assert!(!csp.contains('*'));
            assert!(!csp.contains('\r'));
            assert!(!csp.contains('\n'));
            assert_eq!(csp.matches(';').count(), 1);
        }

        let _ = validate_optical_frontier_qr_frame(&text);
        let mut camera = CameraGuard::new();
        let _ = camera.request_track(1, true, true);
        let _ = camera.complete_optical_qr_scan(&text);
        assert_eq!(
            camera.active_track_count(),
            0,
            "complete_optical_qr_scan must stop all camera tracks"
        );

        assert_eq!(
            render_dtn_spool_hud_html(true, true, Some(text.as_str()), 2, 1, 1, 0),
            ""
        );
        assert_eq!(
            render_dtn_spool_hud_html(false, false, Some(text.as_str()), 2, 1, 1, 0),
            ""
        );
        let rendered = render_dtn_spool_hud_html(false, true, Some(text.as_str()), 1, 2, 1, 0);
        if !rendered.is_empty() {
            assert!(text == "GATT" || text == "L2CAP");
        }
    }
}

#[test]
fn fuzz_smoke_clipboard_quarantine() {
    let mut rng = SplitMix64(0x51A0_0005_0000_0005);
    for i in 0..ITERS_PER_BOUNDARY {
        let body = if i % 2 == 0 {
            rng.fill_bytes(96)
        } else {
            rng.next_adversarial_text(20).into_bytes()
        };
        let payload = match i % 4 {
            0 => ClipboardPayload::PlainText(body),
            1 => ClipboardPayload::Html(body),
            2 => ClipboardPayload::Image {
                mime: "image/svg+xml".to_owned(),
                bytes: body,
            },
            _ => ClipboardPayload::Image {
                mime: "image/png".to_owned(),
                bytes: body,
            },
        };
        let res = quarantine_clipboard(payload);
        if i % 4 == 2 {
            assert!(
                res.is_err(),
                "SVG clipboard payload must always fail closed"
            );
        }
        if let Ok(SanitizedClipboard::Text(clean)) = res {
            assert!(!clean.contains("\x1b[200~"));
            assert!(!clean.contains("\x1b[201~"));
            assert!(!clean.chars().any(is_disallowed_paste_char));
        }
    }
}

#[test]
fn fuzz_smoke_ppm_decode() {
    let mut rng = SplitMix64(0x51A0_0006_0000_0006);
    for i in 0..ITERS_PER_BOUNDARY {
        let mut buf = rng.fill_bytes(96);
        match i % 4 {
            0 => {
                buf.splice(0..0, b"P6\n1 1\n255\n".iter().copied());
            }
            1 => {
                buf.splice(
                    0..0,
                    b"P6\n# hostile comment\n99999 99999\n255\n".iter().copied(),
                );
            }
            2 => {
                buf.splice(0..0, b"P6\n0 0\n255\n".iter().copied());
            }
            _ => {}
        }
        let _ = decode_ppm(&buf);
    }
}

#[test]
fn fuzz_smoke_ui_state_json() {
    let oversized = " ".repeat((256 * 1024) + 1);
    assert!(decode_ui_state_json(&oversized).is_err());
    assert!(
        decode_ui_state_json(
            r#"{"schema_ver":1,"repo_root_hash":"a","mode":"ide_full","left_rail_open":true,"split_ratios":[0.5],"extra":1,"extra":2}"#
        )
        .is_err()
    );
    assert!(
        decode_ui_state_json(
            r#"{"schema_ver":1,"repo_root_hash":"a","mode":"ide_full","left_rail_open":true,"split_ratios":[0.5],"extra":{"k":1,"k":2}}"#
        )
        .is_err()
    );

    let mut rng = SplitMix64(0x51A0_0007_0000_0007);
    for i in 0..ITERS_PER_BOUNDARY {
        let text = if i % 3 == 0 {
            format!(
                "{{\"schema_version\":{},\"workspace\":\"{}\"}}",
                (rng.next_u64() % 10),
                rng.next_adversarial_text(8)
            )
        } else {
            rng.next_adversarial_text(24)
        };
        let _ = decode_ui_state_json(&text);
    }
}

#[test]
fn fuzz_smoke_text_utf16_offsets() {
    let mut rng = SplitMix64(0x51A0_0008_0000_0008);
    for _ in 0..ITERS_PER_BOUNDARY {
        let text = rng.next_adversarial_text(24);
        let _ = classify_line(&text);
        let total_u16 = byte_to_utf16_offset(&text, ByteOffset(text.len()));
        if let Some(u16_end) = total_u16 {
            assert_eq!(
                utf16_to_byte_offset(&text, Utf16UnitOffset(u16_end.0)),
                Some(ByteOffset(text.len()))
            );
        }
        for (byte_idx, _) in text.char_indices() {
            if let Some(u16_off) = byte_to_utf16_offset(&text, ByteOffset(byte_idx)) {
                assert_eq!(
                    utf16_to_byte_offset(&text, u16_off),
                    Some(ByteOffset(byte_idx))
                );
            }
        }
    }
}

#[test]
fn fuzz_smoke_replay_and_snapshot_json() {
    let oversized = " ".repeat(DEFAULT_MAX_REPLAY_FILE_BYTES + 1);
    assert!(matches!(
        parse_replay_fixture(&oversized),
        Err(ref err) if matches!(err, ReplayError::Schema(_)) && err.exit_code() == 2
    ));

    if let Ok(wb) = PrangriWorkbench::new(
        320,
        180,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) {
        let tiny_caps = SnapshotCaps {
            max_bytes: 256,
            max_ops: 0,
        };
        let s1 = dump_workbench_state_json(&wb, tiny_caps);
        let s2 = dump_workbench_state_json(&wb, tiny_caps);
        assert_eq!(s1, s2);
        assert!(!s1.chars().any(|c| (c as u32) < 0x20));
    }

    let mut rng = SplitMix64(0x51A0_0009_0000_0009);
    for i in 0..ITERS_PER_BOUNDARY {
        let adv = rng.next_adversarial_text(12);
        let mut escaped = String::new();
        let _ = write_json_escaped(&mut escaped, &adv);

        let caps = if i % 8 == 0 {
            SnapshotCaps {
                max_bytes: 512,
                max_ops: 2,
            }
        } else {
            SnapshotCaps {
                max_bytes: 8_192,
                max_ops: 64,
            }
        };

        match i % 4 {
            0 => {
                let click_x = (rng.next_u64() as i32).wrapping_sub(500);
                let click_y = (rng.next_u64() as i32).wrapping_sub(500);
                let src = format!(
                    "{{\"schema_version\":1,\"width\":320,\"height\":180,\"events\":[{{\"kind\":\"set_pane_text\",\"pane\":\"editor\",\"text\":\"{escaped} Bearer tok999 sk-secret12345678\"}},{{\"kind\":\"open_lane_b_quarantine\",\"bundle_id\":\"b-{i}\",\"diff\":\"{escaped} ghp_secret12345678\",\"now_ms\":{i}}},{{\"kind\":\"pointer_click\",\"x\":{click_x},\"y\":{click_y}}},{{\"kind\":\"clipboard_text\",\"text\":\"password=hunter2\",\"now_ms\":{i}}},{{\"kind\":\"step_frame\",\"now_us\":{}}}]}}",
                    i * 16_667
                );
                if let Ok(out) = run_replay_json(&src, None, caps) {
                    assert!(
                        !out.snapshot_json.chars().any(|c| (c as u32) < 0x20),
                        "raw C0 control character escaped snapshot JSON"
                    );
                    for secret in [
                        "tok999",
                        "sk-secret12345678",
                        "ghp_secret12345678",
                        "hunter2",
                    ] {
                        assert!(
                            !out.snapshot_json.contains(secret),
                            "snapshot leaked secret {secret}"
                        );
                    }
                    let replay2 = run_replay_json(&src, Some(out.fnv1a64), caps);
                    assert_eq!(
                        replay2.as_ref().map(|r| r.snapshot_json.as_str()),
                        Ok(out.snapshot_json.as_str())
                    );
                }
            }
            1 => {
                let bad = match i % 20 {
                    1 => "{\"schema_version\":2,\"events\":[]}".to_owned(),
                    5 => "{\"schema_version\":99,\"events\":[]}".to_owned(),
                    9 => "{\"schema_version\":2,\"schema_version\":1,\"events\":[]}".to_owned(),
                    13 => "{\"schema_version\":1,\"events\":[],}".to_owned(),
                    _ => "{\"schema_version\":1,\"events\":[{\"kind\":\"exec_shell\"}]}".to_owned(),
                };
                assert!(matches!(
                    parse_replay_fixture(&bad),
                    Err(ref err) if matches!(err, ReplayError::Schema(_)) && err.exit_code() == 2
                ));
            }
            2 => {
                let corrupt = format!("{{\"schema_version\":1,\"events\":[{adv}");
                let _ = parse_replay_fixture(&corrupt);
                if let Ok(out) = run_replay_json(&corrupt, None, caps) {
                    assert!(!out.snapshot_json.chars().any(|c| (c as u32) < 0x20));
                }
            }
            _ => {
                let raw = rng.next_adversarial_text(32);
                let _ = parse_replay_fixture(&raw);
                if let Ok(out) = run_replay_json(&raw, None, caps) {
                    assert!(!out.snapshot_json.chars().any(|c| (c as u32) < 0x20));
                }
            }
        }
    }
}
