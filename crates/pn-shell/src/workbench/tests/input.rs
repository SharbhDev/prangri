use super::*;

#[test]
fn phase0_safety_modal_escape_minimize_rail_toggle_and_a11y_roles() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::ShunyaDark,
        WorkspaceKind::IdeFull,
        RiskTier::High,
        true,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    // ToggleRail is independent of MorphWorkspace.
    assert!(wb.left_rail_open());
    assert!(wb.pane_rect(PaneId::Rail).is_some());
    assert_eq!(
        wb.handle_key_chord(KeyChord::ctrl(KeyEvent::Char('b')), 1),
        Some(KeyAction::ToggleRail)
    );
    assert!(!wb.left_rail_open());
    assert_eq!(wb.workspace(), WorkspaceKind::IdeFull);
    assert!(wb.pane_rect(PaneId::Rail).is_none());

    // Open Lane B quarantine SafetyModal and verify SafetyBanner A11y role retained.
    assert_eq!(
        wb.open_lane_b_quarantine_diff("bundle-99", "\x1b[31m+patch", 10),
        Ok(true)
    );
    assert_eq!(
        wb.last_a11y_commit().map(|c| c.role),
        Some(A11yRole::SafetyBanner)
    );
    assert_eq!(
        wb.telemetry().security_counters().sanitized_payload_count,
        1
    );

    // Escape cannot dismiss SafetyModal even with a lower-layer Tooltip pushed afterward.
    assert!(
        wb.open_overlay(OverlayEntry {
            id: 777,
            layer: OverlayLayer::Tooltip,
            title: "Hint".to_owned(),
            bounds: Rect::new(10, 10, 100, 30),
            traps_focus: false,
        })
        .is_ok()
    );
    assert_eq!(
        wb.handle_key_chord(KeyChord::plain(KeyEvent::Escape), 20),
        Some(KeyAction::DismissOverlay)
    );
    assert!(wb.overlays.contains_layer(OverlayLayer::SafetyModal));
    assert!(wb.is_safety_esc_hint_visible());
    assert_eq!(
        wb.telemetry().security_counters().safety_modal_esc_blocks,
        1
    );
    assert!(!wb.telemetry().events().is_empty());

    // Alt+A minimizes SafetyModal while keeping quarantine clipboard blocking active.
    assert_eq!(
        wb.handle_key_chord(KeyChord::alt(KeyEvent::Char('a')), 30),
        Some(KeyAction::MinimizeSafetyModal)
    );
    assert!(wb.overlays.has_minimized_safety_modal());
    assert!(!wb.is_safety_esc_hint_visible());
    assert_eq!(
        wb.handle_clipboard(ClipboardPayload::PlainText(b"blocked".to_vec()), 35),
        Ok(false)
    );

    // Reopen restores SafetyModal; Allow resolves backing state so paste succeeds.
    assert_eq!(
        wb.reopen_minimized_safety_modal(),
        Some(LANE_B_QUARANTINE_MODAL_ID)
    );
    assert_eq!(
        wb.handle_key_chord(KeyChord::plain(KeyEvent::Enter), 40),
        Some(KeyAction::ConfirmSafetyModal)
    );
    assert!(wb.lane_b_quarantine_view().is_none());
    assert_eq!(
        wb.handle_clipboard(ClipboardPayload::PlainText(b"ok".to_vec()), 50),
        Ok(true)
    );
    assert!(wb.step_frame(100_000).is_ok());
}

#[test]
fn safety_modal_blocks_clipboard_and_hiding_focused_pane_realigns_focus() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::High,
        true,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    // Focus left rail, then toggle rail closed: focus must realign to visible Editor.
    let rail_rect = wb
        .pane_rect(PaneId::Rail)
        .unwrap_or_else(|| panic!("rail rect expected"));
    assert_eq!(
        wb.handle_pointer_click(rail_rect.x + 2, rail_rect.y + 2),
        WorkbenchClickResult::PaneFocused(PaneId::Rail)
    );
    assert_eq!(wb.focused(), PaneId::Rail);
    assert_eq!(
        wb.handle_key_chord(KeyChord::ctrl(KeyEvent::Char('b')), 1),
        Some(KeyAction::ToggleRail)
    );
    assert_eq!(wb.focused(), PaneId::Editor);

    // Focus Diff, then morph to ThreadFirst: focus must realign to Editor.
    let diff_rect = wb
        .pane_rect(PaneId::Diff)
        .unwrap_or_else(|| panic!("diff rect expected"));
    assert_eq!(
        wb.handle_pointer_click(diff_rect.x + 2, diff_rect.y + 2),
        WorkbenchClickResult::PaneFocused(PaneId::Diff)
    );
    wb.morph_workspace(WorkspaceKind::ThreadFirst);
    assert_eq!(wb.focused(), PaneId::Editor);

    // Any active SafetyModal (not just Lane B quarantine) must block clipboard paste.
    assert!(
        wb.open_overlay(OverlayEntry {
            id: 888,
            layer: OverlayLayer::SafetyModal,
            title: "Export Approval".to_owned(),
            bounds: Rect::new(40, 40, 320, 120),
            traps_focus: true,
        })
        .is_ok()
    );
    assert_eq!(
        wb.handle_clipboard(ClipboardPayload::PlainText(b"blocked".to_vec()), 10),
        Ok(false)
    );
}

