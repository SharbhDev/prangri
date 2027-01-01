use super::*;

#[test]
fn airgap_view_model_matches_posture() {
    let local = AirgapViewModel::from_posture(AirgapBadgeState::AirgapLocal, RadioAdvisory::Clear);
    assert_eq!(local.badge_label, AIRGAP_BADGE_LOCAL);
    assert_eq!(local.egress_state, AirgapBadgeState::AirgapLocal);
    assert_eq!(local.radio_advisory, RadioAdvisory::Clear);
    assert!(local.lane_b_diff_sanitized);
    assert!(local.pending_receipt.is_none());

    let lan = AirgapViewModel::from_posture(AirgapBadgeState::LanVpnMesh, RadioAdvisory::Partial);
    assert_eq!(lan.badge_label, "LAN:MESH");
    let relay =
        AirgapViewModel::from_posture(AirgapBadgeState::InternetRelay, RadioAdvisory::Active);
    assert_eq!(relay.badge_label, "EGRESS:RELAY");
}

#[test]
fn dtn_spool_hud_view_fails_closed_on_u32_counter_overflow() {
    assert_eq!(
        DtnSpoolHudView::from_wire(Some("gatt"), u32::MAX, u32::MAX, 1, 0),
        DtnSpoolHudView::disabled()
    );
    let overflow = DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: u32::MAX,
        control_bundles: u32::MAX,
        bulk_bundles: 1,
        tombstones: 0,
    };
    assert!(overflow.to_binary_wire().is_err());
    assert_eq!(overflow.summary_badge(), None);

    let mut raw = [0u8; DTN_TELEMETRY_WIRE_BYTES];
    raw[0] = 2;
    raw[1..5].copy_from_slice(&u32::MAX.to_le_bytes());
    raw[5..9].copy_from_slice(&u32::MAX.to_le_bytes());
    raw[9..13].copy_from_slice(&1u32.to_le_bytes());
    assert!(DtnSpoolHudView::from_binary_wire(&raw).is_err());
}

#[test]
fn dtn_spool_hud_binary_wire_matches_shulni_and_fails_closed() {
    let disabled = DtnSpoolHudView::disabled();
    let dis_bytes = disabled
        .to_binary_wire()
        .unwrap_or_else(|e| panic!("encode disabled failed: {e}"));
    assert_eq!(dis_bytes, [0u8; DTN_TELEMETRY_WIRE_BYTES]);
    assert_eq!(DtnSpoolHudView::from_binary_wire(&dis_bytes), Ok(disabled));

    let l2cap = DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 7,
        control_bundles: 2,
        bulk_bundles: 4,
        tombstones: 3,
    };
    let wire = l2cap
        .to_binary_wire()
        .unwrap_or_else(|e| panic!("encode l2cap failed: {e}"));
    assert_eq!(wire[0], 2);
    assert_eq!(wire[1..5], 7u32.to_le_bytes());
    assert_eq!(wire[5..9], 2u32.to_le_bytes());
    assert_eq!(wire[9..13], 4u32.to_le_bytes());
    assert_eq!(wire[13..17], 3u32.to_le_bytes());
    assert_eq!(DtnSpoolHudView::from_binary_wire(&wire), Ok(l2cap));

    let gatt = DtnSpoolHudView {
        transport: DtnTransportMode::Gatt,
        queued_bundles: 3,
        control_bundles: 1,
        bulk_bundles: 2,
        tombstones: 0,
    };
    let gatt_wire = gatt
        .to_binary_wire()
        .unwrap_or_else(|e| panic!("encode gatt failed: {e}"));
    assert_eq!(gatt_wire[0], 1);
    assert_eq!(DtnSpoolHudView::from_binary_wire(&gatt_wire), Ok(gatt));

    // Fail-closed checks: short, trailing, bad mode, disabled+nonzero, queued < ctrl+bulk.
    assert!(DtnSpoolHudView::from_binary_wire(&wire[..16]).is_err());
    let mut trailing = [0u8; DTN_TELEMETRY_WIRE_BYTES + 1];
    trailing[..DTN_TELEMETRY_WIRE_BYTES].copy_from_slice(&wire);
    assert!(DtnSpoolHudView::from_binary_wire(&trailing).is_err());
    let mut bad_mode = wire;
    bad_mode[0] = 9;
    assert!(DtnSpoolHudView::from_binary_wire(&bad_mode).is_err());
    let mut bad_disabled = [0u8; DTN_TELEMETRY_WIRE_BYTES];
    bad_disabled[1..5].copy_from_slice(&1u32.to_le_bytes());
    assert!(DtnSpoolHudView::from_binary_wire(&bad_disabled).is_err());
    let mut bad_queued = wire;
    bad_queued[1..5].copy_from_slice(&5u32.to_le_bytes());
    assert!(DtnSpoolHudView::from_binary_wire(&bad_queued).is_err());
}

