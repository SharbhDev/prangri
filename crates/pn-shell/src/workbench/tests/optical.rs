use super::*;

#[test]
fn optical_frontier_modal_validates_bounds_and_enforces_airgap() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    let base = OpticalFrontierSheet {
        workspace_id: "sharbh-main".to_owned(),
        repo_head_short: "e2bd4ded".to_owned(),
        frame_count: 3,
        signature_verified: true,
        airgap_enforced: false,
    };
    assert_eq!(
        wb.open_optical_frontier_modal(
            OpticalFrontierSheet {
                frame_count: 0,
                ..base.clone()
            },
            1
        ),
        Ok(false)
    );
    assert_eq!(
        wb.open_optical_frontier_modal(
            OpticalFrontierSheet {
                frame_count: 9,
                ..base.clone()
            },
            2
        ),
        Ok(false)
    );
    assert_eq!(
        wb.open_optical_frontier_modal(
            OpticalFrontierSheet {
                workspace_id: "   ".to_owned(),
                ..base.clone()
            },
            3
        ),
        Ok(false)
    );
    assert_eq!(
        wb.open_optical_frontier_modal(
            OpticalFrontierSheet {
                workspace_id: "ws\x1b[31m".to_owned(),
                ..base.clone()
            },
            3
        ),
        Ok(false)
    );
    assert_eq!(
        wb.open_optical_frontier_modal(
            OpticalFrontierSheet {
                workspace_id: "a".repeat(65),
                ..base.clone()
            },
            3
        ),
        Ok(false)
    );
    assert_eq!(
        wb.open_optical_frontier_modal(
            OpticalFrontierSheet {
                repo_head_short: "xyz1".to_owned(),
                ..base.clone()
            },
            3
        ),
        Ok(false)
    );
    assert_eq!(
        wb.open_optical_frontier_modal(
            OpticalFrontierSheet {
                repo_head_short: "abc".to_owned(),
                ..base.clone()
            },
            3
        ),
        Ok(false)
    );
    assert_eq!(wb.open_optical_frontier_modal(base, 4), Ok(true));
    assert!(wb.overlays.contains_layer(OverlayLayer::SafetyModal));
    assert_eq!(wb.handle_escape(), None);
    assert_eq!(
        wb.optical_frontier_sheet().map(|s| s.airgap_enforced),
        Some(true)
    );
    let dismissed = wb.dismiss_optical_frontier_modal();
    assert_eq!(dismissed.map(|s| s.frame_count), Some(3));
    assert!(wb.optical_frontier_sheet().is_none());
    assert!(!wb.overlays.contains_layer(OverlayLayer::SafetyModal));
}

