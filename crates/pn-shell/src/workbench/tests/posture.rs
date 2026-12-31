use super::*;

#[test]
fn posture_badges_default_airgap_and_enforce_airgap_override() {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    assert_eq!(wb.airgap_view().egress_state, AirgapBadgeState::AirgapLocal);
    assert!(!wb.proximity_view().radio_active);
    assert_eq!(wb.posture_badges(), vec!["AIRGAP:LOCAL"]);
    assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");

    // Activating proximity while AirgapLocal is set must remain disabled.
    wb.set_proximity_view(ProximityViewModel::active(3_600, None));
    assert!(!wb.proximity_view().radio_active);
    assert_eq!(wb.posture_badges(), vec!["AIRGAP:LOCAL"]);

    assert!(wb.step_frame(0).is_ok());
    let hash_airgap = wb.fnv1a64();

    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Partial,
    ));
    wb.set_proximity_view(ProximityViewModel::active(1_800, None));
    assert!(wb.proximity_view().radio_active);
    assert_eq!(wb.posture_badges(), vec!["LAN:MESH", "BLE:ACTIVE"]);
    assert_eq!(wb.header_badge_text(), "[LAN:MESH] [BLE:ACTIVE]");

    assert!(wb.step_frame(20_000).is_ok());
    assert_ne!(wb.fnv1a64(), hash_airgap);

    // Returning to AirgapLocal must force proximity back to disabled.
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::AirgapLocal,
        RadioAdvisory::Clear,
    ));
    assert!(!wb.proximity_view().radio_active);
    assert_eq!(wb.posture_badges(), vec!["AIRGAP:LOCAL"]);
    assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");
}

#[test]
fn set_airgap_local_dismisses_proximity_modal_and_syncs_optical_airgap_flag() {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        true,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Partial,
    ));
    wb.set_proximity_view(ProximityViewModel::active(900, None));
    let pairing = ProximityPairingSheet {
        peer_short_fingerprint: "ab12cd34".to_owned(),
        session_ttl_secs: 900,
        foreground_manual_only: true,
    };
    assert_eq!(wb.open_proximity_pairing_modal(pairing), Ok(true));
    let _ = wb.step_frame(16);
    assert!(
        !wb.pointer_capture
            .allow_modal_confirm(ModalConfirmInput::PointerDown, 20)
    );

    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::AirgapLocal,
        RadioAdvisory::Partial,
    ));
    assert!(wb.proximity_view().pairing_sheet.is_none());
    assert!(!wb.overlays.contains_layer(OverlayLayer::SafetyModal));
    assert!(
        wb.pointer_capture
            .allow_modal_confirm(ModalConfirmInput::PointerDown, 25)
    );
    let rep = wb
        .step_frame(33)
        .unwrap_or_else(|e| panic!("step_frame after airgap override failed: {e}"));
    assert!(rep.painted);
    assert_eq!(rep.dirty_panes, 4);

    // Optical frontier sheet airgap_enforced flag tracks egress posture transitions.
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Partial,
    ));
    let head = "0123456789abcdef0123456789abcdef01234567";
    let blake = "ab".repeat(32);
    let sheet = OpticalFrontierSheet::from_waterline_toml(
        format!(
            "version = 1\nworkspace_id = \"ws-sync-28\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1735689600\n"
        )
        .as_bytes(),
        1,
        false,
        true,
    )
    .unwrap_or_else(|e| panic!("build sheet failed: {e}"));
    assert_eq!(wb.open_optical_frontier_modal(sheet, 100), Ok(true));
    assert_eq!(
        wb.optical_frontier_badge().as_deref(),
        Some("[QR:1/1 SIG:UNVERIFIED] ws-sync-28 @ 0123456789ab")
    );
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::AirgapLocal,
        RadioAdvisory::Partial,
    ));
    assert!(
        wb.optical_frontier_sheet()
            .is_some_and(|s| s.airgap_enforced)
    );
    assert_eq!(
        wb.optical_frontier_badge().as_deref(),
        Some("[QR:1/1 SIG:UNVERIFIED AIRGAP] ws-sync-28 @ 0123456789ab")
    );
    assert_eq!(
        wb.header_badge_text(),
        "[AIRGAP:LOCAL] [QR:1/1 SIG:UNVERIFIED AIRGAP] ws-sync-28 @ 0123456789ab"
    );
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Partial,
    ));
    assert!(
        wb.optical_frontier_sheet()
            .is_some_and(|s| !s.airgap_enforced)
    );
    assert_eq!(
        wb.optical_frontier_badge().as_deref(),
        Some("[QR:1/1 SIG:UNVERIFIED] ws-sync-28 @ 0123456789ab")
    );
}

