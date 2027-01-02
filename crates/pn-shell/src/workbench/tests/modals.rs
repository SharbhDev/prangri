use super::*;

#[test]
fn safety_modal_isolates_receipt_and_proximity_pairing_sheets() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    // Invalid receipts fail closed without pushing a SafetyModal or mutating pending_receipt.
    let base_receipt = AirgapReceiptPrompt {
        receipt_id: "rcpt-pn-1".to_owned(),
        issuer_key_id: "org-key-1".to_owned(),
        org_mdm_authorized: true,
        expires_in_secs: 600,
    };
    for bad in [
        AirgapReceiptPrompt {
            receipt_id: "   ".to_owned(),
            ..base_receipt.clone()
        },
        AirgapReceiptPrompt {
            issuer_key_id: "key\x1b[31m".to_owned(),
            ..base_receipt.clone()
        },
        AirgapReceiptPrompt {
            expires_in_secs: 0,
            ..base_receipt.clone()
        },
        AirgapReceiptPrompt {
            expires_in_secs: AirgapReceiptPrompt::MAX_EXPIRES_IN_SECS + 1,
            ..base_receipt.clone()
        },
    ] {
        assert!(matches!(
            wb.open_airgap_receipt_modal(bad),
            Err(WorkbenchError::InvalidReceipt(_))
        ));
        assert!(!wb.overlays.contains_layer(OverlayLayer::SafetyModal));
        assert!(wb.airgap_view().pending_receipt.is_none());
    }

    // Receipt sheet traps focus under SafetyModal and resists Esc dismissal.
    let receipt = base_receipt;
    assert!(wb.open_airgap_receipt_modal(receipt.clone()).is_ok());
    assert_eq!(wb.airgap_view().pending_receipt, Some(receipt));
    assert!(wb.overlays.contains_layer(OverlayLayer::SafetyModal));
    assert_eq!(wb.handle_escape(), None);
    assert_eq!(wb.overlays.pop(), None);
    assert!(
        wb.resolve_safety_modal(AIRGAP_RECEIPT_MODAL_ID, SafetyDecision::Allow)
            .is_some()
    );

    // Pairing sheet fails closed under AirgapLocal and without foreground_manual_only.
    let sheet = ProximityPairingSheet {
        peer_short_fingerprint: "ab12cd34".to_owned(),
        session_ttl_secs: 14_400,
        foreground_manual_only: true,
    };
    assert_eq!(wb.open_proximity_pairing_modal(sheet.clone()), Ok(false));
    assert!(wb.proximity_disclosure_lines().is_empty());

    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Partial,
    ));
    let non_manual = ProximityPairingSheet {
        foreground_manual_only: false,
        ..sheet.clone()
    };
    assert_eq!(wb.open_proximity_pairing_modal(non_manual), Ok(false));
    let bad_ttl = ProximityPairingSheet {
        session_ttl_secs: 0,
        ..sheet.clone()
    };
    assert_eq!(wb.open_proximity_pairing_modal(bad_ttl), Ok(false));
    let empty_fp = ProximityPairingSheet {
        peer_short_fingerprint: "   ".to_owned(),
        ..sheet.clone()
    };
    assert_eq!(wb.open_proximity_pairing_modal(empty_fp), Ok(false));
    assert_eq!(wb.open_proximity_pairing_modal(sheet.clone()), Ok(true));
    assert_eq!(wb.proximity_view().pairing_sheet, Some(sheet));
    assert_eq!(wb.handle_escape(), None);

    wb.set_proximity_view(ProximityViewModel::active(900, None));
    let lines = wb.proximity_disclosure_lines();
    assert_eq!(lines.len(), 4);
    assert!(lines[0].contains("0x2A00"));
    assert!(lines[1].contains("Bluetooth controller"));
    assert!(lines[2].contains("900s"));
    assert!(lines[3].contains("srx bundle export --change <id>"));
}

#[test]
fn lane_b_quarantine_strips_hazards_blocks_clipboard_and_resolves() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    let raw = "\x1b[31m+fn safe()\x1b[0m\u{202E}ok\x00";
    assert_eq!(
        wb.open_lane_b_quarantine_diff("\x1b[31mbundle-42\u{202E}", raw, 10),
        Ok(true)
    );
    assert_eq!(wb.pane_text[PaneId::Diff as usize], "+fn safe()ok");
    assert!(wb.overlays.contains_layer(OverlayLayer::SafetyModal));
    assert_eq!(wb.handle_escape(), None);
    assert_eq!(
        wb.lane_b_quarantine_view(),
        Some(&LaneBQuarantineView {
            bundle_id: "bundle-42".to_owned(),
            raw_bytes_stripped: true,
            active: true,
        })
    );

    // Clipboard paste into Editor is blocked while Lane B quarantine is active.
    assert_eq!(
        wb.handle_clipboard(ClipboardPayload::PlainText(b"blocked".to_vec()), 20),
        Ok(false)
    );
    assert!(wb.pane_text[PaneId::Editor as usize].is_empty());

    // Approve keeps sanitized diff visible and lifts the barrier.
    assert_eq!(
        wb.resolve_lane_b_quarantine(LaneBDecision::Approved),
        Some("bundle-42".to_owned())
    );
    assert!(wb.lane_b_quarantine_view().is_none());
    assert!(!wb.overlays.contains_layer(OverlayLayer::SafetyModal));
    assert_eq!(wb.pane_text[PaneId::Diff as usize], "+fn safe()ok");
    assert_eq!(
        wb.handle_clipboard(ClipboardPayload::PlainText(b"allowed".to_vec()), 30),
        Ok(true)
    );
}

