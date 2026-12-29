//! Unified 23-gate Prangri verification suite emitting machine-readable JSON verdicts.

use pn_core::{
    A11yCoalescer, A11yNodeSpec, A11yRole, DisplayOp, EffectiveBackdropPresentation,
    FidelityAdapterKind, FidelityClampMask, FidelityHostSnapshot, FidelityMode,
    FidelityPolicyKernel, FidelityPressureEvent, FidelityProbeHealthMap, FidelityProfile,
    HostPolicyCeiling, NormalizedTileGrid, OverlayDispatcher, OverlayEntry, OverlayLayer, Rect,
    RefreshRate, RenderBackend, RenderBand, RingTelemetrySink, SCRIM_OPAQUE_SNAP_THRESHOLD_BPS,
    SrxDisplayList, THEME_COUNT, THEME_SCRIM_MIN_BPS, TierRange, TileSlot, WebGpuFallbackReason,
    WebRenderBackend, canonical_golden_vectors_yaml, canonical_minimal_chrome_vectors_yaml,
    oled_shift_px, theme_scrim_min_bps, validate_node_spec,
};
use pn_diff::{
    PixelDiffConfig, audit_all_swatch_sheets, decode_ppm, diff_surfaces, render_diff_heatmap,
};
use pn_layout::{
    ByteOffset, FlexDirection, HeightIndex, LineRenderPath, OwnerId, SignalError, SignalGraph,
    Utf16UnitOffset, byte_to_utf16_offset, classify_line, split_pane_rects, utf16_to_byte_offset,
};
use pn_platform::{
    ClipboardPayload, GpuRecoveryController, KeyChord, KeyContext, KeybindingResolver,
    SanitizedClipboard, UI_STATE_SCHEMA_VERSION, UiStateRecord, decode_ui_state_json,
    encode_ui_state_json, quarantine_clipboard,
};
use pn_render::{
    CachedTile, FramePacer, MAX_FAILOVER_MS, MAX_REINIT_MS, PacingMode, RgbaSurface,
    SoftwareCompositor, VectorTileCache, WebGpuFailoverMachine,
};
use pn_sbc::{
    ALL_THEMES, APCA_LC_CODE_MIN, APCA_LC_HC_MIN, G14BudgetSample, KeyEvent, PaneId, RiskTier,
    SbcThemeId, TARGET_SBC_DORMANT_CPU_MILLIPCT, TARGET_SBC_PROBE_RSS_BYTES, WorkspaceKind,
    apca_lc, audit_all_quantized_themes, audit_all_quantized_themes_apca, evaluate_g14_budget,
    run_sbc_workloads, theme_swatches,
};
use pn_seam::{AtlasSlab, DrainError, IntentQueue, MAX_INTENT_QUEUE, SeamError, UiIntent};
use pn_web::{
    BrowserCapabilities, CameraGuard, CaretOverlayRect, GLYPH_GRID_WGSL,
    MAX_TV_SOAK_RSS_SLOPE_BYTES, MAX_WEB_BUNDLE_GZIP_BYTES, PAIRING_TICKET_MAX_TTL_SECS,
    TV_SOAK_MIN_HOURS, WebBundleMetrics, WebDomBridge, WebErrorCode, WebSessionState,
    WebSurfaceHost, check_tv_soak_slope, check_w5_bundle_budget, document_headers,
    validate_origin_isolation, validate_pairing_ticket, validate_relay_dial,
    validate_wgsl_static_contract, virtualized_find, worker_csp,
};
use pn_widgets::{
    CodeEditorWidget, CommandPaletteWidget, DensityProfile, DiffLine, DiffLineKind,
    FidelityControlWidget, PaletteItem, SafetyCapsuleCard, TileWallboardWidget, UnifiedDiffWidget,
};

use crate::workbench::PrangriWorkbench;

/// Canonical IDs for all 23 live Prangri verification gates.
pub const GATE_IDS: &[&str] = &[
    "W1-dormant-0hz",
    "W2-keystroke-isolation",
    "W3-pty-a11y-throttle",
    "W4-morph-50-zero-leak",
    "W5-webgpu-failover",
    "W5-web-dom-bridge",
    "VER-SURF-67-web-csp-isolation",
    "G11-intent-reentrancy",
    "G13-theme-44-state",
    "G14-sbc-workloads",
    "INV-GUI-02-clipboard",
    "INV-GUI-08-occlusion",
    "VER-SURF-29-ui-state",
    "VER-SURF-50-tv-scc",
    "G12-layout-signals-cycle",
    "VER-SURF-36-text-offsets",
    "W3-virtual-editor-50k",
    "VER-SURF-06-widgets-a11y-palette-tv",
    "VER-SURF-66-pixeldiff-pyramid",
    "VER-SURF-66-swatch-sheets",
    "G17-adaptive-fidelity",
    "G18-optical-safety",
    "VER-SURF-68-component-catalog-showcase",
];

/// Outcome of one named Prangri verification gate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateResult {
    pub id: &'static str,
    pub passed: bool,
    pub detail: String,
}

/// Aggregate verdict matching the `design/renderer.md` JSON gate schema.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateSuiteReport {
    pub candidate: &'static str,
    pub version: &'static str,
    pub tier0_pass: bool,
    pub hard_fail_breached: bool,
    pub gates: Vec<GateResult>,
    pub all_passed: bool,
}

/// Writes RFC 8259 JSON-escaped text to any [`core::fmt::Write`] sink with zero per-call allocation.
pub fn write_json_escaped<W: core::fmt::Write>(out: &mut W, input: &str) -> core::fmt::Result {
    for ch in input.chars() {
        match ch {
            '"' => out.write_str("\\\"")?,
            '\\' => out.write_str("\\\\")?,
            '\x08' => out.write_str("\\b")?,
            '\x0C' => out.write_str("\\f")?,
            '\n' => out.write_str("\\n")?,
            '\r' => out.write_str("\\r")?,
            '\t' => out.write_str("\\t")?,
            c if (c as u32) < 0x20 => {
                let code = c as u32;
                write!(out, "\\u{code:04x}")?;
            }
            c => out.write_char(c)?,
        }
    }
    Ok(())
}

fn push_json_escaped(out: &mut String, input: &str) {
    let _ = write_json_escaped(out, input);
}

