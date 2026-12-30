//! Deterministic adversarial fuzz-smoke suite across all ten hostile-input boundaries.
//!
//! Runs on stable Rust in CI with zero external dependencies and complements the
//! out-of-workspace `libfuzzer-sys` harnesses under `fuzz/fuzz_targets/`.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use pn_core::{
    Direction, DisplayListError, DisplayOp, NormalizedTileGrid, OverlayDispatcher, OverlayEntry,
    OverlayLayer, Rect, RenderBackend, RenderBand, RenderError, SafetyDecision, SafetyModalMeta,
    SrxDisplayList, TileSlot,
};
use pn_diff::decode_ppm;
use pn_ffi::os_fidelity::{
    OsFidelityProbeInput, build_os_fidelity_probe_report, is_software_or_vdd_adapter,
    parse_linux_drm_mode_hz, parse_linux_psi_some_avg10_bps, parse_linux_thermal_milli_c,
    parse_macos_bool_default, parse_macos_pmset_power, parse_macos_pmset_thermal,
};
use pn_ffi::os_leaf::{
    EditableA11yThrottle, MAX_A11Y_LABEL_BYTES, MAX_UNIX_SUN_PATH_BYTES, MAX_WIRE_BUFFER_BYTES,
    MacOsTextInputClient, NsRange, OsImeLeaf, OsLeafBridge, OsLeafError, WaylandTextInputV3,
    WaylandTi3ClientSession, WaylandTi3WireRequest, WaylandWireFrameBuffer, WindowsTsfComposition,
    decode_wayland_ti3_frame, encode_wayland_ti3_request, nstext_first_rect,
    resolve_wayland_socket_path, utf16_to_utf8_offset,
};
use pn_layout::{
    ByteOffset, FlexDirection, Insets, LayoutStyle, LayoutTree, SizeSpec, Utf16UnitOffset,
    byte_to_utf16_offset, classify_line, split_pane_rects, utf16_to_byte_offset,
};
use pn_platform::{
    ClipboardPayload, SanitizedClipboard, decode_ui_state_json, quarantine_clipboard,
};
use pn_render::compositor::MAX_DAMAGE_RECTS as RENDER_MAX_DAMAGE_RECTS;
use pn_render::{CachedTile, RgbaAtlas, SoftwareCompositor};
use pn_sbc::{RiskTier, SbcThemeId, WorkspaceKind, decode_ansi_keys, sanitize_paste_bytes};
use pn_seam::{AirgapReceiptPrompt, DtnSpoolHudView, ProximityPairingSheet, sanitize_lane_b_text};
use pn_shell::{
    DEFAULT_MAX_REPLAY_FILE_BYTES, PrangriWorkbench, ReplayError, SnapshotCaps,
    dump_workbench_state_json, parse_replay_fixture, run_replay_json, write_json_escaped,
};
use pn_web::canvas2d::MAX_DAMAGE_RECTS as WEB_MAX_DAMAGE_RECTS;
use pn_web::{
    CameraGuard, Canvas2dBackend, render_dtn_spool_hud_html, validate_optical_frontier_qr_frame,
    validate_pairing_ticket, validate_relay_dial, worker_csp,
};

const ITERS_PER_BOUNDARY: usize = 1_024;

#[derive(Clone, Copy)]
struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_usize(&mut self, upper: usize) -> usize {
        if upper == 0 {
            return 0;
        }
        (self.next_u64() as usize) % upper
    }

    fn fill_bytes(&mut self, max_len: usize) -> Vec<u8> {
        let len = self.next_usize(max_len + 1);
        let mut out = Vec::with_capacity(len);
        for _ in 0..len {
            out.push((self.next_u64() & 0xFF) as u8);
        }
        out
    }

    fn next_adversarial_text(&mut self, max_chars: usize) -> String {
        const POOL: &[&str] = &[
            "a",
            "Z",
            "0",
            "-",
            "_",
            ".",
            ":",
            "/",
            ";",
            "*",
            "%",
            " ",
            "\t",
            "\n",
            "\r",
            "\x00",
            "\x07",
            "\x1b",
            "\x1b[31m",
            "\x1b[200~",
            "\x1b[201~",
            "\x1b]0;spoof\x07",
            "\x1b]8;;https://evil.invalid\x1b\\",
            "\x7f",
            "\u{0085}",
            "\u{061C}",
            "\u{200B}",
            "\u{200E}",
            "\u{200F}",
            "\u{202A}",
            "\u{202E}",
            "\u{2066}",
            "\u{2069}",
            "日",
            "🚀",
            "GATT",
            "L2CAP",
            "SRX-FRONTIER-V1:1/2:",
            "https://relay.sharbh.dev",
            "{\"schema_version\":",
            "<script>",
        ];
        let count = self.next_usize(max_chars + 1);
        let mut out = String::new();
        for _ in 0..count {
            out.push_str(POOL[self.next_usize(POOL.len())]);
        }
        out
    }
}

fn is_disallowed_paste_char(ch: char) -> bool {
    ch == '\x1b' || ch == '\x7f' || ch == '\r' || (ch.is_control() && ch != '\n' && ch != '\t')
}

fn is_bidi_override_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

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