#[test]
fn lane_b_bundle_id_uses_the_same_utf8_prefix_for_review_and_approval() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    for (raw, expected) in [
        ("a".repeat(65), "a".repeat(64)),
        ("é".repeat(32), "é".repeat(32)),
        ("é".repeat(33), "é".repeat(32)),
        (format!("  {}é", "a".repeat(63)), "a".repeat(63)),
    ] {
        assert_eq!(wb.open_lane_b_quarantine_diff(raw, "+ok", 10), Ok(false));
        assert_eq!(
            wb.lane_b_quarantine_view().map(|v| v.bundle_id.as_str()),
            Some(expected.as_str())
        );
        assert_eq!(
            wb.resolve_lane_b_quarantine(LaneBDecision::Approved),
            Some(expected)
        );
    }
}

#[test]
fn lane_b_quarantine_diff_strips_newlines_and_tabs_from_bundle_id() {
    let mut wb = PrangriWorkbench::new(
        640,
        480,
        SbcThemeId::ShunyaDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
    assert_eq!(
        wb.open_lane_b_quarantine_diff("bnd-1\nFAKE ALERT\t2\r", "+ok", 10),
        Ok(false)
    );
    let view = wb
        .lane_b_quarantine_view()
        .unwrap_or_else(|| panic!("expected active Lane B quarantine view"));
    assert_eq!(view.bundle_id, "bnd-1FAKE ALERT2");
    assert!(!view.bundle_id.contains(['\n', '\r', '\t']));
    let modal_summary = wb
        .overlays
        .safety_meta(LANE_B_QUARANTINE_MODAL_ID)
        .map(|m| m.summary.as_str())
        .unwrap_or("");
    assert!(!modal_summary.contains(['\n', '\r', '\t']));
    if let Some(a11y) = wb.last_a11y_commit.as_ref() {
        assert!(!a11y.text.contains(['\n', '\r', '\t']));
    }

    // Reject replaces Diff text with explicit marker.
    assert_eq!(
        wb.open_lane_b_quarantine_diff("bundle-43", "+clean", 40),
        Ok(false)
    );
    assert_eq!(
        wb.resolve_lane_b_quarantine(LaneBDecision::Rejected),
        Some("bundle-43".to_owned())
    );
    assert_eq!(
        wb.pane_text[PaneId::Diff as usize],
        "[Lane B diff rejected]"
    );
}

#[test]
fn dismiss_optical_and_lane_b_modals_release_pointer_capture_and_repaint_all_panes() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        true,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
    let _ = wb.step_frame(0);

    let head = "0123456789abcdef0123456789abcdef01234567";
    let blake = "ab".repeat(32);
    let sheet = OpticalFrontierSheet::from_waterline_toml(
        format!(
            "version = 1\nworkspace_id = \"ws-dismiss-27\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1735689600\n"
        )
        .as_bytes(),
        1,
        false,
        true,
    )
    .unwrap_or_else(|e| panic!("build sheet failed: {e}"));
    assert_eq!(wb.open_optical_frontier_modal(sheet, 100), Ok(true));
    let _ = wb.step_frame(116);
    assert!(
        !wb.pointer_capture
            .allow_modal_confirm(ModalConfirmInput::PointerDown, 120)
    );
    assert!(wb.dismiss_optical_frontier_modal().is_some());
    assert!(
        wb.pointer_capture
            .allow_modal_confirm(ModalConfirmInput::PointerDown, 125)
    );
    let rep = wb
        .step_frame(133)
        .unwrap_or_else(|e| panic!("step_frame after optical dismiss failed: {e}"));
    assert!(rep.painted);
    assert_eq!(rep.dirty_panes, 4);

    assert!(
        wb.open_lane_b_quarantine_diff("bundle-27", "diff --git a/x b/x", 200)
            .is_ok()
    );
    let _ = wb.step_frame(216);
    assert!(
        !wb.pointer_capture
            .allow_modal_confirm(ModalConfirmInput::PointerDown, 220)
    );
    assert_eq!(
        wb.resolve_lane_b_quarantine(LaneBDecision::Rejected)
            .as_deref(),
        Some("bundle-27")
    );
    assert!(
        wb.pointer_capture
            .allow_modal_confirm(ModalConfirmInput::PointerDown, 225)
    );
    let rep2 = wb
        .step_frame(233)
        .unwrap_or_else(|e| panic!("step_frame after lane b dismiss failed: {e}"));
    assert!(rep2.painted);
    assert_eq!(rep2.dirty_panes, 4);
}