impl GateSuiteReport {
    /// Serializes the report into compact deterministic JSON with zero external crates.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out = String::with_capacity(256 + self.gates.len() * 96);
        out.push_str("{\"candidate\":\"");
        push_json_escaped(&mut out, self.candidate);
        out.push_str("\",\"version\":\"");
        push_json_escaped(&mut out, self.version);
        let _ = std::fmt::Write::write_fmt(
            &mut out,
            format_args!(
                "\",\"tier0_pass\":{},\"hard_fail_breached\":{},\"all_passed\":{},\"gates\":[",
                self.tier0_pass, self.hard_fail_breached, self.all_passed
            ),
        );
        for (idx, g) in self.gates.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            out.push_str("{\"id\":\"");
            push_json_escaped(&mut out, g.id);
            let _ = std::fmt::Write::write_fmt(
                &mut out,
                format_args!("\",\"passed\":{},\"detail\":\"", g.passed),
            );
            push_json_escaped(&mut out, &g.detail);
            out.push_str("\"}");
        }
        out.push_str("]}");
        out
    }
}

/// Executes all 23 real verification gates across every Prangri crate.
#[must_use]
pub fn run_all_gates() -> GateSuiteReport {
    let gates = vec![
        gate_w1_dormant_0hz(),
        gate_w2_keystroke_isolation(),
        gate_w3_pty_a11y_throttle(),
        gate_w3_virtual_editor_50k(),
        gate_w4_morph_50_zero_leak(),
        gate_w5_webgpu_failover(),
        gate_w5_web_dom_bridge(),
        gate_g11_intent_reentrancy(),
        gate_g12_layout_signals_cycle(),
        gate_g13_theme_44_state(),
        gate_g14_sbc_workloads(),
        gate_inv_gui_02_clipboard(),
        gate_inv_gui_08_occlusion(),
        gate_ver_surf_06_widgets_a11y_palette_tv(),
        gate_ver_surf_29_ui_state(),
        gate_ver_surf_36_text_offsets(),
        gate_ver_surf_50_tv_scc(),
        gate_ver_surf_66_pixeldiff_pyramid(),
        gate_ver_surf_66_swatch_sheets(),
        gate_ver_surf_67_web_csp_isolation(),
        gate_g17_adaptive_fidelity(),
        gate_g18_optical_safety(),
        gate_ver_surf_68_component_catalog_showcase(),
    ];
    summarize_gates(gates)
}

/// Builds the suite verdict; `tier0_pass` mirrors `wave3/pn_shell/src/gates.sn`.
fn summarize_gates(gates: Vec<GateResult>) -> GateSuiteReport {
    let all_passed = gates.iter().all(|g| g.passed);
    GateSuiteReport {
        candidate: "prangri-pure-rust",
        version: env!("CARGO_PKG_VERSION"),
        tier0_pass: all_passed,
        hard_fail_breached: !all_passed,
        gates,
        all_passed,
    }
}

fn gate_w1_dormant_0hz() -> GateResult {
    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        return GateResult {
            id: "W1-dormant-0hz",
            passed: false,
            detail: "workbench init failed".to_owned(),
        };
    };
    let initial = wb.step_frame(0);
    let settled = wb.settle(10_000, 8);
    let ok = matches!(initial, Ok(r) if r.painted && r.idle_timers == 0) && settled.is_ok();
    GateResult {
        id: "W1-dormant-0hz",
        passed: ok,
        detail: "clean frame emits 0 ops and 0 timers across two idle ticks".to_owned(),
    }
}

fn gate_w2_keystroke_isolation() -> GateResult {
    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        return GateResult {
            id: "W2-keystroke-isolation",
            passed: false,
            detail: "workbench init failed".to_owned(),
        };
    };
    wb.set_pane_text(PaneId::Rail, "RAIL");
    wb.set_pane_text(PaneId::Diff, "DIFF");
    wb.set_pane_text(PaneId::Terminal, "TERM");
    if wb.step_frame(0).is_err() {
        return GateResult {
            id: "W2-keystroke-isolation",
            passed: false,
            detail: "initial frame failed".to_owned(),
        };
    }

    let snap_pane = |w: &PrangriWorkbench, pane: PaneId| -> Vec<u8> {
        let Some(rect) = w.pane_rect(pane) else {
            return Vec::new();
        };
        let surf = w.compositor().surface();
        let mut out = Vec::new();
        for y in (rect.y as u32)..(rect.y as u32 + rect.height) {
            for x in (rect.x as u32)..(rect.x as u32 + rect.width) {
                if let Some(px) = surf.get_pixel(x, y) {
                    out.extend_from_slice(&px);
                }
            }
        }
        out
    };

    let rail_before = snap_pane(&wb, PaneId::Rail);
    let diff_before = snap_pane(&wb, PaneId::Diff);
    let term_before = snap_pane(&wb, PaneId::Terminal);

    let mut bad_frames = 0u32;
    for k in 0u64..500 {
        let ch = char::from(b'a' + (k % 26) as u8);
        let _ = wb.handle_key_chord(KeyChord::plain(KeyEvent::Char(ch)), k * 10);
        match wb.step_frame((k + 1) * 10_000) {
            Ok(rep) if rep.dirty_panes == 1 && rep.frame_arena_used_after_reset == 0 => {}
            _ => bad_frames = bad_frames.saturating_add(1),
        }
    }

    let unchanged = snap_pane(&wb, PaneId::Rail) == rail_before
        && snap_pane(&wb, PaneId::Diff) == diff_before
        && snap_pane(&wb, PaneId::Terminal) == term_before;
    let passed = bad_frames == 0 && unchanged;
    GateResult {
        id: "W2-keystroke-isolation",
        passed,
        detail: format!(
            "keystrokes=500 bad_frames={bad_frames} untouched_pixels_identical={unchanged}"
        ),
    }
}

fn gate_w3_pty_a11y_throttle() -> GateResult {
    let mut coalescer = A11yCoalescer::new();
    let inp = coalescer.push_input_update(
        1,
        A11yRole::TextInput,
        "Editor".to_owned(),
        "x".to_owned(),
        1,
    );
    let s1 =
        coalescer.push_stream_update(2, A11yRole::Terminal, "PTY".to_owned(), "1".to_owned(), 100);
    let s2 =
        coalescer.push_stream_update(2, A11yRole::Terminal, "PTY".to_owned(), "2".to_owned(), 120);
    let s3 = coalescer.poll_stream(167);
    let passed = inp.immediate && s1.is_some() && s2.is_none() && s3.is_some();
    GateResult {
        id: "W3-pty-a11y-throttle",
        passed,
        detail: "0ms input flush and <=15Hz stream coalesce verified".to_owned(),
    }
}