#[test]
fn fuzz_smoke_display_list_compositor_overlay_and_layout() {
    let mut rng = SplitMix64(0x0010_C0DE_5AFE_1010);
    let Ok(mut comp) = SoftwareCompositor::new(64, 64, 0xFF00_0000) else {
        panic!("compositor init failed");
    };
    let Ok(mut c2d) = Canvas2dBackend::new(64, 64) else {
        panic!("canvas2d init failed");
    };
    if let Some(atlas) = RgbaAtlas::new(1, 4, 4, vec![0xCCu8; 4 * 4 * 4]) {
        comp.register_atlas(atlas);
    }
    let _ = comp.tile_cache_mut().insert(CachedTile {
        tile_hash: 1,
        width: 4,
        height: 4,
        pixels: vec![0xAAu8; 4 * 4 * 4],
    });

    // Oversized damage slices fail closed on both SoftwareCompositor and Canvas2dBackend.
    let empty_list = SrxDisplayList::new();
    let too_many_render = vec![Rect::new(0, 0, 1, 1); RENDER_MAX_DAMAGE_RECTS + 1];
    assert_eq!(
        comp.submit_frame(&empty_list, &too_many_render),
        Err(RenderError::InvalidDisplayList(
            DisplayListError::CapacityExceeded {
                max: RENDER_MAX_DAMAGE_RECTS,
            }
        ))
    );
    let too_many_web = vec![Rect::new(0, 0, 1, 1); WEB_MAX_DAMAGE_RECTS + 1];
    assert_eq!(
        c2d.submit_frame(&empty_list, &too_many_web),
        Err(RenderError::InvalidDisplayList(
            DisplayListError::CapacityExceeded {
                max: WEB_MAX_DAMAGE_RECTS,
            }
        ))
    );

    const HOSTILE_RATIOS: &[f32] = &[
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        -1.0,
        0.0,
        0.5,
        1e30,
    ];
    let extreme_coords = [i32::MIN, -100, -1, 0, 1, 63, i32::MAX];
    let extreme_spans = [0u32, 1, 4, 64, (i32::MAX as u32) + 1, u32::MAX];

    for i in 0..ITERS_PER_BOUNDARY {
        let mut list = SrxDisplayList::new();
        let text = rng.next_adversarial_text(24);
        comp.set_glyph_buffer(text.clone());
        comp.register_shaped_run(1, text);

        if i % 16 == 0 {
            list.begin_sealed_safety();
        }
        let op_count = 1 + rng.next_usize(12);
        let mut open_clips = 0u16;
        for _ in 0..op_count {
            let band = match rng.next_usize(3) {
                0 => RenderBand::Chrome,
                1 => RenderBand::GlyphGrid,
                _ => RenderBand::Overlay,
            };
            let rx = extreme_coords[rng.next_usize(extreme_coords.len())];
            let ry = extreme_coords[rng.next_usize(extreme_coords.len())];
            let rw = extreme_spans[rng.next_usize(extreme_spans.len())];
            let rh = extreme_spans[rng.next_usize(extreme_spans.len())];
            let rect = Rect::new(rx, ry, rw, rh);
            let op = match rng.next_usize(10) {
                0 => DisplayOp::FillRect {
                    rect,
                    color_argb: rng.next_u64() as u32,
                    radius_px: rng.next_u64() as u16,
                    border_width_px: 0,
                    border_argb: 0,
                },
                1 => DisplayOp::ShadowRect {
                    rect,
                    spread_px: (rng.next_u64() % 8) as u16,
                    blur_px: (rng.next_u64() % 8) as u16,
                    radius_px: 0,
                    color_argb: rng.next_u64() as u32,
                },
                2 => DisplayOp::HairlineRule {
                    x0: extreme_coords[rng.next_usize(extreme_coords.len())],
                    y0: extreme_coords[rng.next_usize(extreme_coords.len())],
                    x1: extreme_coords[rng.next_usize(extreme_coords.len())],
                    y1: extreme_coords[rng.next_usize(extreme_coords.len())],
                    color_argb: rng.next_u64() as u32,
                },
                3 => {
                    if open_clips < 4 {
                        open_clips += 1;
                    }
                    DisplayOp::ClipPush {
                        rect,
                        radius_px: rng.next_u64() as u16,
                    }
                }
                4 => {
                    open_clips = open_clips.saturating_sub(1);
                    DisplayOp::ClipPop
                }
                5 => DisplayOp::GlyphSlab {
                    rect,
                    cols: rng.next_u64() as u16,
                    rows: rng.next_u64() as u16,
                    cell_w: rng.next_u64() as u16,
                    cell_h: rng.next_u64() as u16,
                    fg_argb: rng.next_u64() as u32,
                    bg_argb: rng.next_u64() as u32,
                    glyph_offset: rng.next_u64() as u32,
                    glyph_len: rng.next_u64() as u32,
                },
                6 => DisplayOp::ShapedRun {
                    rect,
                    fg_argb: rng.next_u64() as u32,
                    run_id: u64::from((rng.next_u64() & 1) == 0),
                },
                7 => DisplayOp::ImeUnderline {
                    x: rx,
                    y: ry,
                    width: rw,
                    color_argb: rng.next_u64() as u32,
                    dashed: (rng.next_u64() & 1) != 0,
                },
                8 => DisplayOp::AtlasQuad {
                    dst: rect,
                    src: Rect::new(
                        extreme_coords[rng.next_usize(extreme_coords.len())],
                        extreme_coords[rng.next_usize(extreme_coords.len())],
                        rw,
                        rh,
                    ),
                    atlas_id: (rng.next_u64() & 1) as u32,
                    tint_argb: rng.next_u64() as u32,
                },
                _ => DisplayOp::CachedVectorTile {
                    rect,
                    tile_hash: rng.next_u64() & 1,
                },
            };
            let _ = list.push(band, op);
        }
        let damage = [Rect::new(
            extreme_coords[rng.next_usize(extreme_coords.len())],
            extreme_coords[rng.next_usize(extreme_coords.len())],
            extreme_spans[rng.next_usize(extreme_spans.len())],
            extreme_spans[rng.next_usize(extreme_spans.len())],
        )];
        let _ = comp.submit_frame(&list, &damage);
        let _ = c2d.submit_frame(&list, &damage);

        // OverlayDispatcher invariants under hostile coordinates and sequences.
        let mut overlays = OverlayDispatcher::new();
        let safety_id = 100u64 + (i as u64 % 8);
        let _ = overlays.push(OverlayEntry {
            id: 1,
            layer: OverlayLayer::EmbeddedWebView,
            title: "webview".to_owned(),
            bounds: Rect::new(0, 0, 64, 64),
            traps_focus: false,
        });
        let _ = overlays.push_safety_modal(
            OverlayEntry {
                id: safety_id,
                layer: OverlayLayer::SafetyModal,
                title: "safety".to_owned(),
                bounds: Rect::new(10, 10, 32, 24),
                traps_focus: true,
            },
            SafetyModalMeta {
                summary: "check".to_owned(),
                risk_tier_code: (i % 4) as u8,
                cvd_safe: (i & 1) != 0,
            },
        );
        let px = extreme_coords[rng.next_usize(extreme_coords.len())];
        let py = extreme_coords[rng.next_usize(extreme_coords.len())];
        let _ = overlays.hit_test(px, py);
        let _ = overlays.dispatch_pointer_click(px, py);
        assert!(overlays.contains_layer(OverlayLayer::SafetyModal));
        assert!(overlays.is_webview_occluded());
        assert_eq!(overlays.pop_protected(), None);
        if i % 3 == 0 {
            let _ = overlays.toggle_minimize_top_safety_modal();
            assert!(overlays.is_webview_occluded());
        }
        let decision = if i % 2 == 0 {
            SafetyDecision::Allow
        } else {
            SafetyDecision::Deny
        };
        assert!(overlays.resolve_safety_modal(safety_id, decision).is_some());
        assert!(!overlays.contains_layer(OverlayLayer::SafetyModal));

        // LayoutTree and split_pane_rects invariants with hostile ratios and bounds.
        let mut tree = LayoutTree::new();
        if let Ok(root) = tree.add_root(LayoutStyle {
            direction: if i % 2 == 0 {
                FlexDirection::Row
            } else {
                FlexDirection::Column
            },
            width: SizeSpec::Fill(1),
            height: SizeSpec::Fill(1),
            padding: Insets {
                top: extreme_spans[rng.next_usize(extreme_spans.len())],
                right: extreme_spans[rng.next_usize(extreme_spans.len())],
                bottom: extreme_spans[rng.next_usize(extreme_spans.len())],
                left: extreme_spans[rng.next_usize(extreme_spans.len())],
            },
            gap: extreme_spans[rng.next_usize(extreme_spans.len())],
            hidden: false,
        }) {
            for _ in 0..(1 + rng.next_usize(4)) {
                let spec = match rng.next_usize(3) {
                    0 => SizeSpec::Fixed(extreme_spans[rng.next_usize(extreme_spans.len())]),
                    1 => SizeSpec::Fill((rng.next_u64() % 4) as u16),
                    _ => SizeSpec::MinMax {
                        min: extreme_spans[rng.next_usize(extreme_spans.len())],
                        max: extreme_spans[rng.next_usize(extreme_spans.len())],
                    },
                };
                let _ = tree.add_child(
                    root,
                    LayoutStyle {
                        width: spec,
                        height: spec,
                        ..LayoutStyle::default()
                    },
                );
            }
            if let Ok(boxes) = tree.compute(Rect::new(
                extreme_coords[rng.next_usize(extreme_coords.len())],
                extreme_coords[rng.next_usize(extreme_coords.len())],
                extreme_spans[rng.next_usize(extreme_spans.len())],
                extreme_spans[rng.next_usize(extreme_spans.len())],
            )) {
                let limit = i64::from(i32::MAX) + 1;
                for b in &boxes {
                    assert!(i64::from(b.rect.x) + i64::from(b.rect.width) <= limit);
                    assert!(i64::from(b.rect.y) + i64::from(b.rect.height) <= limit);
                }
                let kids: Vec<Rect> = boxes
                    .iter()
                    .skip(1)
                    .filter(|b| b.visible && b.rect.width > 0 && b.rect.height > 0)
                    .map(|b| b.rect)
                    .collect();
                for (i, a) in kids.iter().enumerate() {
                    let ax1 = i64::from(a.x) + i64::from(a.width);
                    let ay1 = i64::from(a.y) + i64::from(a.height);
                    for b in kids.iter().skip(i + 1) {
                        let bx1 = i64::from(b.x) + i64::from(b.width);
                        let by1 = i64::from(b.y) + i64::from(b.height);
                        let x_hit = i64::from(a.x) < bx1 && i64::from(b.x) < ax1;
                        let y_hit = i64::from(a.y) < by1 && i64::from(b.y) < ay1;
                        assert!(!(x_hit && y_hit), "sibling {a:?} overlaps {b:?}");
                    }
                }
            }
        }

        let rcount = 1 + rng.next_usize(5);
        let mut ratios = Vec::with_capacity(rcount);
        for _ in 0..rcount {
            ratios.push(HOSTILE_RATIOS[rng.next_usize(HOSTILE_RATIOS.len())]);
        }
        let dir = if i % 2 == 0 {
            FlexDirection::Row
        } else {
            FlexDirection::Column
        };
        let container_span = 128u32;
        let container = Rect::new(0, 0, container_span, container_span);
        let gap = (rng.next_u64() % 8) as u32;
        let rects = split_pane_rects(container, dir, &ratios, gap);
        assert_eq!(rects.len(), ratios.len());
        let total_span: u64 = rects
            .iter()
            .map(|r| {
                if dir == FlexDirection::Row {
                    u64::from(r.width)
                } else {
                    u64::from(r.height)
                }
            })
            .sum();
        assert!(total_span <= u64::from(container_span));

        // NormalizedTileGrid iterative Tarjan SCC under adversarial tile layouts.
        let grid_cols = (rng.next_usize(12) + 1) as u8;
        let grid_rows = (rng.next_usize(12) + 1) as u8;
        let tile_count = 1 + rng.next_usize(8);
        let mut tiles = Vec::with_capacity(tile_count);
        for t in 0..tile_count {
            tiles.push(TileSlot {
                id: if i % 17 == 0 && t > 0 {
                    1
                } else {
                    (t + 1) as u32
                },
                col: (rng.next_usize(usize::from(grid_cols) + 2)) as u8,
                row: (rng.next_usize(usize::from(grid_rows) + 2)) as u8,
                col_span: (rng.next_usize(4)) as u8,
                row_span: (rng.next_usize(4)) as u8,
                stale: (t & 1) != 0,
            });
        }
        if let Ok(mut grid) = NormalizedTileGrid::new(grid_cols, grid_rows, tiles) {
            assert!(grid.tarjan_scc_count() >= 1);
            let dir = match i % 4 {
                0 => Direction::Up,
                1 => Direction::Down,
                2 => Direction::Left,
                _ => Direction::Right,
            };
            let _ = grid.move_focus(dir);
        }
    }
}

#[test]
fn fuzz_smoke_os_fidelity_parsers() {
    assert_eq!(
        parse_linux_psi_some_avg10_bps("some fakeavg10=99.00\n"),
        None
    );
    assert_eq!(parse_linux_psi_some_avg10_bps("some avg10=12.\n"), None);
    assert_eq!(parse_macos_pmset_power("AC Power Battery Power"), None);
    assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 999"), None);

    let mut rng = SplitMix64(0x05F1_DE11_7100_0011);
    for i in 0..ITERS_PER_BOUNDARY {
        let adv = rng.next_adversarial_text(24);
        let psi_in = if i % 2 == 0 {
            format!("some avg10={adv} total=0\n")
        } else {
            adv.clone()
        };
        if let Some(bps) = parse_linux_psi_some_avg10_bps(&psi_in) {
            assert!(bps <= 10_000);
        }
        if let Some(mc) = parse_linux_thermal_milli_c(&adv) {
            assert!((-50_000..=200_000).contains(&mc));
        }
        let drm_in = if i % 2 == 0 {
            format!("1920x1080@{adv}\n")
        } else {
            adv.clone()
        };
        if let Some(hz) = parse_linux_drm_mode_hz(&drm_in) {
            assert!((1..=1_000).contains(&hz));
        }
        let _ = parse_macos_pmset_power(&adv);
        if let Some(level) = parse_macos_pmset_thermal(&format!("CPU_Speed_Limit = {adv}")) {
            assert!(level <= 3);
        }
        let _ = parse_macos_bool_default(&adv);
        let _ = is_software_or_vdd_adapter(&adv);

        let report = build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                gpu_adapter_name: Some(&adv),
                refresh_hz: Some((rng.next_u64() % 2_000) as u32),
                psi_some_avg10_bps: Some((rng.next_u64() % 12_000) as u16),
                thermal_temp_milli_c: Some(rng.next_u64() as i64),
                ..OsFidelityProbeInput::default()
            },
            if i % 2 == 0 {
                "fuzz\n\x00src"
            } else {
                "fuzz-src"
            },
        );
        assert!(
            !report.to_json().chars().any(|c| (c as u32) < 0x20),
            "raw C0 control character leaked in OsFidelityProbeReport JSON"
        );
    }
}

#[cfg(feature = "desktop-host")]
#[test]
fn fuzz_smoke_desktop_host_a11y_and_shaper() {
    use std::collections::BTreeSet;

    use pn_core::A11yRole;
    use pn_ffi::desktop_host::{
        DesktopHost, MAX_A11Y_LABEL_BYTES as DH_MAX_LABEL_BYTES, MAX_A11Y_NODES,
        MAX_SHAPED_CACHE_ENTRIES, ROOT_NODE_ID,
    };

    let Ok(mut host) = DesktopHost::new(32, 32, 0xFF00_0000, "fuzz-dh") else {
        panic!("DesktopHost::new failed");
    };
    let mut rng = SplitMix64(0xDEAD_BEEF_F055_0012);
    let dims = [0u32, 1, 16, 64, 3_840, 3_841, u32::MAX];
    let sizes = [-10.0f32, 0.0, 12.5, 1e9, f32::NAN, f32::INFINITY];

    for i in 0..64usize {
        let w = dims[rng.next_usize(dims.len())];
        let h = dims[rng.next_usize(dims.len())];
        let _ = host.resize(w, h);
        let (cur_w, cur_h) = host.dimensions();
        assert!((1..=3_840).contains(&cur_w));
        assert!((1..=2_160).contains(&cur_h));

        let root_label = rng.next_adversarial_text(24);
        let label_a = rng.next_adversarial_text(28);
        let label_b = rng.next_adversarial_text(28);
        let nodes = [
            (0, A11yRole::Button, label_a.as_str()),
            (ROOT_NODE_ID, A11yRole::Window, label_b.as_str()),
            (2, A11yRole::TextInput, label_a.as_str()),
            (2, A11yRole::Button, label_b.as_str()),
            (3, A11yRole::SafetyBanner, label_b.as_str()),
        ];
        let update = host.build_accesskit_tree(&root_label, i % 2 == 0, &nodes);
        assert!(update.nodes.len() <= MAX_A11Y_NODES + 1);
        let mut seen = BTreeSet::new();
        for (id, node) in &update.nodes {
            assert!(seen.insert(id.0), "duplicate AccessKit NodeId {}", id.0);
            if let Some(label) = node.label() {
                assert!(label.len() <= DH_MAX_LABEL_BYTES);
                assert!(!label.chars().any(|c| {
                    c.is_control()
                        || matches!(
                            c,
                            '\u{200B}'..='\u{200F}'
                                | '\u{2028}'..='\u{202E}'
                                | '\u{2066}'..='\u{2069}'
                                | '\u{FEFF}'
                                | '\u{E0000}'..='\u{E007F}'
                        )
                }));
            }
        }

        let size = sizes[rng.next_usize(sizes.len())];
        let _ = host.shape_text_run(&label_a, size);
        assert!(host.shaper().len() <= MAX_SHAPED_CACHE_ENTRIES);
    }
}

