use super::*;

#[test]
fn dtn_spool_hud_fails_closed_under_airgap_and_renders_transport_modes() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 5,
        control_bundles: 2,
        bulk_bundles: 3,
        tombstones: 1,
    });
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
    assert_eq!(wb.dtn_spool_hud_summary(), None);

    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Partial,
    ));
    wb.set_proximity_view(ProximityViewModel::active(1_800, None));
    wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::Gatt,
        queued_bundles: 1,
        control_bundles: 2,
        bulk_bundles: 1,
        tombstones: 4,
    });
    assert_eq!(wb.dtn_spool_hud().queued_bundles, 3);
    assert_eq!(
        wb.dtn_spool_hud_summary().as_deref(),
        Some("[BLE:GATT] q=3 ctrl=2 bulk=1 tomb=4")
    );
    assert_eq!(
        wb.header_badge_text(),
        "[LAN:MESH] [BLE:ACTIVE] [BLE:GATT] q=3 ctrl=2 bulk=1 tomb=4"
    );

    wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 6,
        control_bundles: 1,
        bulk_bundles: 2,
        tombstones: 3,
    });
    assert_eq!(
        wb.dtn_spool_hud_summary().as_deref(),
        Some("[BLE:L2CAP] q=6 ctrl=1 bulk=2 tomb=3")
    );
    assert_eq!(
        wb.header_badge_text(),
        "[LAN:MESH] [BLE:ACTIVE] [BLE:L2CAP] q=6 ctrl=1 bulk=2 tomb=3"
    );

    wb.set_proximity_view(ProximityViewModel::disabled());
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
    assert_eq!(wb.dtn_spool_hud_summary(), None);

    wb.set_proximity_view(ProximityViewModel::active(900, None));
    wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 2,
        control_bundles: 1,
        bulk_bundles: 1,
        tombstones: 0,
    });
    assert!(wb.dtn_spool_hud_summary().is_some());

    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::AirgapLocal,
        RadioAdvisory::Clear,
    ));
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
    assert_eq!(wb.dtn_spool_hud_summary(), None);
    assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");
    assert_eq!(wb.render_web_dtn_spool_hud_html(), "");

    let wire_l2cap: [u8; DTN_TELEMETRY_WIRE_BYTES] =
        [2, 5, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 1, 0, 0, 0];
    // Under AirgapLocal, binary wire HUD stays empty fail-closed.
    assert_eq!(
        wb.ingest_dtn_telemetry_wire_html(&wire_l2cap),
        Ok(String::new())
    );
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Clear,
    ));
    wb.set_proximity_view(ProximityViewModel::disabled());
    // With radio inactive, binary wire HUD stays empty fail-closed.
    assert_eq!(
        wb.ingest_dtn_telemetry_wire_html(&wire_l2cap),
        Ok(String::new())
    );
    wb.set_proximity_view(ProximityViewModel::active(900, None));
    let Ok(hud_html) = wb.ingest_dtn_telemetry_wire_html(&wire_l2cap) else {
        panic!("expected valid L2CAP HUD HTML from wire");
    };
    assert!(pn_web::validate_no_inline_style_attr(&hud_html));
    assert_eq!(
        hud_html,
        "<span class=\"pn-dtn-hud\" data-transport=\"L2CAP\">[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1</span>"
    );
    assert!(
        wb.ingest_dtn_telemetry_wire_html(&wire_l2cap[..16])
            .is_err()
    );
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());

    // Typed wire parsing and web HUD adapter fail closed under AirgapLocal/disabled radio.
    let active_prox = ProximityViewModel::active(3_600, None);
    let disabled_prox = ProximityViewModel::disabled();
    let l2cap_hud = DtnSpoolHudView::from_wire(Some("l2cap_coc"), 5, 2, 3, 1);
    let invalid_hud = DtnSpoolHudView::from_wire(Some("invalid_rf"), 5, 2, 3, 1);
    assert_eq!(invalid_hud, DtnSpoolHudView::disabled());
    assert_eq!(
        render_dtn_spool_hud_from_view(AirgapBadgeState::AirgapLocal, &active_prox, &l2cap_hud),
        ""
    );
    assert_eq!(
        render_dtn_spool_hud_from_view(AirgapBadgeState::LanVpnMesh, &disabled_prox, &l2cap_hud),
        ""
    );
    assert_eq!(
        render_dtn_spool_hud_from_view(AirgapBadgeState::LanVpnMesh, &active_prox, &invalid_hud),
        ""
    );
    assert_eq!(
        render_dtn_spool_hud_from_view(AirgapBadgeState::LanVpnMesh, &active_prox, &l2cap_hud),
        "<span class=\"pn-dtn-hud\" data-transport=\"L2CAP\">[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1</span>"
    );
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Active,
    ));
    wb.set_proximity_view(active_prox);
    wb.set_dtn_spool_hud(l2cap_hud);
    assert_eq!(
        wb.render_web_dtn_spool_hud_html(),
        "<span class=\"pn-dtn-hud\" data-transport=\"L2CAP\">[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1</span>"
    );
}

