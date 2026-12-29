//! Integration contract tests for `pn-web` (`W5`, `VER-SURF-44`, and `VER-SURF-67`).

use pn_core::{
    A11yLivePoliteness, A11yRole, A11yStateFlags, AriaMirrorBuilder, DisplayListError, DisplayOp,
    OverlayDispatcher, OverlayEntry, OverlayLayer, Rect, RenderBackend, RenderBand, RenderError,
    SafetyModalMeta, SrxDisplayList, WebGpuFallbackReason, WebRenderBackend,
};
use pn_layout::{ByteOffset, Utf16UnitOffset};
use pn_web::{
    AriaShadowPatch, BrowserCapabilities, CameraGuard, Canvas2dBackend, Canvas2dOp,
    CaretOverlayRect, GLYPH_GRID_WGSL, GLYPH_INSTANCE_BYTES, MAX_ARIA_MIRROR_NODES,
    MAX_ARIA_PATCH_OPS, MAX_TV_SOAK_RSS_SLOPE_BYTES, MAX_WEB_BUNDLE_GZIP_BYTES,
    PAIRING_TICKET_MAX_TTL_SECS, STATIC_ARIA_MIRROR_CSS, TV_SOAK_MIN_HOURS, WebBundleMetrics,
    WebDomBridge, WebErrorCode, WebHostError, WebSessionState, WebSurfaceHost, aria_role_attr,
    check_tv_soak_slope, check_w5_bundle_budget, document_headers, encode_instance_bytes,
    ime_grid_class, pack_glyph_instances, validate_no_inline_style_attr, validate_origin_isolation,
    validate_pairing_ticket, validate_relay_dial, validate_wgsl_static_contract, virtualized_find,
    worker_csp,
};

fn sample_display_list() -> Result<SrxDisplayList, DisplayListError> {
    let mut list = SrxDisplayList::new();
    list.push(
        RenderBand::Overlay,
        DisplayOp::FillRect {
            rect: Rect::new(4, 4, 120, 40),
            color_argb: 0xFF20_2430,
            radius_px: 4,
            border_width_px: 0,
            border_argb: 0,
        },
    )?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::HairlineRule {
            x0: 0,
            y0: 16,
            x1: 320,
            y1: 16,
            color_argb: 0xFF33_4455,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::ClipPush {
            rect: Rect::new(0, 16, 320, 160),
            radius_px: 0,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: Rect::new(8, 20, 64, 32),
            cols: 4,
            rows: 2,
            cell_w: 8,
            cell_h: 16,
            fg_argb: 0xFFEE_EEFF,
            bg_argb: 0xFF10_141C,
            glyph_offset: 3,
            glyph_len: 6,
        },
    )?;
    list.push(RenderBand::GlyphGrid, DisplayOp::ClipPop)?;
    list.finalize()?;
    Ok(list)
}

#[test]
fn static_wgsl_contract_and_32_byte_glyph_instance_packing() -> Result<(), DisplayListError> {
    assert!(validate_wgsl_static_contract(GLYPH_GRID_WGSL));
    assert!(!validate_wgsl_static_contract(""));
    assert!(!validate_wgsl_static_contract(
        "@vertex fn v() {} @fragment fn f() {} @compute fn c() {}"
    ));
    for suffix in [
        "\n// \u{202E}",
        "\n// \u{200B}",
        "\n// \u{E0041}",
        "\0",
        "\x1b",
    ] {
        let hostile = format!("{GLYPH_GRID_WGSL}{suffix}");
        assert!(!validate_wgsl_static_contract(&hostile));
    }

    let list = sample_display_list()?;
    assert!(pack_glyph_instances(&list, 0, 16).is_empty());
    assert!(pack_glyph_instances(&list, 16, 0).is_empty());

    let instances = pack_glyph_instances(&list, 16, 16);
    assert_eq!(instances.len(), 6);
    assert_eq!(instances[0].x, 8.0);
    assert_eq!(instances[0].y, 20.0);
    assert_eq!(instances[4].x, 8.0);
    assert_eq!(instances[4].y, 36.0);
    assert_eq!(instances[0].fg_argb, 0xFFEE_EEFF);
    assert_eq!(instances[0].bg_argb, 0xFF10_141C);

    let encoded = encode_instance_bytes(&instances);
    assert_eq!(encoded.len(), 6 * GLYPH_INSTANCE_BYTES);
    assert_eq!(encoded[0..4], 8.0_f32.to_le_bytes());
    assert_eq!(encoded[24..28], 0xFFEE_EEFF_u32.to_le_bytes());
    Ok(())
}