#[test]
fn fuzz_smoke_m2_controls_aria_mirror_and_cell_backend() {
    use std::collections::BTreeSet;

    use pn_core::{
        AriaMirrorBuilder, KeyModifiers, PointerButton, WidgetEvent, WidgetId, WidgetKey,
    };
    use pn_render::DisplayListCellBackend;
    use pn_sbc::build_theme_palette;
    use pn_web::{MAX_ARIA_MIRROR_NODES, WebDomBridge, validate_no_inline_style_attr};
    use pn_widgets::{
        ActionItem, ActionList, ActionListOrientation, HitMap, PaintContext, RenderContext,
        SplitTabStrip, SurfaceProfile, TabItem, TextField,
    };

    let mut rng = SplitMix64(0x51A0_0012_0000_0012);
    let palette = build_theme_palette(SbcThemeId::PrangriDark);
    let Ok(mut cell) = DisplayListCellBackend::new(40, 12, palette) else {
        panic!("DisplayListCellBackend::new failed");
    };
    let mut dom = WebDomBridge::new();
    let overlays = OverlayDispatcher::new();
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);

    let mut field = TextField::new(WidgetId(101), "Filter", "Type", 64);
    let mut actions = ActionList::new(
        WidgetId(102),
        "Actions",
        vec![ActionItem::new(201, "Apply"), ActionItem::new(202, "Reset")],
        ActionListOrientation::Vertical,
    );
    let mut strip = SplitTabStrip::new(
        WidgetId(u64::MAX),
        "Views",
        vec![TabItem::new(301, "Code"), TabItem::new(302, "Diff")],
        FlexDirection::Column,
        5_000,
        6,
    );

    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(-50, -20, 400, 180),
        Rect::new(10, 10, u32::MAX, u32::MAX),
        Rect::new(i32::MAX - 4, i32::MAX - 4, 200, 100),
    ];

    for i in 0..128usize {
        let adv = rng.next_adversarial_text(24);
        let ev = match i % 6 {
            0 => WidgetEvent::FocusChanged {
                focused: Some(WidgetId(101 + (i as u64 % 3))),
            },
            1 => WidgetEvent::Paste {
                text: adv.clone(),
                now_ms: i as u64,
            },
            2 => WidgetEvent::ImePreedit {
                text: adv.clone(),
                clauses: Vec::new(),
                cursor_byte: rng.next_usize(adv.len().saturating_add(4)),
            },
            3 => WidgetEvent::Key {
                key: WidgetKey::Enter,
                modifiers: KeyModifiers::none(),
                now_ms: i as u64,
            },
            4 => WidgetEvent::PointerDown {
                x: rng.next_u64() as i32,
                y: rng.next_u64() as i32,
                button: PointerButton::Primary,
                now_ms: i as u64,
            },
            _ => WidgetEvent::ImeCommit {
                text: adv.clone(),
                now_ms: i as u64,
            },
        };
        let _ = field.handle_event(&ev);
        let _ = actions.handle_event(&ev);
        let _ = strip.handle_event(&ev);

        let bounds = rects[rng.next_usize(rects.len())];
        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::new();
        let mut shaped_runs = Vec::new();
        let mut hit_map = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        {
            let mut ctx = PaintContext::new(
                &mut list,
                &mut glyph_buf,
                &mut shaped_runs,
                &mut hit_map,
                Some(&mut aria),
                &render,
            );
            let _ = field.paint(&mut ctx, bounds);
            let _ = actions.paint(&mut ctx, bounds);
            let _ = strip.paint(&mut ctx, bounds);
            let _ = ctx.finalize();
        }
        let mut snap = aria.finish();
        // Inject duplicate ID and dangling focus ID on alternating iterations.
        if i % 2 == 0 {
            if let Some(first) = snap.nodes.first().cloned() {
                snap.nodes.push(first);
            }
            snap.focus_node_id = Some(999_999_999);
        }
        let _ = dom.sync_aria_mirror(&snap, &overlays);
        assert!(dom.mirror_nodes().len() <= MAX_ARIA_MIRROR_NODES);
        let mut ids = BTreeSet::new();
        for node in dom.mirror_nodes() {
            assert!(ids.insert(node.id), "duplicate ARIA mirror id {}", node.id);
        }
        let html = dom.render_aria_mirror_html();
        assert!(
            validate_no_inline_style_attr(&html),
            "ARIA mirror HTML failed inline style validation"
        );

        let _ = list.push(
            RenderBand::Chrome,
            DisplayOp::HairlineRule {
                x0: i32::MIN,
                y0: (i % 12) as i32 * 16,
                x1: i32::MAX,
                y1: (i % 12) as i32 * 16,
                color_argb: 0xFFFF_FFFF,
            },
        );
        cell.set_glyph_buffer(adv.clone());
        cell.register_shaped_run(i as u64 % 32, adv);
        if list.finalize().is_ok() {
            let _ = cell.submit_frame(&list, &[]);
        }
        assert_eq!(cell.vector_tile_bytes(), 0);
    }
}

#[test]
fn fuzz_smoke_sbc_c1_clipboard_html_and_workbench_bounds() {
    use pn_platform::KeyChord;
    use pn_sbc::{KeyEvent, PaneId, PlaneCaps, SbcHost, SbcViewModel};
    use pn_shell::MAX_WORKBENCH_PANE_TEXT_BYTES;

    let mut rng = SplitMix64(0xC1A5_C10B_0012_0012);
    let c1_samples = [
        "\u{009B}A",
        "\u{009B}31m",
        "\u{009D}0;evil\x07",
        "\u{009D}0;evil\u{009C}",
        "\u{0090}dcs_body\u{009C}",
        "\u{0098}sos_body\u{009C}",
        "\u{009E}pm_body\u{009C}",
        "\u{009F}apc_body\u{009C}",
        "\u{008F}P",
        "\u{009D}unterminated_evil",
    ];
    for i in 0..128usize {
        let sample = c1_samples[rng.next_usize(c1_samples.len())];
        let payload = format!("{sample}ok");
        let keys = decode_ansi_keys(payload.as_bytes());
        for ev in keys {
            if let KeyEvent::Char(ch) = ev {
                assert!(!ch.is_control(), "leaked control char U+{:04X}", ch as u32);
                assert!(
                    !matches!(ch, '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{E0000}'..='\u{E007F}'),
                    "leaked invisible char U+{:04X}",
                    ch as u32
                );
            }
        }
        let html = match i % 4 {
            0 => "<div title=\"1 > 2\">ok</div>",
            1 => "<script data-x=\"</script>\">alert(1)</script>safe",
            2 => "<style title=\"</style>\">body{}</style>ok",
            _ => "<svg data-x=\"</svg>\"><text>hidden</text></svg>end",
        };
        let sanitized = quarantine_clipboard(ClipboardPayload::Html(html.as_bytes().to_vec()));
        if let Ok(SanitizedClipboard::Text(out)) = sanitized {
            assert!(!out.contains("alert(1)"));
            assert!(!out.contains("hidden"));
        }
    }

    let Ok(mut sbc) = SbcHost::new(
        320,
        160,
        PlaneCaps::new(true, true),
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        panic!("SbcHost::new failed");
    };
    let long_line = "z".repeat(SbcHost::MAX_LINE_CHARS + 32);
    let mut vm = SbcViewModel::sample_ide(SbcThemeId::PrangriDark, false);
    vm.editor = (0..(SbcHost::MAX_EDITOR_LINES + 16))
        .map(|_| format!("x\u{2028}\u{00AD}\u{3164}{long_line}"))
        .collect();
    assert!(sbc.apply_view_model(&vm).is_ok());
    let _ = sbc.flush_to_idle();

    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        panic!("PrangriWorkbench::new failed");
    };
    wb.set_pane_text(
        PaneId::Editor,
        "a".repeat(MAX_WORKBENCH_PANE_TEXT_BYTES + 128),
    );
    assert_eq!(
        wb.handle_key_chord(KeyChord::plain(KeyEvent::Char('\u{202E}')), 1),
        None
    );
    assert_eq!(
        wb.handle_clipboard(ClipboardPayload::PlainText(b"overflow".to_vec()), 2),
        Ok(false)
    );
    let rep = wb.step_frame(16_667);
    assert!(rep.is_ok());
    assert_eq!(rep.map(|r| r.frame_arena_used_after_reset), Ok(0));
}

#[test]
fn fuzz_smoke_layout_zero_width_signal_caps_and_rollback_sanitizer() {
    use pn_core::is_unsafe_ui_char;
    use pn_ffi::rollback::{GuiBackend, RuntimeBackend};
    use pn_layout::{
        HeightIndex, LineRenderPath, MAX_HEIGHT_INDEX_LINES, MAX_SIGNAL_EDGES_PER_NODE, OwnerId,
        SignalError, SignalGraph, display_cell_width, wrap_line_cells,
    };

    // 1. Invisible, filler, line/paragraph separator, and Unicode Tag characters in pn-layout.
    let invisibles = [
        '\u{00AD}',
        '\u{034F}',
        '\u{061C}',
        '\u{115F}',
        '\u{1160}',
        '\u{17B4}',
        '\u{17B5}',
        '\u{180E}',
        '\u{200B}',
        '\u{200F}',
        '\u{2028}',
        '\u{2029}',
        '\u{202E}',
        '\u{2060}',
        '\u{2066}',
        '\u{2069}',
        '\u{3164}',
        '\u{FEFF}',
        '\u{FFA0}',
        '\u{E0000}',
        '\u{E0041}',
        '\u{E007F}',
    ];
    for ch in invisibles {
        assert!(is_unsafe_ui_char(ch), "expected unsafe U+{:04X}", ch as u32);
        let s = format!("a{ch}b");
        assert_eq!(
            classify_line(&s),
            LineRenderPath::ShapedComplex,
            "U+{:04X} must promote off MonospaceGlyphGrid",
            ch as u32
        );
        assert_eq!(
            display_cell_width(ch),
            0,
            "U+{:04X} must contribute zero cells",
            ch as u32
        );
        let wrapped = wrap_line_cells(&s, 4);
        assert_eq!(wrapped.len(), 1);
    }

    // 2. HeightIndex caps overly large line slices at MAX_HEIGHT_INDEX_LINES without panicking.
    let big_heights = vec![16u32; MAX_HEIGHT_INDEX_LINES + 16];
    let idx = HeightIndex::from_line_heights(&big_heights);
    assert_eq!(idx.line_count(), MAX_HEIGHT_INDEX_LINES);

    // 3. SignalGraph enforces MAX_SIGNAL_EDGES_PER_NODE atomically without orphaning nodes.
    let mut graph = SignalGraph::new();
    let owner = OwnerId(1);
    let mut deps = Vec::with_capacity(MAX_SIGNAL_EDGES_PER_NODE + 1);
    for i in 0..=MAX_SIGNAL_EDGES_PER_NODE {
        let Ok(sig) = graph.create_signal(owner, i as u64) else {
            panic!("create_signal failed at {i}");
        };
        deps.push(sig);
    }
    let nodes_before = graph.len();
    let err = graph.create_derived(owner, &deps);
    assert_eq!(
        err,
        Err(SignalError::CapacityExceeded {
            max: MAX_SIGNAL_EDGES_PER_NODE
        })
    );
    assert_eq!(
        graph.len(),
        nodes_before,
        "failed create_derived must not orphan a node"
    );

    let Ok(exact) = graph.create_derived(owner, &deps[..MAX_SIGNAL_EDGES_PER_NODE]) else {
        panic!("expected exact MAX_SIGNAL_EDGES_PER_NODE derived signal to succeed");
    };
    assert_eq!(
        graph.add_dependency(exact, deps[MAX_SIGNAL_EDGES_PER_NODE]),
        Err(SignalError::CapacityExceeded {
            max: MAX_SIGNAL_EDGES_PER_NODE
        })
    );

    // 4. RuntimeBackend::parse and GuiBackend::parse strip every unsafe UI char.
    for ch in invisibles {
        let raw = format!("bad{ch}val");
        let Err(core_err) = RuntimeBackend::parse(&raw) else {
            panic!("expected core backend error for U+{:04X}", ch as u32);
        };
        let Err(gui_err) = GuiBackend::parse(&raw) else {
            panic!("expected gui backend error for U+{:04X}", ch as u32);
        };
        for rendered in [core_err.to_string(), gui_err.to_string()] {
            assert!(
                !rendered.contains(ch),
                "rollback error leaked U+{:04X}: {rendered:?}",
                ch as u32
            );
            assert!(
                rendered.contains("'badval'"),
                "rollback error mangled safe text for U+{:04X}: {rendered:?}",
                ch as u32
            );
        }
    }
}

