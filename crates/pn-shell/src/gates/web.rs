//! Web surface gates: WebGPU failover, DOM bridge, and CSP isolation.

use pn_core::WebRenderBackend;
use pn_core::{
    DisplayOp, Rect, RenderBand, RingTelemetrySink, SrxDisplayList, WebGpuFallbackReason,
};
use pn_layout::{ByteOffset, Utf16UnitOffset};
use pn_render::{MAX_FAILOVER_MS, MAX_REINIT_MS, WebGpuFailoverMachine};
use pn_web::{
    BrowserCapabilities, CameraGuard, CaretOverlayRect, GLYPH_GRID_WGSL,
    MAX_TV_SOAK_RSS_SLOPE_BYTES, MAX_WEB_BUNDLE_GZIP_BYTES, PAIRING_TICKET_MAX_TTL_SECS,
    TV_SOAK_MIN_HOURS, WebBundleMetrics, WebDomBridge, WebErrorCode, WebSessionState,
    WebSurfaceHost, check_tv_soak_slope, check_w5_bundle_budget, document_headers,
    validate_origin_isolation, validate_pairing_ticket, validate_relay_dial,
    validate_wgsl_static_contract, virtualized_find, worker_csp,
};

use super::GateResult;

pub(super) fn gate_w5_webgpu_failover() -> GateResult {
    let mut sink = RingTelemetrySink::new(16 * 1024);
    let mut machine = WebGpuFailoverMachine::new();
    let _ = machine.on_device_lost(100, MAX_REINIT_MS, &mut sink);
    let _ = machine.on_device_lost(200, MAX_FAILOVER_MS, &mut sink);
    let in_budget_ok = machine.session_intact()
        && machine.last_failover_ms() == Some(MAX_FAILOVER_MS)
        && !machine.failover_over_budget()
        && machine.fallback_reason() == Some(WebGpuFallbackReason::DeviceLostTwice);

    // Over-budget path: failover still latches fail-closed but flags the breach in telemetry.
    let mut over_sink = RingTelemetrySink::new(16 * 1024);
    let mut over = WebGpuFailoverMachine::new();
    let _ = over.on_device_lost(100, MAX_REINIT_MS, &mut over_sink);
    let over_backend = over.on_device_lost(200, MAX_FAILOVER_MS + 1, &mut over_sink);
    let over_budget_ok = over_backend == WebRenderBackend::Canvas2dFallback
        && over.session_intact()
        && over.failover_over_budget()
        && over_sink
            .events()
            .back()
            .is_some_and(|e| e.is_software_fallback && e.note.contains("over budget"));
    let machine_ok = in_budget_ok && over_budget_ok;

    let wgsl_ok = validate_wgsl_static_contract(GLYPH_GRID_WGSL);
    let session = WebSessionState {
        auth_token_hash: 0x1234_5678,
        manifest_id: 7,
        tv_mode: false,
    };
    let caps = BrowserCapabilities {
        cross_origin_isolated: true,
        web_crypto: true,
        has_navigator_gpu: true,
        airgap_local: false,
    };
    let mut host_ok = false;
    if let Ok(mut host) = WebSurfaceHost::init(&caps, 320, 180, session, 0) {
        let mut list = SrxDisplayList::new();
        let built = list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(0, 0, 16, 16),
                cols: 2,
                rows: 1,
                cell_w: 8,
                cell_h: 16,
                fg_argb: 0xFFFF_FFFF,
                bg_argb: 0xFF00_0000,
                glyph_offset: 0,
                glyph_len: 2,
            },
        );
        if built.is_ok()
            && host.inject_gpu_loss(100, 100) == WebRenderBackend::WebGpu
            && host.inject_gpu_loss(200, 200) == WebRenderBackend::Canvas2dFallback
            && host.session() == &session
            && matches!(
                host.submit_display_list(&list, &[]),
                Ok(out) if out.backend == WebRenderBackend::Canvas2dFallback && out.canvas_ops_emitted == 1
            )
        {
            host_ok = true;
        }
    }

    GateResult {
        id: "W5-webgpu-failover",
        passed: machine_ok && wgsl_ok && host_ok,
        detail: format!(
            "WGSL static contract and 2x device lost Canvas2D latch verified; in_budget={in_budget_ok} over_budget_flagged={over_budget_ok} max_failover_ms={MAX_FAILOVER_MS}"
        ),
    }
}