#[test]
fn canvas2d_backend_emits_3_band_order_and_rejects_unclosed_clips()
-> Result<(), Box<dyn core::error::Error>> {
    assert_eq!(
        Canvas2dBackend::new(0, 100),
        Err(RenderError::BackendUnavailable)
    );
    assert_eq!(
        Canvas2dBackend::new(4000, 100),
        Err(RenderError::BackendUnavailable)
    );

    let list = sample_display_list()?;
    let mut backend = Canvas2dBackend::new(320, 180)?;
    backend.submit_frame(&list, &[Rect::new(0, 0, 320, 180)])?;
    assert_eq!(backend.frames_rendered(), 1);
    assert_eq!(backend.last_damage().len(), 1);

    let ops = backend.ops();
    assert!(matches!(ops[0], Canvas2dOp::HairlineRule { .. }));
    assert_eq!(ops[1], Canvas2dOp::Save);
    assert!(matches!(ops[2], Canvas2dOp::ClipRect(_, _)));
    assert!(matches!(ops[3], Canvas2dOp::DrawGlyphSlab { .. }));
    assert_eq!(ops[4], Canvas2dOp::Restore);
    assert!(matches!(ops[5], Canvas2dOp::FillRect { .. }));

    let mut unclosed = SrxDisplayList::new();
    unclosed.push(
        RenderBand::Chrome,
        DisplayOp::ClipPush {
            rect: Rect::new(0, 0, 10, 10),
            radius_px: 0,
        },
    )?;
    assert_eq!(
        backend.submit_frame(&unclosed, &[]),
        Err(RenderError::InvalidDisplayList(
            DisplayListError::UnclosedClips { depth: 1 }
        ))
    );
    Ok(())
}

#[test]
fn dom_bridge_utf16_caret_aria_live_and_virtualized_find() {
    let mut dom = WebDomBridge::new();
    let line = "a😀中a";
    let caret = CaretOverlayRect {
        x_px: 24,
        y_px: 48,
        height_px: 16,
    };

    // Reversed valid byte offsets normalize cleanly to UTF-16 code units.
    let synced = dom.sync_caret_selection(line, ByteOffset(5), ByteOffset(1), caret);
    assert_eq!(
        synced.map(|s| (s.selection_utf16_start, s.selection_utf16_end)),
        Some((Utf16UnitOffset(1), Utf16UnitOffset(3)))
    );

    // Mid-character UTF-8 byte offset fails closed.
    assert!(
        dom.sync_caret_selection(line, ByteOffset(2), ByteOffset(5), caret)
            .is_none()
    );

    dom.set_focus(true);
    dom.set_preedit(true);
    assert!(dom.ime_state().focused);
    assert!(dom.ime_state().preedit_active);

    let a1 = dom.announce_live("Ready");
    let a2 = dom.announce_live("Ready");
    assert_eq!(a1.seq, 1);
    assert_eq!(a2.seq, 2);
    assert_eq!(dom.aria_seq(), 2);
    assert_eq!(a2.text, "Ready");

    assert!(virtualized_find(&[line], "", 10).is_empty());
    assert!(virtualized_find(&[line], "a", 0).is_empty());
    let hits = virtualized_find(&["hdr", line], "中a", 4);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].line_idx, 1);
    assert_eq!(hits[0].byte_start, ByteOffset(5));
    assert_eq!(hits[0].byte_end, ByteOffset(9));
    assert_eq!(hits[0].utf16_start, Utf16UnitOffset(3));
    assert_eq!(hits[0].utf16_end, Utf16UnitOffset(5));
}