#[test]
fn proximity_view_model_active_and_airgap_override() {
    let sheet = ProximityPairingSheet {
        peer_short_fingerprint: "ab12cd34".to_owned(),
        session_ttl_secs: 14_400,
        foreground_manual_only: true,
    };
    let active = ProximityViewModel::active(3_600, Some(sheet.clone()));
    assert!(active.radio_active);
    assert_eq!(active.posture, ProximityPostureView::PairedTeamDtn);
    assert_eq!(active.badge_label, PROXIMITY_BADGE_ACTIVE);
    assert_eq!(active.ttl_remaining_secs, 3_600);
    assert_eq!(
        active.hostname_exposure_warning,
        PROXIMITY_HOSTNAME_EXPOSURE_WARNING
    );
    assert_eq!(
        active.controller_power_disclosure,
        PROXIMITY_CONTROLLER_POWER_DISCLOSURE
    );
    assert_eq!(
        active.oversize_fallback_hint,
        PROXIMITY_OVERSIZE_FALLBACK_HINT
    );
    assert_eq!(active.pairing_sheet, Some(sheet));

    let overridden = ProximityViewModel::for_airgap_override();
    assert!(!overridden.radio_active);
    assert_eq!(overridden.posture, ProximityPostureView::Disabled);
    assert_eq!(overridden.ttl_remaining_secs, 0);
    assert!(overridden.badge_label.is_empty());
    assert!(overridden.pairing_sheet.is_none());
}

#[test]
fn proximity_view_model_active_zero_ttl_and_validate_fail_closed() {
    assert_eq!(
        ProximityViewModel::active(0, None),
        ProximityViewModel::disabled()
    );
    let bad_sheet = ProximityPairingSheet {
        peer_short_fingerprint: "-bad".to_owned(),
        session_ttl_secs: 60,
        foreground_manual_only: true,
    };
    let sanitized = ProximityViewModel::active(60, Some(bad_sheet.clone()));
    assert!(sanitized.is_active_valid());
    assert!(sanitized.pairing_sheet.is_none());
    assert_eq!(sanitized.validate(), Ok(()));
    assert_eq!(ProximityViewModel::disabled().validate(), Ok(()));

    let mut zero_ttl = ProximityViewModel::active(60, None);
    zero_ttl.ttl_remaining_secs = 0;
    assert!(!zero_ttl.is_active_valid());
    assert!(zero_ttl.validate().is_err());

    let mut bad_posture = ProximityViewModel::active(60, None);
    bad_posture.posture = ProximityPostureView::Disabled;
    assert!(!bad_posture.is_active_valid());
    assert!(bad_posture.validate().is_err());

    let mut bad_active_sheet = ProximityViewModel::active(60, None);
    bad_active_sheet.pairing_sheet = Some(bad_sheet);
    assert!(bad_active_sheet.validate().is_err());

    let mut inactive_with_sheet = ProximityViewModel::disabled();
    inactive_with_sheet.pairing_sheet = Some(ProximityPairingSheet {
        peer_short_fingerprint: "ab12cd34".to_owned(),
        session_ttl_secs: 60,
        foreground_manual_only: true,
    });
    assert!(inactive_with_sheet.validate().is_err());
}

#[test]
fn proximity_active_and_validate_enforce_max_ttl_ceiling() {
    let max_ok = ProximityViewModel::active(PROXIMITY_MAX_TTL_SECS, None);
    assert!(max_ok.is_active_valid());
    assert_eq!(max_ok.validate(), Ok(()));

    assert_eq!(
        ProximityViewModel::active(PROXIMITY_MAX_TTL_SECS + 1, None),
        ProximityViewModel::disabled()
    );

    let mut mutated = max_ok;
    mutated.ttl_remaining_secs = PROXIMITY_MAX_TTL_SECS + 1;
    assert!(!mutated.is_active_valid());
    assert!(mutated.validate().is_err());
}

