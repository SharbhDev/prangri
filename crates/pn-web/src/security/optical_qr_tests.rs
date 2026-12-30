use super::*;

#[test]
fn optical_frontier_qr_frame_validates_rfc9285_and_fails_closed() {
    assert_eq!(
        validate_optical_frontier_qr_frame("SRX-FRONTIER-V1:1/2:BB8"),
        Ok((1, 2))
    );
    assert_eq!(
        validate_optical_frontier_qr_frame("SRX-FRONTIER-V1:2/2:%69 VD92EX0"),
        Ok((2, 2))
    );
    let oversize = format!(
        "{OPTICAL_FRONTIER_QR_PREFIX}1/1:{}",
        "0".repeat(OPTICAL_FRONTIER_MAX_BASE45_CHARS + 1)
    );
    let rejected = [
        "WRONG:1/1:BB8",
        "SRX-FRONTIER-V1:01/2:BB8",
        "SRX-FRONTIER-V1:+1/2:BB8",
        "SRX-FRONTIER-V1:3/2:BB8",
        "SRX-FRONTIER-V1:1/9:BB8",
        "SRX-FRONTIER-V1:1/1:",
        "SRX-FRONTIER-V1:1/1:A",
        "SRX-FRONTIER-V1:1/1:ZZZ",
        "SRX-FRONTIER-V1:1/1:::",
        "SRX-FRONTIER-V1:1/1:ab",
        oversize.as_str(),
    ];
    for frame in rejected {
        assert_eq!(
            validate_optical_frontier_qr_frame(frame),
            Err(WebErrorCode::CameraAccessAborted),
            "expected rejection for frame={frame:?}"
        );
    }
}