#[test]
fn set_proximity_view_disabled_dismisses_pairing_modal_fail_closed() {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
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
    wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 3,
        control_bundles: 1,
        bulk_bundles: 2,
        tombstones: 0,
    });
    let optical = OpticalFrontierSheet {
        workspace_id: "sharbh-main".to_owned(),
        repo_head_short: "e2bd4ded".to_owned(),
        frame_count: 3,
        signature_verified: true,
        airgap_enforced: false,
    };
    assert_eq!(wb.open_optical_frontier_modal(optical, 1), Ok(true));
    let sheet = ProximityPairingSheet {
        peer_short_fingerprint: "ab12cd34".to_owned(),
        session_ttl_secs: 900,
        foreground_manual_only: true,
    };
    assert_eq!(wb.open_proximity_pairing_modal(sheet.clone()), Ok(true));
    assert!(wb.pointer_capture().modal_cooldown_until_ms().is_some());
    wb.overlay_dirty = false;
    wb.dirty_panes = [false; 4];

    // Disabling radio while optical_frontier_modal is also mounted dismisses only the
    // pairing modal, disables DTN HUD, preserves the zero-RF optical frontier sheet,
    // repaints all panes, and keeps pointer capture held for the optical SafetyModal.
    wb.set_proximity_view(ProximityViewModel::disabled());
    assert!(
        wb.overlays
            .resolve_safety_modal(PROXIMITY_PAIRING_MODAL_ID, SafetyDecision::Deny)
            .is_none()
    );
    assert!(wb.overlays.has_active_unminimized_safety_modal());
    assert!(wb.pointer_capture().modal_cooldown_until_ms().is_some());
    assert!(wb.overlay_dirty);
    assert_eq!(wb.dirty_panes, [true, true, true, true]);
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
    assert!(wb.optical_frontier_sheet().is_some());
    assert_eq!(wb.telemetry().last_dirty_reason(), DirtyReason::Overlay);

    // When PROXIMITY_PAIRING_MODAL_ID is the sole SafetyModal, disabling radio releases
    // pointer capture cleanly.
    assert!(wb.dismiss_optical_frontier_modal().is_some());
    wb.set_proximity_view(ProximityViewModel::active(900, None));
    assert_eq!(wb.open_proximity_pairing_modal(sheet.clone()), Ok(true));
    assert!(wb.pointer_capture().modal_cooldown_until_ms().is_some());
    wb.overlay_dirty = false;
    wb.dirty_panes = [false; 4];
    wb.set_proximity_view(ProximityViewModel::disabled());
    assert!(
        wb.overlays
            .resolve_safety_modal(PROXIMITY_PAIRING_MODAL_ID, SafetyDecision::Deny)
            .is_none()
    );
    assert!(!wb.overlays.has_active_unminimized_safety_modal());
    assert!(wb.pointer_capture().modal_cooldown_until_ms().is_none());
    assert!(wb.overlay_dirty);
    assert_eq!(wb.dirty_panes, [true, true, true, true]);
    assert_eq!(wb.telemetry().last_dirty_reason(), DirtyReason::Overlay);

    // When another SafetyModal (AIRGAP_RECEIPT_MODAL_ID) remains mounted, pointer capture stays held.
    wb.set_proximity_view(ProximityViewModel::active(900, None));
    assert_eq!(wb.open_proximity_pairing_modal(sheet), Ok(true));
    let receipt = AirgapReceiptPrompt {
        receipt_id: "rcpt-pn-2".to_owned(),
        issuer_key_id: "org-key-1".to_owned(),
        org_mdm_authorized: true,
        expires_in_secs: 600,
    };
    assert!(wb.open_airgap_receipt_modal(receipt).is_ok());
    wb.set_proximity_view(ProximityViewModel::disabled());
    assert!(
        wb.overlays
            .resolve_safety_modal(PROXIMITY_PAIRING_MODAL_ID, SafetyDecision::Deny)
            .is_none()
    );
    assert!(wb.overlays.has_active_unminimized_safety_modal());
    assert!(wb.pointer_capture().modal_cooldown_until_ms().is_some());
    assert!(wb.airgap_view().pending_receipt.is_some());
}