#[test]
fn receipt_prompt_rejects_dot_edges_and_windows_reserved_stems() {
    let valid = AirgapReceiptPrompt {
        receipt_id: "rcpt-01".to_owned(),
        issuer_key_id: "org-key:2026".to_owned(),
        org_mdm_authorized: true,
        expires_in_secs: 300,
    };
    assert_eq!(valid.validate(), Ok(()));
    for bad in [".hidden", "rcpt.", "CON", "NUL.txt", "com1"] {
        assert!(
            AirgapReceiptPrompt {
                receipt_id: bad.to_owned(),
                ..valid.clone()
            }
            .validate()
            .is_err(),
            "expected receipt_id rejection for {bad:?}"
        );
        assert!(
            AirgapReceiptPrompt {
                issuer_key_id: bad.to_owned(),
                ..valid.clone()
            }
            .validate()
            .is_err(),
            "expected issuer_key_id rejection for {bad:?}"
        );
    }
}

#[test]
fn sanitize_lane_b_strips_ansi_control_and_bidi() {
    let raw = "\x1b[31m+added\x1b[0m\tline\n\x1b]0;spoofed\x07\x1b]8;;https://evil\x1b\\ok\u{202E}rlo\u{200B}zw\x00\u{0085}café";
    assert_eq!(sanitize_lane_b_text(raw), "+added\tline\nokrlozwcafé");
}

#[test]
fn pairing_sheet_validate_fails_closed_on_invalid_fields() {
    let valid = ProximityPairingSheet {
        peer_short_fingerprint: "ab12cd34".to_owned(),
        session_ttl_secs: 3_600,
        foreground_manual_only: true,
    };
    assert_eq!(valid.validate(), Ok(()));
    assert!(
        ProximityPairingSheet {
            foreground_manual_only: false,
            ..valid.clone()
        }
        .validate()
        .is_err()
    );
    assert!(
        ProximityPairingSheet {
            session_ttl_secs: 0,
            ..valid.clone()
        }
        .validate()
        .is_err()
    );
    assert!(
        ProximityPairingSheet {
            session_ttl_secs: 86_401,
            ..valid.clone()
        }
        .validate()
        .is_err()
    );
    assert!(
        ProximityPairingSheet {
            peer_short_fingerprint: "   ".to_owned(),
            ..valid.clone()
        }
        .validate()
        .is_err()
    );
    assert!(
        ProximityPairingSheet {
            peer_short_fingerprint: "ab\x1b[31m".to_owned(),
            ..valid.clone()
        }
        .validate()
        .is_err()
    );
    for bad_fp in [" ab12cd34", "ab12cd34 ", "-ab12cd34"] {
        assert!(
            ProximityPairingSheet {
                peer_short_fingerprint: bad_fp.to_owned(),
                ..valid.clone()
            }
            .validate()
            .is_err(),
            "expected rejection for fingerprint {bad_fp:?}"
        );
    }
}

