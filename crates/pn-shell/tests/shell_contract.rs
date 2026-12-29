//! Integration contract tests for `pn-shell`, `PrangriWorkbench`, 23 gates, and `srx-gui`.

use std::fs;
use std::process::Command;

use pn_core::{KeyModifiers, OverlayEntry, OverlayLayer, Rect, WidgetEvent, WidgetKey};
use pn_platform::{ClipboardPayload, KeyAction, KeyChord, QuarantineError};
use pn_sbc::{KeyEvent, PaneId, RiskTier, SbcThemeId, WorkspaceKind};
use pn_seam::ProximityPairingSheet;
use pn_shell::{
    AirgapBadgeState, AirgapViewModel, DtnSpoolHudView, DtnTransportMode, M3B_ALERT_BANNER_ID,
    M3B_AVATAR_BADGE_ID, M3B_COMMAND_BAR_ID, M3B_COMPARE_MATRIX_ID, M3B_CONTEXT_MENU_ID,
    M3B_COPY_CHIP_ID, M3B_DRAWER_SHEET_ID, M3B_FILE_DROP_ZONE_ID, M3B_GAUGE_STRIP_ID,
    M3B_HOTKEY_RECORDER_ID, M3B_JSON_INSPECTOR_ID, M3B_KANBAN_BOARD_ID, M3B_KPI_CARD_ID,
    M3B_LINK_BUTTON_ID, M3B_MARKDOWN_VIEWER_ID, M3B_METER_GAUGE_ID, M3B_METRIC_CHART_ID,
    M3B_NOTIFICATIONS_ID, M3B_PIPELINE_FLOW_ID, M3B_SEARCH_BAR_ID, M3B_SELECT_ID,
    M3B_SHORTCUT_SHEET_ID, M3B_SPLIT_DIVIDER_ID, M3B_TAB_PANEL_ID, M3B_TERMINAL_PANE_ID,
    M3B_THEME_PICKER_ID, M3B_TIMELINE_FEED_ID, M3B_TOGGLE_ID, M3B_TOOLTIP_ID, PrangriWorkbench,
    ProximityViewModel, RadioAdvisory, WorkbenchError, WorkbenchM3bChrome, run_all_gates,
};
use pn_widgets::{ComparisonMode, LinkTargetKind, UsageSnapshot, WidgetAction};

fn snap_pane_rgba(wb: &PrangriWorkbench, pane: PaneId) -> Vec<u8> {
    let Some(rect) = wb.pane_rect(pane) else {
        return Vec::new();
    };
    let surf = wb.compositor().surface();
    let mut out = Vec::new();
    for y in (rect.y as u32)..(rect.y as u32 + rect.height) {
        for x in (rect.x as u32)..(rect.x as u32 + rect.width) {
            if let Some(px) = surf.get_pixel(x, y) {
                out.extend_from_slice(&px);
            }
        }
    }
    out
}

#[test]
fn workbench_w2_500_keystrokes_preserve_untouched_pane_pixels_and_0hz_idle()
-> Result<(), WorkbenchError> {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.set_pane_text(PaneId::Rail, "EXPLORER");
    wb.set_pane_text(PaneId::Diff, "DIFF");
    wb.set_pane_text(PaneId::Terminal, "TERM");

    let first = wb.step_frame(0)?;
    assert!(first.painted);
    assert_eq!(first.dirty_panes, 4);
    assert_eq!(first.untouched_panes, 0);
    assert_eq!(first.frame_arena_used_after_reset, 0);
    assert_eq!(first.idle_timers, 0);

    // Clean frame renders 0 ops at 0 Hz.
    let idle = wb.step_frame(10_000)?;
    assert!(!idle.painted);
    assert_eq!(idle.ops_submitted, 0);
    assert_eq!(idle.idle_timers, 0);

    let rail_before = snap_pane_rgba(&wb, PaneId::Rail);
    let diff_before = snap_pane_rgba(&wb, PaneId::Diff);
    let term_before = snap_pane_rgba(&wb, PaneId::Terminal);

    for k in 0u64..500 {
        let ch = char::from(b'a' + (k % 26) as u8);
        assert_eq!(
            wb.handle_key_chord(KeyChord::plain(KeyEvent::Char(ch)), k * 5),
            None
        );
        let rep = wb.step_frame((k + 2) * 10_000)?;
        assert!(rep.painted);
        assert_eq!(rep.dirty_panes, 1);
        assert_eq!(rep.untouched_panes, 3);
        assert_eq!(rep.frame_arena_used_after_reset, 0);
        assert_eq!(rep.buffer_rev, k + 1);
    }

    assert_eq!(snap_pane_rgba(&wb, PaneId::Rail), rail_before);
    assert_eq!(snap_pane_rgba(&wb, PaneId::Diff), diff_before);
    assert_eq!(snap_pane_rgba(&wb, PaneId::Terminal), term_before);

    // IME preedit freezes BufferRev until commit.
    let rev_before_ime = wb.render_guard().buffer_rev();
    wb.set_ime_preedit(true);
    let _ = wb.handle_key_chord(KeyChord::plain(KeyEvent::Char('z')), 9_000);
    assert_eq!(wb.render_guard().buffer_rev(), rev_before_ime);
    wb.set_ime_preedit(false);
    assert_eq!(wb.render_guard().buffer_rev(), rev_before_ime + 1);

    // Clipboard quarantine rejects SVG fail-closed.
    assert!(matches!(
        wb.handle_clipboard(
            ClipboardPayload::Image {
                mime: "image/svg+xml".to_owned(),
                bytes: b"<svg/>".to_vec(),
            },
            10_000,
        ),
        Err(WorkbenchError::Quarantine(QuarantineError::BlockedMime))
    ));
    Ok(())
}

#[test]
fn workbench_safety_modal_occludes_webview_and_blocks_global_shortcuts()
-> Result<(), WorkbenchError> {
    let mut wb = PrangriWorkbench::new(
        480,
        240,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::High,
        false,
    )?;
    let full = Rect::new(40, 40, 200, 120);
    wb.open_overlay(OverlayEntry {
        id: 1,
        layer: OverlayLayer::EmbeddedWebView,
        title: "Docs".to_owned(),
        bounds: full,
        traps_focus: false,
    })?;
    let rep_wv = wb.step_frame(0)?;
    assert!(!rep_wv.webview_occluded);

    wb.open_overlay(OverlayEntry {
        id: 2,
        layer: OverlayLayer::SafetyModal,
        title: "Cedar Gate".to_owned(),
        bounds: full,
        traps_focus: true,
    })?;
    let rep_modal = wb.step_frame(20_000)?;
    assert!(rep_modal.webview_occluded);

    // Global Ctrl+P must NOT open CommandPalette while SafetyModal owns focus.
    assert_eq!(
        wb.handle_key_chord(KeyChord::ctrl(KeyEvent::Char('p')), 50),
        None
    );
    assert_eq!(wb.overlays().top().map(|e| e.id), Some(2));

    // Enter confirms and dismisses the modal cleanly.
    assert_eq!(
        wb.handle_key_chord(KeyChord::plain(KeyEvent::Enter), 60),
        Some(KeyAction::ConfirmSafetyModal)
    );
    let rep_after = wb.step_frame(40_000)?;
    assert!(!rep_after.webview_occluded);
    assert_eq!(wb.overlays().len(), 1);
    Ok(())
}