#[test]
fn proximity_disclosure_lines_sanitize_hazards_and_include_active_dtn_hud() {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Clear,
    ));
    let mut dirty_prox = ProximityViewModel::active(900, None);
    dirty_prox.hostname_exposure_warning = "\x1b[31mBLE 0x2A00\u{202E} exposed\x1b[0m".to_owned();
    dirty_prox.oversize_fallback_hint = "srx bundle\u{202E} export".to_owned();
    wb.set_proximity_view(dirty_prox);
    let lines = wb.proximity_disclosure_lines();
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[0], "BLE 0x2A00 exposed");
    assert_eq!(lines[3], "Fallback: srx bundle export");

    wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 5,
        control_bundles: 2,
        bulk_bundles: 3,
        tombstones: 1,
    });
    let lines_with_hud = wb.proximity_disclosure_lines();
    assert_eq!(lines_with_hud.len(), 5);
    assert_eq!(lines_with_hud[4], "[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1");

    // Direct mutation of airgap_view to AirgapLocal still suppresses BLE badges and disclosures.
    wb.airgap_view =
        AirgapViewModel::from_posture(AirgapBadgeState::AirgapLocal, RadioAdvisory::Clear);
    assert!(wb.proximity_disclosure_lines().is_empty());
    assert!(!wb.posture_badges().contains(&"BLE:ACTIVE"));
    assert!(!wb.header_badge_text().contains("BLE:ACTIVE"));

    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Clear,
    ));
    wb.set_proximity_view(ProximityViewModel::disabled());
    assert!(wb.proximity_disclosure_lines().is_empty());
    assert!(!wb.posture_badges().contains(&"BLE:ACTIVE"));
    assert!(!wb.header_badge_text().contains("BLE:ACTIVE"));
}