#[test]
fn fuzz_smoke_wire_v1_sdf_aa_and_m3b_batch2_widgets() {
    use pn_core::{KeyModifiers, WidgetEvent, WidgetId, WidgetKey};
    use pn_render::RgbaSurface;
    use pn_render::sdf::{
        blend_fill_and_border_pixel, evaluate_shadow_coverage, rounded_rect_sdf_q8,
    };
    use pn_web::wire::{
        MAX_WIRE_CLIP_DEPTH, TAG_CLIP_POP, TAG_CLIP_PUSH, TAG_IME_UNDERLINE, WIRE_HEADER_BYTES,
        WIRE_MAGIC, WIRE_VERSION, WireError, encode_wire_v1, validate_wire_v1,
    };
    use pn_widgets::{
        AccordionGroup, AccordionSection, ActionItem, BreadcrumbSegment, BreadcrumbTrail,
        DataTable, DialogSheet, HitMap, MAX_PROGRESS_BPS, MAX_SPARKLINE_SAMPLES, PaintContext,
        ProgressMeter, RenderContext, SortOrder, SurfaceProfile, TableColumn, TableRow,
    };

    // 1. DisplayListWireV1 validation over explicit vectors and deterministic byte corruptions.
    let make_wire = |flags: u16, op_count: u32, ops: &[u8], slab: &[u8]| -> Vec<u8> {
        let mut out = Vec::with_capacity(WIRE_HEADER_BYTES + ops.len() + slab.len());
        out.extend_from_slice(&WIRE_MAGIC);
        out.extend_from_slice(&WIRE_VERSION.to_le_bytes());
        out.extend_from_slice(&flags.to_le_bytes());
        out.extend_from_slice(&op_count.to_le_bytes());
        out.extend_from_slice(&((WIRE_HEADER_BYTES + ops.len()) as u32).to_le_bytes());
        out.extend_from_slice(&(slab.len() as u32).to_le_bytes());
        out.extend_from_slice(ops);
        out.extend_from_slice(slab);
        out
    };

    assert_eq!(
        validate_wire_v1(&make_wire(1, 0, &[], &[])),
        Err(WireError::UnsupportedFlags(1))
    );
    let mut trailing = make_wire(0, 0, &[], b"ok");
    trailing.push(0xFF);
    assert_eq!(validate_wire_v1(&trailing), Err(WireError::InvalidTextSlab));

    assert_eq!(
        validate_wire_v1(&make_wire(0, 1, &[TAG_CLIP_POP], &[])),
        Err(WireError::UnbalancedClipStack)
    );
    let mut clip_push = vec![TAG_CLIP_PUSH];
    clip_push.extend_from_slice(&[0u8; 20]);
    assert_eq!(
        validate_wire_v1(&make_wire(0, 1, &clip_push, &[])),
        Err(WireError::UnbalancedClipStack)
    );
    let mut too_deep = Vec::new();
    for _ in 0..=MAX_WIRE_CLIP_DEPTH {
        too_deep.extend_from_slice(&clip_push);
    }
    too_deep.extend(std::iter::repeat_n(TAG_CLIP_POP, MAX_WIRE_CLIP_DEPTH + 1));
    assert_eq!(
        validate_wire_v1(&make_wire(
            0,
            ((MAX_WIRE_CLIP_DEPTH + 1) * 2) as u32,
            &too_deep,
            &[]
        )),
        Err(WireError::UnbalancedClipStack)
    );

    let mut bad_ime = vec![TAG_IME_UNDERLINE];
    bad_ime.extend_from_slice(&[0u8; 16]);
    bad_ime.push(2);
    bad_ime.extend_from_slice(&[1, 0, 0]);
    assert_eq!(
        validate_wire_v1(&make_wire(0, 1, &bad_ime, &[])),
        Err(WireError::InvalidPayload { index: 0 })
    );

    // Valid encoded wire round-trips and mutating arbitrary bytes never panics.
    let Ok(mut canvas) = pn_web::Canvas2dBackend::new(640, 360) else {
        panic!("Canvas2dBackend::new failed");
    };
    canvas.set_glyph_buffer("hello · 😀");
    let mut list = SrxDisplayList::new();
    let _ = list.push(
        RenderBand::Chrome,
        DisplayOp::ClipPush {
            rect: Rect::new(0, 0, 320, 180),
            radius_px: 8,
        },
    );
    let _ = list.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: Rect::new(4, 4, 120, 16),
            cols: 12,
            rows: 1,
            cell_w: 8,
            cell_h: 16,
            fg_argb: 0xFFFF_FFFF,
            bg_argb: 0,
            glyph_offset: 0,
            glyph_len: "hello · 😀".len() as u32,
        },
    );
    let _ = list.push(RenderBand::Chrome, DisplayOp::ClipPop);
    assert!(
        canvas
            .submit_frame(&list, &[Rect::new(0, 0, 640, 360)])
            .is_ok()
    );
    let mut encoded = Vec::new();
    assert_eq!(encode_wire_v1(&canvas, &mut encoded), Ok(()));
    assert!(validate_wire_v1(&encoded).is_ok());

    let mut state = 0x5EED_F00D_u64;
    for _ in 0..ITERS_PER_BOUNDARY {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let idx = (state as usize) % encoded.len();
        let mut mutated = encoded.clone();
        mutated[idx] ^= ((state >> 32) as u8).max(1);
        let _ = validate_wire_v1(&mutated);
    }

    // 2. SDF AA functions handle extreme coordinates without overflow or panic.
    let Ok(mut surf) = RgbaSurface::new(16, 16) else {
        panic!("RgbaSurface::new failed");
    };
    let extreme_rects = [
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(i32::MAX, i32::MAX, u32::MAX, u32::MAX),
        Rect::new(0, 0, 0, 0),
        Rect::new(-100, -100, 50, 50),
    ];
    for rect in extreme_rects {
        for (px, py) in [(i32::MIN, i32::MAX), (0, 0), (8, 8), (i32::MAX, i32::MIN)] {
            let _ = rounded_rect_sdf_q8(px, py, rect, u16::MAX);
            let _ = evaluate_shadow_coverage(px, py, rect, u16::MAX, u16::MAX, u16::MAX, true);
            let _ = blend_fill_and_border_pixel(
                &mut surf,
                px,
                py,
                rect,
                u16::MAX,
                0x8011_2233,
                u16::MAX,
                0xFFFF_0000,
                255,
                true,
            );
        }
    }

    // 3. M3B Batch 2 widgets across hostile sizes, invisibles, secrets, duplicates, and sorting.
    let evil = "tok=sk-1234567890abcdef\u{202E}\u{200B}\u{E0041}";
    let dlg = DialogSheet::new(
        WidgetId(201),
        evil,
        evil,
        vec![ActionItem::new(202, "OK")],
        true,
    );
    let _ = dlg.sheet_rect(
        Rect::new(0, 0, u32::MAX, u32::MAX),
        SurfaceProfile::MobileTablet,
    );
    let _ = dlg.sheet_rect(Rect::new(0, 0, 0, 0), SurfaceProfile::Desktop);

    let mut meter = ProgressMeter::new(WidgetId(203), evil, u16::MAX);
    for i in 0..(MAX_SPARKLINE_SAMPLES + 10) {
        meter.push_sample((i as u16).saturating_mul(1_000).min(MAX_PROGRESS_BPS));
    }
    let mut trail = BreadcrumbTrail::new(
        WidgetId(204),
        evil,
        vec![
            BreadcrumbSegment::new(1, "dup"),
            BreadcrumbSegment::new(2, "\u{202E}\u{200B}"),
            BreadcrumbSegment::new(3, "dup"),
        ],
    );
    let _ = trail.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(204)),
    });
    let _ = trail.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Right,
        modifiers: KeyModifiers::default(),
        now_ms: 1,
    });
    let accordion = AccordionGroup::new(
        WidgetId(205),
        evil,
        vec![AccordionSection::new(1, evil, evil, true)],
        false,
    );
    let mut table = DataTable::new(
        WidgetId(206),
        evil,
        vec![TableColumn::new(1, evil, 8)],
        vec![
            TableRow::new(1, vec!["Éclair".to_owned()]),
            TableRow::new(2, vec!["eclair".to_owned()]),
            TableRow::new(3, vec![evil.to_owned()]),
        ],
        16,
        64,
    );
    table.sort_by_column(0, SortOrder::Ascending);
    assert_eq!(table.display_order().len(), 3);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let mut wlist = SrxDisplayList::new();
    let mut wg = String::new();
    let mut ws = Vec::new();
    let mut wh = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut wlist, &mut wg, &mut ws, &mut wh, None, &render);
        assert!(meter.paint(&mut ctx, Rect::new(0, 0, 12, 48)).is_ok());
        assert!(trail.paint(&mut ctx, Rect::new(0, 50, 160, 24)).is_ok());
        assert!(accordion.paint(&mut ctx, Rect::new(0, 80, 120, 48)).is_ok());
        assert!(table.paint(&mut ctx, Rect::new(0, 130, 120, 64)).is_ok());
        assert!(dlg.paint(&mut ctx, Rect::new(0, 0, 160, 120)).is_ok());
    }
    assert!(!wg.contains("sk-1234567890abcdef"));
    assert!(!wg.contains('\u{202E}'));
    assert!(!wg.contains('\u{200B}'));
    assert!(!wg.contains("[]"));
}