#[test]
fn run_all_gates_passes_all_23_prangri_gates_and_emits_valid_json() {
    let report = run_all_gates();
    assert_eq!(report.gates.len(), 23);
    assert!(report.tier0_pass);
    assert!(!report.hard_fail_breached);
    assert!(report.all_passed, "failed gates: {:?}", report.gates);

    let json = report.to_json();
    assert!(json.contains("\"candidate\":\"prangri-pure-rust\""));
    assert!(json.contains("\"tier0_pass\":true"));
    assert!(json.contains("\"hard_fail_breached\":false"));
    assert!(json.contains("\"all_passed\":true"));
    assert!(json.contains("\"W1-dormant-0hz\""));
    assert!(json.contains("\"W3-virtual-editor-50k\""));
    assert!(json.contains("\"W5-web-dom-bridge\""));
    assert!(json.contains("\"G12-layout-signals-cycle\""));
    assert!(json.contains("\"G17-adaptive-fidelity\""));
    assert!(json.contains("\"G18-optical-safety\""));
    assert!(json.contains("\"VER-SURF-06-widgets-a11y-palette-tv\""));
    assert!(json.contains("\"VER-SURF-36-text-offsets\""));
    assert!(json.contains("\"VER-SURF-50-tv-scc\""));
    assert!(json.contains("\"VER-SURF-66-pixeldiff-pyramid\""));
    assert!(json.contains("\"VER-SURF-66-swatch-sheets\""));
    assert!(json.contains("\"VER-SURF-67-web-csp-isolation\""));
    assert!(json.contains("\"VER-SURF-68-component-catalog-showcase\""));
}

#[test]
fn srx_gui_cli_gates_and_preview_ppm_exit_zero() -> Result<(), std::io::Error> {
    let bin = env!("CARGO_BIN_EXE_srx-gui");

    let gates = Command::new(bin).args(["gates", "--json"]).output()?;
    assert!(gates.status.success(), "srx-gui gates failed: {gates:?}");
    let out = String::from_utf8_lossy(&gates.stdout);
    assert!(out.contains("\"all_passed\":true"));

    let out_path = std::env::temp_dir().join(format!("srx_gui_preview_{}.ppm", std::process::id()));
    let out_str = out_path.to_string_lossy().into_owned();
    let preview = Command::new(bin)
        .args([
            "preview-ppm",
            "--out",
            &out_str,
            "--width",
            "320",
            "--height",
            "180",
            "--theme",
            "prangri-dark",
            "--safety-modal",
        ])
        .output()?;
    assert!(
        preview.status.success(),
        "srx-gui preview-ppm failed: {preview:?}"
    );
    let stdout = String::from_utf8_lossy(&preview.stdout);
    assert!(stdout.contains("OK ppm="));
    assert!(stdout.contains("fnv1a64=0x"));

    let bytes = fs::read(&out_path)?;
    let _ = fs::remove_file(&out_path);
    let header = b"P6\n320 180\n255\n";
    assert!(bytes.starts_with(header));
    assert_eq!(bytes.len(), header.len() + 320 * 180 * 3);

    // Exercise swatch-sheet (normal vs --cvd) and diff-ppm (pass + fail heatmap).
    let pid = std::process::id();
    let sw_norm = std::env::temp_dir().join(format!("srx_gui_sw_norm_{pid}.ppm"));
    let sw_cvd = std::env::temp_dir().join(format!("srx_gui_sw_cvd_{pid}.ppm"));
    let heat = std::env::temp_dir().join(format!("srx_gui_heat_{pid}.ppm"));
    let sw_norm_s = sw_norm.to_string_lossy().into_owned();
    let sw_cvd_s = sw_cvd.to_string_lossy().into_owned();
    let heat_s = heat.to_string_lossy().into_owned();

    let s1 = Command::new(bin)
        .args([
            "swatch-sheet",
            "--theme",
            "prangri-dark",
            "--out",
            &sw_norm_s,
        ])
        .output()?;
    let s2 = Command::new(bin)
        .args([
            "swatch-sheet",
            "--theme",
            "prangri-dark",
            "--out",
            &sw_cvd_s,
            "--cvd",
        ])
        .output()?;
    assert!(s1.status.success(), "swatch normal failed: {s1:?}");
    assert!(s2.status.success(), "swatch cvd failed: {s2:?}");

    let same = Command::new(bin)
        .args(["diff-ppm", "--left", &sw_norm_s, "--right", &sw_norm_s])
        .output()?;
    assert!(same.status.success(), "identical diff-ppm failed: {same:?}");
    assert!(String::from_utf8_lossy(&same.stdout).contains("\"passed\":true"));

    let diff = Command::new(bin)
        .args([
            "diff-ppm",
            "--left",
            &sw_norm_s,
            "--right",
            &sw_cvd_s,
            "--max-ppm",
            "0",
            "--heatmap",
            &heat_s,
        ])
        .output()?;
    assert!(
        !diff.status.success(),
        "expected diff-ppm to fail on CVD mismatch"
    );
    assert!(String::from_utf8_lossy(&diff.stdout).contains("\"passed\":false"));
    let heat_bytes = fs::read(&heat)?;
    assert!(heat_bytes.starts_with(b"P6\n384 160\n255\n"));

    let _ = fs::remove_file(&sw_norm);
    let _ = fs::remove_file(&sw_cvd);
    let _ = fs::remove_file(&heat);
    Ok(())
}

#[test]
fn workbench_ambient_usage_badge_updates_chrome_without_breaking_idle_or_panes()
-> Result<(), WorkbenchError> {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        true,
    )?;
    assert!(wb.usage_badge().is_none());
    let first = wb.step_frame(0)?;
    assert!(first.painted);
    let idle = wb.step_frame(10_000)?;
    assert!(!idle.painted);
    assert_eq!(idle.ops_submitted, 0);

    let editor_before = snap_pane_rgba(&wb, PaneId::Editor);
    wb.set_usage_snapshot(UsageSnapshot {
        prompt_tokens: 10_000,
        completion_tokens: 2_500,
        total_usd_micros: 450_000,
        task_usd_cap_micros: 500_000,
        breaker_state: "open".to_owned(),
    });
    assert!(wb.usage_badge().is_some_and(|b| b.is_alert()));
    let rep = wb.step_frame(20_000)?;
    assert!(rep.painted);
    assert_eq!(rep.dirty_panes, 0);
    assert_eq!(rep.untouched_panes, 4);
    assert_eq!(rep.frame_arena_used_after_reset, 0);
    assert_eq!(snap_pane_rgba(&wb, PaneId::Editor), editor_before);

    let idle_after = wb.step_frame(30_000)?;
    assert!(!idle_after.painted);
    assert_eq!(idle_after.idle_timers, 0);
    Ok(())
}