#[test]
fn csp_split_error_codes_camera_teardown_and_w5_budgets() {
    let headers = document_headers();
    assert_eq!(headers[0], ("Cross-Origin-Opener-Policy", "same-origin"));
    assert_eq!(headers[1], ("Cross-Origin-Embedder-Policy", "require-corp"));
    assert_eq!(headers[2], ("X-Frame-Options", "DENY"));
    assert!(headers[3].1.contains("connect-src 'self'"));
    assert!(headers[3].1.contains("'wasm-unsafe-eval'"));

    let wcsp = worker_csp(&["https://relay.sharbh.dev", "wss://edge.sharbh.dev"]);
    assert_eq!(
        wcsp,
        Ok(
            "default-src 'none'; connect-src 'self' https://relay.sharbh.dev wss://edge.sharbh.dev"
                .to_owned()
        )
    );
    assert_eq!(
        worker_csp(&["http://evil.example"]),
        Err(WebErrorCode::RelayConnectBlocked)
    );
    assert_eq!(
        worker_csp(&["https://ok.dev;evil"]),
        Err(WebErrorCode::RelayConnectBlocked)
    );

    assert_eq!(
        validate_origin_isolation(&BrowserCapabilities {
            cross_origin_isolated: false,
            web_crypto: true,
            has_navigator_gpu: true,
            airgap_local: false,
        }),
        Err(WebErrorCode::OriginIsolationMissing)
    );
    assert_eq!(
        validate_pairing_ticket(PAIRING_TICKET_MAX_TTL_SECS + 1, false, false, "abc"),
        Err(WebErrorCode::PairingTicketRejected)
    );
    assert_eq!(
        validate_pairing_ticket(30, true, false, "abc"),
        Err(WebErrorCode::PairingTicketRejected)
    );
    assert_eq!(
        validate_pairing_ticket(30, false, false, "bad/slug"),
        Err(WebErrorCode::PairingTicketRejected)
    );
    assert_eq!(
        validate_pairing_ticket(30, false, false, "-slug"),
        Err(WebErrorCode::PairingTicketRejected)
    );
    assert!(validate_pairing_ticket(30, false, false, "pair_01-ok").is_ok());

    let allow = ["https://relay.sharbh.dev", "wss://127.0.0.1:4433"];
    assert!(validate_relay_dial("https://relay.sharbh.dev/r/abc", &allow, false).is_ok());
    assert_eq!(
        validate_relay_dial("https://relay.sharbh.dev/r/abc", &allow, true),
        Err(WebErrorCode::RelayConnectBlocked)
    );
    assert_eq!(
        validate_relay_dial("https://relay.sharbh.dev.evil.tld/r/x", &allow, false),
        Err(WebErrorCode::RelayConnectBlocked)
    );

    let mut cam = CameraGuard::new();
    assert!(cam.request_track(1, true, true).is_ok());
    assert_eq!(cam.active_track_count(), 1);
    assert_eq!(
        cam.request_track(2, true, false),
        Err(WebErrorCode::CameraAccessAborted)
    );
    assert_eq!(cam.active_track_count(), 0);
    assert_eq!(cam.stopped_tracks(), 1);

    assert!(check_w5_bundle_budget(&WebBundleMetrics {
        gzip_bytes: MAX_WEB_BUNDLE_GZIP_BYTES,
        contains_wgpu: false,
        contains_naga: false,
        contains_font_binaries: false,
    }));
    assert!(!check_w5_bundle_budget(&WebBundleMetrics {
        gzip_bytes: 1024,
        contains_wgpu: true,
        contains_naga: false,
        contains_font_binaries: false,
    }));
    assert!(check_tv_soak_slope(
        100,
        100 + MAX_TV_SOAK_RSS_SLOPE_BYTES,
        TV_SOAK_MIN_HOURS
    ));
    assert!(!check_tv_soak_slope(
        100,
        101 + MAX_TV_SOAK_RSS_SLOPE_BYTES,
        TV_SOAK_MIN_HOURS
    ));
}