#[test]
fn airgap_receipt_prompt_validate_fails_closed_on_invalid_fields() {
    let valid = AirgapReceiptPrompt {
        receipt_id: "rcpt-01:ab_c.1".to_owned(),
        issuer_key_id: "org-key:2026".to_owned(),
        org_mdm_authorized: true,
        expires_in_secs: 3_600,
    };
    assert_eq!(valid.validate(), Ok(()));
    assert!(
        AirgapReceiptPrompt {
            receipt_id: "   ".to_owned(),
            ..valid.clone()
        }
        .validate()
        .is_err()
    );
    assert!(
        AirgapReceiptPrompt {
            receipt_id: "bad id".to_owned(),
            ..valid.clone()
        }
        .validate()
        .is_err()
    );
    for bad_id in [".", "..", "a..b", "-rcpt"] {
        assert!(
            AirgapReceiptPrompt {
                receipt_id: bad_id.to_owned(),
                ..valid.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            AirgapReceiptPrompt {
                issuer_key_id: bad_id.to_owned(),
                ..valid.clone()
            }
            .validate()
            .is_err()
        );
    }
    assert!(
        AirgapReceiptPrompt {
            issuer_key_id: "key\x1b[31m".to_owned(),
            ..valid.clone()
        }
        .validate()
        .is_err()
    );
    assert!(
        AirgapReceiptPrompt {
            issuer_key_id: "a".repeat(129),
            ..valid.clone()
        }
        .validate()
        .is_err()
    );
    assert!(
        AirgapReceiptPrompt {
            expires_in_secs: 0,
            ..valid.clone()
        }
        .validate()
        .is_err()
    );
    assert!(
        AirgapReceiptPrompt {
            expires_in_secs: AirgapReceiptPrompt::MAX_EXPIRES_IN_SECS + 1,
            ..valid
        }
        .validate()
        .is_err()
    );
}

#[test]
fn dtn_spool_hud_from_wire_normalizes_and_fails_closed() {
    assert_eq!(
        DtnTransportMode::from_wire("gatt"),
        Some(DtnTransportMode::Gatt)
    );
    assert_eq!(
        DtnTransportMode::from_wire("l2cap_coc"),
        Some(DtnTransportMode::L2capCoc)
    );
    assert_eq!(DtnTransportMode::from_wire("invalid"), None);
    assert_eq!(DtnTransportMode::Disabled.badge_label(), None);
    assert_eq!(DtnTransportMode::Gatt.badge_label(), Some("GATT"));
    assert_eq!(DtnTransportMode::L2capCoc.badge_label(), Some("L2CAP"));

    assert_eq!(
        DtnSpoolHudView::from_wire(None, 5, 2, 3, 1),
        DtnSpoolHudView::disabled()
    );
    assert_eq!(
        DtnSpoolHudView::from_wire(Some("ble_mesh"), 5, 2, 3, 1),
        DtnSpoolHudView::disabled()
    );
    let l2cap = DtnSpoolHudView::from_wire(Some("l2cap_coc"), 1, 2, 3, 4);
    assert_eq!(l2cap.transport, DtnTransportMode::L2capCoc);
    assert_eq!(l2cap.queued_bundles, 5);
    assert_eq!(
        l2cap.summary_badge().as_deref(),
        Some("[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=4")
    );
    let gatt = DtnSpoolHudView::from_wire(Some("gatt"), 8, 1, 2, 0);
    assert_eq!(
        gatt.summary_badge().as_deref(),
        Some("[BLE:GATT] q=8 ctrl=1 bulk=2 tomb=0")
    );
}

#[test]
fn sanitize_lane_b_strips_c1_csi_and_ecma48_string_sequences() {
    let raw = "\u{009B}31mred\x1bP+q544e\x1b\\\x1b_apc\u{009C}\u{009D}0;title\x07safe";
    assert_eq!(sanitize_lane_b_text(raw), "redsafe");
}

#[test]
fn sanitize_lane_b_strips_unicode_tags_and_pairing_rejects_them() {
    assert_eq!(
        sanitize_lane_b_text("ok\u{E0001}hidden\u{E0041}!"),
        "okhidden!"
    );
    let sheet = ProximityPairingSheet {
        peer_short_fingerprint: "ab12\u{E0001}cd34".to_owned(),
        session_ttl_secs: 3_600,
        foreground_manual_only: true,
    };
    assert!(sheet.validate().is_err());
}

#[test]
fn pairing_sheet_rejects_trimmed_control_and_bidi_chars() {
    for bad_fp in ["\nab12cd34\r", "ab12cd34\t", "ab12\u{202E}cd34"] {
        let sheet = ProximityPairingSheet {
            peer_short_fingerprint: bad_fp.to_owned(),
            session_ttl_secs: 3_600,
            foreground_manual_only: true,
        };
        assert!(
            sheet.validate().is_err(),
            "expected rejection for fingerprint {bad_fp:?}"
        );
    }
}

#[test]
fn sanitize_and_pairing_sheet_cover_tags_line_separators_and_fillers() {
    let hostile = "ok\u{E0001}\u{E0041}\u{2028}\u{2029}\u{3164}\u{180E}end";
    assert_eq!(sanitize_lane_b_text(hostile), "okend");
    for bad_ch in [
        '\u{E0001}',
        '\u{E0041}',
        '\u{2028}',
        '\u{2029}',
        '\u{3164}',
        '\u{180E}',
    ] {
        let sheet = ProximityPairingSheet {
            peer_short_fingerprint: format!("ab{bad_ch}cd"),
            session_ttl_secs: 3_600,
            foreground_manual_only: true,
        };
        assert!(
            sheet.validate().is_err(),
            "expected rejection for U+{:04X}",
            bad_ch as u32
        );
    }
}

#[test]
fn receipt_and_pairing_reject_leading_trailing_whitespace_and_oversized_padding() {
    let valid_receipt = AirgapReceiptPrompt {
        receipt_id: "rcpt-01".to_owned(),
        issuer_key_id: "org-key:2026".to_owned(),
        org_mdm_authorized: true,
        expires_in_secs: 600,
    };
    for bad in [
        "\nrcpt-01\r",
        " rcpt-01",
        "rcpt-01\t",
        "\u{2028}rcpt-01",
        "\u{00A0}rcpt-01",
    ] {
        assert!(
            AirgapReceiptPrompt {
                receipt_id: bad.to_owned(),
                ..valid_receipt.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            AirgapReceiptPrompt {
                issuer_key_id: bad.to_owned(),
                ..valid_receipt.clone()
            }
            .validate()
            .is_err()
        );
    }

    let valid_sheet = ProximityPairingSheet {
        peer_short_fingerprint: "ab12 cd34".to_owned(),
        session_ttl_secs: 600,
        foreground_manual_only: true,
    };
    assert_eq!(valid_sheet.validate(), Ok(()));
    for bad_fp in [
        format!("{}ab12", " ".repeat(64)),
        "\u{00A0}ab12cd34".to_owned(),
        "\u{3000}ab12cd34".to_owned(),
        "ab12\u{FE0F}cd34".to_owned(),
    ] {
        assert!(
            ProximityPairingSheet {
                peer_short_fingerprint: bad_fp,
                ..valid_sheet.clone()
            }
            .validate()
            .is_err()
        );
    }
}

#[test]
fn sanitize_lane_b_handles_malformed_csi_nf_esc_and_variation_selectors() {
    assert_eq!(sanitize_lane_b_text("\x1b[31\n+added"), "\n+added");
    assert_eq!(sanitize_lane_b_text("\x1b(B\x1b#8\x1b%Gclean"), "clean");
    assert_eq!(sanitize_lane_b_text("\x1b Bearer tok999"), " Bearer tok999");
    assert_eq!(sanitize_lane_b_text("\x1bBearer tok999"), "Bearer tok999");
    assert_eq!(sanitize_lane_b_text("\x1b[2 qok\u{009B}0 q!"), "ok!");
    assert_eq!(
        sanitize_lane_b_text("a\u{FE0F}b\u{E0100}c\u{FFF9}d\u{206A}e"),
        "abcde"
    );
}

#[test]
fn proximity_view_model_validate_rejects_spoofed_inactive_fields_and_unsafe_disclosures() {
    assert_eq!(ProximityViewModel::disabled().validate(), Ok(()));
    assert_eq!(ProximityViewModel::active(60, None).validate(), Ok(()));

    let mut spoof_posture = ProximityViewModel::disabled();
    spoof_posture.posture = ProximityPostureView::PairedTeamDtn;
    assert!(spoof_posture.validate().is_err());

    let mut spoof_ttl = ProximityViewModel::disabled();
    spoof_ttl.ttl_remaining_secs = 60;
    assert!(spoof_ttl.validate().is_err());

    let mut spoof_badge = ProximityViewModel::disabled();
    spoof_badge.badge_label = "BLE:ACTIVE".to_owned();
    assert!(spoof_badge.validate().is_err());

    let mut empty_badge = ProximityViewModel::active(60, None);
    empty_badge.badge_label.clear();
    assert!(empty_badge.validate().is_err());

    let mut bidi_badge = ProximityViewModel::active(60, None);
    bidi_badge.badge_label = "BLE:\u{202E}ACTIVE".to_owned();
    assert!(bidi_badge.validate().is_err());

    let mut empty_disc = ProximityViewModel::active(60, None);
    empty_disc.controller_power_disclosure.clear();
    assert!(empty_disc.validate().is_err());

    let mut bidi_disc = ProximityViewModel::active(60, None);
    bidi_disc.hostname_exposure_warning = "OS 0x2A00 \u{202E}warn".to_owned();
    assert!(bidi_disc.validate().is_err());
}

#[test]
fn airgap_view_model_validate_and_reserved_stems_fail_closed() {
    let local = AirgapViewModel::from_posture(AirgapBadgeState::AirgapLocal, RadioAdvisory::Clear);
    assert_eq!(local.validate(), Ok(()));
    let lan = AirgapViewModel::from_posture(AirgapBadgeState::LanVpnMesh, RadioAdvisory::Partial);
    assert_eq!(lan.validate(), Ok(()));
    let relay =
        AirgapViewModel::from_posture(AirgapBadgeState::InternetRelay, RadioAdvisory::Active);
    assert_eq!(relay.validate(), Ok(()));

    for bad_badge in [
        "",
        "AIRGAP:\x1b[31m",
        "AIRGAP:\u{202E}LOCAL",
        "AIRGAP\nLOCAL",
    ] {
        let mut model = local.clone();
        model.badge_label = bad_badge.to_owned();
        assert!(
            model.validate().is_err(),
            "expected badge_label rejection for {bad_badge:?}"
        );
    }

    let mut bad_receipt = local.clone();
    bad_receipt.pending_receipt = Some(AirgapReceiptPrompt {
        receipt_id: "CONIN$".to_owned(),
        issuer_key_id: "org-key:2026".to_owned(),
        org_mdm_authorized: true,
        expires_in_secs: 60,
    });
    assert!(bad_receipt.validate().is_err());

    let mut good_receipt = local;
    good_receipt.pending_receipt = Some(AirgapReceiptPrompt {
        receipt_id: "rcpt-50".to_owned(),
        issuer_key_id: "org-key:2026".to_owned(),
        org_mdm_authorized: true,
        expires_in_secs: 60,
    });
    assert_eq!(good_receipt.validate(), Ok(()));

    for reserved in ["CONIN$", "CONOUT$", "conout$.txt", "CON .txt"] {
        assert!(
            is_windows_reserved_stem(reserved),
            "expected reserved stem match for {reserved:?}"
        );
    }
}

#[test]
fn dtn_spool_hud_validate_and_summary_badge_reject_invalid_counters() {
    assert_eq!(DtnSpoolHudView::disabled().validate(), Ok(()));
    assert_eq!(DtnSpoolHudView::disabled().summary_badge(), None);

    let disabled_nonzero = DtnSpoolHudView {
        transport: DtnTransportMode::Disabled,
        queued_bundles: 1,
        control_bundles: 0,
        bulk_bundles: 0,
        tombstones: 0,
    };
    assert!(disabled_nonzero.validate().is_err());
    assert_eq!(disabled_nonzero.summary_badge(), None);

    let underreported = DtnSpoolHudView {
        transport: DtnTransportMode::Gatt,
        queued_bundles: 1,
        control_bundles: 2,
        bulk_bundles: 1,
        tombstones: 0,
    };
    assert!(underreported.validate().is_err());
    assert_eq!(underreported.summary_badge(), None);

    let overflow = DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: u32::MAX,
        control_bundles: u32::MAX,
        bulk_bundles: 1,
        tombstones: 0,
    };
    assert!(overflow.validate().is_err());
    assert_eq!(overflow.summary_badge(), None);

    let valid = DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 5,
        control_bundles: 2,
        bulk_bundles: 3,
        tombstones: 1,
    };
    assert_eq!(valid.validate(), Ok(()));
    assert_eq!(
        valid.summary_badge().as_deref(),
        Some("[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1")
    );
}

#[test]
fn view_model_validators_reject_whitespace_only_badges_and_disclosures() {
    let airgap_ok =
        AirgapViewModel::from_posture(AirgapBadgeState::AirgapLocal, RadioAdvisory::Clear);
    assert_eq!(airgap_ok.validate(), Ok(()));
    let mut airgap_bad = airgap_ok;
    airgap_bad.badge_label = "   ".to_owned();
    assert!(airgap_bad.validate().is_err());

    let prox_ok = ProximityViewModel::active(900, None);
    assert_eq!(prox_ok.validate(), Ok(()));

    let mut bad_badge = prox_ok.clone();
    bad_badge.badge_label = "   ".to_owned();
    assert!(bad_badge.validate().is_err());

    let mut bad_host = prox_ok.clone();
    bad_host.hostname_exposure_warning = "   ".to_owned();
    assert!(bad_host.validate().is_err());

    let mut bad_power = prox_ok.clone();
    bad_power.controller_power_disclosure = "   ".to_owned();
    assert!(bad_power.validate().is_err());

    let mut bad_fallback = prox_ok;
    bad_fallback.oversize_fallback_hint = "   ".to_owned();
    assert!(bad_fallback.validate().is_err());
}