#[test]
fn hostile_m3b_batch3_widgets_enforce_bounds_sanitization_and_seal() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        ChipGroup, ChipItem, ContextMenu, HitMap, LogEntry, LogLevel, LogStreamViewer, MAX_CHIPS,
        MAX_LOG_ENTRIES, MAX_MENU_ITEMS, MAX_SHORTCUT_ENTRIES, MenuItem, NumericStepper,
        PaintContext, RenderContext, ShortcutEntry, ShortcutHelpSheet, SurfaceMetrics,
        SurfaceProfile,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let stepper =
        NumericStepper::new(WidgetId(301), evil, i64::MAX, i64::MIN, 0, i64::MAX).with_unit(evil);
    let chips = ChipGroup::new(
        WidgetId(302),
        evil,
        (0..(MAX_CHIPS + 20))
            .map(|i| {
                ChipItem::new(
                    i as u64 + 1,
                    if i % 3 == 0 { "\u{202E}\u{200B}" } else { evil },
                )
                .with_removable(true)
            })
            .collect(),
        true,
    );
    assert_eq!(chips.chips().len(), MAX_CHIPS);

    let mut menu_items = Vec::with_capacity(MAX_MENU_ITEMS + 20);
    for i in 0..(MAX_MENU_ITEMS + 20) {
        if i % 5 == 0 {
            menu_items.push(MenuItem::separator(i as u64 + 1));
        } else {
            menu_items.push(MenuItem::action(i as u64 + 1, evil).with_shortcut("\u{202E}\u{200B}"));
        }
    }
    let menu = ContextMenu::new(WidgetId(303), evil, menu_items, i32::MAX, i32::MIN, true);
    assert_eq!(menu.items().len(), MAX_MENU_ITEMS);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark);
    let _ = menu.menu_rect(Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX), &metrics);
    let _ = menu.menu_rect(Rect::new(0, 0, 0, 0), &metrics);

    let mut logs = LogStreamViewer::new(WidgetId(304), evil, 16, 64);
    for i in 0..(MAX_LOG_ENTRIES + 50) {
        logs.push_entry(LogEntry::new(
            i as u64,
            i as u64,
            LogLevel::Warn,
            evil,
            evil,
        ));
    }
    assert_eq!(logs.entries().len(), MAX_LOG_ENTRIES);

    let sheet = ShortcutHelpSheet::new(
        WidgetId(305),
        evil,
        (0..(MAX_SHORTCUT_ENTRIES + 20))
            .map(|i| ShortcutEntry::new(i as u64 + 1, evil, evil, evil))
            .collect(),
        16,
        64,
        true,
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(0, 0, 3, 3),
        Rect::new(0, 0, 12, 12),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(0, 0, u32::MAX, 24),
        Rect::new(0, 0, 200, 120),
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
        assert!(stepper.paint(&mut ctx, rect).is_ok());
        assert!(chips.paint(&mut ctx, rect).is_ok());
        assert!(menu.paint(&mut ctx, rect).is_ok());
        assert!(logs.paint(&mut ctx, rect).is_ok());
        assert!(sheet.paint(&mut ctx, rect).is_ok());
    }
    let snap = aria.finish();
    for forbidden in [
        "sk-1234567890abcdef",
        "\x1b",
        "\u{202E}",
        "\u{200B}",
        "\u{206A}",
        "()",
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

    // Band 2 safety seal suppresses ContextMenu and ShortcutHelpSheet fail-closed.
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
        assert!(menu.paint(&mut ctx, Rect::new(0, 0, 200, 120)).is_ok());
        assert!(sheet.paint(&mut ctx, Rect::new(0, 0, 200, 120)).is_ok());
    }
    assert!(sealed.is_empty());
    assert!(saria.finish().nodes.is_empty());
}

#[test]
fn fuzz_smoke_m15_theme_pack_glyph_atlas_and_host_abi() {
    use core::ptr;

    use pn_core::theme::{PRANGRI_DARK, PRANGRI_LIGHT, PRANGRI_METRICS};
    use pn_core::theme_lut::{
        CvdKind, apca_lc_abs_q16, oklab_delta_e_q16, simulate_machado_oklab_q16,
    };
    use pn_core::theme_pack::{
        MAX_THEME_PACK_BYTES, THEME_PACK_HEADER_BYTES, ThemePackError, decode_theme_pack_v1,
        encode_theme_pack_v1,
    };
    use pn_core::{GlyphKey, GlyphMetrics};
    use pn_ffi::SRX_FFI_PANIC_STATUS;
    use pn_ffi::fault_ring::{
        FfiFaultKind, FfiFaultRing, LEAF_GLYPH, LEAF_PRESENT, MAX_FFI_LEAVES,
    };
    use pn_ffi::host_abi::{PnOsLeafVtableV1, invoke_host_callback, validate_vtable};
    use pn_render::glyph_atlas::{
        GLYPH_ATLAS_PAGE_DIM, GlyphAtlas, GlyphAtlasError, MAX_GLYPH_ATLAS_BYTES,
        MAX_GLYPH_ATLAS_PAGES,
    };

    // 1. ThemePackV1 roundtrip, explicit errors, and deterministic byte corruptions.
    let mut dark_buf = Vec::new();
    let Ok(dark_hdr) = encode_theme_pack_v1(&PRANGRI_DARK, &PRANGRI_METRICS, &mut dark_buf) else {
        panic!("PRANGRI_DARK must encode cleanly");
    };
    assert_eq!(dark_hdr.version, 1);
    assert!(decode_theme_pack_v1(&dark_buf).is_ok());

    let mut light_buf = Vec::new();
    let Ok(_) = encode_theme_pack_v1(&PRANGRI_LIGHT, &PRANGRI_METRICS, &mut light_buf) else {
        panic!("PRANGRI_LIGHT must encode cleanly");
    };
    assert!(decode_theme_pack_v1(&light_buf).is_ok());

    assert_eq!(
        decode_theme_pack_v1(&dark_buf[..THEME_PACK_HEADER_BYTES - 1]),
        Err(ThemePackError::TruncatedHeader)
    );
    let mut bad_magic = dark_buf.clone();
    bad_magic[0] ^= 0xFF;
    assert_eq!(
        decode_theme_pack_v1(&bad_magic),
        Err(ThemePackError::BadMagic)
    );

    let mut bad_ver = dark_buf.clone();
    bad_ver[4..6].copy_from_slice(&2u16.to_le_bytes());
    assert_eq!(
        decode_theme_pack_v1(&bad_ver),
        Err(ThemePackError::UnsupportedVersion(2))
    );

    let mut bad_flags = dark_buf.clone();
    bad_flags[6..8].copy_from_slice(&1u16.to_le_bytes());
    assert_eq!(
        decode_theme_pack_v1(&bad_flags),
        Err(ThemePackError::UnsupportedFlags(1))
    );

    let mut bad_sum = dark_buf.clone();
    let last_idx = bad_sum.len() - 1;
    bad_sum[last_idx] ^= 0x01;
    assert_eq!(
        decode_theme_pack_v1(&bad_sum),
        Err(ThemePackError::ChecksumMismatch)
    );

    let oversized = vec![0u8; MAX_THEME_PACK_BYTES + 1];
    assert!(matches!(
        decode_theme_pack_v1(&oversized),
        Err(ThemePackError::CapacityExceeded { .. })
    ));

    let mut state = 0xD15E_A5E5_u64;
    for _ in 0..ITERS_PER_BOUNDARY {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let mut mutated = dark_buf.clone();
        let idx = (state as usize) % mutated.len();
        mutated[idx] ^= ((state >> 32) as u8).max(1);
        let _ = decode_theme_pack_v1(&mutated);

        let rlen = ((state >> 48) as usize) % 256;
        let mut rand_buf = vec![0u8; rlen];
        for b in &mut rand_buf {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            *b = (state >> 56) as u8;
        }
        let _ = decode_theme_pack_v1(&rand_buf);
    }

    // 2. GlyphAtlas zero-page disable, oversized rejection, pinned page 0, and LRU cap.
    let mut disabled = GlyphAtlas::new(0);
    let key_bang = GlyphKey {
        codepoint: u32::from(b'!'),
        font_role: 0,
        px_size_q4: 16 * 16,
        scale_q8: 256,
    };
    let m_small = GlyphMetrics {
        width: 8,
        height: 16,
        bearing_x: 0,
        bearing_y: 16,
        advance_q8: 8 * 256,
    };
    assert_eq!(disabled.allocated_bytes(), 0);
    assert_eq!(
        disabled.insert(key_bang, m_small, &[0xFF; 128], true),
        Err(GlyphAtlasError::Disabled)
    );

    let mut atlas = GlyphAtlas::new(MAX_GLYPH_ATLAS_PAGES);
    let m_huge = GlyphMetrics {
        width: GLYPH_ATLAS_PAGE_DIM + 1,
        height: 8,
        bearing_x: 0,
        bearing_y: 8,
        advance_q8: 0,
    };
    assert!(matches!(
        atlas.insert(key_bang, m_huge, &[], false),
        Err(GlyphAtlasError::OversizedGlyph { .. })
    ));
    assert!(matches!(
        atlas.insert(key_bang, m_small, &[0u8; 4], true),
        Err(GlyphAtlasError::BitmapLenMismatch { .. })
    ));
    assert!(atlas.insert(key_bang, m_small, &[0xAA; 128], true).is_ok());

    let m_big = GlyphMetrics {
        width: 256,
        height: 256,
        bearing_x: 0,
        bearing_y: 256,
        advance_q8: 0,
    };
    let big_bitmap = vec![0x77u8; 256 * 256];
    for cp in 0x4E00u32..0x4E14u32 {
        atlas.advance_epoch();
        let key = GlyphKey {
            codepoint: cp,
            font_role: 1,
            px_size_q4: 24 * 16,
            scale_q8: 256,
        };
        let _ = atlas.insert(key, m_big, &big_bitmap, false);
        assert!(atlas.allocated_bytes() <= MAX_GLYPH_ATLAS_BYTES);
    }
    assert!(atlas.get(key_bang).is_some());

    // 3. FfiFaultRing sticky first-fault, clock regression, OOB fail-closed, and host_abi.
    assert_eq!(FfiFaultRing::ring_byte_size(), 2_048);
    let mut ring = FfiFaultRing::new();
    let _ = ring.record(LEAF_GLYPH, FfiFaultKind::HostError, 11, 22, 1_000);
    for i in 1..256u64 {
        let _ = ring.record(
            LEAF_PRESENT,
            FfiFaultKind::Timeout,
            i as u32,
            0,
            1_000 + i.wrapping_mul(10_000),
        );
    }
    assert_eq!(ring.total_faults(), 256);
    let Some(first) = ring.first_fault() else {
        panic!("first_fault must stay sticky across 256 wraparound records");
    };
    assert_eq!(first.seq, 1);
    assert_eq!(first.leaf_id, LEAF_GLYPH);
    assert!(ring.is_breaker_open(MAX_FFI_LEAVES as u32));

    let mut reg_ring = FfiFaultRing::new();
    assert!(!reg_ring.record(LEAF_GLYPH, FfiFaultKind::HostError, 1, 0, 5_000));
    assert!(!reg_ring.record(LEAF_GLYPH, FfiFaultKind::HostError, 2, 0, 6_000));
    assert!(!reg_ring.record(LEAF_GLYPH, FfiFaultKind::HostError, 3, 0, 1_000));
    assert!(!reg_ring.is_breaker_open(LEAF_GLYPH));

    let mut bad_ver = PnOsLeafVtableV1::empty(ptr::null_mut());
    bad_ver.abi_version = 42;
    assert_eq!(
        validate_vtable(&bad_ver, &mut reg_ring, 7_000),
        Err(FfiFaultKind::AbiMismatch)
    );
    let mut bad_size = PnOsLeafVtableV1::empty(ptr::null_mut());
    bad_size.struct_size = 4;
    assert_eq!(
        validate_vtable(&bad_size, &mut reg_ring, 7_001),
        Err(FfiFaultKind::AbiMismatch)
    );
    let panic_status = invoke_host_callback(&mut reg_ring, LEAF_PRESENT, 7_002, || {
        panic!("m15 synthetic host callback panic");
    });
    assert_eq!(panic_status, SRX_FFI_PANIC_STATUS);

    // 4. Q16.16 theme_lut corner and random RGB pairs never panic or overflow.
    let corners = [
        0xFF00_0000u32,
        0xFFFF_FFFF,
        0xFFFF_0000,
        0xFF00_FF00,
        0xFF00_00FF,
    ];
    for &a in &corners {
        for &b in &corners {
            let _ = apca_lc_abs_q16(a, b);
            for kind in [CvdKind::Protan, CvdKind::Deutan, CvdKind::Tritan] {
                let la = simulate_machado_oklab_q16(a, kind);
                let lb = simulate_machado_oklab_q16(b, kind);
                let _ = oklab_delta_e_q16(la, lb);
            }
        }
    }
    for _ in 0..ITERS_PER_BOUNDARY {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let fg = 0xFF00_0000 | ((state as u32) & 0x00FF_FFFF);
        let bg = 0xFF00_0000 | (((state >> 24) as u32) & 0x00FF_FFFF);
        let _ = apca_lc_abs_q16(fg, bg);
        let lf = simulate_machado_oklab_q16(fg, CvdKind::Deutan);
        let lb = simulate_machado_oklab_q16(bg, CvdKind::Deutan);
        let _ = oklab_delta_e_q16(lf, lb);
    }
}