#[test]
fn web_surface_host_failover_preserves_session_and_switches_to_canvas2d()
-> Result<(), Box<dyn core::error::Error>> {
    let caps = BrowserCapabilities {
        cross_origin_isolated: true,
        web_crypto: true,
        has_navigator_gpu: true,
        airgap_local: false,
    };
    let session = WebSessionState {
        auth_token_hash: 0xABCD_1234_5678_EF90,
        manifest_id: 42,
        tv_mode: false,
    };
    let mut host = WebSurfaceHost::init(&caps, 640, 360, session, 0)?;
    let list = sample_display_list()?;

    let first = host.submit_display_list(&list, &[])?;
    assert_eq!(first.backend, WebRenderBackend::WebGpu);
    assert_eq!(first.instance_bytes.len(), 6 * GLYPH_INSTANCE_BYTES);
    // Non-latching per-frame routing emits Canvas2D ops for non-glyph ops while staying on WebGPU.
    assert!(first.canvas_ops_emitted >= 6);
    assert_eq!(host.failover().backend(), WebRenderBackend::WebGpu);

    // Glyph-only frame on WebGPU emits zero Canvas2D ops.
    let mut glyph_only = SrxDisplayList::new();
    glyph_only.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: Rect::new(0, 0, 32, 16),
            cols: 4,
            rows: 1,
            cell_w: 8,
            cell_h: 16,
            fg_argb: 0xFFFF_FFFF,
            bg_argb: 0xFF00_0000,
            glyph_offset: 0,
            glyph_len: 4,
        },
    )?;
    glyph_only.finalize()?;
    let g_out = host.submit_display_list(&glyph_only, &[])?;
    assert_eq!(g_out.backend, WebRenderBackend::WebGpu);
    assert_eq!(g_out.canvas_ops_emitted, 0);

    // loss #1 inside 500 ms re-initializes WebGPU without latching Canvas2D.
    assert_eq!(host.inject_gpu_loss(100, 120), WebRenderBackend::WebGpu);
    assert_eq!(host.session(), &session);

    // loss #2 latches Canvas2D while preserving session identity.
    assert_eq!(
        host.inject_gpu_loss(200, 80),
        WebRenderBackend::Canvas2dFallback
    );
    assert_eq!(
        host.failover().fallback_reason(),
        Some(WebGpuFallbackReason::DeviceLostTwice)
    );
    assert_eq!(host.session(), &session);

    let fallback = host.submit_display_list(&list, &[Rect::new(0, 0, 640, 360)])?;
    assert_eq!(fallback.backend, WebRenderBackend::Canvas2dFallback);
    assert!(fallback.instance_bytes.is_empty());
    assert!(fallback.canvas_ops_emitted >= 6);

    let no_iso = BrowserCapabilities {
        cross_origin_isolated: false,
        web_crypto: true,
        has_navigator_gpu: true,
        airgap_local: false,
    };
    assert!(matches!(
        WebSurfaceHost::init(&no_iso, 320, 180, session, 0),
        Err(WebHostError::Security(WebErrorCode::OriginIsolationMissing))
    ));
    Ok(())
}