#[test]
fn reopening_airgap_receipt_or_proximity_pairing_modal_deduplicates_stack() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    let r1 = AirgapReceiptPrompt {
        receipt_id: "rcpt-dup-1".to_owned(),
        issuer_key_id: "org-key-1".to_owned(),
        org_mdm_authorized: true,
        expires_in_secs: 600,
    };
    let r2 = AirgapReceiptPrompt {
        receipt_id: "rcpt-dup-2".to_owned(),
        ..r1.clone()
    };
    assert!(wb.open_airgap_receipt_modal(r1).is_ok());
    assert!(wb.open_airgap_receipt_modal(r2.clone()).is_ok());
    assert_eq!(wb.airgap_view().pending_receipt, Some(r2));
    assert!(
        wb.resolve_safety_modal(AIRGAP_RECEIPT_MODAL_ID, SafetyDecision::Allow)
            .is_some()
    );
    assert!(!wb.overlays.has_active_unminimized_safety_modal());
    assert!(wb.pointer_capture().modal_cooldown_until_ms().is_none());

    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Clear,
    ));
    wb.set_proximity_view(ProximityViewModel::active(900, None));
    let p1 = ProximityPairingSheet {
        peer_short_fingerprint: "aa11bb22".to_owned(),
        session_ttl_secs: 900,
        foreground_manual_only: true,
    };
    let p2 = ProximityPairingSheet {
        peer_short_fingerprint: "cc33dd44".to_owned(),
        ..p1.clone()
    };
    assert_eq!(wb.open_proximity_pairing_modal(p1), Ok(true));
    assert_eq!(wb.open_proximity_pairing_modal(p2.clone()), Ok(true));
    assert_eq!(wb.proximity_view().pairing_sheet, Some(p2));
    wb.set_proximity_view(ProximityViewModel::disabled());
    assert!(!wb.overlays.has_active_unminimized_safety_modal());
    assert!(wb.pointer_capture().modal_cooldown_until_ms().is_none());
}

#[test]
fn modal_active_accessors_fail_closed_on_invalid_payloads_and_airgap() {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    let receipt = AirgapReceiptPrompt {
        receipt_id: "rcpt-ok-1".to_owned(),
        issuer_key_id: "org-key-1".to_owned(),
        org_mdm_authorized: true,
        expires_in_secs: 600,
    };
    assert!(wb.open_airgap_receipt_modal(receipt).is_ok());
    assert!(wb.airgap_pending_receipt_active());
    if let Some(ref mut pending) = wb.airgap_view.pending_receipt {
        pending.receipt_id = "CONIN$".to_owned();
    }
    assert!(!wb.airgap_pending_receipt_active());

    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Clear,
    ));
    wb.set_proximity_view(ProximityViewModel::active(900, None));
    let sheet = ProximityPairingSheet {
        peer_short_fingerprint: "aa11bb22".to_owned(),
        session_ttl_secs: 900,
        foreground_manual_only: true,
    };
    assert_eq!(wb.open_proximity_pairing_modal(sheet), Ok(true));
    assert!(wb.proximity_pairing_active());

    if let Some(ref mut active) = wb.proximity_view.pairing_sheet {
        active.foreground_manual_only = false;
    }
    assert!(!wb.proximity_pairing_active());
    if let Some(ref mut active) = wb.proximity_view.pairing_sheet {
        active.foreground_manual_only = true;
    }
    assert!(wb.proximity_pairing_active());

    wb.airgap_view.egress_state = AirgapBadgeState::AirgapLocal;
    assert!(!wb.proximity_pairing_active());
}

#[test]
fn lane_b_quarantine_view_fails_closed_on_direct_mutation() {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    assert!(
        wb.open_lane_b_quarantine_diff("bundle-01", "+ok\n", 10)
            .is_ok()
    );
    assert!(wb.lane_b_quarantine_view().is_some());

    if let Some(ref mut view) = wb.lane_b_quarantine {
        view.active = false;
    }
    assert!(wb.lane_b_quarantine_view().is_none());

    if let Some(ref mut view) = wb.lane_b_quarantine {
        view.active = true;
        view.bundle_id = "   ".to_owned();
    }
    assert!(wb.lane_b_quarantine_view().is_none());

    if let Some(ref mut view) = wb.lane_b_quarantine {
        view.bundle_id = "bad\u{202E}id".to_owned();
    }
    assert!(wb.lane_b_quarantine_view().is_none());

    if let Some(ref mut view) = wb.lane_b_quarantine {
        view.bundle_id = "a".repeat(65);
    }
    assert!(wb.lane_b_quarantine_view().is_none());

    if let Some(ref mut view) = wb.lane_b_quarantine {
        view.bundle_id = "bundle-01".to_owned();
    }
    assert!(wb.lane_b_quarantine_view().is_some());
}

