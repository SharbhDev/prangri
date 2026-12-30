// M3B chrome wiring contracts up to the popup short-circuit cases.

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