#[test]
fn workbench_dtn_spool_hud_isolates_content_panes_and_enforces_airgap_override()
-> Result<(), WorkbenchError> {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        true,
    )?;
    let first = wb.step_frame(0)?;
    assert!(first.painted);
    let idle = wb.step_frame(10_000)?;
    assert!(!idle.painted);
    assert_eq!(idle.ops_submitted, 0);
    assert_eq!(idle.idle_timers, 0);

    let editor_before = snap_pane_rgba(&wb, PaneId::Editor);

    // Under default AirgapLocal, L2CAP HUD and pairing modal must stay fail-closed.
    wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 5,
        control_bundles: 2,
        bulk_bundles: 3,
        tombstones: 1,
    });
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
    assert!(!wb.open_proximity_pairing_modal(ProximityPairingSheet {
        peer_short_fingerprint: "ab12cd34".to_owned(),
        session_ttl_secs: 900,
        foreground_manual_only: true,
    })?);

    // Under LanVpnMesh + active BLE, updating the DTN HUD repaints chrome only.
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Partial,
    ));
    wb.set_proximity_view(ProximityViewModel::active(900, None));
    wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 5,
        control_bundles: 2,
        bulk_bundles: 3,
        tombstones: 1,
    });
    let rep = wb.step_frame(20_000)?;
    assert!(rep.painted);
    assert_eq!(rep.dirty_panes, 0);
    assert_eq!(rep.untouched_panes, 4);
    assert_eq!(rep.frame_arena_used_after_reset, 0);
    assert_eq!(snap_pane_rgba(&wb, PaneId::Editor), editor_before);
    assert_eq!(
        wb.header_badge_text(),
        "[LAN:MESH] [BLE:ACTIVE] [BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1"
    );

    let idle_after = wb.step_frame(30_000)?;
    assert!(!idle_after.painted);
    assert_eq!(idle_after.idle_timers, 0);

    // Returning to AirgapLocal clears proximity and DTN HUD without touching content panes.
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::AirgapLocal,
        RadioAdvisory::Clear,
    ));
    let reset_rep = wb.step_frame(40_000)?;
    assert!(reset_rep.painted);
    assert_eq!(reset_rep.dirty_panes, 0);
    assert_eq!(reset_rep.untouched_panes, 4);
    assert_eq!(snap_pane_rgba(&wb, PaneId::Editor), editor_before);
    assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
    assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");
    Ok(())
}

#[test]
fn srx_gui_cli_showcase_verify_json_exits_zero() -> Result<(), std::io::Error> {
    let bin = env!("CARGO_BIN_EXE_srx-gui");
    let out = Command::new(bin)
        .args(["showcase", "--verify", "--json"])
        .output()?;
    assert!(
        out.status.success(),
        "srx-gui showcase --verify --json failed: {out:?}"
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"all_passed\":true"), "stdout={stdout}");
    assert!(stdout.contains("\"tier1_passed\":true"), "stdout={stdout}");
    assert!(
        stdout.contains("\"tier2_dormancy_passed\":true"),
        "stdout={stdout}"
    );
    assert!(stdout.contains("\"tier2_passed\":true"), "stdout={stdout}");
    assert!(stdout.contains("\"tier3_passed\":true"), "stdout={stdout}");
    Ok(())
}

#[test]
fn workbench_m3b_chrome_preserves_0hz_idle_theme_sync_and_safety_seal() -> Result<(), WorkbenchError>
{
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.set_pane_text(PaneId::Editor, "fn main() {}");
    wb.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(
        SbcThemeId::PrangriDark,
        false,
    )));

    let first = wb.step_frame(0)?;
    assert!(first.painted);
    assert!(first.idle_timers == 0);
    assert!(
        wb.last_aria_snapshot()
            .nodes
            .iter()
            .any(|n| n.id == M3B_TOGGLE_ID.0)
    );
    assert!(
        wb.last_aria_snapshot()
            .nodes
            .iter()
            .any(|n| n.id == M3B_SELECT_ID.0)
    );

    let idle = wb.step_frame(10_000)?;
    assert!(!idle.painted);
    assert_eq!(idle.ops_submitted, 0);
    assert_eq!(idle.idle_timers, 0);

    // Toast expiry is purely caller-driven (`0 Hz` idle once pruned).
    assert_eq!(wb.next_m3b_deadline_ms(), Some(5_000));
    assert!(wb.prune_m3b_toasts(5_000));
    assert_eq!(wb.next_m3b_deadline_ms(), None);

    // Toggle checkbox via normalized focus + key events.
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::FocusChanged {
                focused: Some(M3B_TOGGLE_ID),
            },
            5_100,
        ),
        WidgetAction::Redraw
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Char(' '),
                modifiers: KeyModifiers::default(),
                now_ms: 5_110,
            },
            5_110,
        ),
        WidgetAction::Activated {
            widget_id: M3B_TOGGLE_ID,
            item_index: 0,
        }
    );
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| !c.strict_toggle.is_checked())
    );

    // Open SelectControl dropdown, then mount SafetyModal and verify fail-closed close.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_SELECT_ID),
        },
        5_200,
    );
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::Key {
            key: WidgetKey::Enter,
            modifiers: KeyModifiers::default(),
            now_ms: 5_210,
        },
        5_210,
    );
    assert!(wb.m3b_chrome().is_some_and(|c| c.backend_select.is_open()));

    // ThemeCvdPicker syncs workbench theme cleanly.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_THEME_PICKER_ID),
        },
        5_300,
    );
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::Key {
            key: WidgetKey::Down,
            modifiers: KeyModifiers::default(),
            now_ms: 5_310,
        },
        5_310,
    );
    let rep_sync = wb.step_frame(5_320_000)?;
    assert!(rep_sync.painted);

    // W2 Editor keystroke still isolates untouched panes and returns to 0 Hz idle.
    let _ = wb.handle_key_chord(KeyChord::plain(KeyEvent::Char('x')), 5_400);
    let rep_w2 = wb.step_frame(5_410_000)?;
    assert!(rep_w2.painted);
    assert_eq!(rep_w2.dirty_panes, 1);
    assert_eq!(rep_w2.untouched_panes, 3);
    let idle2 = wb.step_frame(5_420_000)?;
    assert!(!idle2.painted);
    assert_eq!(idle2.ops_submitted, 0);

    // SafetyModal mount closes SelectControl popup and retains top authority.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_SELECT_ID),
        },
        5_500,
    );
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::Key {
            key: WidgetKey::Enter,
            modifiers: KeyModifiers::default(),
            now_ms: 5_510,
        },
        5_510,
    );
    wb.open_overlay(OverlayEntry {
        id: 777,
        layer: OverlayLayer::SafetyModal,
        title: "Cedar Gate".to_owned(),
        bounds: Rect::new(80, 60, 240, 120),
        traps_focus: true,
    })?;
    assert!(wb.m3b_chrome().is_some_and(|c| !c.backend_select.is_open()));
    let rep_modal = wb.step_frame(5_600_000)?;
    assert!(rep_modal.painted);
    assert_eq!(wb.overlays().top().map(|e| e.id), Some(777));
    Ok(())
}