#[test]
fn proximity_pairing_active_fails_closed_on_inactive_or_invalid_proximity_view() {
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
    wb.set_proximity_view(ProximityViewModel::active(900, None));
    let sheet = ProximityPairingSheet {
        peer_short_fingerprint: "aa11bb22".to_owned(),
        session_ttl_secs: 900,
        foreground_manual_only: true,
    };
    assert_eq!(wb.open_proximity_pairing_modal(sheet), Ok(true));
    assert!(wb.proximity_pairing_active());

    wb.proximity_view.radio_active = false;
    assert!(!wb.proximity_pairing_active());
    wb.proximity_view.radio_active = true;
    assert!(wb.proximity_pairing_active());

    wb.proximity_view.ttl_remaining_secs = 0;
    assert!(!wb.proximity_pairing_active());
    wb.proximity_view.ttl_remaining_secs = 900;
    assert!(wb.proximity_pairing_active());

    wb.proximity_view.hostname_exposure_warning = "   ".to_owned();
    assert!(!wb.proximity_pairing_active());

    let snap =
        crate::snapshot::dump_workbench_state_json(&wb, crate::snapshot::SnapshotCaps::default());
    assert!(snap.contains("\"proximity_pairing_active\":false"));
}

#[test]
fn resolve_lane_b_quarantine_fails_closed_on_invalid_or_inactive_state() {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    assert!(
        wb.open_lane_b_quarantine_diff("bundle-01", "+ok\n", 10)
            .is_ok()
    );
    if let Some(ref mut view) = wb.lane_b_quarantine {
        view.bundle_id = "bad\u{202E}id".to_owned();
    }
    assert_eq!(wb.resolve_lane_b_quarantine(LaneBDecision::Approved), None);
    assert!(wb.lane_b_quarantine_view().is_none());
    assert_eq!(
        wb.pane_text[PaneId::Diff as usize],
        "[Lane B diff rejected]"
    );

    assert!(
        wb.open_lane_b_quarantine_diff("bundle-02", "+ok\n", 20)
            .is_ok()
    );
    if let Some(ref mut view) = wb.lane_b_quarantine {
        view.active = false;
    }
    assert_eq!(wb.resolve_lane_b_quarantine(LaneBDecision::Approved), None);
    assert_eq!(
        wb.pane_text[PaneId::Diff as usize],
        "[Lane B diff rejected]"
    );
}

#[test]
fn lane_b_modal_resolution_agrees_across_interfaces() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    for (decision, typed) in [
        (SafetyDecision::Allow, LaneBDecision::Approved),
        (SafetyDecision::Deny, LaneBDecision::Rejected),
    ] {
        for route in ["typed", "by_id", "active"] {
            for state in ["valid", "inactive", "invalid", "missing"] {
                assert_eq!(
                    wb.open_lane_b_quarantine_diff("bundle", "+safe", 10),
                    Ok(false)
                );
                match state {
                    "inactive" => wb
                        .lane_b_quarantine
                        .iter_mut()
                        .for_each(|v| v.active = false),
                    "invalid" => wb
                        .lane_b_quarantine
                        .iter_mut()
                        .for_each(|v| v.bundle_id.clear()),
                    "missing" => wb.lane_b_quarantine = None,
                    _ => {}
                }
                let valid = state == "valid";
                let resolved = match route {
                    "typed" => wb.resolve_lane_b_quarantine(typed).is_some(),
                    "by_id" => wb
                        .resolve_safety_modal(LANE_B_QUARANTINE_MODAL_ID, decision)
                        .is_some(),
                    _ => wb.resolve_active_safety_modal(decision).is_some(),
                };
                assert_eq!(resolved, valid, "{route} {state} {decision:?}");
                let expected = if valid && decision == SafetyDecision::Allow {
                    "+safe"
                } else {
                    "[Lane B diff rejected]"
                };
                assert_eq!(
                    wb.pane_text[PaneId::Diff as usize],
                    expected,
                    "{route} {state}"
                );
                assert_eq!(wb.focused(), PaneId::Diff);
                assert!(wb.lane_b_quarantine.is_none());
                assert!(!wb.overlays.has_active_unminimized_safety_modal());
                assert!(wb.pointer_capture().modal_cooldown_until_ms().is_none());
            }
        }
    }
}