pub(super) fn gate_w5_web_dom_bridge() -> GateResult {
    let mut dom = WebDomBridge::new();
    let sample = "a😀中";
    let synced = dom.sync_caret_selection(
        sample,
        ByteOffset(1),
        ByteOffset(5),
        CaretOverlayRect {
            x_px: 8,
            y_px: 16,
            height_px: 16,
        },
    );
    let surrogate_rejected = dom
        .sync_caret_selection(
            sample,
            ByteOffset(2),
            ByteOffset(5),
            CaretOverlayRect::default(),
        )
        .is_none();
    let a1 = dom.announce_live("ok");
    let a2 = dom.announce_live("ok");
    let hits = virtualized_find(&[sample], "中", 4);
    let soak_ok = check_tv_soak_slope(10, 10 + MAX_TV_SOAK_RSS_SLOPE_BYTES, TV_SOAK_MIN_HOURS)
        && !check_tv_soak_slope(10, 11 + MAX_TV_SOAK_RSS_SLOPE_BYTES, TV_SOAK_MIN_HOURS);
    let passed = synced.is_some()
        && surrogate_rejected
        && a2.seq == a1.seq + 1
        && hits.len() == 1
        && hits[0].utf16_start == Utf16UnitOffset(3)
        && soak_ok;
    GateResult {
        id: "W5-web-dom-bridge",
        passed,
        detail: "IME UTF-16 sync, ARIA counter, find, and 72h TV soak verified".to_owned(),
    }
}

pub(super) fn gate_ver_surf_67_web_csp_isolation() -> GateResult {
    let headers = document_headers();
    let headers_ok = headers[0].1 == "same-origin"
        && headers[1].1 == "require-corp"
        && headers[2].1 == "DENY"
        && headers[3].1.contains("connect-src 'self'");
    let worker_ok = worker_csp(&["https://relay.sharbh.dev"]).is_ok()
        && worker_csp(&["http://evil.example"]) == Err(WebErrorCode::RelayConnectBlocked);
    let e01_ok = validate_origin_isolation(&BrowserCapabilities {
        cross_origin_isolated: false,
        web_crypto: true,
        has_navigator_gpu: true,
        airgap_local: false,
    }) == Err(WebErrorCode::OriginIsolationMissing);
    let e02_ok = validate_pairing_ticket(PAIRING_TICKET_MAX_TTL_SECS + 1, false, false, "ok")
        == Err(WebErrorCode::PairingTicketRejected);
    let e03_ok = validate_relay_dial("https://relay.sharbh.dev/r/x", &[], true)
        == Err(WebErrorCode::RelayConnectBlocked);
    let mut cam = CameraGuard::new();
    let _ = cam.request_track(1, true, true);
    let e05_ok = cam.request_track(2, true, false) == Err(WebErrorCode::CameraAccessAborted)
        && cam.active_track_count() == 0;
    let budget_ok = check_w5_bundle_budget(&WebBundleMetrics {
        gzip_bytes: MAX_WEB_BUNDLE_GZIP_BYTES,
        contains_wgpu: false,
        contains_naga: false,
        contains_font_binaries: false,
    });
    GateResult {
        id: "VER-SURF-67-web-csp-isolation",
        passed: headers_ok && worker_ok && e01_ok && e02_ok && e03_ok && e05_ok && budget_ok,
        detail:
            "CSP split, SRX-WEB-E01/E02/E03/E05, camera stop, W5 budget (E04: no toolkit producer)"
                .to_owned(),
    }
}