#[test]
fn workbench_optical_qr_scan_flow_tears_down_camera_and_collects_frames() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("new workbench failed: {e}"));
    let f1 = "SRX-FRONTIER-V1:1/2:BB8";
    let f2 = "SRX-FRONTIER-V1:2/2:%69 VD92EX0";

    // Unclicked or denied camera requests fail closed with zero active tracks.
    assert_eq!(
        wb.begin_optical_qr_camera_scan(1, false, true),
        Err(pn_web::WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(
        wb.begin_optical_qr_camera_scan(1, true, false),
        Err(pn_web::WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(wb.optical_qr_active_camera_tracks(), 0);

    // Out-of-order 2-frame scan stops camera track on every frame and invalid frame.
    assert_eq!(wb.begin_optical_qr_camera_scan(10, true, true), Ok(()));
    assert_eq!(wb.optical_qr_active_camera_tracks(), 1);
    assert_eq!(wb.ingest_optical_qr_frame(f2), Ok((1, 2, false)));
    assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
    assert_eq!(wb.optical_qr_progress(), (1, Some(2), false));

    assert_eq!(wb.begin_optical_qr_camera_scan(11, true, true), Ok(()));
    assert_eq!(
        wb.ingest_optical_qr_frame("SRX-FRONTIER-V1:1/2:ZZZ"),
        Err(pn_web::WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
    assert_eq!(wb.optical_qr_progress(), (1, Some(2), false));

    assert_eq!(wb.begin_optical_qr_camera_scan(12, true, true), Ok(()));
    assert_eq!(wb.ingest_optical_qr_frame(f1), Ok((2, 2, true)));
    assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
    assert_eq!(
        wb.take_completed_optical_qr_frames(),
        Ok(vec![f1.to_owned(), f2.to_owned()])
    );
    assert_eq!(wb.optical_qr_progress(), (0, None, false));

    // Dismissing the modal stops any dangling track and clears partial scan progress.
    assert_eq!(wb.begin_optical_qr_camera_scan(13, true, true), Ok(()));
    assert_eq!(wb.ingest_optical_qr_frame(f1), Ok((1, 2, false)));
    assert_eq!(wb.begin_optical_qr_camera_scan(14, true, true), Ok(()));
    assert_eq!(wb.optical_qr_active_camera_tracks(), 1);
    assert_eq!(wb.dismiss_optical_frontier_modal(), None);
    assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
    assert_eq!(wb.optical_qr_progress(), (0, None, false));

    // Out-of-order frames reassemble exact binary bytes with zero active tracks.
    assert_eq!(wb.begin_optical_qr_camera_scan(15, true, true), Ok(()));
    assert_eq!(wb.ingest_optical_qr_frame(f2), Ok((1, 2, false)));
    assert_eq!(wb.begin_optical_qr_camera_scan(16, true, true), Ok(()));
    assert_eq!(wb.ingest_optical_qr_frame(f1), Ok((2, 2, true)));
    assert_eq!(wb.begin_optical_qr_camera_scan(17, true, true), Ok(()));
    assert_eq!(
        wb.take_completed_optical_qr_bytes(),
        Ok(b"ABHello!!".to_vec())
    );
    assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
    assert_eq!(wb.optical_qr_progress(), (0, None, false));
}

#[test]
fn workbench_completes_optical_qr_waterline_toml_into_safety_modal() {
    fn encode_base45_test(input: &[u8]) -> String {
        const ALPHABET: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
        let mut out = String::with_capacity(input.len() * 3 / 2 + 2);
        let mut i = 0usize;
        while i + 2 <= input.len() {
            let mut val = (u32::from(input[i]) << 8) | u32::from(input[i + 1]);
            let c = val % 45;
            val /= 45;
            let d = val % 45;
            let e = val / 45;
            out.push(ALPHABET[c as usize] as char);
            out.push(ALPHABET[d as usize] as char);
            out.push(ALPHABET[e as usize] as char);
            i += 2;
        }
        if i < input.len() {
            let val = u32::from(input[i]);
            let c = val % 45;
            let d = val / 45;
            out.push(ALPHABET[c as usize] as char);
            out.push(ALPHABET[d as usize] as char);
        }
        out
    }

    let head = "0123456789abcdef0123456789abcdef01234567";
    let blake = "ab".repeat(32);
    let sig = "cd".repeat(64);
    let toml = format!(
        "version = 1\nworkspace_id = \"ws-airgap-19\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1700000000\nsignature_hex = \"{sig}\"\n"
    );
    let mid = toml.len() / 2;
    let f1 = format!(
        "SRX-FRONTIER-V1:1/2:{}",
        encode_base45_test(&toml.as_bytes()[..mid])
    );
    let f2 = format!(
        "SRX-FRONTIER-V1:2/2:{}",
        encode_base45_test(&toml.as_bytes()[mid..])
    );

    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::High,
        true,
    )
    .unwrap_or_else(|e| panic!("new workbench failed: {e}"));

    // No scan in progress fails closed.
    assert!(matches!(
        wb.complete_optical_qr_into_modal(true, 10),
        Err(WorkbenchError::InvalidReceipt(_))
    ));

    // Out-of-order frames parse into validated OpticalFrontierSheet inside SafetyModal.
    assert_eq!(wb.begin_optical_qr_camera_scan(1, true, true), Ok(()));
    assert_eq!(wb.ingest_optical_qr_frame(&f2), Ok((1, 2, false)));
    assert!(matches!(
        wb.complete_optical_qr_into_modal(true, 20),
        Err(WorkbenchError::InvalidReceipt(_))
    ));
    assert_eq!(wb.begin_optical_qr_camera_scan(2, true, true), Ok(()));
    assert_eq!(wb.ingest_optical_qr_frame(&f1), Ok((2, 2, true)));
    assert_eq!(wb.begin_optical_qr_camera_scan(3, true, true), Ok(()));
    assert_eq!(wb.complete_optical_qr_into_modal(true, 100), Ok(true));
    assert!(wb.overlays.contains_layer(OverlayLayer::SafetyModal));
    assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
    assert_eq!(wb.optical_qr_progress(), (0, None, false));
    assert_eq!(
        wb.optical_frontier_sheet(),
        Some(&OpticalFrontierSheet {
            workspace_id: "ws-airgap-19".to_owned(),
            repo_head_short: "0123456789ab".to_owned(),
            frame_count: 2,
            signature_verified: true,
            airgap_enforced: true,
        })
    );

    // Strict TOML parser rejects bad version, duplicate key, bad OID, unknown key, and bad UTF-8.
    let bad_ver = toml.replacen("version = 1", "version = 2", 1);
    let dup_ws = format!("{toml}\nworkspace_id = \"ws-dup\"\n");
    let bad_oid = toml.replacen(head, "deadbeef", 1);
    let unknown = format!("{toml}\nextra_key = \"nope\"\n");
    for bad in [
        bad_ver.as_bytes(),
        dup_ws.as_bytes(),
        bad_oid.as_bytes(),
        unknown.as_bytes(),
        &[0xFF, 0xFE],
    ] {
        assert!(OpticalFrontierSheet::from_waterline_toml(bad, 1, false, true).is_err());
        assert!(PrangriWorkbench::encode_optical_waterline_qr_frames(bad).is_err());
    }

    // Encoder emits valid frames that round-trip back into SafetyModal.
    let encoded = PrangriWorkbench::encode_optical_waterline_qr_frames(toml.as_bytes())
        .unwrap_or_else(|e| panic!("encode waterline failed: {e}"));
    assert_eq!(encoded.len(), 1);
    assert_eq!(wb.begin_optical_qr_camera_scan(4, true, true), Ok(()));
    assert_eq!(wb.ingest_optical_qr_frame(&encoded[0]), Ok((1, 1, true)));
    assert_eq!(wb.complete_optical_qr_into_modal(true, 120), Ok(true));
    assert_eq!(
        wb.optical_frontier_sheet().map(|s| s.workspace_id.as_str()),
        Some("ws-airgap-19")
    );

    // G17.5 composite-signed (6,810 hex chars) waterline spans 3 QR V40-L frames,
    // round-trips out of order into a CSP-safe modal HTML card, and clears on Dormant0Hz.
    let g175_toml = format!(
        "version = 1\nworkspace_id = \"ws-airgap-21\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1735689600\nsignature_hex = \"{}\"\n",
        "c".repeat(6_810)
    );
    let mut g175_frames =
        PrangriWorkbench::encode_optical_waterline_qr_frames(g175_toml.as_bytes())
            .unwrap_or_else(|e| panic!("encode G17.5 waterline failed: {e}"));
    assert_eq!(g175_frames.len(), 3);
    for frame in &g175_frames {
        assert!(frame.len() <= pn_web::OPTICAL_FRONTIER_MAX_BASE45_CHARS);
    }
    g175_frames.reverse();
    wb.abort_optical_qr_scan();
    assert_eq!(wb.begin_optical_qr_camera_scan(5, true, true), Ok(()));
    for (i, frame) in g175_frames.iter().enumerate() {
        let expected_done = i + 1 == g175_frames.len();
        assert_eq!(
            wb.ingest_optical_qr_frame(frame),
            Ok(((i + 1) as u8, 3, expected_done))
        );
    }
    assert_eq!(wb.complete_optical_qr_into_modal(true, 150), Ok(true));
    let Some(card_html) = wb.render_optical_frontier_modal_html() else {
        panic!("expected rendered optical frontier modal HTML");
    };
    assert!(pn_web::validate_no_inline_style_attr(&card_html));
    assert!(card_html.contains("ws-airgap-21"));
    assert!(card_html.contains("data-frames=\"3\""));
    assert!(card_html.contains("SIG:VERIFIED"));
    assert_eq!(
        wb.optical_frontier_badge().as_deref(),
        Some("[QR:3/3 SIG:VERIFIED AIRGAP] ws-airgap-21 @ 0123456789ab")
    );
    assert_eq!(
        wb.header_badge_text(),
        "[AIRGAP:LOCAL] [QR:3/3 SIG:VERIFIED AIRGAP] ws-airgap-21 @ 0123456789ab"
    );
    wb.set_pacing_mode(PacingMode::Dormant0Hz);
    assert!(wb.render_optical_frontier_modal_html().is_none());
    assert!(wb.optical_frontier_badge().is_none());
    assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");

    // Verify dismiss_optical_frontier_modal also clears header badge text.
    let single_sheet = OpticalFrontierSheet::from_waterline_toml(
        format!(
            "version = 1\nworkspace_id = \"ws-airgap-25\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1735689600\nsignature_hex = \"{}\"\n",
            "d".repeat(128)
        )
        .as_bytes(),
        1,
        true,
        true,
    )
    .unwrap_or_else(|e| panic!("build single sheet failed: {e}"));
    wb.set_pacing_mode(PacingMode::Interactive120Hz);
    assert_eq!(wb.open_optical_frontier_modal(single_sheet, 200), Ok(true));
    assert_eq!(
        wb.header_badge_text(),
        "[AIRGAP:LOCAL] [QR:1/1 SIG:VERIFIED AIRGAP] ws-airgap-25 @ 0123456789ab"
    );
    wb.dismiss_optical_frontier_modal();
    assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");
}

#[test]
fn waterline_toml_rejects_signed_ints_padded_workspace_invisibles_and_unsigned_verified() {
    let head = "0123456789abcdef0123456789abcdef01234567";
    let blake = "ab".repeat(32);
    let sig = "cd".repeat(64);
    let unsigned_toml = format!(
        "version = 1\nworkspace_id = \"ws-1\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1700000000\n"
    );
    let signed_toml = format!("{unsigned_toml}signature_hex = \"{sig}\"\n");

    // Verified flag without signature_hex must fail closed.
    assert!(
        OpticalFrontierSheet::from_waterline_toml(unsigned_toml.as_bytes(), 1, true, true).is_err()
    );
    assert!(
        OpticalFrontierSheet::from_waterline_toml(unsigned_toml.as_bytes(), 1, false, true).is_ok()
    );

    let plus_ver = signed_toml.replacen("version = 1", "version = +1", 1);
    let leading_zero_ver = signed_toml.replacen("version = 1", "version = 01", 1);
    let plus_ts = signed_toml.replacen(
        "created_unix_secs = 1700000000",
        "created_unix_secs = +1700000000",
        1,
    );
    let leading_zero_ts = signed_toml.replacen(
        "created_unix_secs = 1700000000",
        "created_unix_secs = 01700000000",
        1,
    );
    let padded_ws = signed_toml.replacen("workspace_id = \"ws-1\"", "workspace_id = \" ws-1 \"", 1);
    let bidi_ws = format!("{signed_toml}# \u{202E}spoof\n");
    let nul_line = format!("{signed_toml}# \0nul\n");
    let zwsp_line = format!("{signed_toml}# \u{200B}zwsp\n");
    let vs16_line = format!("{signed_toml}# \u{FE0F}vs16\n");
    let filler_line = format!("{signed_toml}# \u{3164}filler\n");
    for bad in [
        plus_ver.as_bytes(),
        leading_zero_ver.as_bytes(),
        plus_ts.as_bytes(),
        leading_zero_ts.as_bytes(),
        padded_ws.as_bytes(),
        bidi_ws.as_bytes(),
        nul_line.as_bytes(),
        zwsp_line.as_bytes(),
        vs16_line.as_bytes(),
        filler_line.as_bytes(),
    ] {
        assert!(
            OpticalFrontierSheet::from_waterline_toml(bad, 1, true, true).is_err(),
            "expected rejection for adversarial waterline TOML"
        );
    }
}

#[test]
fn dormant_0hz_dirties_chrome_only_when_optical_qr_scan_was_active() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    // Idle Dormant0Hz must not dirty overlay or chrome.
    assert!(wb.step_frame(10_000).is_ok());
    assert!(!wb.overlay_dirty && !wb.chrome_dirty);
    let _ = wb.set_pacing_mode(PacingMode::Dormant0Hz);
    assert!(!wb.overlay_dirty && !wb.chrome_dirty);

    // Active camera track + partial QR frame without an open modal must dirty on Dormant0Hz.
    let _ = wb.set_pacing_mode(PacingMode::Interactive120Hz);
    assert_eq!(wb.begin_optical_qr_camera_scan(1, true, true), Ok(()));
    assert_eq!(
        wb.ingest_optical_qr_frame("SRX-FRONTIER-V1:1/2:BB8"),
        Ok((1, 2, false))
    );
    assert_eq!(wb.begin_optical_qr_camera_scan(2, true, true), Ok(()));
    assert!(wb.step_frame(20_000).is_ok());
    assert!(wb.optical_frontier_sheet().is_none());
    assert_eq!(wb.optical_qr_active_camera_tracks(), 1);
    assert_eq!(wb.optical_qr_progress(), (1, Some(2), false));

    let _ = wb.set_pacing_mode(PacingMode::Dormant0Hz);
    assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
    assert_eq!(wb.optical_qr_progress(), (0, None, false));
    assert!(wb.overlay_dirty);
    assert!(wb.chrome_dirty);
    assert_eq!(wb.dirty_panes, [true, true, true, true]);
}

#[test]
fn optical_frontier_badge_validates_and_rejects_untrimmed_or_invalid_sheet() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    let valid = OpticalFrontierSheet {
        workspace_id: "sharbh-main".to_owned(),
        repo_head_short: "e2bd4ded".to_owned(),
        frame_count: 3,
        signature_verified: true,
        airgap_enforced: true,
    };
    for bad in [
        OpticalFrontierSheet {
            workspace_id: " sharbh-main".to_owned(),
            ..valid.clone()
        },
        OpticalFrontierSheet {
            workspace_id: "sharbh-main\n".to_owned(),
            ..valid.clone()
        },
        OpticalFrontierSheet {
            repo_head_short: " e2bd4ded".to_owned(),
            ..valid.clone()
        },
    ] {
        assert_eq!(wb.open_optical_frontier_modal(bad, 1), Ok(false));
    }

    assert_eq!(wb.open_optical_frontier_modal(valid.clone(), 2), Ok(true));
    assert_eq!(
        wb.optical_frontier_badge().as_deref(),
        Some("[QR:3/3 SIG:VERIFIED AIRGAP] sharbh-main @ e2bd4ded")
    );

    for bad in [
        OpticalFrontierSheet {
            frame_count: 0,
            ..valid.clone()
        },
        OpticalFrontierSheet {
            frame_count: 9,
            ..valid.clone()
        },
        OpticalFrontierSheet {
            repo_head_short: "xyz1".to_owned(),
            ..valid.clone()
        },
        OpticalFrontierSheet {
            workspace_id: " sharbh-main".to_owned(),
            ..valid.clone()
        },
        OpticalFrontierSheet {
            workspace_id: ".".to_owned(),
            ..valid.clone()
        },
        OpticalFrontierSheet {
            workspace_id: "..".to_owned(),
            ..valid.clone()
        },
        OpticalFrontierSheet {
            workspace_id: "a..b".to_owned(),
            ..valid.clone()
        },
        OpticalFrontierSheet {
            workspace_id: "-ws".to_owned(),
            ..valid
        },
    ] {
        wb.optical_frontier = Some(bad);
        assert_eq!(wb.optical_frontier_badge(), None);
    }
}

#[test]
fn optical_frontier_waterline_rejects_cf_invisible_format_chars() {
    let head = "a".repeat(40);
    let crdt = "b".repeat(64);
    for bad in ['\u{0600}', '\u{06DD}', '\u{180B}', '\u{1BCA0}', '\u{1D173}'] {
        let toml = format!(
            "version = 1\nworkspace_id = \"ws{bad}1\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{crdt}\"\ncreated_unix_secs = 1700000000\n"
        );
        assert!(
            OpticalFrontierSheet::from_waterline_toml(toml.as_bytes(), 1, false, true).is_err(),
            "expected rejection for U+{:04X}",
            bad as u32
        );
    }
}

#[test]
fn optical_frontier_sheet_rejects_dot_edges_reserved_stems_and_all_zero_hex() {
    for bad_ws in [".ws", "ws.", "CON", "NUL.ws"] {
        let sheet = OpticalFrontierSheet {
            workspace_id: bad_ws.to_owned(),
            repo_head_short: "deadbeef".to_owned(),
            frame_count: 1,
            signature_verified: false,
            airgap_enforced: true,
        };
        assert!(sheet.validate().is_err(), "ws={bad_ws:?}");
    }
    assert!(
        OpticalFrontierSheet {
            workspace_id: "ws-01".to_owned(),
            repo_head_short: "00000000".to_owned(),
            frame_count: 1,
            signature_verified: false,
            airgap_enforced: true,
        }
        .validate()
        .is_err()
    );

    let head = "a".repeat(40);
    let crdt = "b".repeat(64);
    for bad_ws in [".ws", "ws.", "CON", "NUL.toml"] {
        let toml = format!(
            "version = 1\nworkspace_id = \"{bad_ws}\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{crdt}\"\ncreated_unix_secs = 1700000000\n"
        );
        assert!(
            OpticalFrontierSheet::from_waterline_toml(toml.as_bytes(), 1, false, true).is_err(),
            "toml ws={bad_ws:?}"
        );
    }
    for zero_head in ["0".repeat(40), "0".repeat(64)] {
        let toml = format!(
            "version = 1\nworkspace_id = \"ws-01\"\nrepo_head_oid_hex = \"{zero_head}\"\ncrdt_frontier_blake3_hex = \"{crdt}\"\ncreated_unix_secs = 1700000000\n"
        );
        assert!(
            OpticalFrontierSheet::from_waterline_toml(toml.as_bytes(), 1, false, true).is_err()
        );
    }
    let zero_crdt = format!(
        "version = 1\nworkspace_id = \"ws-01\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{}\"\ncreated_unix_secs = 1700000000\n",
        "0".repeat(64)
    );
    assert!(
        OpticalFrontierSheet::from_waterline_toml(zero_crdt.as_bytes(), 1, false, true).is_err()
    );
    for zero_sig in ["0".repeat(128), "0".repeat(6_810)] {
        let toml = format!(
            "version = 1\nworkspace_id = \"ws-01\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{crdt}\"\ncreated_unix_secs = 1700000000\nsignature_hex = \"{zero_sig}\"\n"
        );
        assert!(
            OpticalFrontierSheet::from_waterline_toml(toml.as_bytes(), 1, false, true).is_err()
        );
    }
}

#[test]
fn open_optical_modal_stops_camera_and_render_html_validates_sheet() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    assert_eq!(wb.begin_optical_qr_camera_scan(99, true, true), Ok(()));
    assert_eq!(wb.optical_qr_active_camera_tracks(), 1);
    let sheet = OpticalFrontierSheet {
        workspace_id: "sharbh-main".to_owned(),
        repo_head_short: "e2bd4ded".to_owned(),
        frame_count: 2,
        signature_verified: false,
        airgap_enforced: true,
    };
    assert_eq!(wb.open_optical_frontier_modal(sheet, 10), Ok(true));
    assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
    assert!(wb.render_optical_frontier_modal_html().is_some());

    if let Some(ref mut active) = wb.optical_frontier {
        active.workspace_id = "../evil".to_owned();
    }
    assert!(wb.render_optical_frontier_modal_html().is_none());
    assert!(wb.optical_frontier_sheet().is_none());
}

#[test]
fn optical_frontier_sheet_rejects_conin_conout_and_trailing_space_reserved_stems() {
    for bad in ["CONIN$", "CONOUT$", "conin$.ws", "conout$.txt", "CON .ws"] {
        let sheet = OpticalFrontierSheet {
            workspace_id: bad.to_owned(),
            repo_head_short: "e2bd4ded".to_owned(),
            frame_count: 1,
            signature_verified: false,
            airgap_enforced: true,
        };
        assert!(
            sheet.validate().is_err(),
            "expected OpticalFrontierSheet::validate rejection for {bad:?}"
        );
        let toml = format!("workspace_id = \"{bad}\"\nrepo_head_oid_hex = \"e2bd4ded00112233\"\n");
        assert!(
            OpticalFrontierSheet::from_waterline_toml(toml.as_bytes(), 1, false, true).is_err(),
            "expected from_waterline_toml rejection for {bad:?}"
        );
    }

    let ok = OpticalFrontierSheet {
        workspace_id: "console-01".to_owned(),
        repo_head_short: "e2bd4ded".to_owned(),
        frame_count: 1,
        signature_verified: false,
        airgap_enforced: true,
    };
    assert!(ok.validate().is_ok());
}

#[test]
fn optical_frontier_read_paths_reflect_live_airgap_override() {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Clear,
    ));
    let sheet = OpticalFrontierSheet {
        workspace_id: "sharbh-main".to_owned(),
        repo_head_short: "e2bd4ded".to_owned(),
        frame_count: 2,
        signature_verified: false,
        airgap_enforced: false,
    };
    assert_eq!(wb.open_optical_frontier_modal(sheet, 10), Ok(true));

    let badge_before = wb.optical_frontier_badge().unwrap_or_default();
    assert!(!badge_before.contains(" AIRGAP"));
    assert!(!wb.header_badge_text().contains(" AIRGAP"));
    let html_before = wb.render_optical_frontier_modal_html().unwrap_or_default();

    wb.airgap_view.egress_state = AirgapBadgeState::AirgapLocal;
    let badge_after = wb.optical_frontier_badge().unwrap_or_default();
    assert!(badge_after.contains(" AIRGAP"));
    assert!(wb.header_badge_text().contains(" AIRGAP"));
    let html_after = wb.render_optical_frontier_modal_html().unwrap_or_default();
    assert_ne!(html_before, html_after);
    assert!(html_after.contains("AIRGAP"));
}