#[test]
fn workbench_ingests_binary_dtn_telemetry_wire_and_fails_closed() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    let mut frame = [0u8; DTN_TELEMETRY_WIRE_BYTES];
    frame[0] = 2; // L2CAP CoC
    frame[1..5].copy_from_slice(&5u32.to_le_bytes());
    frame[5..9].copy_from_slice(&2u32.to_le_bytes());
    frame[9..13].copy_from_slice(&3u32.to_le_bytes());
    frame[13..17].copy_from_slice(&1u32.to_le_bytes());

    // Under default AirgapLocal, valid wire fails closed to disabled.
    assert_eq!(
        wb.ingest_dtn_telemetry_wire(&frame),
        Ok(DtnSpoolHudView::disabled())
    );
    assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");
    assert_eq!(
        wb.dtn_spool_hud_binary_wire(),
        Ok([0u8; DTN_TELEMETRY_WIRE_BYTES])
    );

    // Under LanVpnMesh with disabled radio, valid wire also stays disabled.
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Active,
    ));
    assert_eq!(
        wb.ingest_dtn_telemetry_wire(&frame),
        Ok(DtnSpoolHudView::disabled())
    );

    // Active proximity accepts canonical 17-byte frame and round-trips identically.
    wb.set_proximity_view(ProximityViewModel::active(1_800, None));
    let expected = DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 5,
        control_bundles: 2,
        bulk_bundles: 3,
        tombstones: 1,
    };
    assert_eq!(wb.ingest_dtn_telemetry_wire(&frame), Ok(expected));
    assert!(
        wb.header_badge_text()
            .contains("[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1")
    );
    assert_eq!(
        wb.render_web_dtn_spool_hud_html(),
        "<span class=\"pn-dtn-hud\" data-transport=\"L2CAP\">[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1</span>"
    );
    assert_eq!(wb.dtn_spool_hud_binary_wire(), Ok(frame));

    // Corrupted frames return Err and reset active HUD to disabled (fail-closed).
    let mut bad_mode = frame;
    bad_mode[0] = 9;
    let mut bad_disabled = [0u8; DTN_TELEMETRY_WIRE_BYTES];
    bad_disabled[1..5].copy_from_slice(&1u32.to_le_bytes());
    let mut bad_queued = frame;
    bad_queued[1..5].copy_from_slice(&4u32.to_le_bytes());
    for bad in [
        &frame[..16],
        &bad_mode[..],
        &bad_disabled[..],
        &bad_queued[..],
    ] {
        assert!(wb.ingest_dtn_telemetry_wire(&frame).is_ok());
        assert!(matches!(
            wb.ingest_dtn_telemetry_wire(bad),
            Err(WorkbenchError::InvalidReceipt(_))
        ));
        assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
    }
}

#[test]
fn set_dtn_spool_hud_and_wire_reject_u32_counter_overflow() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Active,
    ));
    wb.set_proximity_view(ProximityViewModel::active(900, None));
    wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::Gatt,
        queued_bundles: 5,
        control_bundles: 2,
        bulk_bundles: 3,
        tombstones: 1,
    });
    assert_eq!(
        wb.dtn_spool_hud_summary().as_deref(),
        Some("[BLE:GATT] q=5 ctrl=2 bulk=3 tomb=1")
    );

    wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::Gatt,
        queued_bundles: u32::MAX,
        control_bundles: u32::MAX,
        bulk_bundles: 1,
        tombstones: 0,
    });
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());

    let mut raw = [0u8; DTN_TELEMETRY_WIRE_BYTES];
    raw[0] = 2;
    raw[1..5].copy_from_slice(&u32::MAX.to_le_bytes());
    raw[5..9].copy_from_slice(&u32::MAX.to_le_bytes());
    raw[9..13].copy_from_slice(&1u32.to_le_bytes());
    assert!(wb.ingest_dtn_telemetry_wire(&raw).is_err());
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
}

#[test]
fn dtn_spool_hud_read_path_fails_closed_on_direct_mutation() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Active,
    ));
    wb.set_proximity_view(ProximityViewModel::active(900, None));
    wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::Gatt,
        queued_bundles: 5,
        control_bundles: 2,
        bulk_bundles: 3,
        tombstones: 1,
    });
    assert_eq!(wb.dtn_spool_hud().queued_bundles, 5);

    wb.dtn_spool_hud.queued_bundles = 1;
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
    wb.dtn_spool_hud.queued_bundles = 5;

    wb.dtn_spool_hud.transport = DtnTransportMode::Disabled;
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
    wb.dtn_spool_hud.transport = DtnTransportMode::Gatt;

    wb.proximity_view.ttl_remaining_secs = 0;
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
    wb.proximity_view.ttl_remaining_secs = 900;

    wb.airgap_view.egress_state = AirgapBadgeState::AirgapLocal;
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
}