#[test]
fn workbench_bounds_pane_text_and_blocks_unsafe_key_chars() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    // Multi-byte UTF-8 truncation preserves scalar boundaries.
    let multibyte = "é".repeat(MAX_WORKBENCH_PANE_TEXT_BYTES);
    wb.set_pane_text(PaneId::Editor, multibyte);
    assert!(wb.pane_text[PaneId::Editor as usize].len() <= MAX_WORKBENCH_PANE_TEXT_BYTES);
    assert_eq!(wb.pane_text[PaneId::Editor as usize].len() % 2, 0);

    // Unsafe key characters are rejected and counted in security telemetry.
    let before_sanitized = wb.telemetry().security_counters().sanitized_payload_count;
    let before_rev = wb.render_guard().buffer_rev();
    for bad in ['\x1b', '\0', '\u{202E}', '\u{E0041}'] {
        assert_eq!(
            wb.handle_key_chord(KeyChord::plain(KeyEvent::Char(bad)), 1),
            None
        );
    }
    assert_eq!(
        wb.telemetry().security_counters().sanitized_payload_count,
        before_sanitized + 4
    );
    assert_eq!(wb.render_guard().buffer_rev(), before_rev);

    // Keystroke and clipboard append fail closed at MAX_WORKBENCH_PANE_TEXT_BYTES.
    wb.set_pane_text(
        PaneId::Editor,
        "a".repeat(MAX_WORKBENCH_PANE_TEXT_BYTES - 1),
    );
    assert_eq!(
        wb.handle_clipboard(ClipboardPayload::PlainText(b"xyz".to_vec()), 2),
        Ok(true)
    );
    assert_eq!(
        wb.pane_text[PaneId::Editor as usize].len(),
        MAX_WORKBENCH_PANE_TEXT_BYTES
    );
    assert_eq!(
        wb.handle_clipboard(ClipboardPayload::PlainText(b"more".to_vec()), 3),
        Ok(false)
    );
    assert_eq!(
        wb.handle_key_chord(KeyChord::plain(KeyEvent::Char('q')), 4),
        None
    );
    assert_eq!(
        wb.pane_text[PaneId::Editor as usize].len(),
        MAX_WORKBENCH_PANE_TEXT_BYTES
    );
}

#[test]
fn handle_key_chord_suppresses_raw_char_while_ime_preedit_is_active() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
    wb.set_pane_text(PaneId::Editor, "x");
    wb.set_ime_preedit(true);
    let rev_before = wb.render_guard().buffer_rev();
    assert!(wb.last_a11y_commit().is_none());

    // A raw Char during composition leaves pane text, a11y, and BufferRev untouched.
    assert_eq!(
        wb.handle_key_chord(KeyChord::plain(KeyEvent::Char('a')), 1),
        None
    );
    assert_eq!(wb.pane_text[PaneId::Editor as usize], "x");
    assert!(wb.last_a11y_commit().is_none());
    assert_eq!(wb.render_guard().buffer_rev(), rev_before);
    assert!(wb.render_guard().ime_preedit_active());

    // Commit ends composition and advances BufferRev exactly once.
    wb.set_ime_preedit(false);
    assert!(!wb.render_guard().ime_preedit_active());
    assert_eq!(wb.render_guard().buffer_rev(), rev_before + 1);

    // After commit the same Char lands exactly once and emits one TextInput update.
    assert_eq!(
        wb.handle_key_chord(KeyChord::plain(KeyEvent::Char('a')), 2),
        None
    );
    assert!(wb.step_frame(0).is_ok());
    assert_eq!(wb.pane_text[PaneId::Editor as usize], "xa");
    assert_eq!(wb.render_guard().buffer_rev(), rev_before + 2);
    assert!(matches!(
        wb.last_a11y_commit(),
        Some(c) if c.role == A11yRole::TextInput && c.text == "xa" && c.timestamp_ms == 2
    ));
}

#[test]
fn workbench_density_profile_and_protected_escape_follow_wave2_rules() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::ThreadFirst,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
    assert_eq!(wb.density_profile(), pn_widgets::DensityProfile::Spacious);
    wb.morph_workspace(WorkspaceKind::IdeFull);
    assert_eq!(wb.density_profile(), pn_widgets::DensityProfile::Compact);

    assert!(
        wb.overlays
            .push(OverlayEntry {
                id: 1,
                layer: OverlayLayer::CommandPalette,
                title: "Palette".to_owned(),
                bounds: Rect::new(20, 20, 200, 120),
                traps_focus: true,
            })
            .is_ok()
    );
    assert_eq!(wb.handle_escape().map(|e| e.id), Some(1));

    assert!(
        wb.overlays
            .push(OverlayEntry {
                id: 2,
                layer: OverlayLayer::SafetyModal,
                title: "Approval".to_owned(),
                bounds: Rect::new(40, 40, 220, 120),
                traps_focus: true,
            })
            .is_ok()
    );
    assert_eq!(wb.handle_escape(), None);
    assert!(wb.overlays.contains_layer(OverlayLayer::SafetyModal));
}

#[test]
fn set_pane_text_sanitized_strips_lane_b_hazards() {
    let mut wb = PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

    wb.set_pane_text_sanitized(PaneId::Diff, "\x1b[31m+added\x1b[0m\u{202E}ok\x00");
    assert_eq!(wb.pane_text[PaneId::Diff as usize], "+addedok");
    assert!(wb.step_frame(0).is_ok());
}
