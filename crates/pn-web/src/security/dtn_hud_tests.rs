use super::*;

#[test]
fn dtn_spool_hud_html_fails_closed_under_airgap_and_invalid_labels() {
    assert_eq!(
        render_dtn_spool_hud_html(true, true, Some("L2CAP"), 3, 1, 2, 0),
        ""
    );
    assert_eq!(
        render_dtn_spool_hud_html(false, false, Some("GATT"), 3, 1, 2, 0),
        ""
    );
    assert_eq!(
        render_dtn_spool_hud_html(false, true, Some("INVALID"), 3, 1, 2, 0),
        ""
    );
    assert_eq!(render_dtn_spool_hud_html(false, true, None, 3, 1, 2, 0), "");
    assert_eq!(
        render_dtn_spool_hud_html(false, true, Some("GATT"), 1, 2, 1, 4),
        ""
    );
    assert_eq!(
        render_dtn_spool_hud_html(false, true, Some("GATT"), 3, 2, 1, 4),
        "<span class=\"pn-dtn-hud\" data-transport=\"GATT\">[BLE:GATT] q=3 ctrl=2 bulk=1 tomb=4</span>"
    );
    assert_eq!(
        render_dtn_spool_hud_html(false, true, Some("L2CAP"), 5, 2, 3, 1),
        "<span class=\"pn-dtn-hud\" data-transport=\"L2CAP\">[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1</span>"
    );
    assert_eq!(
        render_dtn_spool_hud_html(false, true, Some("GATT"), u32::MAX, u32::MAX, 1, 0),
        ""
    );
}

#[test]
fn dtn_spool_hud_from_wire_html_validates_binary_frame_and_enforces_airgap() {
    let mut l2cap = [0u8; DTN_TELEMETRY_WIRE_BYTES];
    l2cap[0] = 2;
    l2cap[1..5].copy_from_slice(&5u32.to_le_bytes());
    l2cap[5..9].copy_from_slice(&2u32.to_le_bytes());
    l2cap[9..13].copy_from_slice(&3u32.to_le_bytes());
    l2cap[13..17].copy_from_slice(&1u32.to_le_bytes());

    let Ok(html) = render_dtn_spool_hud_from_wire_html(false, &l2cap) else {
        panic!("expected valid L2CAP HUD HTML");
    };
    assert!(validate_no_inline_style_attr(&html));
    assert_eq!(
        html,
        "<span class=\"pn-dtn-hud\" data-transport=\"L2CAP\">[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1</span>"
    );
    assert_eq!(
        render_dtn_spool_hud_from_wire_html(true, &l2cap),
        Ok(String::new())
    );

    let mut gatt = l2cap;
    gatt[0] = 1;
    assert_eq!(
        render_dtn_spool_hud_from_wire_html(false, &gatt),
        Ok("<span class=\"pn-dtn-hud\" data-transport=\"GATT\">[BLE:GATT] q=5 ctrl=2 bulk=3 tomb=1</span>".to_owned())
    );
    assert_eq!(
        render_dtn_spool_hud_from_wire_html(false, &[0u8; DTN_TELEMETRY_WIRE_BYTES]),
        Ok(String::new())
    );

    let mut bad_mode = l2cap;
    bad_mode[0] = 9;
    let mut bad_disabled = [0u8; DTN_TELEMETRY_WIRE_BYTES];
    bad_disabled[1..5].copy_from_slice(&1u32.to_le_bytes());
    let mut bad_overflow = l2cap;
    bad_overflow[5..9].copy_from_slice(&u32::MAX.to_le_bytes());
    bad_overflow[9..13].copy_from_slice(&1u32.to_le_bytes());
    let mut bad_queued = l2cap;
    bad_queued[1..5].copy_from_slice(&4u32.to_le_bytes());
    let trailing = [0u8; DTN_TELEMETRY_WIRE_BYTES + 1];
    for bad in [
        &l2cap[..16],
        &trailing[..],
        &bad_mode[..],
        &bad_disabled[..],
        &bad_overflow[..],
        &bad_queued[..],
    ] {
        assert_eq!(
            render_dtn_spool_hud_from_wire_html(false, bad),
            Err(WebErrorCode::PairingTicketRejected)
        );
    }
}

#[test]
fn relay_origin_and_dial_reject_loopback_prefix_userinfo_backslash_and_csp_injection() {
    assert!(worker_csp(&["http://127.0.0.1", "ws://127.0.0.1:8080"]).is_ok());
    assert!(worker_csp(&["https://[::1]:8443", "wss://relay.sharbh.dev:443"]).is_ok());
    for bad in [
        "http://127.0.0.1.evil.com",
        "ws://127.0.0.1.nip.io:8080",
        "http://127.0.0.1@evil.com",
        "https://relay.sharbh.dev@evil.com",
        "https://relay.sharbh.dev\\evil.com",
        "https://relay.sharbh.dev,evil.com",
        "https://relay.sharbh.dev'unsafe-inline'",
        "https://:443",
        "https://relay.sharbh.dev:",
        "https://relay.sharbh.dev:0",
        "https://relay.sharbh.dev:99999",
        "https://relay.sharbh.dev:abc",
        "https://[::1",
        "https://relay.sharbh.dev\0",
    ] {
        assert_eq!(
            worker_csp(&[bad]),
            Err(WebErrorCode::RelayConnectBlocked),
            "expected bad origin rejected: {bad}"
        );
        assert_eq!(
            validate_relay_dial(bad, &[bad], false),
            Err(WebErrorCode::RelayConnectBlocked),
            "expected bad dial rejected: {bad}"
        );
    }
    let allow = ["https://relay.sharbh.dev"];
    assert_eq!(
        validate_relay_dial("https://relay.sharbh.dev/\\evil.com", &allow, false),
        Err(WebErrorCode::RelayConnectBlocked)
    );
    assert_eq!(
        validate_relay_dial("https://relay.sharbh.dev/r/ok\u{202E}", &allow, false),
        Err(WebErrorCode::RelayConnectBlocked)
    );
    assert_eq!(
        validate_relay_dial("https://relay.sharbh.dev/r/ok\0", &allow, false),
        Err(WebErrorCode::RelayConnectBlocked)
    );

    let long_label = format!("https://{}.dev", "a".repeat(64));
    for bad_rfc in [
        "https://[:::]",
        "https://[1:2:3:4:5:6:7:8:9]",
        "https://[g::1]",
        "https://a.-b.dev",
        "https://a-.b.dev",
        long_label.as_str(),
    ] {
        assert_eq!(
            worker_csp(&[bad_rfc]),
            Err(WebErrorCode::RelayConnectBlocked),
            "expected invalid host/IPv6 rejected: {bad_rfc}"
        );
    }
    assert_eq!(
        worker_csp(&[
            "https://relay.sharbh.dev",
            "https://relay.sharbh.dev",
            "wss://[::1]:443",
        ]),
        Ok(
            "default-src 'none'; connect-src 'self' https://relay.sharbh.dev wss://[::1]:443"
                .to_owned()
        )
    );
}