#[test]
fn cuj3_aria_shadow_mirror_inert_gating_csp_and_glyph_buffer()
-> Result<(), Box<dyn core::error::Error>> {
    for role in [
        A11yRole::Window,
        A11yRole::Pane,
        A11yRole::Region,
        A11yRole::TextInput,
        A11yRole::Terminal,
        A11yRole::Button,
        A11yRole::ListBox,
        A11yRole::Option,
        A11yRole::TabList,
        A11yRole::Tab,
        A11yRole::TabPanel,
        A11yRole::Splitter,
        A11yRole::Status,
        A11yRole::SafetyBanner,
        A11yRole::ModalDialog,
        A11yRole::Tile,
        A11yRole::Slider,
    ] {
        assert!(!aria_role_attr(role).is_empty());
    }
    assert!(STATIC_ARIA_MIRROR_CSS.contains(".pn-sr-only"));
    assert!(validate_no_inline_style_attr(
        "<div class=\"pn-sr-only\">ok</div>"
    ));
    assert!(!validate_no_inline_style_attr(
        "<div style=\"left:1px\">bad</div>"
    ));
    assert!(!validate_no_inline_style_attr("<STYLE>body{}</STYLE>"));

    let caps = BrowserCapabilities {
        cross_origin_isolated: true,
        web_crypto: true,
        has_navigator_gpu: true,
        airgap_local: false,
    };
    let session = WebSessionState {
        auth_token_hash: 99,
        manifest_id: 1,
        tv_mode: false,
    };
    let mut host = WebSurfaceHost::init(&caps, 640, 360, session, 0)?;
    host.set_glyph_buffer("prangri-m2");
    assert_eq!(host.canvas().glyph_text(), "prangri-m2");

    let cls = ime_grid_class(
        CaretOverlayRect {
            x_px: 320,
            y_px: 180,
            height_px: 16,
        },
        640,
        360,
    );
    assert!(cls.starts_with("pn-ime-grid pn-ime-c"));
    assert!(validate_no_inline_style_attr(&format!(
        "<textarea class=\"{cls}\"></textarea>"
    )));

    let mut builder = AriaMirrorBuilder::new();
    builder.set_focus(Some(1));
    assert!(builder.push_node(
        1,
        None,
        A11yRole::TextInput,
        Rect::new(0, 0, 100, 32),
        A11yStateFlags::default().with(A11yStateFlags::FOCUSED),
        A11yLivePoliteness::Off,
        "Query\u{202E}",
        "api_key=sk-12345678901234567890",
        "Enter query",
    ));
    assert!(builder.push_node(
        2,
        None,
        A11yRole::ModalDialog,
        Rect::new(10, 10, 200, 120),
        A11yStateFlags::default().with(A11yStateFlags::MODAL),
        A11yLivePoliteness::Assertive,
        "Approval",
        "",
        "Review diff",
    ));
    let snap = builder.finish();

    let mut overlays = OverlayDispatcher::new();
    let patches_idle = host.dom_mut().sync_aria_mirror(&snap, &overlays);
    assert!(
        patches_idle
            .iter()
            .any(|p| matches!(p, AriaShadowPatch::Upsert(n) if n.id == 1 && !n.inert))
    );
    assert!(!host.dom().mirror_safety_inert());

    // Push unminimized SafetyModal -> non-safety node becomes inert.
    overlays.push_safety_modal(
        OverlayEntry {
            id: 77,
            layer: OverlayLayer::SafetyModal,
            title: "Approve action".to_owned(),
            bounds: Rect::new(10, 10, 200, 120),
            traps_focus: true,
        },
        SafetyModalMeta {
            summary: "Confirm action".to_owned(),
            risk_tier_code: 2,
            cvd_safe: false,
        },
    )?;
    let patches_modal = host.dom_mut().sync_aria_mirror(&snap, &overlays);
    assert!(
        patches_modal
            .iter()
            .any(|p| matches!(p, AriaShadowPatch::SetGlobalInert { inert: true }))
    );
    assert!(host.dom().mirror_safety_inert());
    assert!(
        host.dom()
            .mirror_nodes()
            .iter()
            .any(|n| n.id == 1 && n.inert)
    );
    assert!(
        host.dom()
            .mirror_nodes()
            .iter()
            .any(|n| n.id == 2 && !n.inert)
    );

    let html = host.dom().render_aria_mirror_html();
    assert!(validate_no_inline_style_attr(&html));
    assert!(html.contains("role=\"textbox\""));
    assert!(html.contains("role=\"alertdialog\""));
    assert!(html.contains(" inert"));

    // Alt+A minimize clears inert gating immediately.
    assert!(overlays.set_minimized(77, true));
    let _ = host.dom_mut().sync_aria_mirror(&snap, &overlays);
    assert!(!host.dom().mirror_safety_inert());
    assert!(
        host.dom()
            .mirror_nodes()
            .iter()
            .any(|n| n.id == 1 && !n.inert)
    );

    let redacted = host.dom_mut().announce_redaction(2);
    assert!(redacted.text.contains("2"));
    Ok(())
}

