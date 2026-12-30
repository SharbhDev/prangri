// M3B batch 7 to 12 chrome wiring contracts.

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