#[test]
fn srx_gui_cli_preview_ppm_m3b_chrome_exits_zero() -> Result<(), std::io::Error> {
    let bin = env!("CARGO_BIN_EXE_srx-gui");
    let pid = std::process::id();
    let plain = std::env::temp_dir().join(format!("srx_gui_plain_{pid}.ppm"));
    let chrome = std::env::temp_dir().join(format!("srx_gui_m3b_{pid}.ppm"));
    let plain_s = plain.to_string_lossy().into_owned();
    let chrome_s = chrome.to_string_lossy().into_owned();

    let r1 = Command::new(bin)
        .args([
            "preview-ppm",
            "--out",
            &plain_s,
            "--width",
            "640",
            "--height",
            "360",
            "--theme",
            "prangri-dark",
        ])
        .output()?;
    let r2 = Command::new(bin)
        .args([
            "preview-ppm",
            "--out",
            &chrome_s,
            "--width",
            "640",
            "--height",
            "360",
            "--theme",
            "prangri-dark",
            "--m3b-chrome",
        ])
        .output()?;
    assert!(r1.status.success(), "plain preview-ppm failed: {r1:?}");
    assert!(r2.status.success(), "m3b preview-ppm failed: {r2:?}");

    let b1 = fs::read(&plain)?;
    let b2 = fs::read(&chrome)?;
    let _ = fs::remove_file(&plain);
    let _ = fs::remove_file(&chrome);
    let hdr = b"P6\n640 360\n255\n";
    assert!(b1.starts_with(hdr));
    assert!(b2.starts_with(hdr));
    assert_eq!(b1.len(), hdr.len() + 640 * 360 * 3);
    assert_eq!(b2.len(), hdr.len() + 640 * 360 * 3);
    assert_ne!(b1, b2, "--m3b-chrome output must differ from plain preview");
    Ok(())
}

#[test]
fn workbench_m3b_chrome_batch2_batch3_popups_close_on_safety_modal()
-> Result<(), Box<dyn std::error::Error>> {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(
        SbcThemeId::PrangriDark,
        false,
    )));
    let first = wb.step_frame(0)?;
    assert!(first.painted);
    let idle = wb.step_frame(16_666)?;
    assert!(!idle.painted);
    assert_eq!(idle.ops_submitted, 0);

    // Open SelectControl, ContextMenu, and ShortcutHelpSheet together; paint keeps 0 Band 2 ops.
    if let Some(chrome) = wb.m3b_chrome_mut() {
        let _ = chrome.backend_select.open();
        chrome.context_menu.set_open(true);
        chrome.shortcut_sheet.set_open(true);
        assert_eq!(chrome.breadcrumb.segments().len(), 3);
        assert_eq!(chrome.progress.value_bps(), 10_000);
        assert_eq!(chrome.log_stream.entries().len(), 2);
    }
    let popup_frame = wb.step_frame(33_333)?;
    assert!(popup_frame.painted);
    assert!(
        wb.last_display_ops()
            .iter()
            .all(|t| t.band != pn_core::RenderBand::Overlay)
    );

    // Mounting SafetyModal closes all three Band-1 popups atomically and keeps top authority.
    wb.open_overlay(OverlayEntry {
        id: 888,
        layer: OverlayLayer::SafetyModal,
        title: "Seal Gate".to_owned(),
        bounds: Rect::new(80, 60, 240, 120),
        traps_focus: true,
    })?;
    assert!(wb.m3b_chrome().is_some_and(|c| {
        !c.backend_select.is_open() && !c.context_menu.is_open() && !c.shortcut_sheet.is_open()
    }));
    let sealed_frame = wb.step_frame(50_000)?;
    assert!(sealed_frame.painted);
    assert_eq!(wb.overlays().top().map(|e| e.id), Some(888));
    Ok(())
}

