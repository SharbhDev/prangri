// Test cases, included so that test names do not change.

#[test]
fn m29_bounded_sanitization_blocks_zero_width_secret_smuggling_and_widget_oversized_inputs() {
    use pn_core::telemetry::MAX_TELEMETRY_TEXT_BYTES;
    use pn_core::{
        DEFAULT_RING_MAX_BYTES, GpuBackend, RingTelemetrySink, UiTelemetryEvent, UiTelemetrySink,
        WidgetId, is_unsafe_ui_char, sanitize_bounded_ui_text,
    };
    use pn_widgets::{
        MAX_MARKDOWN_LINE_BYTES, MAX_TEXT_AREA_LINE_BYTES, TextArea, parse_markdown_lines,
    };

    let mut huge = concat!(
        "sk-\u{200B}m29leak12345 ",
        "pass\u{200C}word=m29hunter2 ",
        "Bea\u{202E}rer m29tok9876 ",
        "sk-\nm29nlsecret ",
        "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
    )
    .to_owned();
    huge.push_str(&"x".repeat(256 * 1024));

    let cleaned = sanitize_bounded_ui_text(&huge, 256);
    assert!(cleaned.len() <= 256);
    assert!(!cleaned.chars().any(is_unsafe_ui_char));
    for leak in ["m29leak12345", "m29hunter2", "m29tok9876", "m29nlsecret"] {
        assert!(!cleaned.contains(leak), "leaked {leak} in: {cleaned}");
    }

    let mut sink = RingTelemetrySink::new(DEFAULT_RING_MAX_BYTES);
    sink.record(UiTelemetryEvent {
        backend: GpuBackend::Metal,
        adapter_name: huge.clone(),
        is_software_fallback: false,
        device_lost_events: 0,
        web_gpu_fallback_reason: None,
        frame_p99_us: 0,
        untouched_pane_repaints: 0,
        timestamp_ms: 1,
        is_startup: true,
        note: huge,
    });
    let Some(startup) = sink.pinned_startup() else {
        panic!("expected pinned startup event");
    };
    for field in [&startup.adapter_name, &startup.note] {
        assert!(field.len() <= MAX_TELEMETRY_TEXT_BYTES);
        assert!(!field.chars().any(is_unsafe_ui_char));
        for leak in ["m29leak12345", "m29hunter2", "m29tok9876", "m29nlsecret"] {
            assert!(!field.contains(leak), "telemetry leaked {leak}");
        }
    }

    let mut md_hostile = "### sk-\u{200B}m29mdleak \u{202E}\u{E0041}".to_owned();
    md_hostile.push_str(&"m".repeat(128 * 1024));
    let lines = parse_markdown_lines(&md_hostile);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].text.len() <= MAX_MARKDOWN_LINE_BYTES);
    assert!(!lines[0].text.contains("m29mdleak"));
    assert!(!lines[0].text.chars().any(is_unsafe_ui_char));

    let mut area = TextArea::new(WidgetId(929), "Notes", "Type", 16, 128);
    let mut ta_hostile = "pass\u{200C}word=m29taleak \u{202E}\u{1BCA0}".to_owned();
    ta_hostile.push_str(&"t".repeat(128 * 1024));
    area.set_text(&ta_hostile);
    let ta_text = area.text();
    assert!(ta_text.len() <= MAX_TEXT_AREA_LINE_BYTES);
    assert!(!ta_text.contains("m29taleak"));
    assert!(!ta_text.chars().any(is_unsafe_ui_char));
}