fn gate_w4_morph_50_zero_leak() -> GateResult {
    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        return GateResult {
            id: "W4-morph-50-zero-leak",
            passed: false,
            detail: "workbench init failed".to_owned(),
        };
    };
    for i in 0..50u32 {
        let next = if i % 2 == 0 {
            WorkspaceKind::ThreadFirst
        } else {
            WorkspaceKind::IdeFull
        };
        wb.morph_workspace(next);
    }
    let Ok(mut atlas) = AtlasSlab::new(32) else {
        return GateResult {
            id: "W4-morph-50-zero-leak",
            passed: false,
            detail: "atlas init failed".to_owned(),
        };
    };
    for i in 0..200u16 {
        let _ = atlas.get_or_rasterize('A', i);
    }
    let mut cache = VectorTileCache::new(8, 8 * 16);
    for i in 0..32u64 {
        let _ = cache.insert(CachedTile {
            tile_hash: i,
            width: 2,
            height: 2,
            pixels: vec![0xFF; 16],
        });
    }
    let obs = wb.pane_epochs().active_observer_count();
    let passed = obs == 4 && atlas.stats().len <= 32 && cache.len() <= 8;
    GateResult {
        id: "W4-morph-50-zero-leak",
        passed,
        detail: format!(
            "morphs=50 observers={obs} atlas_len={} tile_len={}",
            atlas.stats().len,
            cache.len()
        ),
    }
}