#[test]
fn workbench_m3b_chrome_batch4_to_6_wiring_aria_and_safety_seal()
-> Result<(), Box<dyn std::error::Error>> {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(
        SbcThemeId::PrangriDark,
        false,
    )));
    let first = wb.step_frame(0)?;
    assert!(first.painted);
    let aria = wb.last_aria_snapshot();
    for expected in [
        M3B_ALERT_BANNER_ID.0,
        M3B_SEARCH_BAR_ID.0,
        M3B_KPI_CARD_ID.0,
        M3B_SPLIT_DIVIDER_ID.0,
        M3B_TAB_PANEL_ID.0,
    ] {
        assert!(
            aria.nodes.iter().any(|n| n.id == expected),
            "missing ARIA node for widget id {expected}"
        );
    }
    assert!(
        aria.nodes
            .iter()
            .any(|n| n.role == pn_core::A11yRole::Splitter)
    );
    assert!(
        aria.nodes
            .iter()
            .any(|n| n.role == pn_core::A11yRole::TabPanel)
    );
    assert!(
        aria.nodes
            .iter()
            .any(|n| n.role == pn_core::A11yRole::TextInput)
    );
    assert!(
        aria.nodes
            .iter()
            .any(|n| n.role == pn_core::A11yRole::Status)
    );

    // Returns to 0 Hz idle dormancy after initial paint.
    let idle = wb.step_frame(16_666)?;
    assert!(!idle.painted);
    assert_eq!(idle.ops_submitted, 0);

    // Focus and type into SearchFilterBar, then step match.
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::FocusChanged {
                focused: Some(M3B_SEARCH_BAR_ID),
            },
            20,
        ),
        WidgetAction::Redraw
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Char('p'),
                modifiers: KeyModifiers::default(),
                now_ms: 21,
            },
            21,
        ),
        WidgetAction::Redraw
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Enter,
                modifiers: KeyModifiers::default(),
                now_ms: 22,
            },
            22,
        ),
        WidgetAction::Activated {
            widget_id: M3B_SEARCH_BAR_ID,
            item_index: 2,
        }
    );
    assert!(wb.m3b_chrome().is_some_and(|c| c.search_bar.query() == "p"));

    // SplitDivider responds to Right arrow.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_SPLIT_DIVIDER_ID),
        },
        23,
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Right,
                modifiers: KeyModifiers::default(),
                now_ms: 24,
            },
            24,
        ),
        WidgetAction::Activated {
            widget_id: M3B_SPLIT_DIVIDER_ID,
            item_index: 3_300,
        }
    );

    // TabPanelContainer switches tabs on Right arrow.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_TAB_PANEL_ID),
        },
        25,
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Right,
                modifiers: KeyModifiers::default(),
                now_ms: 26,
            },
            26,
        ),
        WidgetAction::Activated {
            widget_id: M3B_TAB_PANEL_ID,
            item_index: 1,
        }
    );

    // Open tooltip and start a split_divider drag, then mount SafetyModal -> both revert atomically.
    let div_bounds = wb
        .last_aria_snapshot()
        .nodes
        .iter()
        .find(|n| n.id == M3B_SPLIT_DIVIDER_ID.0)
        .map(|n| n.bounds)
        .ok_or("missing split divider ARIA bounds")?;
    if let Some(chrome) = wb.m3b_chrome_mut() {
        chrome.tooltip.set_open(true);
        let handle =
            chrome
                .split_divider
                .divider_rect(Rect::new(0, div_bounds.y, 640, div_bounds.height));
        let _ = chrome.handle_event(&WidgetEvent::PointerDown {
            x: handle.x,
            y: handle.y,
            button: pn_core::PointerButton::Primary,
            now_ms: 30,
        });
        let _ = chrome.handle_event(&WidgetEvent::PointerMove {
            x: 420,
            y: div_bounds.y.saturating_add(16),
            now_ms: 31,
        });
        assert!(chrome.tooltip.is_open());
        assert!(chrome.split_divider.is_dragging());
    }
    let open_frame = wb.step_frame(33_333)?;
    assert!(open_frame.painted);
    assert!(
        wb.last_aria_snapshot()
            .nodes
            .iter()
            .any(|n| n.id == M3B_TOOLTIP_ID.0)
    );

    wb.open_overlay(OverlayEntry {
        id: 999,
        layer: OverlayLayer::SafetyModal,
        title: "Seal Batch 4-6".to_owned(),
        bounds: Rect::new(80, 60, 240, 120),
        traps_focus: true,
    })?;
    assert!(wb.m3b_chrome().is_some_and(|c| {
        !c.tooltip.is_open()
            && !c.split_divider.is_dragging()
            && c.split_divider.effective_ratio_bp() == 3_300
    }));
    Ok(())
}

#[test]
fn workbench_optical_frontier_qr_and_binary_dtn_wire_enforce_airgap_and_dormancy()
-> Result<(), Box<dyn std::error::Error>> {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        true,
    )?;
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::AirgapLocal,
        RadioAdvisory::Partial,
    ));

    let head = "0123456789abcdef0123456789abcdef01234567";
    let blake = "ab".repeat(32);
    let sig = "c".repeat(6_810);
    let g175_toml = format!(
        "version = 1\nworkspace_id = \"ws-contract-26\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1735689600\nsignature_hex = \"{sig}\"\n"
    );
    let mut frames = PrangriWorkbench::encode_optical_waterline_qr_frames(g175_toml.as_bytes())?;
    assert_eq!(frames.len(), 3);
    frames.reverse();

    wb.abort_optical_qr_scan();
    wb.begin_optical_qr_camera_scan(7, true, true)?;
    for (idx, frame) in frames.iter().enumerate() {
        let done = idx + 1 == frames.len();
        assert_eq!(
            wb.ingest_optical_qr_frame(frame)?,
            ((idx + 1) as u8, 3, done)
        );
    }
    assert!(wb.complete_optical_qr_into_modal(true, 100)?);
    assert_eq!(
        wb.header_badge_text(),
        "[AIRGAP:LOCAL] [QR:3/3 SIG:VERIFIED AIRGAP] ws-contract-26 @ 0123456789ab"
    );
    let card_html = wb
        .render_optical_frontier_modal_html()
        .ok_or("expected rendered optical frontier modal HTML")?;
    assert!(pn_web::validate_no_inline_style_attr(&card_html));
    assert!(card_html.contains("SIG:VERIFIED"));
    assert!(card_html.contains("ws-contract-26"));

    // Valid 17-byte L2CAP DTN frame is suppressed under AirgapLocal; truncated frame fails closed.
    let wire: [u8; pn_web::DTN_TELEMETRY_WIRE_BYTES] =
        [2, 5, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 1, 0, 0, 0];
    assert_eq!(wb.ingest_dtn_telemetry_wire_html(&wire)?, String::new());
    assert!(wb.ingest_dtn_telemetry_wire_html(&wire[..16]).is_err());

    // Dormant0Hz purges the optical frontier modal and restores [AIRGAP:LOCAL].
    wb.set_pacing_mode(pn_render::PacingMode::Dormant0Hz);
    assert!(wb.render_optical_frontier_modal_html().is_none());
    assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");

    // Under LanVpnMesh + active BLE, binary wire renders strict-CSP HUD HTML and updates header badge.
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Partial,
    ));
    wb.set_proximity_view(ProximityViewModel::active(1_800, None));
    let hud_html = wb.ingest_dtn_telemetry_wire_html(&wire)?;
    assert!(pn_web::validate_no_inline_style_attr(&hud_html));
    assert!(hud_html.contains("[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1"));
    assert_eq!(
        wb.header_badge_text(),
        "[LAN:MESH] [BLE:ACTIVE] [BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1"
    );
    Ok(())
}