#[test]
fn hostile_m3b_batch4_widgets_enforce_bounds_and_sanitization() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        AlertBanner, HitMap, MAX_INSPECTOR_ROWS, MAX_RADIO_OPTIONS, PaginationBar, PaintContext,
        PropertyEntry, PropertyInspector, RadioGroup, RadioOption, RadioOrientation, RangeSlider,
        RenderContext, SurfaceProfile, ToastSeverity,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let slider = RangeSlider::range(
        WidgetId(401),
        evil,
        i64::MAX,
        i64::MIN,
        0,
        i64::MAX,
        i64::MIN,
    )
    .with_unit(evil);
    let radios = RadioGroup::new(
        WidgetId(402),
        evil,
        (0..(MAX_RADIO_OPTIONS + 12))
            .map(|i| RadioOption::new(i as u64 + 1, if i % 2 == 0 { "\u{202E}" } else { evil }))
            .collect(),
        RadioOrientation::Horizontal,
    );
    assert_eq!(radios.options().len(), MAX_RADIO_OPTIONS);
    let pager = PaginationBar::new(WidgetId(403), evil, u32::MAX, u32::MAX);
    let insp = PropertyInspector::new(
        WidgetId(404),
        evil,
        (0..(MAX_INSPECTOR_ROWS + 20))
            .map(|i| PropertyEntry::new(i as u64 + 1, evil, evil, evil))
            .collect(),
        16,
        64,
    );
    assert_eq!(insp.entries().len(), MAX_INSPECTOR_ROWS);
    let banner = AlertBanner::new(WidgetId(405), ToastSeverity::Fail, evil, evil)
        .with_action_label("\u{202E}\u{200B}")
        .with_dismissible(true);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(0, 0, 3, 3),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(0, 0, u32::MAX, 24),
        Rect::new(0, 0, 260, 80),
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
        assert!(radios.paint(&mut ctx, rect).is_ok());
        assert!(pager.paint(&mut ctx, rect).is_ok());
        assert!(insp.paint(&mut ctx, rect).is_ok());
        assert!(banner.paint(&mut ctx, rect).is_ok());
    }
    let snap = aria.finish();
    for forbidden in [
        "sk-1234567890abcdef",
        "\x1b",
        "\u{202E}",
        "\u{200B}",
        "\u{206A}",
        "[]",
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
}

#[test]
fn hostile_m3b_batch5_widgets_enforce_bounds_sanitization_and_seal() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        ActionItem, Combobox, HitMap, KpiStatCard, MAX_COMBOBOX_OPTIONS, MAX_SEGMENTS,
        MAX_STAT_SAMPLES, MAX_TEXT_AREA_LINES, PaintContext, RenderContext, SegmentItem,
        SegmentedControl, SurfaceProfile, TextArea, ToastSeverity, TooltipPopover,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let many_lines: String = (0..(MAX_TEXT_AREA_LINES + 10))
        .map(|_| format!("{evil}\n"))
        .collect();
    let area = TextArea::new(WidgetId(501), evil, evil, 16, 64).with_text(&many_lines);
    assert!(area.line_count() <= MAX_TEXT_AREA_LINES);

    let mut combo = Combobox::new(
        WidgetId(502),
        evil,
        evil,
        (0..(MAX_COMBOBOX_OPTIONS + 20))
            .map(|i| ActionItem::new(i as u64 + 1, evil))
            .collect(),
    );
    combo.open();

    let seg = SegmentedControl::new(
        WidgetId(503),
        evil,
        (0..(MAX_SEGMENTS + 8))
            .map(|i| SegmentItem::new(i as u64 + 1, evil))
            .collect(),
    );
    assert_eq!(seg.items().len(), MAX_SEGMENTS);

    let tip = TooltipPopover::new(WidgetId(504), evil, evil, i32::MAX, i32::MIN, true);
    let mut card = KpiStatCard::new(WidgetId(505), evil, evil, ToastSeverity::Warn)
        .with_unit(evil)
        .with_delta_bps(i32::MAX);
    for i in 0..(MAX_STAT_SAMPLES + 10) {
        card.push_sample((i as u16).saturating_mul(1_000));
    }

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(0, 0, 3, 3),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(0, 0, u32::MAX, 24),
        Rect::new(0, 0, 260, 96),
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
        assert!(area.paint(&mut ctx, rect).is_ok());
        assert!(combo.paint(&mut ctx, rect).is_ok());
        assert!(seg.paint(&mut ctx, rect).is_ok());
        assert!(tip.paint(&mut ctx, rect).is_ok());
        assert!(card.paint(&mut ctx, rect).is_ok());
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

    // Safety seal suppresses TooltipPopover and Combobox dropdown options.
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
        assert!(tip.paint(&mut ctx, Rect::new(0, 0, 200, 100)).is_ok());
        assert!(combo.paint(&mut ctx, Rect::new(0, 0, 200, 100)).is_ok());
    }
    assert!(
        !saria
            .finish()
            .nodes
            .iter()
            .any(|n| n.id == 504 || n.role == pn_core::A11yRole::Option)
    );
}

#[test]
fn hostile_m3b_batch6_widgets_enforce_bounds_and_sanitization() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_layout::FlexDirection;
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        EmptyStateCard, HitMap, MAX_PANEL_LINES, MAX_TAB_PANELS, MAX_WIZARD_STEPS, PaintContext,
        RenderContext, SearchFilterBar, SplitDivider, StepperWizard, SurfaceProfile,
        TabPanelContainer, TabPanelPage, ToastSeverity, WizardStep,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let div = SplitDivider::new(WidgetId(601), evil, FlexDirection::Row, u16::MAX, u32::MAX);
    assert_eq!(div.ratio_bp(), 9_500);

    let pages: Vec<TabPanelPage> = (0..(MAX_TAB_PANELS + 4))
        .map(|i| {
            TabPanelPage::new(
                i as u64 + 1,
                evil,
                (0..(MAX_PANEL_LINES + 8))
                    .map(|_| evil.to_owned())
                    .collect(),
            )
        })
        .collect();
    let mut tabs = TabPanelContainer::new(WidgetId(602), evil, pages);
    assert_eq!(tabs.pages().len(), MAX_TAB_PANELS);
    assert_eq!(
        tabs.active_page().map(|p| p.lines.len()),
        Some(MAX_PANEL_LINES)
    );

    let steps: Vec<WizardStep> = (0..(MAX_WIZARD_STEPS + 4))
        .map(|i| WizardStep::new(i as u64 + 1, evil, evil))
        .collect();
    let wiz = StepperWizard::new(WidgetId(603), evil, steps);
    assert_eq!(wiz.steps().len(), MAX_WIZARD_STEPS);

    let search = SearchFilterBar::new(WidgetId(604), evil, evil)
        .with_query(evil)
        .with_matches(u32::MAX, 5);
    assert_eq!(search.match_index(), 5);

    let empty =
        EmptyStateCard::new(WidgetId(605), ToastSeverity::Fail, evil, evil).with_action(evil);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 0);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(0, 0, 3, 3),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(0, 0, u32::MAX, 24),
        Rect::new(0, 0, 260, 96),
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
        assert!(div.paint(&mut ctx, rect).is_ok());
        assert!(tabs.paint(&mut ctx, rect).is_ok());
        assert!(wiz.paint(&mut ctx, rect).is_ok());
        assert!(search.paint(&mut ctx, rect).is_ok());
        assert!(empty.paint(&mut ctx, rect).is_ok());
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
}