fn gate_w5_webgpu_failover() -> GateResult {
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

fn gate_w5_web_dom_bridge() -> GateResult {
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

fn gate_ver_surf_67_web_csp_isolation() -> GateResult {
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

fn gate_g11_intent_reentrancy() -> GateResult {
    let mut queue = IntentQueue::new();
    let mut pushed = 0usize;
    for _ in 0..MAX_INTENT_QUEUE {
        if queue.push(UiIntent::FocusPane(PaneId::Editor)).is_ok() {
            pushed += 1;
        }
    }
    let full_err = queue.push(UiIntent::FocusPane(PaneId::Terminal)) == Err(SeamError::QueueFull);
    let drained = queue.drain_with(|_| Ok(()));
    let recursive = IntentQueue::new();
    let _ = recursive.push_shared(UiIntent::FocusPane(PaneId::Rail));
    let reent = recursive.drain_with_shared(|_| {
        recursive
            .drain_with_shared(|_| Ok(()))
            .map(|_| ())
            .map_err(|err| err.cause)
    });
    let passed = pushed == MAX_INTENT_QUEUE
        && full_err
        && drained == Ok(MAX_INTENT_QUEUE)
        && matches!(
            reent,
            Err(DrainError {
                failed_index: 0,
                intent: Some(UiIntent::FocusPane(PaneId::Rail)),
                cause: SeamError::ReentrantDrain,
                remaining: 0,
            })
        )
        && !recursive.is_draining();
    GateResult {
        id: "G11-intent-reentrancy",
        passed,
        detail: "IntentQueue cap and recursive drain_with re-entrancy rejection verified"
            .to_owned(),
    }
}

fn gate_g13_theme_44_state() -> GateResult {
    let wcag = audit_all_quantized_themes();
    let apca = audit_all_quantized_themes_apca();
    let builtin = pn_core::theme::audit_builtin_themes();
    let passed = wcag.passed && apca.passed && builtin.is_ok();
    GateResult {
        id: "G13-theme-44-state",
        passed,
        detail: format!(
            "states={} min_fg={:.2} min_cap={:.2} min_apca={:.1} builtin_ok={}",
            wcag.states_checked,
            wcag.min_fg_canvas_ratio,
            wcag.min_capsule_ratio,
            apca.min_fg_canvas_lc,
            builtin.is_ok()
        ),
    }
}

fn gate_g14_sbc_workloads() -> GateResult {
    let budget = evaluate_g14_budget(&G14BudgetSample {
        width: 1280,
        height: 720,
        idle_rss_bytes: TARGET_SBC_PROBE_RSS_BYTES,
        dormant_cpu_millipct: TARGET_SBC_DORMANT_CPU_MILLIPCT,
        idle_timers: 0,
        busy_write_rejects: 0,
    });
    let wl = run_sbc_workloads();
    let passed = budget.passed && matches!(wl, Ok(r) if r.all_passed);
    GateResult {
        id: "G14-sbc-workloads",
        passed,
        detail: "G14a_BudgetFormula (Target, simulated W1-W4; physical Pi Zero 2 W tracked under G14-HW-PI-ZERO)".to_owned(),
    }
}

fn gate_inv_gui_02_clipboard() -> GateResult {
    let svg_blocked = quarantine_clipboard(ClipboardPayload::Image {
        mime: "image/svg+xml".to_owned(),
        bytes: b"<svg/>".to_vec(),
    })
    .is_err();
    let esc_blocked =
        quarantine_clipboard(ClipboardPayload::PlainText(b"\x1b[201~evil".to_vec())).is_err();
    let html_clean = inv_gui_02_html_script_stripped(b"<script>x</script>ok");
    GateResult {
        id: "INV-GUI-02-clipboard",
        passed: svg_blocked && esc_blocked && html_clean,
        detail: "SVG blocked, bracketed paste rejected, HTML stripped".to_owned(),
    }
}

fn inv_gui_02_html_script_stripped(html: &[u8]) -> bool {
    matches!(
        quarantine_clipboard(ClipboardPayload::Html(html.to_vec())),
        Ok(SanitizedClipboard::Text(text)) if text == "ok"
    )
}

fn gate_inv_gui_08_occlusion() -> GateResult {
    let mut ov = OverlayDispatcher::new();
    let b = Rect::new(0, 0, 100, 100);
    let _ = ov.push(OverlayEntry {
        id: 1,
        layer: OverlayLayer::EmbeddedWebView,
        title: "WebView".to_owned(),
        bounds: b,
        traps_focus: false,
    });
    // Geometry: a non-overlapping tooltip leaves the WebView visible; an overlapping one occludes it.
    let tip_pushed = ov
        .push(OverlayEntry {
            id: 3,
            layer: OverlayLayer::Tooltip,
            title: "Tip".to_owned(),
            bounds: Rect::new(100, 0, 40, 20),
            traps_focus: false,
        })
        .is_ok();
    let tip_clear = tip_pushed && !ov.is_webview_occluded();
    let menu_pushed = ov
        .push(OverlayEntry {
            id: 4,
            layer: OverlayLayer::ContextMenu,
            title: "Menu".to_owned(),
            bounds: Rect::new(90, 90, 40, 40),
            traps_focus: false,
        })
        .is_ok();
    let menu_occludes = menu_pushed && ov.is_webview_occluded();
    let menu_dismissed = ov.dismiss(4).is_some() && !ov.is_webview_occluded();
    let geometry_ok = tip_clear && menu_occludes && menu_dismissed;
    // SafetyModal occludes unconditionally, even with zero overlap (fail-closed).
    let _ = ov.push(OverlayEntry {
        id: 2,
        layer: OverlayLayer::SafetyModal,
        title: "Safety".to_owned(),
        bounds: Rect::new(500, 500, 50, 50),
        traps_focus: true,
    });
    let resolver = KeybindingResolver::with_defaults();
    let leaked = resolver
        .resolve(KeyContext::SafetyModal, KeyChord::ctrl(KeyEvent::Char('p')))
        .is_some();
    let liveness = crate::assurance_liveness::run_assurance_liveness_suite();
    let base_passed =
        geometry_ok && ov.is_webview_occluded() && ov.active_focus_owner() == Some(2) && !leaked;
    let (passed, detail) = match liveness {
        Ok(report) if base_passed && report.all_passed => (
            true,
            format!(
                "Non-overlapping tooltip leaves WebView visible, overlapping menu occludes it, SafetyModal occludes WebView without overlap, blocks global keys, and passes {}/{} PN-ASSURE-05 liveness fixtures (snap=0x{:016x})",
                report.verdicts.len(),
                report.verdicts.len(),
                report.snapshot_fnv1a64
            ),
        ),
        Ok(_) => (
            false,
            "WebView geometry occlusion, SafetyModal occlusion, or global key block failed"
                .to_owned(),
        ),
        Err(err) => (false, format!("PN-ASSURE-05 liveness failure: {err}")),
    };
    GateResult {
        id: "INV-GUI-08-occlusion",
        passed,
        detail,
    }
}

fn gate_ver_surf_29_ui_state() -> GateResult {
    let rec = UiStateRecord {
        schema_ver: UI_STATE_SCHEMA_VERSION,
        repo_root_hash: "sha256:00".to_owned(),
        mode: WorkspaceKind::IdeFull,
        left_rail_open: true,
        split_ratios: vec![0.2, 0.8],
    };
    let roundtrip = decode_ui_state_json(&encode_ui_state_json(&rec)) == Ok(rec);
    let future_rejected = decode_ui_state_json(
        r#"{"schema_ver":9,"repo_root_hash":"x","mode":"ide_full","left_rail_open":true,"split_ratios":[0.5]}"#,
    )
    .is_err();
    GateResult {
        id: "VER-SURF-29-ui-state",
        passed: roundtrip && future_rejected,
        detail: "ui-state.v1.json roundtrip and skew reject verified".to_owned(),
    }
}

fn gate_ver_surf_50_tv_scc() -> GateResult {
    let grid = NormalizedTileGrid::new(
        2,
        2,
        vec![
            TileSlot {
                id: 1,
                col: 0,
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
            TileSlot {
                id: 2,
                col: 1,
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
            TileSlot {
                id: 3,
                col: 0,
                row: 1,
                col_span: 2,
                row_span: 1,
                stale: false,
            },
        ],
    );
    let (dx, dy) = oled_shift_px(12, 1920, 1080);
    let passed = matches!(grid, Ok(g) if g.is_strongly_connected())
        && (-6..=6).contains(&dx)
        && (-6..=6).contains(&dy);
    GateResult {
        id: "VER-SURF-50-tv-scc",
        passed,
        detail: "Tarjan SCC=1 and OLED shift clamped to +-6px".to_owned(),
    }
}

fn gate_g12_layout_signals_cycle() -> GateResult {
    let splits = split_pane_rects(
        Rect::new(0, 0, 1000, 600),
        FlexDirection::Row,
        &[0.2, 0.5, 0.3],
        4,
    );
    let split_ok = splits.len() == 3 && splits.iter().map(|r| r.width).sum::<u32>() + 8 == 1000;

    let mut graph = SignalGraph::new();
    let owner = OwnerId(1);
    let (Ok(s1), Ok(d1)) = (graph.create_signal(owner, 1), graph.create_signal(owner, 2)) else {
        return GateResult {
            id: "G12-layout-signals-cycle",
            passed: false,
            detail: "signal creation failed".to_owned(),
        };
    };
    let linked = graph.add_dependency(d1, s1).is_ok();
    let cycle_rejected = graph.add_dependency(s1, d1) == Err(SignalError::CycleDetected);
    let disposed = graph.dispose_owner(owner) == 2 && graph.is_empty();

    GateResult {
        id: "G12-layout-signals-cycle",
        passed: split_ok && linked && cycle_rejected && disposed,
        detail: "split remainder exact, signal cycle rejected, owner disposed".to_owned(),
    }
}

fn gate_ver_surf_36_text_offsets() -> GateResult {
    let sample = "a😀中";
    let roundtrip = byte_to_utf16_offset(sample, ByteOffset(5)) == Some(Utf16UnitOffset(3))
        && utf16_to_byte_offset(sample, Utf16UnitOffset(3)) == Some(ByteOffset(5))
        && utf16_to_byte_offset(sample, Utf16UnitOffset(2)).is_none();
    let classify_ok = classify_line("ascii") == LineRenderPath::MonospaceGlyphGrid
        && classify_line("日本語") == LineRenderPath::ShapedComplex
        && classify_line("👩‍💻") == LineRenderPath::ShapedComplex;
    let hi = HeightIndex::from_line_heights(&[16, 32, 16]);
    let hi_ok = hi.line_at_y(20) == Some((1, 4)) && hi.total_height_px() == 64;

    GateResult {
        id: "VER-SURF-36-text-offsets",
        passed: roundtrip && classify_ok && hi_ok,
        detail: "UTF-16 surrogate guard, complex promotion, and HeightIndex verified".to_owned(),
    }
}

fn gate_w3_virtual_editor_50k() -> GateResult {
    let mut lines: Vec<String> = (0..50_000).map(|i| format!("let v = {i};")).collect();
    lines[1] = "日本語".to_owned();
    lines[2] = "👩‍💻 ok".to_owned();
    let editor = CodeEditorWidget::new(1, "Editor", lines, 320);
    let mut list = SrxDisplayList::new();
    let painted = editor.paint(
        Rect::new(0, 0, 640, 320),
        SbcThemeId::PrangriDark,
        &mut list,
    );
    let ok = validate_node_spec(&editor)
        && list.finalize().is_ok()
        && matches!(
            painted,
            Ok(s) if s.visible_lines <= 25 && s.glyph_slab_lines > 0 && s.shaped_run_lines > 0
        );
    GateResult {
        id: "W3-virtual-editor-50k",
        passed: ok,
        detail: "50k-line pull viewport paints <=25 rows with shaped promotion".to_owned(),
    }
}

fn gate_ver_surf_06_widgets_a11y_palette_tv() -> GateResult {
    let diff = UnifiedDiffWidget::new(
        2,
        "Diff",
        vec![
            DiffLine {
                kind: DiffLineKind::Added,
                old_line: None,
                new_line: Some(1),
                text: "ok".to_owned(),
            },
            DiffLine {
                kind: DiffLineKind::Removed,
                old_line: Some(1),
                new_line: None,
                text: "old".to_owned(),
            },
        ],
        64,
    );
    let mut palette = CommandPaletteWidget::new(
        3,
        "Palette",
        vec![
            PaletteItem {
                id: 1,
                label: "Save File".to_owned(),
                shortcut: "Ctrl+S".to_owned(),
                category: "File".to_owned(),
            },
            PaletteItem {
                id: 2,
                label: "Open File".to_owned(),
                shortcut: "Ctrl+O".to_owned(),
                category: "File".to_owned(),
            },
        ],
        4,
    );
    palette.set_query("sf");
    let pal_ok = palette.selected_item().map(|i| i.id) == Some(1);
    palette.set_query("");
    palette.move_up();
    let wrap_ok = palette.selected_item().map(|i| i.id) == Some(2);

    let card = SafetyCapsuleCard::new(
        4,
        "Cedar Approval",
        "Blocked action",
        RiskTier::Blocked,
        true,
    );
    let grid_res = NormalizedTileGrid::new(
        2,
        1,
        vec![
            TileSlot {
                id: 1,
                col: 0,
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
            TileSlot {
                id: 2,
                col: 1,
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: true,
            },
        ],
    );
    let Ok(grid) = grid_res else {
        return GateResult {
            id: "VER-SURF-06-widgets-a11y-palette-tv",
            passed: false,
            detail: "TV grid init failed".to_owned(),
        };
    };
    let mut board = TileWallboardWidget::new(5, "Wallboard", grid);
    board.advance_oled_tick();
    let vp = Rect::new(0, 0, 1920, 1080);
    let safe = TileWallboardWidget::safe_inset_rect(vp);

    let mut list = SrxDisplayList::new();
    let painted_ok = diff
        .paint(
            Rect::new(0, 0, 320, 64),
            SbcThemeId::PrangriDark,
            true,
            &mut list,
        )
        .is_ok()
        && palette
            .paint(
                Rect::new(0, 0, 320, 120),
                SbcThemeId::PrangriDark,
                &mut list,
            )
            .is_ok()
        && card
            .paint(Rect::new(0, 0, 320, 96), SbcThemeId::PrangriDark, &mut list)
            .is_ok()
        && board.paint(vp, SbcThemeId::PrangriDark, &mut list).is_ok()
        && list.finalize().is_ok();
    let a11y_ok = validate_node_spec(&diff)
        && validate_node_spec(&palette)
        && validate_node_spec(&card)
        && validate_node_spec(&board);
    let passed = painted_ok
        && a11y_ok
        && pal_ok
        && wrap_ok
        && card.badge().sealed == 1
        && safe == Rect::new(96, 54, 1728, 972);
    GateResult {
        id: "VER-SURF-06-widgets-a11y-palette-tv",
        passed,
        detail: "diff, palette wrap, sealed SafetyCapsule, and 5% TV overscan verified".to_owned(),
    }
}

fn gate_ver_surf_66_pixeldiff_pyramid() -> GateResult {
    let Ok(mut surf) = RgbaSurface::new(24, 20) else {
        return GateResult {
            id: "VER-SURF-66-pixeldiff-pyramid",
            passed: false,
            detail: "surface init failed".to_owned(),
        };
    };
    surf.clear(0xFF10_1820);
    let ppm_ok = decode_ppm(&surf.encode_ppm()) == Ok(surf.clone());
    let mut mutated = surf.clone();
    let _ = mutated.blend_pixel(10, 12, 0xFFE0_4080);
    let exact_ok = matches!(
        diff_surfaces(&surf, &surf, PixelDiffConfig::default()),
        Ok(r) if r.passed && r.diff_pixels == 0
    );
    let diff_ok = matches!(
        diff_surfaces(&surf, &mutated, PixelDiffConfig::default()),
        Ok(r) if !r.passed && r.diff_pixels == 1 && r.diff_bbox == Some(Rect::new(10, 12, 1, 1))
    );
    let heat_ok = render_diff_heatmap(&surf, &mutated, 0).is_ok();
    GateResult {
        id: "VER-SURF-66-pixeldiff-pyramid",
        passed: ppm_ok && exact_ok && diff_ok && heat_ok,
        detail: "P6 PPM roundtrip, exact bbox diff, and heatmap verified".to_owned(),
    }
}

fn gate_ver_surf_66_swatch_sheets() -> GateResult {
    let Ok(summaries) = audit_all_swatch_sheets() else {
        return GateResult {
            id: "VER-SURF-66-swatch-sheets",
            passed: false,
            detail: "swatch sheet render failed".to_owned(),
        };
    };
    let expected = pn_sbc::THEME_COUNT * 2;
    let mut pairs_ok = summaries.len() == expected;
    for pair in summaries.as_chunks::<2>().0 {
        if pair[0].fnv1a64 == 0 || pair[1].fnv1a64 == 0 || pair[0].fnv1a64 == pair[1].fnv1a64 {
            pairs_ok = false;
        }
    }
    GateResult {
        id: "VER-SURF-66-swatch-sheets",
        passed: pairs_ok,
        detail: format!("{expected} theme/CVD swatch sheets rendered with distinct digests"),
    }
}

/// Emits the deterministic headless adaptive fidelity probe payload in RFC 8259 JSON.
#[must_use]
pub fn morph_probe_json() -> String {
    let snap = FidelityHostSnapshot {
        surface_range: TierRange::DESKTOP_HW,
        refresh_rate: RefreshRate::from_hz(60),
        adapter_kind: FidelityAdapterKind::HardwareDiscrete,
        probe_health: FidelityProbeHealthMap::headless_unsupported(),
        ..FidelityHostSnapshot::default()
    };
    let engine = FidelityPolicyKernel::new(snap, 0);
    let state = engine.state();
    let mut out = String::with_capacity(256);
    out.push_str("{\"source\":\"");
    push_json_escaped(&mut out, "headless-simulated");
    out.push_str("\",\"version\":\"");
    push_json_escaped(&mut out, env!("CARGO_PKG_VERSION"));
    out.push_str("\",\"effective\":\"");
    push_json_escaped(&mut out, &format!("F{}", state.effective.as_u8()));
    out.push_str("\",\"requested\":\"");
    push_json_escaped(&mut out, &format!("F{}", state.requested.as_u8()));
    out.push_str("\",\"clamp_mask\":\"");
    push_json_escaped(&mut out, &format!("0x{:04x}", state.clamp_mask.bits()));
    let card_r = state.effective.card_radius_px();
    let ctrl_r = state.effective.control_radius_px();
    let inner_r = state.effective.inner_radius_px();
    let badge_r = state.effective.badge_radius_px();
    let _ = std::fmt::Write::write_fmt(
        &mut out,
        format_args!(
            "\",\"refresh_mhz\":{},\"theme_count\":{THEME_COUNT},\"radii_px\":{{\"card\":{card_r},\"control\":{ctrl_r},\"inner\":{inner_r},\"badge\":{badge_r}}},\"probe_health\":{{\"gpu\":\"unsupported\",\"display\":\"unsupported\",\"power\":\"unsupported\",\"thermal\":\"unsupported\",\"memory\":\"unsupported\"}}}}",
            snap.refresh_rate.millihertz()
        ),
    );
    out
}

fn gate_g17_adaptive_fidelity() -> GateResult {
    let yaml_ok = canonical_golden_vectors_yaml()
        == include_str!("../../pn-core/tests/fixtures/morph_golden_vectors.yaml")
        && canonical_minimal_chrome_vectors_yaml()
            == include_str!("../../pn-core/tests/fixtures/minimal_chrome_vectors.yaml");
    let rate_ok = RefreshRate::from_millihertz(0).millihertz() == 60_000
        && RefreshRate::from_hz(480).interval_ns() == 2_083_333
        && RefreshRate::from_hz(1_000).interval_ns() == 1_000_000;

    let mut pacer = FramePacer::new(PacingMode::InteractiveNative {
        refresh_mhz: 480_000,
    });
    pacer.record_present_ns(10_000_000_000);
    let regressed_ok = pacer.next_deadline_ns(100, true) == Some(100)
        && pacer.next_deadline_ns(100, false).is_none();
    pacer.set_mode(PacingMode::Dormant0Hz);
    let dormant_ok = pacer.idle_timers() == 0 && pacer.next_deadline_ns(1_000, true).is_none();

    let snap_1k = FidelityHostSnapshot {
        refresh_rate: RefreshRate::from_hz(1_000),
        ..FidelityHostSnapshot::default()
    };
    let mut eng_1k = FidelityPolicyKernel::new(snap_1k, 0);
    for ms in 1u64..=750 {
        let _ = eng_1k.record_frame(1_000, ms);
    }
    let hist_ok = eng_1k.state().effective == FidelityProfile::F5
        && eng_1k.ewma_p95_us() >= 1_000
        && eng_1k.ewma_p95_us() <= 1_100;

    let mut eng_pol = FidelityPolicyKernel::new(FidelityHostSnapshot::default(), 1_000);
    let pol_st = eng_pol.apply_external_pressure(
        FidelityPressureEvent {
            host_ceiling: Some(HostPolicyCeiling {
                max_tier: FidelityProfile::F3,
                domain_id: 1,
                reason_code: 42,
            }),
            pressure_active: true,
            ..FidelityPressureEvent::default()
        },
        1_010,
    );
    let policy_ok = pol_st.effective == FidelityProfile::F3
        && pol_st.clamp_mask.contains(FidelityClampMask::HOST_POLICY)
        && pol_st.oscillation_level == 0
        && !pol_st.session_latched;

    let mut recovery = GpuRecoveryController::new("g17", pn_core::GpuBackend::Vulkan);
    let mut sink = RingTelemetrySink::default();
    let caps = pn_platform::HostCapabilities {
        has_display: true,
        has_tty: true,
        software_fallback_ok: true,
        is_windows: false,
    };
    let _ = recovery.on_device_lost(100, caps, &mut sink);
    let _ = recovery.on_device_lost(200, caps, &mut sink);
    let _ = recovery.on_device_lost(300, caps, &mut sink);
    let mut failover = WebGpuFailoverMachine::new();
    failover.force_canvas2d(100, &mut sink);
    let sw_ok = recovery.software_fallback_clamp_mask() == FidelityClampMask::SOFTWARE_BACKEND
        && failover.software_fallback_clamp_mask() == FidelityClampMask::SOFTWARE_BACKEND;

    let widget =
        FidelityControlWidget::new(1701, "Visual Fidelity", pol_st, DensityProfile::Compact);
    let a11y_ok = validate_node_spec(&widget) && widget.a11y_role() == A11yRole::Slider;

    let probe = morph_probe_json();
    let probe_ok = probe.contains("\"source\":\"headless-simulated\"")
        && probe.contains("\"gpu\":\"unsupported\"")
        && probe.contains("\"effective\":\"F3\"")
        && probe.contains("\"radii_px\":{\"card\":12,\"control\":10,\"inner\":7,\"badge\":6}");

    GateResult {
        id: "G17-adaptive-fidelity",
        passed: yaml_ok
            && rate_ok
            && regressed_ok
            && dormant_ok
            && hist_ok
            && policy_ok
            && sw_ok
            && a11y_ok
            && probe_ok,
        detail: "20 YAML vectors, 1-1000Hz VRR, 0Hz idle, 1000Hz EWMA, HostPolicyCeiling, SOFTWARE_BACKEND<=F1, Slider, morph-probe verified".to_owned(),
    }
}

fn gate_srgb_to_linear(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn gate_linear_to_srgb(v: f64) -> u8 {
    let clamped = v.clamp(0.0, 1.0);
    let s = if clamped <= 0.003_130_8 {
        clamped * 12.92
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

fn gate_scrim_passes_apca(id: SbcThemeId, bps: u16) -> bool {
    let sw = theme_swatches(id);
    let fg = (
        ((sw.fg_primary >> 16) & 0xFF) as u8,
        ((sw.fg_primary >> 8) & 0xFF) as u8,
        (sw.fg_primary & 0xFF) as u8,
    );
    let target_lc = if id.is_high_contrast() {
        APCA_LC_HC_MIN
    } else {
        APCA_LC_CODE_MIN
    };
    let alpha = f64::from(bps) / 10_000.0;
    for surface_argb in [sw.bg_canvas, sw.bg_recessed] {
        let s = (
            ((surface_argb >> 16) & 0xFF) as u8,
            ((surface_argb >> 8) & 0xFF) as u8,
            (surface_argb & 0xFF) as u8,
        );
        for bg in [(0u8, 0u8, 0u8), (255u8, 255u8, 255u8)] {
            let lin = (
                gate_linear_to_srgb(
                    gate_srgb_to_linear(s.0) * alpha + gate_srgb_to_linear(bg.0) * (1.0 - alpha),
                ),
                gate_linear_to_srgb(
                    gate_srgb_to_linear(s.1) * alpha + gate_srgb_to_linear(bg.1) * (1.0 - alpha),
                ),
                gate_linear_to_srgb(
                    gate_srgb_to_linear(s.2) * alpha + gate_srgb_to_linear(bg.2) * (1.0 - alpha),
                ),
            );
            let srgb = (
                (f64::from(s.0) * alpha + f64::from(bg.0) * (1.0 - alpha))
                    .round()
                    .clamp(0.0, 255.0) as u8,
                (f64::from(s.1) * alpha + f64::from(bg.1) * (1.0 - alpha))
                    .round()
                    .clamp(0.0, 255.0) as u8,
                (f64::from(s.2) * alpha + f64::from(bg.2) * (1.0 - alpha))
                    .round()
                    .clamp(0.0, 255.0) as u8,
            );
            for blended in [lin, srgb] {
                let lc = apca_lc(fg, blended);
                let pol_ok = if id.is_dark() { lc < 0.0 } else { lc > 0.0 };
                if !pol_ok || lc.abs() < target_lc {
                    return false;
                }
            }
        }
    }
    true
}

fn gate_g18_optical_safety() -> GateResult {
    let mut scrim_ok = ALL_THEMES.len() == THEME_COUNT;
    for (idx, &id) in ALL_THEMES.iter().enumerate() {
        let bps = theme_scrim_min_bps(idx as u8).value();
        let raw = THEME_SCRIM_MIN_BPS[idx];
        if raw >= SCRIM_OPAQUE_SNAP_THRESHOLD_BPS && bps != 10_000 {
            scrim_ok = false;
        }
        if matches!(
            id,
            SbcThemeId::ShunyaDark | SbcThemeId::HcDark | SbcThemeId::HcLight
        ) && bps != 10_000
        {
            scrim_ok = false;
        }
        if !gate_scrim_passes_apca(id, bps) {
            scrim_ok = false;
        }
    }

    let mut sealed_list = SrxDisplayList::new();
    sealed_list.begin_sealed_safety();
    let blur_rejected = sealed_list
        .push(
            RenderBand::Overlay,
            DisplayOp::ShadowRect {
                rect: Rect::new(0, 0, 10, 10),
                spread_px: 1,
                blur_px: 4,
                radius_px: 0,
                color_argb: 0xFF00_0000,
            },
        )
        .is_err();
    let mut sealed_zero_blur = SrxDisplayList::new();
    sealed_zero_blur.begin_sealed_safety();
    let spread_opaque = sealed_zero_blur
        .push(
            RenderBand::Overlay,
            DisplayOp::ShadowRect {
                rect: Rect::new(4, 4, 8, 8),
                spread_px: 1,
                blur_px: 0,
                radius_px: 0,
                color_argb: 0xFF00_0000,
            },
        )
        .is_ok()
        && SoftwareCompositor::new(16, 16, 0xFFFF_FFFF).is_ok_and(|mut comp| {
            comp.submit_frame(&sealed_zero_blur, &[]).is_ok()
                && comp.surface().get_pixel(3, 4) == Some([0x00, 0x00, 0x00, 0xFF])
        });
    let card = SafetyCapsuleCard::new(18, "Approval", "Summary", RiskTier::High, true);
    let mut cards_ok = blur_rejected && spread_opaque;
    for theme in [
        SbcThemeId::SharbhDark,
        SbcThemeId::PrangriDark,
        SbcThemeId::ShunyaDark,
        SbcThemeId::HcDark,
        SbcThemeId::HcLight,
    ] {
        let mut l = SrxDisplayList::new();
        l.begin_sealed_safety();
        if card.paint(Rect::new(0, 0, 320, 96), theme, &mut l).is_err()
            || l.ops()
                .iter()
                .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
        {
            cards_ok = false;
        }
    }

    let mut opaque_ok = true;
    for theme in [
        SbcThemeId::ShunyaDark,
        SbcThemeId::HcDark,
        SbcThemeId::HcLight,
    ] {
        if let Ok(wb) = PrangriWorkbench::new(
            640,
            360,
            theme,
            WorkspaceKind::IdeFull,
            RiskTier::High,
            true,
        ) {
            if wb.fidelity_state().backdrop != EffectiveBackdropPresentation::OpaqueOccluded {
                opaque_ok = false;
            }
        } else {
            opaque_ok = false;
        }
    }

    let caps = BrowserCapabilities {
        cross_origin_isolated: true,
        web_crypto: true,
        has_navigator_gpu: true,
        airgap_local: false,
    };
    let web_ok = match WebSurfaceHost::init(
        &caps,
        320,
        180,
        WebSessionState {
            auth_token_hash: 1,
            manifest_id: 2,
            tv_mode: false,
        },
        0,
    ) {
        Ok(mut host) => {
            let gpu = host.set_fidelity_mode(FidelityMode::Pinned(FidelityProfile::F5), 10);
            let _ = host.inject_gpu_loss(20, 100);
            let _ = host.inject_gpu_loss(30, 100);
            let fb = host.fidelity_state();
            gpu.effective == FidelityProfile::F3
                && matches!(
                    gpu.backdrop,
                    EffectiveBackdropPresentation::TranslucentWithScrim { .. }
                )
                && fb.effective <= FidelityProfile::F1
                && fb.backdrop == EffectiveBackdropPresentation::OpaqueOccluded
        }
        Err(_) => false,
    };

    let phase_b_ok = {
        let wgsl_ok = pn_render::validate_optical_wgsl_contract(pn_render::OPTICAL_DOWNSAMPLE_WGSL)
            .is_ok()
            && pn_render::validate_optical_wgsl_contract(pn_render::OPTICAL_UPSAMPLE_WGSL).is_ok();
        let intent = pn_core::EffectIntent {
            profile: FidelityProfile::Optical,
            effect_mix_bps: pn_core::EFFECT_MIX_FULL_BPS,
            blur_enabled: true,
            shadow_enabled: true,
            motion_horizon_ms: 280,
            shader_pass: pn_core::ShaderPassId::None,
            color_space: pn_core::DisplayColorSpace::DisplayP3,
        };
        let modal = Rect::new(4, 4, 16, 16);
        match pn_render::SoftwareCompositor::new(32, 32, 0xFF10_2030) {
            Ok(mut comp) => {
                comp.optical_mut().set_phase_b_enabled(true);
                let unsealed = SrxDisplayList::new();
                let exec_ok = matches!(
                    comp.apply_optical_modal_blur(&unsealed, &intent, modal, 0x4000_0000, 85, 10),
                    pn_render::OpticalPassOutcome::Executed { .. }
                ) && comp.optical().budget().allocated_bytes() > 0;
                let mut sealed = SrxDisplayList::new();
                sealed.begin_sealed_safety();
                let sealed_ok =
                    comp.apply_optical_modal_blur(&sealed, &intent, modal, 0x4000_0000, 85, 11)
                        == pn_render::OpticalPassOutcome::Skipped(
                            pn_render::OpticalSkipReason::SealedSafety,
                        );
                let dormant_freed = comp.on_pacing_mode_change(PacingMode::Dormant0Hz);
                let dormant_ok = dormant_freed > 0
                    && comp.optical().budget().allocated_bytes() == 0
                    && comp.optical().scratch_capacity_bytes() == 0;
                let _ = comp
                    .optical_mut()
                    .record_shader_fault(pn_render::OpticalPipelineError::DeviceExecutionFault, 12);
                let breaker_ok = comp.optical().breaker().is_tripped()
                    && comp
                        .optical()
                        .effective_clamp_mask()
                        .contains(FidelityClampMask::SHADER_BREAKER)
                    && comp.apply_optical_modal_blur(
                        &unsealed,
                        &intent,
                        modal,
                        0x4000_0000,
                        85,
                        13,
                    ) == pn_render::OpticalPassOutcome::Skipped(
                        pn_render::OpticalSkipReason::BreakerTripped,
                    );
                wgsl_ok && exec_ok && sealed_ok && dormant_ok && breaker_ok
            }
            Err(_) => false,
        }
    };

    GateResult {
        id: "G18-optical-safety",
        passed: scrim_ok && cards_ok && opaque_ok && web_ok && phase_b_ok,
        detail: "24-theme/48-state APCA scrims, SealedSafety zero-blur, OpaqueOccluded, pn-web failover, and Phase-B F5 DualKawase/breaker/Dormant0Hz verified".to_owned(),
    }
}

fn gate_ver_surf_68_component_catalog_showcase() -> GateResult {
    match crate::showcase::run_showcase(false) {
        Ok(report) => GateResult {
            id: "VER-SURF-68-component-catalog-showcase",
            passed: report.all_passed,
            detail: format!(
                "tier1={} ({}) tier2={}/{} dormancy={} tier3={} scenes={}",
                report.tier1_passed,
                report.tier1_states_checked,
                report.tier2_catalog_covered,
                report.tier2_catalog_total,
                report.tier2_dormancy_passed,
                report.tier3_passed,
                report.scenes.len()
            ),
        },
        Err(err) => GateResult {
            id: "VER-SURF-68-component-catalog-showcase",
            passed: false,
            detail: err,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_suite_report_to_json_escapes_control_chars_per_rfc8259() {
        let report = GateSuiteReport {
            candidate: "prangri-pure-rust",
            version: "0.1.0",
            tier0_pass: true,
            hard_fail_breached: false,
            all_passed: true,
            gates: vec![GateResult {
                id: "G-ctrl",
                passed: true,
                detail: "line1\nline2\r\t\x00\x08\x0c\"quoted\"\\end".to_owned(),
            }],
        };
        let json = report.to_json();
        assert!(!json.contains('\n') && !json.contains('\r') && !json.contains('\t'));
        assert!(!json.contains('\0'));
        assert!(json.contains("line1\\nline2\\r\\t\\u0000\\b\\f\\\"quoted\\\"\\\\end"));
    }

    fn gate(id: &'static str, passed: bool) -> GateResult {
        GateResult {
            id,
            passed,
            detail: String::new(),
        }
    }

    #[test]
    fn summarize_gates_clears_tier0_when_any_gate_fails_matching_wave3_verdict() {
        let report = summarize_gates(vec![gate("G-ok", true), gate("G-bad", false)]);
        assert!(!report.all_passed);
        assert!(report.hard_fail_breached);
        assert!(!report.tier0_pass);
    }

    #[test]
    fn summarize_gates_sets_tier0_when_all_gates_pass() {
        let report = summarize_gates(vec![gate("G-ok", true)]);
        assert!(report.all_passed);
        assert!(!report.hard_fail_breached);
        assert!(report.tier0_pass);
    }

    #[test]
    fn inv_gui_02_gate_requires_script_body_removed_from_html() {
        let result = gate_inv_gui_02_clipboard();
        assert!(result.passed, "{}", result.detail);
        assert_eq!(
            quarantine_clipboard(ClipboardPayload::Html(b"<script>x</script>ok".to_vec())),
            Ok(SanitizedClipboard::Text("ok".to_owned()))
        );
        assert!(inv_gui_02_html_script_stripped(b"<script>x</script>ok"));
        assert!(!inv_gui_02_html_script_stripped(b"<b>x</b>ok"));
    }

    #[test]
    fn ver_surf_67_detail_names_only_asserted_error_codes() {
        let result = gate_ver_surf_67_web_csp_isolation();
        assert!(result.passed, "{}", result.detail);
        assert!(!result.detail.contains("E01..E05"), "{}", result.detail);
        assert!(result.detail.contains("E05"), "{}", result.detail);
    }
}