#[test]
fn inline_style_scanner_and_aria_mirror_dedup_cap_and_priority()
-> Result<(), Box<dyn core::error::Error>> {
    for hostile in [
        r#"<div id="x"style="color:red"></div>"#,
        r#"<div id='x'STYLE = "color:red"></div>"#,
        "<div/style=x>",
        "<style>",
        r#"<STYLE type="text/css">"#,
    ] {
        assert!(
            !validate_no_inline_style_attr(hostile),
            "expected rejection for {hostile}"
        );
    }
    assert!(validate_no_inline_style_attr(
        r#"<div aria-label="style=clean">ok</div>"#
    ));

    let mut dom = WebDomBridge::new();
    let mut overlays = OverlayDispatcher::new();
    let mut snap = AriaMirrorBuilder::new().finish();
    snap.focus_node_id = Some(999_999);
    for id in 1..=(MAX_ARIA_MIRROR_NODES as u64 + 64) {
        snap.nodes.push(pn_core::AriaMirrorNode {
            id,
            parent_id: None,
            role: if id == 1 {
                A11yRole::ModalDialog
            } else {
                A11yRole::Button
            },
            bounds: Rect::new(0, 0, 10, 10),
            flags: A11yStateFlags::default(),
            live: A11yLivePoliteness::Off,
            label: "btn".to_owned(),
            value_text: String::new(),
            description: String::new(),
            mount_generation: 0,
        });
    }
    // Inject duplicate ID 1.
    snap.nodes.push(snap.nodes[0].clone());

    let patches = dom.sync_aria_mirror(&snap, &overlays);
    assert_eq!(dom.mirror_nodes().len(), MAX_ARIA_MIRROR_NODES);
    assert_eq!(dom.mirror_focus_id(), None);
    assert_eq!(patches.len(), MAX_ARIA_PATCH_OPS);

    // Activate SafetyModal and move focus to node 1 -> both control patches must come first.
    overlays.push_safety_modal(
        OverlayEntry {
            id: 500,
            layer: OverlayLayer::SafetyModal,
            title: "Approve".to_owned(),
            bounds: Rect::new(0, 0, 100, 80),
            traps_focus: true,
        },
        SafetyModalMeta {
            summary: "Confirm".to_owned(),
            risk_tier_code: 2,
            cvd_safe: false,
        },
    )?;
    snap.focus_node_id = Some(1);
    let modal_patches = dom.sync_aria_mirror(&snap, &overlays);
    assert_eq!(
        modal_patches.first(),
        Some(&AriaShadowPatch::SetGlobalInert { inert: true })
    );
    assert_eq!(
        modal_patches.get(1),
        Some(&AriaShadowPatch::SetFocus { id: Some(1) })
    );
    assert_eq!(dom.mirror_focus_id(), Some(1));
    assert!(dom.mirror_safety_inert());
    Ok(())
}

#[test]
fn optical_frontier_max_frame_bytes_matches_qr_v40_budget() {
    use pn_web::{
        OPTICAL_FRONTIER_HEADER_BYTES, OPTICAL_FRONTIER_MAX_BASE45_CHARS,
        OPTICAL_FRONTIER_MAX_FRAME_BYTES, OPTICAL_FRONTIER_MAX_PAYLOAD_BASE45_CHARS,
    };

    assert_eq!(
        OPTICAL_FRONTIER_MAX_FRAME_BYTES,
        OPTICAL_FRONTIER_MAX_BASE45_CHARS
    );
    assert_eq!(OPTICAL_FRONTIER_MAX_FRAME_BYTES, 4_296);
    assert_eq!(
        OPTICAL_FRONTIER_HEADER_BYTES + OPTICAL_FRONTIER_MAX_PAYLOAD_BASE45_CHARS,
        OPTICAL_FRONTIER_MAX_FRAME_BYTES
    );
}