#[test]
fn set_airgap_and_proximity_views_drop_invalid_sheets_and_sanitize_badges() {
    let mut wb = PrangriWorkbench::new(
        128,
        40,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        true,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    let mut airgap =
        AirgapViewModel::from_posture(AirgapBadgeState::LanVpnMesh, RadioAdvisory::Partial);
    airgap.badge_label = "\x1b[31mLAN:MESH\u{202E}".to_owned();
    airgap.pending_receipt = Some(AirgapReceiptPrompt {
        receipt_id: "-bad".to_owned(),
        issuer_key_id: "org-key:1".to_owned(),
        org_mdm_authorized: true,
        expires_in_secs: 60,
    });
    wb.set_airgap_view(airgap);
    assert_eq!(wb.airgap_view().badge_label, "LAN:MESH");
    assert!(wb.airgap_view().pending_receipt.is_none());

    let mut bad_manual = ProximityViewModel::active(
        60,
        Some(ProximityPairingSheet {
            peer_short_fingerprint: "ABCD-1234".to_owned(),
            session_ttl_secs: 60,
            foreground_manual_only: false,
        }),
    );
    bad_manual.badge_label = "\x1b[32mBLE:ACTIVE\u{200B}".to_owned();
    wb.set_proximity_view(bad_manual);
    assert_eq!(wb.proximity_view().badge_label, "BLE:ACTIVE");
    assert!(wb.proximity_view().pairing_sheet.is_none());

    wb.set_proximity_view(ProximityViewModel::active(
        60,
        Some(ProximityPairingSheet {
            peer_short_fingerprint: "-leading-dash".to_owned(),
            session_ttl_secs: 60,
            foreground_manual_only: true,
        }),
    ));
    assert!(wb.proximity_view().pairing_sheet.is_none());

    let mut inactive = ProximityViewModel::disabled();
    inactive.pairing_sheet = Some(ProximityPairingSheet {
        peer_short_fingerprint: "ABCD-1234".to_owned(),
        session_ttl_secs: 60,
        foreground_manual_only: true,
    });
    wb.set_proximity_view(inactive);
    assert!(wb.proximity_view().pairing_sheet.is_none());
}

#[test]
fn workbench_fails_closed_on_invalid_active_proximity_and_strips_badge_whitespace() {
    let mut wb = PrangriWorkbench::new(
        128,
        40,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        true,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    let mut airgap =
        AirgapViewModel::from_posture(AirgapBadgeState::LanVpnMesh, RadioAdvisory::Partial);
    airgap.badge_label = "\x1b[31mLAN\n:\rMESH\t!\u{202E}".to_owned();
    wb.set_airgap_view(airgap);
    assert_eq!(wb.airgap_view().badge_label, "LAN:MESH!");

    let mut active = ProximityViewModel::active(60, None);
    active.badge_label = "BLE\n:\rACTIVE\t!".to_owned();
    wb.set_proximity_view(active);
    assert_eq!(wb.proximity_view().badge_label, "BLE:ACTIVE!");
    let hud = DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 2,
        control_bundles: 1,
        bulk_bundles: 1,
        tombstones: 0,
    };
    wb.set_dtn_spool_hud(hud);
    assert!(wb.dtn_spool_hud_summary().is_some());

    let mut zero_ttl = ProximityViewModel::active(60, None);
    zero_ttl.ttl_remaining_secs = 0;
    assert_eq!(
        render_dtn_spool_hud_from_view(AirgapBadgeState::LanVpnMesh, &zero_ttl, &hud),
        ""
    );
    wb.set_proximity_view(zero_ttl);
    assert_eq!(wb.proximity_view(), &ProximityViewModel::disabled());
    assert_eq!(wb.dtn_spool_hud_summary(), None);
    assert!(wb.proximity_disclosure_lines().is_empty());
    assert_eq!(wb.posture_badges(), vec!["LAN:MESH!"]);

    let mut bad_posture = ProximityViewModel::active(60, None);
    bad_posture.posture = pn_seam::ProximityPostureView::Disabled;
    assert_eq!(
        render_dtn_spool_hud_from_view(AirgapBadgeState::LanVpnMesh, &bad_posture, &hud),
        ""
    );
    wb.set_proximity_view(bad_posture);
    assert_eq!(wb.proximity_view(), &ProximityViewModel::disabled());
}

#[test]
fn chrome_posture_canvas_defaults_repo_rejection_zone0_pierce_and_a11y_floor() {
    use pn_core::{
        ChromePolicyOverride, ChromePosture, DisplayOp, OverlayEntry, OverlayLayer, Rect,
        SafetyDecision, Zone0PinReason,
    };
    use pn_platform::KeyChord;
    use pn_sbc::KeyEvent;

    let mut wb = match PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) {
        Ok(w) => w,
        Err(err) => panic!("workbench init: {err}"),
    };
    assert_eq!(wb.chrome_posture(), ChromePosture::Canvas);
    let init_policy = wb.resolved_chrome_policy();
    assert_eq!(init_policy.effective_posture, ChromePosture::Canvas);
    assert_eq!(init_policy.override_reason, ChromePolicyOverride::Default);
    assert!(!init_policy.zone0_pierced);
    assert!(!wb.chrome_repo_override_rejected());

    let rep0 = match wb.step_frame(0) {
        Ok(r) => r,
        Err(err) => panic!("step_frame 0: {err}"),
    };
    assert!(rep0.painted);
    assert!(
        !wb.last_display_ops()
            .iter()
            .any(|t| matches!(t.op, DisplayOp::HairlineRule { .. })),
        "Canvas resting header must omit decorative HairlineRule"
    );
    let idle = match wb.step_frame(10_000) {
        Ok(r) => r,
        Err(err) => panic!("step_frame idle: {err}"),
    };
    assert!(!idle.painted);
    assert_eq!(idle.idle_timers, 0);

    // INV-SURF-02: repo-level chrome override is rejected.
    let rejected = wb.set_chrome_posture(ChromePosture::Pinned, true);
    assert!(rejected.repo_override_rejected);
    assert!(wb.chrome_repo_override_rejected());
    assert_eq!(wb.chrome_posture(), ChromePosture::Canvas);

    // Alt+S peeks chrome without dirtying content panes; Esc dismisses peek.
    let alt_s = KeyChord {
        key: KeyEvent::Char('s'),
        ctrl: false,
        alt: true,
        shift: false,
        meta: false,
    };
    assert_eq!(wb.handle_key_chord(alt_s, 10), None);
    assert!(wb.status_bar_peek_open());
    let rep_peek = match wb.step_frame(20_000) {
        Ok(r) => r,
        Err(err) => panic!("step_frame peek: {err}"),
    };
    assert!(rep_peek.painted);
    assert_eq!(rep_peek.dirty_panes, 0);
    assert!(
        wb.last_display_ops()
            .iter()
            .any(|t| matches!(t.op, DisplayOp::HairlineRule { .. }))
    );
    let _ = wb.handle_key_chord(KeyChord::plain(KeyEvent::Escape), 20);
    assert!(!wb.status_bar_peek_open());

    // VER-SURF-27: SafetyModal and InternetRelay pierce Canvas; Esc stays blocked.
    let _ = wb.toggle_status_bar_peek();
    assert!(wb.status_bar_peek_open());
    let modal = OverlayEntry {
        id: 4242,
        layer: OverlayLayer::SafetyModal,
        title: "Approval".to_owned(),
        bounds: Rect::new(100, 80, 200, 120),
        traps_focus: true,
    };
    assert!(wb.open_overlay(modal).is_ok());
    assert!(wb.resolved_chrome_policy().zone0_pierced);
    assert_eq!(
        wb.resolved_chrome_policy().override_reason,
        ChromePolicyOverride::Zone0SafetyPierce
    );
    let _ = wb.handle_key_chord(KeyChord::plain(KeyEvent::Escape), 30);
    assert!(wb.overlays().contains_layer(OverlayLayer::SafetyModal));
    assert!(wb.status_bar_peek_open());
    let _ = wb.resolve_safety_modal(4242, SafetyDecision::Deny);
    assert!(!wb.resolved_chrome_policy().zone0_pierced);

    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::InternetRelay,
        RadioAdvisory::Clear,
    ));
    assert!(wb.resolved_chrome_policy().zone0_pierced);
    assert_ne!(
        wb.active_zone0_pin_reasons() & Zone0PinReason::CloudEgressActive.bit(),
        0
    );

    // P-14: High contrast / AccessKit restores HairlineRule; reduced_motion sets 0 ms reveal.
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::AirgapLocal,
        RadioAdvisory::Clear,
    ));
    let _ = wb.set_chrome_posture(ChromePosture::Canvas, false);
    wb.set_chrome_accessibility(true, true);
    let a11y_policy = wb.resolved_chrome_policy();
    assert!(a11y_policy.restore_hc_hairlines);
    assert!(a11y_policy.accesskit_landmarks_always_reachable);
    assert_eq!(a11y_policy.reveal_duration_ms, 0);
    let _ = wb.step_frame(40_000);
    assert!(
        wb.last_display_ops()
            .iter()
            .any(|t| matches!(t.op, DisplayOp::HairlineRule { .. }))
    );
}

