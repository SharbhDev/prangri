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