#[test]
fn camera_guard_complete_optical_qr_scan_always_stops_tracks() {
    let mut guard = CameraGuard::new();
    assert_eq!(guard.request_track(1, true, true), Ok(()));
    assert_eq!(guard.active_track_count(), 1);
    assert_eq!(
        guard.complete_optical_qr_scan("SRX-FRONTIER-V1:1/2:BB8"),
        Ok((1, 2))
    );
    assert_eq!(guard.active_track_count(), 0);
    assert_eq!(guard.stopped_tracks(), 1);

    assert_eq!(guard.request_track(2, true, true), Ok(()));
    assert_eq!(guard.active_track_count(), 1);
    assert_eq!(
        guard.complete_optical_qr_scan("SRX-FRONTIER-V1:1/1:ZZZ"),
        Err(WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(guard.active_track_count(), 0);
    assert_eq!(guard.stopped_tracks(), 2);
}

#[test]
fn optical_qr_collector_reassembles_out_of_order_and_fails_closed() {
    let mut guard = CameraGuard::new();
    let mut collector = OpticalQrFrameCollector::new();
    let f1 = "SRX-FRONTIER-V1:1/2:BB8";
    let f2 = "SRX-FRONTIER-V1:2/2:%69 VD92EX0";

    assert_eq!(
        collector.take_ordered_frames(),
        Err(WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(guard.request_track(10, true, true), Ok(()));
    assert_eq!(
        collector.ingest_scanned_frame(&mut guard, f2),
        Ok((1, 2, false))
    );
    assert_eq!(guard.active_track_count(), 0);
    assert_eq!(collector.expected_total(), Some(2));
    assert_eq!(
        collector.take_ordered_frames(),
        Err(WebErrorCode::CameraAccessAborted)
    );

    // Duplicate, inconsistent total, and malformed payload fail closed while stopping tracks.
    assert_eq!(guard.request_track(11, true, true), Ok(()));
    assert_eq!(
        collector.ingest_scanned_frame(&mut guard, f2),
        Err(WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(guard.active_track_count(), 0);
    assert_eq!(guard.request_track(12, true, true), Ok(()));
    assert_eq!(
        collector.ingest_scanned_frame(&mut guard, "SRX-FRONTIER-V1:1/3:BB8"),
        Err(WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(guard.active_track_count(), 0);
    assert_eq!(guard.request_track(13, true, true), Ok(()));
    assert_eq!(
        collector.ingest_scanned_frame(&mut guard, "SRX-FRONTIER-V1:1/2:ZZZ"),
        Err(WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(guard.active_track_count(), 0);

    let mut partial = OpticalQrFrameCollector::new();
    assert_eq!(guard.request_track(15, true, true), Ok(()));
    assert_eq!(
        partial.ingest_scanned_frame(&mut guard, f2),
        Ok((1, 2, false))
    );
    drop(partial);

    // Second valid frame completes out-of-order set and drains in canonical order.
    assert_eq!(guard.request_track(14, true, true), Ok(()));
    assert_eq!(
        collector.ingest_scanned_frame(&mut guard, f1),
        Ok((2, 2, true))
    );
    assert_eq!(guard.active_track_count(), 0);
    assert_eq!(
        collector.take_ordered_frames(),
        Ok(vec![f1.to_owned(), f2.to_owned()])
    );
    assert_eq!(collector.expected_total(), None);
    assert_eq!(collector.received_count(), 0);
    assert!(!collector.is_complete());
}

#[test]
fn optical_qr_base45_decoder_matches_rfc9285_and_reassembles_out_of_order() {
    assert_eq!(
        decode_optical_frontier_qr_frame("SRX-FRONTIER-V1:1/1:BB8"),
        Ok((1, 1, b"AB".to_vec()))
    );
    assert_eq!(
        decode_optical_frontier_qr_frame("SRX-FRONTIER-V1:1/1:%69 VD92EX0"),
        Ok((1, 1, b"Hello!!".to_vec()))
    );
    assert_eq!(
        decode_optical_frontier_qr_frame("SRX-FRONTIER-V1:1/1:UJCLQE7W581"),
        Ok((1, 1, b"base-45".to_vec()))
    );

    for bad in [
        "SRX-FRONTIER-V1:1/1:ZZZ",
        "SRX-FRONTIER-V1:1/1:::",
        "SRX-FRONTIER-V1:0/1:BB8",
        "SRX-FRONTIER-V1:2/1:BB8",
        "SRX-FRONTIER-V1:1/9:BB8",
        "SRX-FRONTIER-V1:1/1:A",
        "WRONG:1/1:BB8",
    ] {
        assert_eq!(
            decode_optical_frontier_qr_frame(bad),
            Err(WebErrorCode::CameraAccessAborted)
        );
    }

    let mut guard = CameraGuard::new();
    let mut collector = OpticalQrFrameCollector::new();
    assert_eq!(guard.request_track(1, true, true), Ok(()));
    assert_eq!(
        collector.ingest_scanned_frame(&mut guard, "SRX-FRONTIER-V1:2/2:%69 VD92EX0"),
        Ok((1, 2, false))
    );
    assert_eq!(
        collector.take_reassembled_bytes(),
        Err(WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(guard.request_track(2, true, true), Ok(()));
    assert_eq!(
        collector.ingest_scanned_frame(&mut guard, "SRX-FRONTIER-V1:1/2:BB8"),
        Ok((2, 2, true))
    );
    assert_eq!(
        collector.take_reassembled_bytes(),
        Ok(b"ABHello!!".to_vec())
    );
    assert_eq!(guard.active_track_count(), 0);
    assert_eq!(collector.received_count(), 0);

    // Encoder matches RFC 9285 vectors and round-trips multi-frame binary payloads.
    assert_eq!(
        encode_optical_frontier_qr_frames(b"AB"),
        Ok(vec!["SRX-FRONTIER-V1:1/1:BB8".to_owned()])
    );
    assert_eq!(
        encode_optical_frontier_qr_frames(b"Hello!!"),
        Ok(vec!["SRX-FRONTIER-V1:1/1:%69 VD92EX0".to_owned()])
    );
    assert_eq!(
        encode_optical_frontier_qr_frames(b""),
        Err(WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(
        encode_optical_frontier_qr_frames(&vec![0x5Au8; 8 * 2_864 + 1]),
        Err(WebErrorCode::CameraAccessAborted)
    );
    let payload: Vec<u8> = (0..4_000usize).map(|i| (i % 251) as u8).collect();
    let encoded = encode_optical_frontier_qr_frames(&payload)
        .unwrap_or_else(|e| panic!("encode failed: {e:?}"));
    assert_eq!(encoded.len(), 2);
    for frame in encoded.iter().rev() {
        assert_eq!(guard.request_track(99, true, true), Ok(()));
        assert!(collector.ingest_scanned_frame(&mut guard, frame).is_ok());
    }
    assert_eq!(collector.take_reassembled_bytes(), Ok(payload));
}

#[test]
fn camera_guard_enforces_32_track_cap_and_relay_guards_bound_lengths_and_counts() {
    let mut guard = CameraGuard::new();
    for id in 0..MAX_ACTIVE_CAMERA_TRACKS {
        assert_eq!(guard.request_track(id as u64, true, true), Ok(()));
    }
    // Idempotent re-request for an existing track succeeds at capacity.
    assert_eq!(guard.request_track(0, true, true), Ok(()));
    // 33rd unique track fails closed without tearing down active tracks.
    assert_eq!(
        guard.request_track(MAX_ACTIVE_CAMERA_TRACKS as u64, true, true),
        Err(WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(guard.active_track_count(), MAX_ACTIVE_CAMERA_TRACKS);

    let too_many = ["https://relay.sharbh.dev"; MAX_RELAY_ALLOWLIST_ORIGINS + 1];
    assert_eq!(
        worker_csp(&too_many),
        Err(WebErrorCode::RelayConnectBlocked)
    );
    assert_eq!(
        validate_relay_dial("https://relay.sharbh.dev/ws", &too_many, false),
        Err(WebErrorCode::RelayConnectBlocked)
    );

    let long_origin = format!("https://{}.dev", "a".repeat(MAX_RELAY_ORIGIN_BYTES));
    assert_eq!(
        worker_csp(&[long_origin.as_str()]),
        Err(WebErrorCode::RelayConnectBlocked)
    );
    let long_url = format!(
        "https://relay.sharbh.dev/{}",
        "p".repeat(MAX_RELAY_URL_BYTES)
    );
    assert_eq!(
        validate_relay_dial(&long_url, &["https://relay.sharbh.dev"], false),
        Err(WebErrorCode::RelayConnectBlocked)
    );
}

#[test]
fn inline_style_and_port_guards_reject_quote_adjacent_nul_leading_zero_and_non_ascii() {
    assert!(!validate_no_inline_style_attr(
        "<div class=\"x\"style=\"color:red\">bad</div>"
    ));
    assert!(!validate_no_inline_style_attr(
        "<div id='x'style='color:red'>bad</div>"
    ));
    assert!(!validate_no_inline_style_attr("<div\0>bad</div>"));
    assert!(validate_no_inline_style_attr(
        "<div class=\"pn-sr-only\" aria-label=\"style=safe\">ok</div>"
    ));

    assert_eq!(
        worker_csp(&["https://relay.sharbh.dev:0443"]),
        Err(WebErrorCode::RelayConnectBlocked)
    );
    assert_eq!(
        validate_relay_dial(
            "https://relay.sharbh.dev/r/ok#frag",
            &["https://relay.sharbh.dev"],
            false,
        ),
        Err(WebErrorCode::RelayConnectBlocked)
    );
    assert_eq!(
        validate_relay_dial(
            "https://relay.sharbh.dev/r/caf\u{00E9}",
            &["https://relay.sharbh.dev"],
            false,
        ),
        Err(WebErrorCode::RelayConnectBlocked)
    );
}

#[test]
fn relay_security_rejects_metadata_ips_path_smuggling_and_namespaced_style_tags() {
    for bad_origin in [
        "https://0.0.0.0:443",
        "https://169.254.169.254",
        "wss://169.254.1.2:443",
        "https://255.255.255.255",
        "https://224.0.0.1",
        "https://[::]:443",
        "https://[fe80::1]:443",
        "wss://[::ffff:169.254.169.254]:443",
        "https://[ff02::1]:443",
    ] {
        assert_eq!(
            worker_csp(&[bad_origin]),
            Err(WebErrorCode::RelayConnectBlocked),
            "expected special-use IP origin rejected: {bad_origin}"
        );
    }

    // Case-insensitive deduplication in worker_csp.
    assert_eq!(
        worker_csp(&["https://Relay.Sharbh.Dev", "https://relay.sharbh.dev"]),
        Ok("default-src 'none'; connect-src 'self' https://Relay.Sharbh.Dev".to_owned())
    );

    let allow = ["https://relay.sharbh.dev"];
    assert_eq!(
        validate_relay_dial("https://relay.sharbh.dev/r/ok?token=a..b", &allow, false),
        Ok(())
    );
    for bad_dial in [
        "https://relay.sharbh.dev//evil.com",
        "https://relay.sharbh.dev/../admin",
        "https://relay.sharbh.dev/r/%2e%2e/admin",
        "https://relay.sharbh.dev/r/.%2E/admin",
        "https://relay.sharbh.dev/r/%2e./admin",
        "https://relay.sharbh.dev/r/ok%2fadmin",
        "https://relay.sharbh.dev/r/ok%5Cadmin",
        "https://relay.sharbh.dev/r/ok%00tail",
        "https://relay.sharbh.dev/r/user@evil.com",
    ] {
        assert_eq!(
            validate_relay_dial(bad_dial, &allow, false),
            Err(WebErrorCode::RelayConnectBlocked),
            "expected unsafe relay dial rejected: {bad_dial}"
        );
    }

    assert!(!validate_no_inline_style_attr(
        "<svg:style>body{display:none}</svg:style>"
    ));
    assert!(!validate_no_inline_style_attr(
        "<X:STYLE type=\"text/css\">a{}</X:STYLE>"
    ));
    assert!(!validate_no_inline_style_attr(
        "<?xml-stylesheet type=\"text/css\" href=\"evil.css\"?>"
    ));
    assert!(validate_no_inline_style_attr(
        "<svg:rect class=\"pn-sr-only\"></svg:rect>"
    ));
}

#[test]
fn optical_frontier_card_html_is_csp_safe_and_enforces_v40l_payload_cap() {
    let html = render_optical_frontier_card_html("ws-airgap-01", "aaaaaaaaaaaa", 3, true, true);
    let Ok(rendered) = html else {
        panic!("expected valid optical frontier card HTML");
    };
    assert!(validate_no_inline_style_attr(&rendered));
    assert!(rendered.contains("data-airgap=\"true\""));
    assert!(rendered.contains("data-verified=\"true\""));
    assert!(rendered.contains("data-frames=\"3\""));
    assert!(rendered.contains("SIG:VERIFIED AIRGAP"));
    assert!(rendered.contains("ws-airgap-01"));

    let unverified = render_optical_frontier_card_html("ws-01", "deadbeef", 1, false, false);
    assert!(unverified.is_ok_and(|h| h.contains("SIG:UNVERIFIED") && !h.contains("AIRGAP")));

    let unverified_airgap = render_optical_frontier_card_html("ws-01", "deadbeef", 1, false, true);
    let Ok(unverified_airgap_html) = unverified_airgap else {
        panic!("expected valid unverified airgap optical frontier card HTML");
    };
    assert!(validate_no_inline_style_attr(&unverified_airgap_html));
    assert!(unverified_airgap_html.contains("SIG:UNVERIFIED AIRGAP"));

    assert_eq!(
        render_optical_frontier_card_html("bad<script>", "deadbeef", 1, true, true),
        Err(WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(
        render_optical_frontier_card_html("ws-01", "xyz1", 1, true, true),
        Err(WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(
        render_optical_frontier_card_html("ws-01", "deadbeef", 0, true, true),
        Err(WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(
        render_optical_frontier_card_html("ws-01", "deadbeef", 9, true, true),
        Err(WebErrorCode::CameraAccessAborted)
    );

    let over_payload = format!(
        "{OPTICAL_FRONTIER_QR_PREFIX}1/1:{}",
        "0".repeat(OPTICAL_FRONTIER_MAX_PAYLOAD_BASE45_CHARS + 3)
    );
    assert_eq!(
        validate_optical_frontier_qr_frame(&over_payload),
        Err(WebErrorCode::CameraAccessAborted)
    );
    assert!(encode_optical_frontier_qr_frames(&vec![1u8; 8 * 2_850 + 1]).is_err());

    for (ws, head) in [
        (" ws-01", "deadbeef"),
        ("ws-01\n", "deadbeef"),
        ("ws-01", " deadbeef"),
        ("ws-01", "deadbeef\t"),
        (".", "deadbeef"),
        ("..", "deadbeef"),
        ("a..b", "deadbeef"),
        ("-ws", "deadbeef"),
        (".ws", "deadbeef"),
        ("ws.", "deadbeef"),
        ("CON", "deadbeef"),
        ("NUL.ws", "deadbeef"),
        ("lpt9", "deadbeef"),
        ("ws-01", "00000000"),
    ] {
        assert_eq!(
            render_optical_frontier_card_html(ws, head, 1, true, true),
            Err(WebErrorCode::CameraAccessAborted),
            "expected invalid optical card field rejected: ws={ws:?} head={head:?}"
        );
    }
    assert!(render_optical_frontier_card_html("org.ws-01", "deadbeef", 1, true, true).is_ok());
}

#[test]
fn inline_style_guard_blocks_comment_quote_bypass_and_unterminated_constructs() {
    assert!(!validate_no_inline_style_attr(
        "<!-- don't --><div style=\"color:red\">x</div>"
    ));
    assert!(!validate_no_inline_style_attr("<!-- unterminated"));
    assert!(!validate_no_inline_style_attr("<div class=\"unclosed"));
    assert!(!validate_no_inline_style_attr("<div class=\"ok\""));
    assert!(validate_no_inline_style_attr(
        "<!-- don't --><div class=\"pn-sr-only\">ok</div>"
    ));
}

#[test]
fn inline_style_guard_blocks_html5_comment_ends_bogus_comments_and_unquoted_quote_desync() {
    for bypass in [
        "<!--><style>body{display:none}</style>-->",
        "<!---><div style=\"color:red\">x</div>-->",
        "<!-- ok --!><style>body{display:none}</style>-->",
        "<!a '><style>body{display:none}</style><a '>",
        "<![CDATA[<style>body{display:none}</style>]]>",
        "<div title=foo\" style=\"color:red\" data-x=y\">x</div>",
        "<div title=foo' style='color:red' data-x=y'>x</div>",
        "<div title=\"a>b\" style=\"color:red\">x</div>",
    ] {
        assert!(
            !validate_no_inline_style_attr(bypass),
            "expected CSP bypass rejected: {bypass}"
        );
    }
    assert!(validate_no_inline_style_attr(
        "<!DOCTYPE html><div class=\"pn-sr-only\" title=\"a>b\">ok</div>"
    ));
    assert!(validate_no_inline_style_attr(
        "<!--><div class=\"pn-sr-only\">ok</div>"
    ));
    assert!(validate_no_inline_style_attr(
        "<!---><div class=\"pn-sr-only\">ok</div>"
    ));
    assert!(validate_no_inline_style_attr(
        "<!-- ok --!><div class=\"pn-sr-only\">ok</div>"
    ));
}

#[test]
fn relay_guards_reject_ipv4_compat_nat64_metadata_crlf_and_malformed_percent_escapes() {
    for bad_origin in [
        "https://[::169.254.169.254]:443",
        "wss://[::127.0.0.1]:443",
        "https://[64:ff9b::169.254.169.254]:443",
        "wss://[64:ff9b::0.0.0.0]:443",
        "https://[64:ff9b::224.0.0.1]:443",
        "https://[64:ff9b::255.255.255.255]:443",
    ] {
        assert_eq!(
            worker_csp(&[bad_origin]),
            Err(WebErrorCode::RelayConnectBlocked),
            "expected IPv6 origin rejected: {bad_origin}"
        );
    }
    assert!(worker_csp(&["https://[64:ff9b::198.51.100.1]:443"]).is_ok());

    let allow = ["https://relay.sharbh.dev"];
    for bad_dial in [
        "https://relay.sharbh.dev/r/ok%0d%0aX-Injected:1",
        "https://relay.sharbh.dev/r/ok%0A",
        "https://relay.sharbh.dev/r/ok%0D",
        "https://relay.sharbh.dev/r/ok%",
        "https://relay.sharbh.dev/r/ok%2",
        "https://relay.sharbh.dev/r/ok%ZZ",
    ] {
        assert_eq!(
            validate_relay_dial(bad_dial, &allow, false),
            Err(WebErrorCode::RelayConnectBlocked),
            "expected relay dial rejected: {bad_dial}"
        );
    }
    assert_eq!(
        validate_relay_dial("https://relay.sharbh.dev/r/ok?name=a%20b", &allow, false),
        Ok(())
    );
}

#[test]
fn validate_pairing_ticket_rejects_windows_reserved_stems() {
    for reserved in ["CON", "nul", "COM1", "LPT9"] {
        assert_eq!(
            validate_pairing_ticket(30, false, false, reserved),
            Err(WebErrorCode::PairingTicketRejected),
            "expected reserved slug rejected: {reserved}"
        );
    }
    assert!(is_windows_reserved_stem("CONIN$"));
    assert!(is_windows_reserved_stem("CONOUT$.txt"));
    assert!(is_windows_reserved_stem("CON .bin"));
    assert!(!is_windows_reserved_stem("COM0"));
    assert!(!is_windows_reserved_stem("LPT0"));
    assert_eq!(
        validate_pairing_ticket(30, false, false, "pair_01-ok"),
        Ok(())
    );
    let mut guard = CameraGuard::new();
    assert_eq!(guard.request_track(1, true, true), Ok(()));
    drop(guard);
}

#[test]
fn relay_guards_reject_numeric_ipv4_shorthands_and_ipv6_transition_ssrf() {
    for bad_origin in [
        "https://2852039166:443",
        "wss://0xa9fea9fe:443",
        "https://169.254.43518:443",
        "https://0251.0376.0251.0376:443",
        "https://0x7f.1:443",
        "https://0x:443",
        "https://[64:ff9b:1::169.254.169.254]:443",
        "wss://[::ffff:0:169.254.169.254]:443",
        "https://[2002:a9fe:a9fe::1]:443",
        "wss://[2002:0000:0000::1]:443",
        "https://[2001:0::1]:443",
    ] {
        assert_eq!(
            worker_csp(&[bad_origin]),
            Err(WebErrorCode::RelayConnectBlocked),
            "expected SSRF relay origin rejected: {bad_origin}"
        );
    }
    assert!(worker_csp(&["https://[2002:c633:6401::1]:443"]).is_ok());
}