#[test]
fn set_proximity_view_normalizes_spoofed_inactive_and_sanitizes_disclosures() {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Clear,
    ));

    let spoofed_inactive = ProximityViewModel {
        posture: pn_seam::ProximityPostureView::PairedTeamDtn,
        radio_active: false,
        badge_label: "BLE:ACTIVE".to_owned(),
        ttl_remaining_secs: 600,
        hostname_exposure_warning: "warn".to_owned(),
        controller_power_disclosure: "pwr".to_owned(),
        oversize_fallback_hint: "hint".to_owned(),
        pairing_sheet: Some(ProximityPairingSheet {
            peer_short_fingerprint: "ab12cd34".to_owned(),
            session_ttl_secs: 600,
            foreground_manual_only: true,
        }),
    };
    wb.set_proximity_view(spoofed_inactive);
    assert_eq!(wb.proximity_view(), &ProximityViewModel::disabled());
    assert!(wb.proximity_view().validate().is_ok());

    let mut dirty_active = ProximityViewModel::active(900, None);
    dirty_active.badge_label = "\x1b[31mBLE\n:ACTIVE\u{202E}".to_owned();
    dirty_active.hostname_exposure_warning = "\x1b[31mHost\n exposed\u{202E}".to_owned();
    dirty_active.controller_power_disclosure = "Power\r ON\u{200B}".to_owned();
    dirty_active.oversize_fallback_hint = "Use\t bundle\u{202E}".to_owned();
    wb.set_proximity_view(dirty_active);
    let view = wb.proximity_view();
    assert!(view.radio_active);
    assert_eq!(view.badge_label, "BLE:ACTIVE");
    assert_eq!(view.hostname_exposure_warning, "Host exposed");
    assert_eq!(view.controller_power_disclosure, "Power ON");
    assert_eq!(view.oversize_fallback_hint, "Use bundle");
    assert!(view.validate().is_ok());

    // Open pairing modal and activate DTN HUD, then send an active view whose
    // disclosure becomes empty after sanitization. Must fail closed.
    let sheet = ProximityPairingSheet {
        peer_short_fingerprint: "ab12cd34".to_owned(),
        session_ttl_secs: 900,
        foreground_manual_only: true,
    };
    assert_eq!(wb.open_proximity_pairing_modal(sheet), Ok(true));
    wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 2,
        control_bundles: 1,
        bulk_bundles: 1,
        tombstones: 0,
    });
    let mut emptied_badge = ProximityViewModel::active(900, None);
    emptied_badge.badge_label = "\x1b[31m\u{202E}\n".to_owned();
    wb.set_proximity_view(emptied_badge);
    assert_eq!(wb.proximity_view(), &ProximityViewModel::disabled());
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
    assert!(
        wb.overlays
            .resolve_safety_modal(PROXIMITY_PAIRING_MODAL_ID, SafetyDecision::Deny)
            .is_none()
    );

    wb.set_proximity_view(ProximityViewModel::active(900, None));
    let mut emptied_disclosure = ProximityViewModel::active(900, None);
    emptied_disclosure.controller_power_disclosure = "\x1b[33m\u{202E}".to_owned();
    wb.set_proximity_view(emptied_disclosure);
    assert_eq!(wb.proximity_view(), &ProximityViewModel::disabled());
}

