//! Platform gates: intents, clipboard, occlusion, UI state, TV, and layout signals.

use pn_core::{
    NormalizedTileGrid, OverlayDispatcher, OverlayEntry, OverlayLayer, Rect, TileSlot,
    oled_shift_px,
};
use pn_layout::{FlexDirection, OwnerId, SignalError, SignalGraph, split_pane_rects};
use pn_platform::{
    ClipboardPayload, KeyChord, KeyContext, KeybindingResolver, SanitizedClipboard,
    UI_STATE_SCHEMA_VERSION, UiStateRecord, decode_ui_state_json, encode_ui_state_json,
    quarantine_clipboard,
};
use pn_sbc::{KeyEvent, PaneId, WorkspaceKind};
use pn_seam::{DrainError, IntentQueue, MAX_INTENT_QUEUE, SeamError, UiIntent};

use super::GateResult;

pub(super) fn gate_g11_intent_reentrancy() -> GateResult {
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

pub(super) fn gate_inv_gui_02_clipboard() -> GateResult {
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

pub(super) fn inv_gui_02_html_script_stripped(html: &[u8]) -> bool {
    matches!(
        quarantine_clipboard(ClipboardPayload::Html(html.to_vec())),
        Ok(SanitizedClipboard::Text(text)) if text == "ok"
    )
}

pub(super) fn gate_inv_gui_08_occlusion() -> GateResult {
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

pub(super) fn gate_ver_surf_29_ui_state() -> GateResult {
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

pub(super) fn gate_ver_surf_50_tv_scc() -> GateResult {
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

pub(super) fn gate_g12_layout_signals_cycle() -> GateResult {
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