#[test]
fn workbench_m3b_chrome_short_circuits_popup_events_and_clears_collapsed_rail_rects()
-> Result<(), Box<dyn std::error::Error>> {
    let mut chrome = WorkbenchM3bChrome::demo(SbcThemeId::PrangriDark, false);

    // Focus ContextMenu, open it, and seed overlapping focus on SearchFilterBar to prove
    // handle_event short-circuits instead of evaluating lower-priority widgets.
    let _ = chrome.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(M3B_SEARCH_BAR_ID),
    });
    let _ = chrome.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Char('z'),
        modifiers: KeyModifiers::default(),
        now_ms: 1,
    });
    assert_eq!(chrome.search_bar.query(), "z");

    let initial_strict = chrome.strict_toggle.is_checked();
    let _ = chrome.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(M3B_CONTEXT_MENU_ID),
    });
    chrome.context_menu.set_open(true);
    let _ = chrome.search_bar.handle_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_SEARCH_BAR_ID),
        },
        Rect::new(0, 0, 180, 20),
    );
    let _ = chrome.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Escape,
        modifiers: KeyModifiers::default(),
        now_ms: 2,
    });
    assert!(!chrome.context_menu.is_open());
    assert_eq!(chrome.search_bar.query(), "z");
    assert_eq!(chrome.strict_toggle.is_checked(), initial_strict);

    // Same short-circuit proof for ShortcutHelpSheet over focused strict_toggle.
    let _ = chrome.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(M3B_SHORTCUT_SHEET_ID),
    });
    chrome.shortcut_sheet.set_open(true);
    let _ = chrome
        .strict_toggle
        .handle_event(&WidgetEvent::FocusChanged {
            focused: Some(M3B_TOGGLE_ID),
        });
    let _ = chrome.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Escape,
        modifiers: KeyModifiers::default(),
        now_ms: 3,
    });
    assert!(!chrome.shortcut_sheet.is_open());
    assert_eq!(chrome.strict_toggle.is_checked(), initial_strict);

    // Painting with rail_rect = None must clear last_search_rect so clicks at (10, 10) miss.
    let render = pn_widgets::RenderContext::new(
        SbcThemeId::PrangriDark,
        pn_widgets::SurfaceProfile::Desktop,
        true,
        0,
    );
    let mut list = pn_core::SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped = Vec::new();
    let mut hit_map = pn_widgets::HitMap::new();
    let mut ctx = pn_widgets::PaintContext::new(
        &mut list,
        &mut glyph_buf,
        &mut shaped,
        &mut hit_map,
        None,
        &render,
    );
    chrome.paint(&mut ctx, 640, 360, 24, None, false)?;
    ctx.finalize()?;
    assert_eq!(
        chrome.handle_event(&WidgetEvent::PointerDown {
            x: 10,
            y: 10,
            button: pn_core::PointerButton::Primary,
            now_ms: 4,
        }),
        WidgetAction::None
    );
    Ok(())
}

#[test]
fn workbench_m3b_chrome_batch7_to_8_wiring_aria_short_circuit_and_safety_seal()
-> Result<(), Box<dyn std::error::Error>> {
    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.set_pane_text(PaneId::Editor, "fn main() {}");
    wb.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(
        SbcThemeId::PrangriDark,
        false,
    )));

    let first = wb.step_frame(0)?;
    assert!(first.painted);
    assert_eq!(first.idle_timers, 0);
    let aria = wb.last_aria_snapshot();
    for id in [
        M3B_TERMINAL_PANE_ID.0,
        M3B_NOTIFICATIONS_ID.0,
        M3B_METRIC_CHART_ID.0,
        M3B_HOTKEY_RECORDER_ID.0,
        M3B_KANBAN_BOARD_ID.0,
    ] {
        assert!(
            aria.nodes.iter().any(|n| n.id == id),
            "missing ARIA node for Batch 7-8 widget {id}"
        );
    }
    assert!(!aria.nodes.iter().any(|n| n.id == M3B_DRAWER_SHEET_ID.0));

    // Returns to 0 Hz idle dormancy after initial paint.
    let idle = wb.step_frame(10_000)?;
    assert!(!idle.painted);
    assert_eq!(idle.ops_submitted, 0);

    // HotkeyRecorder captures Ctrl+Alt+K.
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::FocusChanged {
                focused: Some(M3B_HOTKEY_RECORDER_ID),
            },
            20,
        ),
        WidgetAction::Redraw
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Enter,
                modifiers: KeyModifiers::default(),
                now_ms: 21,
            },
            21,
        ),
        WidgetAction::Redraw
    );
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| c.hotkey_recorder.is_recording())
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Char('k'),
                modifiers: KeyModifiers {
                    ctrl: true,
                    alt: true,
                    ..KeyModifiers::default()
                },
                now_ms: 22,
            },
            22,
        ),
        WidgetAction::Activated {
            widget_id: M3B_HOTKEY_RECORDER_ID,
            item_index: 1,
        }
    );
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| c.hotkey_recorder.formatted_display() == "Ctrl+Alt+K")
    );

    // NotificationCenter toggles unread_only filter on Ctrl+U.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_NOTIFICATIONS_ID),
        },
        23,
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Ctrl(b'u'),
                modifiers: KeyModifiers {
                    ctrl: true,
                    ..KeyModifiers::default()
                },
                now_ms: 24,
            },
            24,
        ),
        WidgetAction::Redraw
    );
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| c.notifications.unread_only() && c.notifications.visible_count() == 1)
    );

    // TerminalPane pauses and resumes tail-follow on Home / End.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_TERMINAL_PANE_ID),
        },
        25,
    );
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::Key {
            key: WidgetKey::Home,
            modifiers: KeyModifiers::default(),
            now_ms: 26,
        },
        26,
    );
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| !c.terminal_pane.follow_tail())
    );
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::Key {
            key: WidgetKey::End,
            modifiers: KeyModifiers::default(),
            now_ms: 27,
        },
        27,
    );
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| c.terminal_pane.follow_tail())
    );

    // MetricBarChart navigates Down and activates index 1 on Enter.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_METRIC_CHART_ID),
        },
        28,
    );
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::Key {
            key: WidgetKey::Down,
            modifiers: KeyModifiers::default(),
            now_ms: 29,
        },
        29,
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Enter,
                modifiers: KeyModifiers::default(),
                now_ms: 30,
            },
            30,
        ),
        WidgetAction::Activated {
            widget_id: M3B_METRIC_CHART_ID,
            item_index: 1,
        }
    );

    // KanbanBoard transfers active card to column 1 on Ctrl+Right.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_KANBAN_BOARD_ID),
        },
        31,
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Right,
                modifiers: KeyModifiers {
                    ctrl: true,
                    ..KeyModifiers::default()
                },
                now_ms: 32,
            },
            32,
        ),
        WidgetAction::Activated {
            widget_id: M3B_KANBAN_BOARD_ID,
            item_index: 1,
        }
    );
    assert!(wb.m3b_chrome().is_some_and(|c| {
        c.kanban_board.active_column() == 1 && c.kanban_board.columns()[1].cards.len() == 2
    }));

    // DrawerSheet short-circuits Escape ahead of overlapping focused strict_toggle.
    let strict_before = wb
        .m3b_chrome()
        .map(|c| c.strict_toggle.is_checked())
        .ok_or("missing m3b_chrome")?;
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_DRAWER_SHEET_ID),
        },
        33,
    );
    if let Some(chrome) = wb.m3b_chrome_mut() {
        chrome.drawer_sheet.set_open(true);
        let _ = chrome
            .strict_toggle
            .handle_event(&WidgetEvent::FocusChanged {
                focused: Some(M3B_TOGGLE_ID),
            });
    }
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::Key {
            key: WidgetKey::Escape,
            modifiers: KeyModifiers::default(),
            now_ms: 34,
        },
        34,
    );
    assert!(wb.m3b_chrome().is_some_and(|c| {
        !c.drawer_sheet.is_open() && c.strict_toggle.is_checked() == strict_before
    }));

    // Reopen drawer and start hotkey recording, paint to verify ARIA, then seal via SafetyModal.
    if let Some(chrome) = wb.m3b_chrome_mut() {
        chrome.drawer_sheet.set_open(true);
        chrome.hotkey_recorder.start_recording();
    }
    let open_frame = wb.step_frame(33_333)?;
    assert!(open_frame.painted);
    assert!(
        wb.last_aria_snapshot()
            .nodes
            .iter()
            .any(|n| n.id == M3B_DRAWER_SHEET_ID.0)
    );
    wb.open_overlay(OverlayEntry {
        id: 1001,
        layer: OverlayLayer::SafetyModal,
        title: "Seal Batch 7-8".to_owned(),
        bounds: Rect::new(80, 60, 240, 120),
        traps_focus: true,
    })?;
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| { !c.drawer_sheet.is_open() && !c.hotkey_recorder.is_recording() })
    );
    let sealed_frame = wb.step_frame(50_000)?;
    assert!(sealed_frame.painted);
    assert!(
        !wb.last_aria_snapshot()
            .nodes
            .iter()
            .any(|n| n.id == M3B_DRAWER_SHEET_ID.0)
    );
    Ok(())
}