#[test]
fn set_airgap_view_restores_canonical_badge_when_empty_or_stripped() {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    for (state, expected) in [
        (AirgapBadgeState::AirgapLocal, "AIRGAP:LOCAL"),
        (AirgapBadgeState::LanVpnMesh, "LAN:MESH"),
        (AirgapBadgeState::InternetRelay, "EGRESS:RELAY"),
    ] {
        for raw_label in ["", "\x1b[31m\u{202E}\n"] {
            let mut view = AirgapViewModel::from_posture(state, RadioAdvisory::Clear);
            view.badge_label = raw_label.to_owned();
            wb.set_airgap_view(view);
            assert_eq!(wb.airgap_view().badge_label, expected);
            assert_eq!(wb.posture_badges(), vec![expected]);
        }
    }
}

#[test]
fn posture_badges_and_disclosures_fail_closed_on_direct_mutation_and_multiline_hazards() {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    // Direct invalid mutation of airgap_view under AirgapLocal preserves canonical AIRGAP:LOCAL.
    wb.airgap_view.badge_label = "AIRGAP\n\u{202E}SPOOF".to_owned();
    assert_eq!(wb.posture_badges(), vec![pn_seam::AIRGAP_BADGE_LOCAL]);
    assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");

    // set_airgap_view validates and restores canonical view when invalid.
    let mut bad_airgap =
        AirgapViewModel::from_posture(AirgapBadgeState::AirgapLocal, RadioAdvisory::Clear);
    bad_airgap.badge_label = "\x1b[31m\n\u{202E}".to_owned();
    wb.set_airgap_view(bad_airgap);
    assert_eq!(wb.airgap_view().validate(), Ok(()));
    assert_eq!(wb.airgap_view().badge_label, pn_seam::AIRGAP_BADGE_LOCAL);

    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Clear,
    ));
    wb.set_proximity_view(ProximityViewModel::active(600, None));

    // Direct mutation injecting multiline/BiDi hazards into disclosures stays single-line clean.
    wb.proximity_view.hostname_exposure_warning = "0x2A00\nwarn\r\t\u{202E}".to_owned();
    wb.proximity_view.controller_power_disclosure = "ctrl\npower\r\t".to_owned();
    wb.proximity_view.oversize_fallback_hint = "srx\nbundle\r\t".to_owned();
    let lines = wb.proximity_disclosure_lines();
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[0], "0x2A00warn");
    assert_eq!(lines[1], "ctrlpower");
    assert_eq!(lines[3], "Fallback: srxbundle");

    // Direct mutation making proximity_view invalid suppresses BLE badge on both read paths.
    wb.proximity_view.badge_label = "BLE:\u{202E}SPOOF".to_owned();
    assert_eq!(wb.posture_badges(), vec!["LAN:MESH"]);
    assert_eq!(wb.header_badge_text(), "[LAN:MESH]");
}