#[test]
fn m30_streaming_and_tabular_widgets_bound_raw_scan_and_block_split_secret_smuggling() {
    use pn_core::{WidgetId, is_unsafe_ui_char};
    use pn_widgets::{
        CommandBar, CommandBarItem, DataTable, LogEntry, LogLevel, LogStreamViewer,
        MAX_COMMAND_LABEL_BYTES, MAX_LOG_MESSAGE_BYTES, MAX_NOTIFICATION_TEXT_BYTES,
        MAX_TABLE_CELL_BYTES, MAX_TERMINAL_LINE_BYTES, MAX_TIMELINE_TEXT_BYTES,
        NotificationCenter, NotificationEntry, TableColumn, TableRow, TerminalLine,
        TerminalLineKind, TerminalPane, TimelineEvent, TimelineFeed, ToastSeverity,
    };

    let mut huge = concat!(
        "sk-\u{200B}m30leak12345 ",
        "pass\u{200C}word=m30hunter2 ",
        "Bea\u{202E}rer m30tok9876 ",
        "sk-\nm30nlsecret ",
        "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
    )
    .to_owned();
    huge.push_str(&"x".repeat(128 * 1024));

    let assert_clean = |name: &str, value: &str, max_bytes: usize| {
        assert!(
            value.len() <= max_bytes,
            "{name} exceeded {max_bytes}: {}",
            value.len()
        );
        assert!(
            !value.chars().any(is_unsafe_ui_char),
            "{name} leaked unsafe char"
        );
        for leak in ["m30leak12345", "m30hunter2", "m30tok9876", "m30nlsecret"] {
            assert!(!value.contains(leak), "{name} leaked {leak}");
        }
    };

    let mut logs = LogStreamViewer::new(WidgetId(930), &huge, 16, 128);
    logs.push_entry(LogEntry::new(1, 1, LogLevel::Error, &huge, &huge));
    for entry in logs.entries() {
        assert_clean("log.source", &entry.source, MAX_LOG_MESSAGE_BYTES);
        assert_clean("log.message", &entry.message, MAX_LOG_MESSAGE_BYTES);
    }

    let mut term = TerminalPane::new(WidgetId(931), &huge, 16, 128);
    term.push_line(TerminalLine::new(1, TerminalLineKind::Output, &huge));
    for line in term.lines() {
        assert_clean("term.text", &line.text, MAX_TERMINAL_LINE_BYTES);
    }

    let bar = CommandBar::new(
        WidgetId(932),
        &huge,
        vec![CommandBarItem::button(1, &huge)],
    );
    for item in bar.items() {
        assert_clean("cmd.label", &item.label, MAX_COMMAND_LABEL_BYTES);
    }

    let table = DataTable::new(
        WidgetId(933),
        &huge,
        vec![TableColumn::new(1, &huge, 16)],
        vec![TableRow::new(1, vec![huge.clone()])],
        16,
        128,
    );
    for col in table.columns() {
        assert_clean("table.col", &col.title, MAX_TABLE_CELL_BYTES);
    }
    for row in table.rows() {
        for cell in &row.cells {
            assert_clean("table.cell", cell, MAX_TABLE_CELL_BYTES);
        }
    }

    let mut notifs = NotificationCenter::new(WidgetId(934), &huge, 16, 128);
    notifs.push(NotificationEntry::new(
        1,
        ToastSeverity::Warn,
        &huge,
        &huge,
        1,
    ));
    for entry in notifs.entries() {
        assert_clean("notif.title", &entry.title, MAX_NOTIFICATION_TEXT_BYTES);
        assert_clean("notif.body", &entry.body, MAX_NOTIFICATION_TEXT_BYTES);
    }

    let feed = TimelineFeed::new(
        WidgetId(935),
        &huge,
        vec![TimelineEvent::new(
            1,
            ToastSeverity::Info,
            &huge,
            &huge,
            &huge,
        )],
        16,
        128,
    );
    for ev in feed.events() {
        assert_clean("tl.timestamp", &ev.timestamp, MAX_TIMELINE_TEXT_BYTES);
        assert_clean("tl.actor", &ev.actor, MAX_TIMELINE_TEXT_BYTES);
        assert_clean("tl.summary", &ev.summary, MAX_TIMELINE_TEXT_BYTES);
    }
}