#[test]
fn workbench_m3b_chrome_emits_strictly_unique_aria_ids_with_all_popups_open()
-> Result<(), Box<dyn std::error::Error>> {
    use std::collections::BTreeSet;

    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.set_pane_text(PaneId::Editor, "fn main() {}");
    let mut chrome = WorkbenchM3bChrome::demo(SbcThemeId::PrangriDark, false);
    let _ = chrome.backend_select.open();
    chrome.tooltip.set_open(true);
    chrome.context_menu.set_open(true);
    chrome.shortcut_sheet.set_open(true);
    chrome.drawer_sheet.set_open(true);
    wb.set_m3b_chrome(Some(chrome));

    let frame = wb.step_frame(0)?;
    assert!(frame.painted);
    let snap = wb.last_aria_snapshot();
    let mut seen = BTreeSet::new();
    for node in &snap.nodes {
        assert!(
            seen.insert(node.id),
            "duplicate ARIA node id {} (role={:?}, label={:?})",
            node.id,
            node.role,
            node.label
        );
    }
    for required in [
        M3B_SEARCH_BAR_ID.0,
        M3B_KPI_CARD_ID.0,
        M3B_TOOLTIP_ID.0,
        M3B_TAB_PANEL_ID.0,
        M3B_DRAWER_SHEET_ID.0,
        M3B_COMMAND_BAR_ID.0,
        M3B_AVATAR_BADGE_ID.0,
        M3B_METER_GAUGE_ID.0,
        M3B_MARKDOWN_VIEWER_ID.0,
        M3B_FILE_DROP_ZONE_ID.0,
        M3B_TIMELINE_FEED_ID.0,
    ] {
        assert_eq!(
            snap.nodes.iter().filter(|n| n.id == required).count(),
            1,
            "expected exactly one ARIA node for {required}"
        );
    }
    Ok(())
}

#[test]
fn workbench_m3b_chrome_batch9_to_10_wiring_aria_and_safety_seal()
-> Result<(), Box<dyn std::error::Error>> {
    use std::collections::BTreeSet;

    use pn_widgets::DropRejectReason;

    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.set_pane_text(PaneId::Editor, "fn main() {}");
    wb.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(
        SbcThemeId::PrangriDark,
        false,
    )));

    let first = wb.step_frame(0)?;
    assert!(first.painted);
    assert_eq!(first.idle_timers, 0);
    let aria = wb.last_aria_snapshot();
    let mut seen = BTreeSet::new();
    for node in &aria.nodes {
        assert_ne!(node.id, 0);
        assert!(seen.insert(node.id), "duplicate ARIA node id {}", node.id);
    }
    let batch9_10_ids = [
        M3B_COMMAND_BAR_ID.0,
        M3B_AVATAR_BADGE_ID.0,
        M3B_METER_GAUGE_ID.0,
        M3B_MARKDOWN_VIEWER_ID.0,
        M3B_FILE_DROP_ZONE_ID.0,
        M3B_TIMELINE_FEED_ID.0,
    ];
    for id in batch9_10_ids {
        assert!(
            aria.nodes.iter().any(|n| n.id == id),
            "missing ARIA node for Batch 9-10 widget {id}"
        );
    }

    // CommandBar skips separator (index 1) to toggle index 2 and flips pressed.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_COMMAND_BAR_ID),
        },
        10,
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Right,
                modifiers: KeyModifiers::default(),
                now_ms: 11,
            },
            11,
        ),
        WidgetAction::Redraw
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Enter,
                modifiers: KeyModifiers::default(),
                now_ms: 12,
            },
            12,
        ),
        WidgetAction::Activated {
            widget_id: M3B_COMMAND_BAR_ID,
            item_index: 2,
        }
    );
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| c.command_bar.active_index() == 2 && c.command_bar.items()[2].pressed)
    );

    // AvatarBadge activates on Enter when focused.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_AVATAR_BADGE_ID),
        },
        13,
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Enter,
                modifiers: KeyModifiers::default(),
                now_ms: 14,
            },
            14,
        ),
        WidgetAction::Activated {
            widget_id: M3B_AVATAR_BADGE_ID,
            item_index: pn_widgets::PresenceStatus::Online as usize,
        }
    );

    // MarkdownViewer scrolls down on PageDown and resets on Home.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_MARKDOWN_VIEWER_ID),
        },
        15,
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::PageDown,
                modifiers: KeyModifiers::default(),
                now_ms: 16,
            },
            16,
        ),
        WidgetAction::Redraw
    );
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| c.markdown_viewer.viewport().scroll_y_px() > 0)
    );
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::Key {
            key: WidgetKey::Home,
            modifiers: KeyModifiers::default(),
            now_ms: 17,
        },
        17,
    );
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| c.markdown_viewer.viewport().scroll_y_px() == 0)
    );

    // FileDropZone rejects traversal, accepts notes.md, and removes active entry on Backspace.
    if let Some(chrome) = wb.m3b_chrome_mut() {
        assert_eq!(
            chrome
                .file_drop_zone
                .try_add_file(9001, "../escape.toml", 4),
            Err(DropRejectReason::UnsafeName)
        );
        assert!(
            chrome
                .file_drop_zone
                .try_add_file(9002, "notes.md", 512)
                .is_ok()
        );
        assert_eq!(chrome.file_drop_zone.files().len(), 2);
    }
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_FILE_DROP_ZONE_ID),
        },
        18,
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Backspace,
                modifiers: KeyModifiers::default(),
                now_ms: 19,
            },
            19,
        ),
        WidgetAction::Redraw
    );
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| c.file_drop_zone.files().len() == 1)
    );

    // TimelineFeed jumps to End and activates on Enter.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_TIMELINE_FEED_ID),
        },
        20,
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::End,
                modifiers: KeyModifiers::default(),
                now_ms: 21,
            },
            21,
        ),
        WidgetAction::Redraw
    );
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| c.timeline_feed.active_index() == c.timeline_feed.events().len() - 1)
    );
    assert_eq!(
        wb.dispatch_m3b_event(
            &WidgetEvent::Key {
                key: WidgetKey::Enter,
                modifiers: KeyModifiers::default(),
                now_ms: 22,
            },
            22,
        ),
        WidgetAction::Activated {
            widget_id: M3B_TIMELINE_FEED_ID,
            item_index: 5343,
        }
    );

    // SafetyModal suppresses all six new widget ARIA nodes.
    wb.open_overlay(OverlayEntry {
        id: 1002,
        layer: OverlayLayer::SafetyModal,
        title: "Seal Batch 9-10".to_owned(),
        bounds: Rect::new(80, 60, 240, 120),
        traps_focus: true,
    })?;
    let sealed_frame = wb.step_frame(50_000)?;
    assert!(sealed_frame.painted);
    let sealed_aria = wb.last_aria_snapshot();
    for id in batch9_10_ids {
        assert!(
            !sealed_aria.nodes.iter().any(|n| n.id == id),
            "Batch 9-10 widget {id} leaked ARIA while Band 2 sealed"
        );
    }
    Ok(())
}