#[test]
fn fuzz_smoke_theme_pack_glyph_atlas_host_abi_and_optical_toml() {
    use core::ptr;
    use pn_core::theme::{PRANGRI_DARK, PRANGRI_METRICS};
    use pn_core::theme_pack::{
        THEME_PACK_HEADER_BYTES, ThemePackError, decode_theme_pack_v1, encode_theme_pack_v1,
        parse_theme_pack_header_v1,
    };
    use pn_core::{GlyphKey, GlyphMetrics};
    use pn_ffi::fault_ring::{FfiFaultKind, FfiFaultRing, LEAF_GLYPH};
    use pn_ffi::host_abi::{OsLeafBridgeV1, PnOsLeafVtableV1, validate_vtable};
    use pn_render::glyph_atlas::{
        GlyphAtlas, GlyphAtlasError, MAX_GLYPH_ATLAS_ENTRIES, MAX_GLYPH_ATLAS_PAGES,
    };
    use pn_shell::workbench::OpticalFrontierSheet;
    use pn_web::security::{OpticalQrFrameCollector, decode_optical_frontier_qr_frame};

    // 1. ThemePackV1 round-trip, header rejections, and deterministic byte corruptions.
    let mut pack = Vec::new();
    let Ok(_hdr) = encode_theme_pack_v1(&PRANGRI_DARK, &PRANGRI_METRICS, &mut pack) else {
        panic!("encode_theme_pack_v1 failed");
    };
    assert!(parse_theme_pack_header_v1(&pack).is_ok());
    assert!(decode_theme_pack_v1(&pack).is_ok());

    let mut bad_flags = pack.clone();
    bad_flags[6..8].copy_from_slice(&1u16.to_le_bytes());
    assert_eq!(
        parse_theme_pack_header_v1(&bad_flags),
        Err(ThemePackError::UnsupportedFlags(1))
    );
    let mut bad_ck = pack.clone();
    bad_ck[THEME_PACK_HEADER_BYTES] ^= 0x55;
    assert_eq!(
        decode_theme_pack_v1(&bad_ck),
        Err(ThemePackError::ChecksumMismatch)
    );
    let mut state = 0xD00D_CAFE_u64;
    for _ in 0..ITERS_PER_BOUNDARY {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let idx = (state as usize) % pack.len();
        let mut mutated = pack.clone();
        mutated[idx] ^= ((state >> 32) as u8).max(1);
        let _ = decode_theme_pack_v1(&mutated);
    }

    // 2. GlyphAtlas entry cap under zero-area flood and safety sigil pinning.
    let mut atlas = GlyphAtlas::new(MAX_GLYPH_ATLAS_PAGES);
    let key = |cp: u32| GlyphKey {
        codepoint: cp,
        font_role: 0,
        px_size_q4: 14 * 16,
        scale_q8: 256,
    };
    let gm = |w: u16, h: u16| GlyphMetrics {
        width: w,
        height: h,
        bearing_x: 0,
        bearing_y: 0,
        advance_q8: w.saturating_mul(256),
    };
    let small = vec![0xFFu8; 8 * 8];
    for ch in "[LOWHIGHBLKD]".chars() {
        assert!(
            atlas
                .insert(key(ch as u32), gm(8, 8), &small, false)
                .is_ok()
        );
    }
    assert_eq!(
        atlas.insert(key(0x9000), gm(1_024, 16), &[], false),
        Err(GlyphAtlasError::OversizedGlyph {
            width: 1_024,
            height: 16
        })
    );
    assert_eq!(
        atlas.insert(key(0x9001), gm(4, 4), &[0u8; 3], false),
        Err(GlyphAtlasError::BitmapLenMismatch {
            expected: 16,
            actual: 3
        })
    );
    for i in 0..(MAX_GLYPH_ATLAS_ENTRIES as u32 + 32) {
        let _ = atlas.insert(key(0x40_000 + i), gm(0, 0), &[], false);
        assert!(atlas.entry_count() <= MAX_GLYPH_ATLAS_ENTRIES);
    }
    for ch in "[LOWHIGHBLKD]".chars() {
        assert!(atlas.get(key(ch as u32)).is_some());
    }

    // 3. Safe host ABI validation and FfiFaultRing breaker tripping (zero unsafe).
    let mut ring = FfiFaultRing::new();
    let mut bad_vt = PnOsLeafVtableV1::empty(ptr::null_mut());
    bad_vt.abi_version = 42;
    assert_eq!(
        validate_vtable(&bad_vt, &mut ring, 1),
        Err(FfiFaultKind::AbiMismatch)
    );
    for t in [10u64, 20, 30] {
        let _ = ring.record(LEAF_GLYPH, FfiFaultKind::BufferTooSmall, 64, 16, t);
    }
    assert!(ring.is_breaker_open(LEAF_GLYPH));
    let good_vt = PnOsLeafVtableV1::empty(ptr::null_mut());
    assert!(OsLeafBridgeV1::new(good_vt, 50).is_ok());

    // 4. Base45 optical QR decoder + strict SyncFrontier waterline TOML parser.
    for bad_qr in [
        "SRX-FRONTIER-V1:1/1:ZZZ",
        "SRX-FRONTIER-V1:1/1:A",
        "SRX-FRONTIER-V1:0/1:BB8",
        "SRX-FRONTIER-V1:2/1:BB8",
        "SRX-FRONTIER-V1:1/9:BB8",
    ] {
        assert!(decode_optical_frontier_qr_frame(bad_qr).is_err());
    }
    let mut collector = OpticalQrFrameCollector::new();
    assert!(collector.take_reassembled_bytes().is_err());

    let head = "0123456789abcdef0123456789abcdef01234567";
    let blake = "ab".repeat(32);
    let base = format!(
        "version = 1\nworkspace_id = \"ws-fuzz\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1700000000\n"
    );
    assert!(OpticalFrontierSheet::from_waterline_toml(base.as_bytes(), 1, true, true).is_err());
    let plus = base.replacen("version = 1", "version = +1", 1);
    let bidi = format!("{base}# \u{202E}x\n");
    for bad in [plus.as_bytes(), bidi.as_bytes(), b"\x00", b"\xff\xfe"] {
        assert!(OpticalFrontierSheet::from_waterline_toml(bad, 1, false, true).is_err());
    }
}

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
        let _ = tag_in.try_push_tag(&format!("{evil}-{i}"));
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