#[test]
fn dtn_hud_summary_and_html_fail_closed_on_invalid_mutated_proximity() {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Clear,
    ));
    wb.set_proximity_view(ProximityViewModel::active(600, None));
    let hud = DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 5,
        control_bundles: 2,
        bulk_bundles: 3,
        tombstones: 1,
    };
    wb.set_dtn_spool_hud(hud);
    assert!(wb.dtn_spool_hud_summary().is_some());
    assert!(
        !render_dtn_spool_hud_from_view(AirgapBadgeState::LanVpnMesh, wb.proximity_view(), &hud)
            .is_empty()
    );

    wb.proximity_view.badge_label = "BLE:\u{202E}SPOOF".to_owned();
    assert_eq!(wb.dtn_spool_hud_summary(), None);
    assert_eq!(
        render_dtn_spool_hud_from_view(AirgapBadgeState::LanVpnMesh, wb.proximity_view(), &hud),
        ""
    );

    wb.set_proximity_view(ProximityViewModel::active(600, None));
    let invalid_hud = DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 1,
        control_bundles: 2,
        bulk_bundles: 3,
        tombstones: 0,
    };
    wb.dtn_spool_hud = invalid_hud;
    assert_eq!(wb.dtn_spool_hud_summary(), None);
    assert_eq!(
        render_dtn_spool_hud_from_view(
            AirgapBadgeState::LanVpnMesh,
            wb.proximity_view(),
            &invalid_hud
        ),
        ""
    );
}

#[test]
fn proximity_disclosure_lines_fail_closed_on_invalid_or_emptied_mutation() {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Clear,
    ));

    wb.set_proximity_view(ProximityViewModel::active(600, None));
    assert_eq!(wb.proximity_disclosure_lines().len(), 4);

    wb.proximity_view.badge_label = "BLE:\u{202E}SPOOF".to_owned();
    assert!(wb.proximity_disclosure_lines().is_empty());

    wb.set_proximity_view(ProximityViewModel::active(600, None));
    wb.proximity_view.hostname_exposure_warning = "\x1b[31m\n\r\t\u{202E}".to_owned();
    assert!(wb.proximity_disclosure_lines().is_empty());

    wb.set_proximity_view(ProximityViewModel::active(600, None));
    wb.proximity_view.oversize_fallback_hint = "\x1b[31m\n\r\t".to_owned();
    assert!(wb.proximity_disclosure_lines().is_empty());
}

#[test]
fn dtn_wire_export_and_setter_fail_closed_under_airgap_and_invalid_proximity() {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    let valid_hud = DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 5,
        control_bundles: 2,
        bulk_bundles: 3,
        tombstones: 1,
    };

    // Direct mutation under AirgapLocal exports all-zero wire frame.
    wb.dtn_spool_hud = valid_hud;
    assert_eq!(
        wb.dtn_spool_hud_binary_wire(),
        Ok([0u8; pn_seam::DTN_TELEMETRY_WIRE_BYTES])
    );

    // Invalid active proximity fails closed for both wire export and setter.
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Clear,
    ));
    wb.set_proximity_view(ProximityViewModel::active(600, None));
    wb.set_dtn_spool_hud(valid_hud);
    wb.proximity_view.badge_label = "BLE:\u{202E}SPOOF".to_owned();
    assert_eq!(
        wb.dtn_spool_hud_binary_wire(),
        Ok([0u8; pn_seam::DTN_TELEMETRY_WIRE_BYTES])
    );
    wb.set_dtn_spool_hud(valid_hud);
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());

    // Valid active proximity and HUD export exact 17-byte LE wire frame.
    wb.set_proximity_view(ProximityViewModel::active(600, None));
    wb.set_dtn_spool_hud(valid_hud);
    assert_eq!(
        wb.dtn_spool_hud_binary_wire(),
        valid_hud
            .to_binary_wire()
            .map_err(crate::workbench::WorkbenchError::InvalidReceipt)
    );
}