#[test]
fn workbench_m3b_chrome_batch11_to_12_wiring_aria_and_safety_seal()
-> Result<(), Box<dyn std::error::Error>> {
    use std::collections::BTreeSet;

    let mut wb = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    wb.set_pane_text(PaneId::Editor, "fn main() {}");
    wb.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(
        SbcThemeId::PrangriDark,
        false,
    )));

    let first = wb.step_frame(0)?;
    assert!(first.painted);
    assert_eq!(first.idle_timers, 0);
    let aria = wb.last_aria_snapshot();
    let mut seen = BTreeSet::new();
    for node in &aria.nodes {
        assert_ne!(node.id, 0);
        assert!(seen.insert(node.id), "duplicate ARIA node id {}", node.id);
    }
    let batch11_12_ids = [
        M3B_COPY_CHIP_ID.0,
        M3B_LINK_BUTTON_ID.0,
        M3B_JSON_INSPECTOR_ID.0,
        M3B_GAUGE_STRIP_ID.0,
        M3B_COMPARE_MATRIX_ID.0,
        M3B_PIPELINE_FLOW_ID.0,
    ];
    for id in batch11_12_ids {
        assert!(
            aria.nodes.iter().any(|n| n.id == id),
            "missing ARIA node for Batch 11-12 widget {id}"
        );
    }

    let key = |k: WidgetKey, ms: u64| WidgetEvent::Key {
        key: k,
        modifiers: KeyModifiers::default(),
        now_ms: ms,
    };

    // CopyableCodeChip activates on Enter and toggles visual reveal on 'r' without leaking ARIA secret.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_COPY_CHIP_ID),
        },
        10,
    );
    assert_eq!(
        wb.dispatch_m3b_event(&key(WidgetKey::Enter, 11), 11),
        WidgetAction::Activated {
            widget_id: M3B_COPY_CHIP_ID,
            item_index: 1,
        }
    );
    assert_eq!(
        wb.dispatch_m3b_event(&key(WidgetKey::Char('r'), 12), 12),
        WidgetAction::Redraw
    );
    let revealed = wb.step_frame(16_667)?;
    assert!(revealed.painted);
    assert!(
        !wb.last_aria_snapshot()
            .nodes
            .iter()
            .any(|n| n.value_text.contains("sk-demo-1234567890")
                || n.label.contains("sk-demo-1234567890"))
    );

    // LinkButton activates on Enter.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_LINK_BUTTON_ID),
        },
        20,
    );
    assert_eq!(
        wb.dispatch_m3b_event(&key(WidgetKey::Enter, 21), 21),
        WidgetAction::Activated {
            widget_id: M3B_LINK_BUTTON_ID,
            item_index: LinkTargetKind::Docs as usize,
        }
    );

    // JsonTreeInspector navigates Down and resets Home.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_JSON_INSPECTOR_ID),
        },
        30,
    );
    assert_eq!(
        wb.dispatch_m3b_event(&key(WidgetKey::Down, 31), 31),
        WidgetAction::Redraw
    );
    assert_eq!(
        wb.dispatch_m3b_event(&key(WidgetKey::Home, 32), 32),
        WidgetAction::Redraw
    );

    // ComparisonMatrix cycles Split -> Baseline on Right and toggles evidence on Enter.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_COMPARE_MATRIX_ID),
        },
        40,
    );
    assert_eq!(
        wb.dispatch_m3b_event(&key(WidgetKey::Right, 41), 41),
        WidgetAction::Redraw
    );
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| c.compare_matrix.mode() == ComparisonMode::Baseline)
    );
    assert_eq!(
        wb.dispatch_m3b_event(&key(WidgetKey::Enter, 42), 42),
        WidgetAction::Activated {
            widget_id: M3B_COMPARE_MATRIX_ID,
            item_index: ComparisonMode::Baseline as usize,
        }
    );
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| c.compare_matrix.is_evidence_open())
    );

    // PipelineFlowDiagram jumps to End (index 2) and activates stage 5383.
    let _ = wb.dispatch_m3b_event(
        &WidgetEvent::FocusChanged {
            focused: Some(M3B_PIPELINE_FLOW_ID),
        },
        50,
    );
    assert_eq!(
        wb.dispatch_m3b_event(&key(WidgetKey::End, 51), 51),
        WidgetAction::Redraw
    );
    assert!(
        wb.m3b_chrome()
            .is_some_and(|c| c.pipeline_flow.active_index() == 2)
    );
    assert_eq!(
        wb.dispatch_m3b_event(&key(WidgetKey::Enter, 52), 52),
        WidgetAction::Activated {
            widget_id: M3B_PIPELINE_FLOW_ID,
            item_index: 5383,
        }
    );

    // SafetyModal suppresses all six Batch 11-12 widget ARIA nodes.
    wb.open_overlay(OverlayEntry {
        id: 1003,
        layer: OverlayLayer::SafetyModal,
        title: "Seal Batch 11-12".to_owned(),
        bounds: Rect::new(80, 60, 240, 120),
        traps_focus: true,
    })?;
    let sealed_frame = wb.step_frame(50_000)?;
    assert!(sealed_frame.painted);
    let sealed_aria = wb.last_aria_snapshot();
    for id in batch11_12_ids {
        assert!(
            !sealed_aria.nodes.iter().any(|n| n.id == id),
            "Batch 11-12 widget {id} leaked ARIA while Band 2 sealed"
        );
    }
    Ok(())
}