#[test]
fn hostile_m3b_batch12_widgets_enforce_bounds_sanitization_and_unique_aria() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        BentoCard, BentoGrid, ComparisonMatrix, ComparisonRow, CtaBadge, GaugeMetric, GaugeTone,
        HitMap, IslandCtaCard, MAX_BENTO_CARDS, MAX_COMPARE_ROWS, MAX_CTA_BADGES,
        MAX_GAUGE_METRICS, MAX_PIPELINE_STAGES, PaintContext, PipelineFlowDiagram, PipelineStage,
        RadialGaugeStrip, RenderContext, SurfaceProfile,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let gauges = RadialGaugeStrip::new(
        WidgetId(u64::MAX),
        evil,
        (0..(MAX_GAUGE_METRICS + 6))
            .map(|i| GaugeMetric::new(i as u64, evil, evil, evil, u8::MAX, GaugeTone::Danger))
            .collect(),
    );
    assert_eq!(gauges.metrics().len(), MAX_GAUGE_METRICS);
    assert!(gauges.metrics().iter().all(|m| m.pct == 100));

    let matrix = ComparisonMatrix::new(
        WidgetId(u64::MAX),
        evil,
        evil,
        evil,
        (0..(MAX_COMPARE_ROWS + 6))
            .map(|i| {
                ComparisonRow::new(
                    i as u64,
                    evil,
                    evil,
                    u8::MAX,
                    evil,
                    u8::MAX,
                    evil,
                    GaugeTone::Ok,
                )
            })
            .collect(),
    )
    .with_evidence(evil, evil);
    assert_eq!(matrix.rows().len(), MAX_COMPARE_ROWS);
    assert!(
        matrix
            .rows()
            .iter()
            .all(|r| r.baseline_pct == 100 && r.native_pct == 100)
    );

    let bento = BentoGrid::new(
        WidgetId(u64::MAX),
        evil,
        (0..(MAX_BENTO_CARDS + 6))
            .map(|i| {
                BentoCard::new(i as u64, 99, evil, evil, evil, GaugeTone::Accent)
                    .with_foot(evil)
                    .with_href("javascript:alert(1)")
            })
            .collect(),
    );
    assert_eq!(bento.cards().len(), MAX_BENTO_CARDS);
    assert!(
        bento
            .cards()
            .iter()
            .all(|c| c.href.is_none() && c.span == 6)
    );

    let flow = PipelineFlowDiagram::new(
        WidgetId(u64::MAX),
        evil,
        (0..(MAX_PIPELINE_STAGES + 6))
            .map(|i| PipelineStage::new(i as u64, evil, evil, evil, GaugeTone::Info))
            .collect(),
    );
    assert_eq!(flow.stages().len(), MAX_PIPELINE_STAGES);

    let cta = IslandCtaCard::new(
        WidgetId(u64::MAX),
        evil,
        evil,
        evil,
        evil,
        "javascript:alert(1)",
    )
    .with_secondary(evil, "data:text/html,boom")
    .with_badges(
        (0..(MAX_CTA_BADGES + 4))
            .map(|_| CtaBadge::new(evil, GaugeTone::Warn))
            .collect(),
    );
    assert_eq!(cta.primary_href(), None);
    assert_eq!(cta.secondary_href(), None);
    assert_eq!(cta.badges().len(), MAX_CTA_BADGES);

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
        assert!(gauges.paint(&mut ctx, rect).is_ok());
        assert!(matrix.paint(&mut ctx, rect).is_ok());
        assert!(bento.paint(&mut ctx, rect).is_ok());
        assert!(flow.paint(&mut ctx, rect).is_ok());
        assert!(cta.paint(&mut ctx, rect).is_ok());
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

    for (name, case) in [
        ("RadialGaugeStrip", 0u8),
        ("ComparisonMatrix", 1),
        ("BentoGrid", 2),
        ("PipelineFlowDiagram", 3),
        ("IslandCtaCard", 4),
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
                0 => assert!(gauges.paint(&mut ctx, rect).is_ok()),
                1 => assert!(matrix.paint(&mut ctx, rect).is_ok()),
                2 => assert!(bento.paint(&mut ctx, rect).is_ok()),
                3 => assert!(flow.paint(&mut ctx, rect).is_ok()),
                _ => assert!(cta.paint(&mut ctx, rect).is_ok()),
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
fn m21_web_components_and_batch11_12_href_disabled_aria_fuzz_smoke() {
    use pn_core::{
        A11yRole, A11yStateFlags, AriaMirrorBuilder, KeyModifiers, WidgetEvent, WidgetId, WidgetKey,
    };
    use pn_sbc::SbcThemeId;
    use pn_web::{
        NxAccordionItem, NxBadge, NxBentoCard, NxCompare, NxCompareRow, NxFlow, NxFlowNode,
        NxGauge, NxIslandCta, NxPopover, NxStep, NxStepper, NxTone, render_accordion, render_bento,
        render_compare, render_flow, render_gauges, render_island_cta, render_popover,
        render_stepper, validate_no_inline_style_attr,
    };
    use pn_widgets::{
        BentoCard, BentoGrid, CopyableCodeChip, DualRangeSlider, GaugeTone, HitMap, IslandCtaCard,
        LinkButton, LinkTargetKind, PaintContext, RenderContext, SurfaceProfile, WidgetAction,
        validate_safe_href,
    };

    // 1. All 8 pn-web zero-JS website component renderers resist hostile Unicode, empty IDs, and malformed hrefs.
    let evil = "ok\x1b\u{202E}\u{200B}\u{206A}\u{FFF9}\u{FE0E}\u{E0041}<script>";
    let empty_id = "\"<> ";
    let too_long = format!("https://prangri.dev/{}", "a".repeat(3_000));
    let bad_hrefs = [
        "/\\evil.example",
        "https://",
        "https:///evil",
        "https://ok.dev/a b",
        too_long.as_str(),
    ];

    let steps = [
        NxStep {
            label: evil,
            eyebrow: evil,
            title: evil,
            body: evil,
            code: Some("line1\nline2\x1b\u{202E}"),
            badges: &[NxBadge {
                label: evil,
                tone: NxTone::Ok,
            }],
        },
        NxStep {
            label: "2",
            eyebrow: "02",
            title: "Two",
            body: "Body",
            code: None,
            badges: &[],
        },
        NxStep {
            label: "3",
            eyebrow: "03",
            title: "Three",
            body: "Body",
            code: None,
            badges: &[],
        },
    ];
    let stepper_html = render_stepper(&NxStepper {
        id: empty_id,
        aria_label: evil,
        steps: &steps,
    });
    let compare_html = render_compare(&NxCompare {
        id: empty_id,
        baseline_name: evil,
        native_name: evil,
        rows: &[NxCompareRow {
            metric: evil,
            baseline_label: evil,
            baseline_pct: u8::MAX,
            native_label: evil,
            native_pct: 50,
            delta: evil,
            tone: NxTone::Warn,
        }],
        evidence_summary: Some(evil),
        evidence_body: Some(evil),
    });
    let bento_html = render_bento(
        &bad_hrefs
            .iter()
            .map(|href| NxBentoCard {
                span: 99,
                eyebrow: evil,
                title: evil,
                body: evil,
                foot: Some(evil),
                href: Some(href),
                tone: Some(NxTone::Danger),
            })
            .collect::<Vec<_>>(),
    );
    let gauges_html = render_gauges(&[NxGauge {
        value: evil,
        label: evil,
        status: evil,
        pct: u8::MAX,
        tone: NxTone::Accent,
        aria_label: evil,
    }]);
    let acc_html = render_accordion(
        empty_id,
        &[NxAccordionItem {
            question: evil,
            answer: evil,
            open: true,
        }],
    );
    let pop_html = render_popover(&NxPopover {
        id: empty_id,
        trigger_label: evil,
        title: evil,
        body: evil,
        code: Some("a\nb\u{206A}"),
        link_href: Some(bad_hrefs[0]),
        link_label: Some(evil),
    });
    let cta_html = render_island_cta(&NxIslandCta {
        eyebrow: evil,
        title: evil,
        body: evil,
        primary_href: bad_hrefs[2],
        primary_label: evil,
        secondary_href: Some(bad_hrefs[4]),
        secondary_label: Some(evil),
        badges: &[NxBadge {
            label: evil,
            tone: NxTone::Info,
        }],
    });
    let flow_html = render_flow(&NxFlow {
        id: empty_id,
        aria_label: evil,
        nodes: &[NxFlowNode {
            id: empty_id,
            eyebrow: evil,
            title: evil,
            sub: evil,
            tone: NxTone::Ok,
        }],
    });

    for (name, html) in [
        ("stepper", stepper_html.as_str()),
        ("compare", compare_html.as_str()),
        ("bento", bento_html.as_str()),
        ("gauges", gauges_html.as_str()),
        ("accordion", acc_html.as_str()),
        ("popover", pop_html.as_str()),
        ("island_cta", cta_html.as_str()),
        ("flow", flow_html.as_str()),
    ] {
        let lower = html.to_ascii_lowercase();
        assert!(
            validate_no_inline_style_attr(html),
            "{name} leaked inline style"
        );
        assert!(!lower.contains("<script"), "{name} leaked <script");
        assert!(!lower.contains("javascript:"), "{name} leaked javascript:");
        assert!(!html.contains("id=\"\""), "{name} emitted empty id");
        assert!(!html.contains("name=\"\""), "{name} emitted empty name");
        assert!(
            !html.contains("popovertarget=\"\""),
            "{name} emitted empty popovertarget"
        );
        for forbidden in [
            '\x1b',
            '\u{202E}',
            '\u{200B}',
            '\u{206A}',
            '\u{FFF9}',
            '\u{FE0E}',
            '\u{E0041}',
        ] {
            assert!(
                !html.contains(forbidden),
                "{name} leaked unsafe char {forbidden:?}"
            );
        }
    }
    assert!(bento_html.contains("href=\"#\""));
    assert!(pop_html.contains("href=\"#\""));
    assert!(cta_html.contains("href=\"#\""));

    // 2. validate_safe_href hostile matrix + disabled/focused Batch 11 widgets across hostile rects.
    for bad in [
        "/\\evil.example/x",
        "https://",
        "http://",
        "https:///evil",
        "http://\\evil",
        "https://?q=1",
    ] {
        assert_eq!(validate_safe_href(bad), None, "expected None for {bad:?}");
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

    let link_id = WidgetId(21_101);
    let mut link = LinkButton::new(link_id, "Bad", "/\\evil.example", LinkTargetKind::External);
    let _ = link.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(link_id),
    });

    let chip_id = WidgetId(21_102);
    let mut chip = CopyableCodeChip::new(chip_id, "Tok", "secret").with_disabled(true);
    let _ = chip.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(chip_id),
    });

    let slider_id = WidgetId(21_103);
    let mut slider =
        DualRangeSlider::new(slider_id, "Range", 0, 100, 10, 90, 5).with_disabled(true);
    let _ = slider.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(slider_id),
    });

    for (name, case) in [
        ("LinkButton", 0u8),
        ("CopyableCodeChip", 1u8),
        ("DualRangeSlider", 2u8),
    ] {
        let mut list = SrxDisplayList::new();
        let mut g = String::new();
        let mut s = Vec::new();
        let mut h = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        for rect in rects {
            let mut ctx =
                PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
            match case {
                0 => assert!(link.paint(&mut ctx, rect).is_ok()),
                1 => assert!(chip.paint(&mut ctx, rect).is_ok()),
                _ => assert!(slider.paint(&mut ctx, rect).is_ok()),
            }
        }
        let snap = aria.finish();
        assert!(!snap.nodes.is_empty(), "{name} emitted no ARIA nodes");
        for node in snap.nodes {
            assert_ne!(node.id, 0, "{name} emitted zero ARIA id");
            assert!(
                node.flags.contains(A11yStateFlags::DISABLED),
                "{name} missing DISABLED on {}",
                node.id
            );
            assert!(
                !node.flags.contains(A11yStateFlags::FOCUSED),
                "{name} unexpectedly FOCUSED on {}",
                node.id
            );
        }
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
            match case {
                0 => assert!(link.paint(&mut ctx, rects[2]).is_ok()),
                1 => assert!(chip.paint(&mut ctx, rects[2]).is_ok()),
                _ => assert!(slider.paint(&mut ctx, rects[2]).is_ok()),
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        for node in baria.finish().nodes {
            assert!(seen.insert(node.id), "{name} duplicate ARIA id {}", node.id);
        }
    }

    // 3. IslandCtaCard with blocked primary & valid secondary stays focused on secondary;
    //    BentoGrid rejects backslash href.
    let bento_id = WidgetId(21_104);
    let bento = BentoGrid::new(
        bento_id,
        "Grid",
        vec![BentoCard::new(1, 6, "E", "T", "B", GaugeTone::Ok).with_href("/\\evil.example")],
    );
    assert_eq!(bento.cards()[0].href, None);

    let cta_id = WidgetId(21_105);
    let mut cta = IslandCtaCard::new(cta_id, "CTA", "Title", "Body", "Bad", "/\\evil.example")
        .with_secondary("Docs", "/docs");
    assert_eq!(cta.active_action(), 1);
    let _ = cta.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(cta_id),
    });
    assert_eq!(
        cta.handle_event(&key_ev(WidgetKey::Tab)),
        WidgetAction::None
    );
    assert_eq!(cta.active_action(), 1);
    assert_eq!(
        cta.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: cta_id,
            item_index: 1,
        }
    );

    let mut clist = SrxDisplayList::new();
    let mut cg = String::new();
    let mut cs = Vec::new();
    let mut ch = HitMap::new();
    let mut caria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut clist,
            &mut cg,
            &mut cs,
            &mut ch,
            Some(&mut caria),
            &render,
        );
        assert!(bento.paint(&mut ctx, rects[2]).is_ok());
        assert!(cta.paint(&mut ctx, rects[2]).is_ok());
    }
    let mut seen = std::collections::BTreeSet::new();
    let snap = caria.finish();
    for node in &snap.nodes {
        assert_ne!(node.id, 0, "Batch 12 emitted zero ARIA id");
        assert!(
            seen.insert(node.id),
            "Batch 12 duplicate ARIA id {}",
            node.id
        );
    }
    let cta_buttons: Vec<_> = snap
        .nodes
        .iter()
        .filter(|n| n.parent_id == Some(cta_id.0) && n.role == A11yRole::Button)
        .collect();
    assert_eq!(cta_buttons.len(), 2);
    assert!(cta_buttons[0].flags.contains(A11yStateFlags::DISABLED));
    assert!(!cta_buttons[0].flags.contains(A11yStateFlags::FOCUSED));
    assert!(cta_buttons[1].flags.contains(A11yStateFlags::FOCUSED));
    assert!(!cta_buttons[1].flags.contains(A11yStateFlags::DISABLED));
}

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

#[test]
fn m29_bounded_sanitization_blocks_zero_width_secret_smuggling_and_widget_oversized_inputs() {
    use pn_core::telemetry::MAX_TELEMETRY_TEXT_BYTES;
    use pn_core::{
        DEFAULT_RING_MAX_BYTES, GpuBackend, RingTelemetrySink, UiTelemetryEvent, UiTelemetrySink,
        WidgetId, is_unsafe_ui_char, sanitize_bounded_ui_text,
    };
    use pn_widgets::{
        MAX_MARKDOWN_LINE_BYTES, MAX_TEXT_AREA_LINE_BYTES, TextArea, parse_markdown_lines,
    };

    let mut huge = concat!(
        "sk-\u{200B}m29leak12345 ",
        "pass\u{200C}word=m29hunter2 ",
        "Bea\u{202E}rer m29tok9876 ",
        "sk-\nm29nlsecret ",
        "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
    )
    .to_owned();
    huge.push_str(&"x".repeat(256 * 1024));

    let cleaned = sanitize_bounded_ui_text(&huge, 256);
    assert!(cleaned.len() <= 256);
    assert!(!cleaned.chars().any(is_unsafe_ui_char));
    for leak in ["m29leak12345", "m29hunter2", "m29tok9876", "m29nlsecret"] {
        assert!(!cleaned.contains(leak), "leaked {leak} in: {cleaned}");
    }

    let mut sink = RingTelemetrySink::new(DEFAULT_RING_MAX_BYTES);
    sink.record(UiTelemetryEvent {
        backend: GpuBackend::Metal,
        adapter_name: huge.clone(),
        is_software_fallback: false,
        device_lost_events: 0,
        web_gpu_fallback_reason: None,
        frame_p99_us: 0,
        untouched_pane_repaints: 0,
        timestamp_ms: 1,
        is_startup: true,
        note: huge,
    });
    let Some(startup) = sink.pinned_startup() else {
        panic!("expected pinned startup event");
    };
    for field in [&startup.adapter_name, &startup.note] {
        assert!(field.len() <= MAX_TELEMETRY_TEXT_BYTES);
        assert!(!field.chars().any(is_unsafe_ui_char));
        for leak in ["m29leak12345", "m29hunter2", "m29tok9876", "m29nlsecret"] {
            assert!(!field.contains(leak), "telemetry leaked {leak}");
        }
    }

    let mut md_hostile = "### sk-\u{200B}m29mdleak \u{202E}\u{E0041}".to_owned();
    md_hostile.push_str(&"m".repeat(128 * 1024));
    let lines = parse_markdown_lines(&md_hostile);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].text.len() <= MAX_MARKDOWN_LINE_BYTES);
    assert!(!lines[0].text.contains("m29mdleak"));
    assert!(!lines[0].text.chars().any(is_unsafe_ui_char));

    let mut area = TextArea::new(WidgetId(929), "Notes", "Type", 16, 128);
    let mut ta_hostile = "pass\u{200C}word=m29taleak \u{202E}\u{1BCA0}".to_owned();
    ta_hostile.push_str(&"t".repeat(128 * 1024));
    area.set_text(&ta_hostile);
    let ta_text = area.text();
    assert!(ta_text.len() <= MAX_TEXT_AREA_LINE_BYTES);
    assert!(!ta_text.contains("m29taleak"));
    assert!(!ta_text.chars().any(is_unsafe_ui_char));
}
