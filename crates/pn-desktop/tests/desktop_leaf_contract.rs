//! Contract tests for standalone zero-unsafe `crates/pn-desktop` (`t-pn14-pn-desktop-leaf`).

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use pn_core::{
    A11yRole, DisplayOp, OverlayDispatcher, OverlayEntry, OverlayLayer, PointerButton, Rect,
    RenderBand, SrxDisplayList, WidgetEvent, WidgetId,
};
use pn_desktop::{
    DesktopHost, FIRST_HOUR_SCHEMA, FirstHourArtifact, FirstHourErrorClass, FirstHourInput,
    FirstHourReceipt, translate_winit_button,
};
use pn_platform::{ClipboardPayload, QuarantineError};
use pn_widgets::HitMap;
use winit::event::MouseButton;

#[test]
fn pointer_click_hit_tests_focuses_widget_and_emits_pointer_down() {
    let Ok(mut host) = DesktopHost::new(128, 96, 0xFF12_151C, "click-test") else {
        panic!("host init failed");
    };
    let a = WidgetId(101);
    let b = WidgetId(102);
    let mut hit_map = HitMap::new();
    assert!(hit_map.push(a, RenderBand::Chrome, Rect::new(10, 10, 40, 24)));
    assert!(hit_map.push(b, RenderBand::Chrome, Rect::new(60, 10, 40, 24)));
    let overlays = OverlayDispatcher::new();

    let first = host.route_pointer_click(20, 20, PointerButton::Primary, 50, &hit_map, &overlays);
    assert_eq!(first.target, Some(a));
    assert_eq!(
        first.focus_event,
        Some(WidgetEvent::FocusChanged { focused: Some(a) })
    );
    assert_eq!(
        first.pointer_down,
        WidgetEvent::PointerDown {
            x: 20,
            y: 20,
            button: PointerButton::Primary,
            now_ms: 50,
        }
    );
    assert_eq!(host.focused_widget(), Some(a));

    let repeat = host.route_pointer_click(24, 22, PointerButton::Primary, 80, &hit_map, &overlays);
    assert_eq!(repeat.target, Some(a));
    assert_eq!(repeat.focus_event, None);
    assert_eq!(host.focused_widget(), Some(a));

    let miss = host.route_pointer_click(5, 80, PointerButton::Primary, 120, &hit_map, &overlays);
    assert_eq!(miss.target, None);
    assert_eq!(
        miss.focus_event,
        Some(WidgetEvent::FocusChanged { focused: None })
    );
    assert_eq!(host.focused_widget(), None);
}

#[test]
fn pointer_click_blocked_below_active_safety_modal() {
    let Ok(mut host) = DesktopHost::new(128, 96, 0xFF12_151C, "modal-click-test") else {
        panic!("host init failed");
    };
    let chrome_btn = WidgetId(201);
    let modal_btn = WidgetId(202);
    let mut hit_map = HitMap::new();
    assert!(hit_map.push(chrome_btn, RenderBand::Chrome, Rect::new(10, 10, 80, 30)));
    assert!(hit_map.push(modal_btn, RenderBand::Overlay, Rect::new(20, 50, 80, 30)));

    let mut overlays = OverlayDispatcher::new();
    assert!(
        overlays
            .push(OverlayEntry {
                id: 9,
                layer: OverlayLayer::SafetyModal,
                title: "Safety Gate".to_owned(),
                bounds: Rect::new(16, 46, 92, 40),
                traps_focus: true,
            })
            .is_ok()
    );

    let blocked = host.route_pointer_click(24, 20, PointerButton::Primary, 10, &hit_map, &overlays);
    assert_eq!(blocked.target, None);
    assert_eq!(blocked.focus_event, None);
    assert_eq!(host.focused_widget(), None);

    let allowed = host.route_pointer_click(30, 60, PointerButton::Primary, 20, &hit_map, &overlays);
    assert_eq!(allowed.target, Some(modal_btn));
    assert_eq!(
        allowed.focus_event,
        Some(WidgetEvent::FocusChanged {
            focused: Some(modal_btn),
        })
    );
    assert_eq!(host.focused_widget(), Some(modal_btn));
}

#[test]
fn desktop_host_compositor_dormancy_shaper_a11y_and_clipboard_contracts() {
    let Ok(mut host) = DesktopHost::new(64, 64, 0xFF00_0000, "leaf-contract") else {
        panic!("host init failed");
    };
    assert_eq!(host.dimensions(), (64, 64));
    assert!(host.resize(80, 48).is_ok());
    assert_eq!(host.dimensions(), (80, 48));

    let mut list = SrxDisplayList::new();
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(0, 0, 80, 48),
                color_argb: 0xFF20_3040,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_ok()
    );
    let mut target = vec![0u32; 80 * 48];
    let damage = [Rect::new(0, 0, 80, 48)];
    let Ok(stats) = host.submit_and_blit(&list, &damage, &mut target) else {
        panic!("submit_and_blit failed");
    };
    assert_eq!(stats.frames_submitted, 1);
    assert_eq!(target[0], 0x0020_3040);

    assert_eq!(host.next_wait_deadline_us(100, false), None);
    assert_eq!(host.next_wait_deadline_us(500, false), None);
    assert_eq!(host.dormancy().noop_wakes, 1);
    assert_eq!(host.next_wait_deadline_us(900, true), Some(900));
    assert_eq!(host.dormancy().event_loop_wakes, 1);

    let first = host.shape_text_run("Prangri Hello", 14.0);
    let second = host.shape_text_run("Prangri Hello", 14.0);
    assert_eq!(first, second);
    assert_eq!(host.shaper().hits(), 1);
    assert_eq!(host.shaper().misses(), 1);

    let tree = host.build_accesskit_tree(
        "Prangri",
        false,
        &[(2, A11yRole::TextInput, "sk-secret123456")],
    );
    assert_eq!(tree.nodes.len(), 2);
    assert!(
        tree.nodes[1]
            .1
            .label()
            .is_some_and(|l| l.contains("[REDACTED:secret]"))
    );

    let svg = ClipboardPayload::Image {
        mime: "image/svg+xml".to_owned(),
        bytes: b"<svg/>".to_vec(),
    };
    assert_eq!(
        host.ingest_clipboard(svg),
        Err(QuarantineError::BlockedMime)
    );
}

#[test]
fn winit_button_translation_maps_primary_secondary_middle() {
    assert_eq!(
        translate_winit_button(MouseButton::Left),
        Some(PointerButton::Primary)
    );
    assert_eq!(
        translate_winit_button(MouseButton::Right),
        Some(PointerButton::Secondary)
    );
    assert_eq!(
        translate_winit_button(MouseButton::Middle),
        Some(PointerButton::Middle)
    );
    assert_eq!(translate_winit_button(MouseButton::Back), None);
}

#[test]
fn desktop_host_frame_fnv1a64_changes_after_submit_and_blit() {
    let Ok(mut host) = DesktopHost::new(32, 32, 0xFF00_0000, "digest-test") else {
        panic!("host init failed");
    };
    let initial = host.frame_fnv1a64();
    let mut list = SrxDisplayList::new();
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(0, 0, 32, 32),
                color_argb: 0xFF33_6699,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_ok()
    );
    let mut target = vec![0u32; 32 * 32];
    let damage = [Rect::new(0, 0, 32, 32)];
    assert!(host.submit_and_blit(&list, &damage, &mut target).is_ok());
    assert_ne!(host.frame_fnv1a64(), initial);
}

#[test]
fn first_hour_receipt_live_ok_and_headless_never_ok() {
    let ok = FirstHourReceipt::live_ok(
        "0.1.0-alpha.1",
        FirstHourArtifact::PnKit,
        FirstHourInput::Pointer,
        0x0123_4567_89ab_cdef,
    );
    assert!(ok.is_ok());
    let ok_json = ok.to_json();
    assert!(ok_json.contains(&format!("\"schema\": \"{FIRST_HOUR_SCHEMA}\"")));
    assert!(ok_json.contains("\"status\": \"ok\""));
    assert!(ok_json.contains("\"artifact\": \"pn-kit\""));
    assert!(ok_json.contains("\"surface\": \"desktop\""));
    assert!(ok_json.contains("\"backend\": \"pn-desktop\""));
    assert!(ok_json.contains("\"input\": \"pointer\""));
    assert!(ok_json.contains("\"frame_digest\": \"0x0123456789abcdef\""));
    assert!(ok_json.contains("\"error_class\": null"));
    assert!(ok_json.contains("\"error_code\": null"));

    let headless =
        FirstHourReceipt::headless_smoke("0.1.0-alpha.1", FirstHourArtifact::PnGui, Some(0x1234));
    assert!(!headless.is_ok());
    let headless_json = headless.to_json();
    assert!(headless_json.contains("\"status\": \"fail\""));
    assert!(headless_json.contains("\"error_class\": \"missing_display\""));
    assert!(headless_json.contains("\"artifact\": \"pn-gui\""));

    for (cls, expected) in [
        (FirstHourErrorClass::MissingToolchain, "missing_toolchain"),
        (FirstHourErrorClass::CrateResolve, "crate_resolve"),
        (FirstHourErrorClass::MissingDisplay, "missing_display"),
        (FirstHourErrorClass::WindowInit, "window_init"),
        (FirstHourErrorClass::InputUnhandled, "input_unhandled"),
    ] {
        let failed = FirstHourReceipt::fail(
            "0.1.0-alpha.1",
            FirstHourArtifact::PnKit,
            FirstHourInput::None,
            None,
            cls,
            "E\"1\\test",
        );
        assert!(!failed.is_ok());
        let json = failed.to_json();
        assert!(json.contains(&format!("\"error_class\": \"{expected}\"")));
        assert!(json.contains("\"error_code\": \"E\\\"1\\\\test\""));
    }

    let path = std::env::temp_dir().join(format!(
        "pn-first-hour-contract-{}.json",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    assert!(ok.write_to_path(&path).is_ok());
    let Ok(written) = std::fs::read_to_string(&path) else {
        panic!("failed reading written receipt");
    };
    assert_eq!(written, ok_json);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a11y_bridge_strips_extended_pn_assure_03_invisible_bidi_and_annotation_chars() {
    let Ok(host) = DesktopHost::new(64, 64, 0xFF00_0000, "a11y-san-test") else {
        panic!("host init failed");
    };
    let dirty_root =
        "Pran\u{00AD}\u{034F}\u{061C}\u{206A}\u{FE00}\u{FFF9}\u{E0041}\u{E0100}\x1b\ngri\tApp";
    let dirty_child = "Pay\u{00AD}\u{034F}\u{061C}\u{206A}\u{FE00}\u{FFF9}\u{E0041}\u{E0100}\x1b\tsk-secret123456\n";
    let tree =
        host.build_accesskit_tree(dirty_root, false, &[(2, A11yRole::TextInput, dirty_child)]);
    assert_eq!(tree.nodes.len(), 2);
    let root_label = tree.nodes[0].1.label();
    assert_eq!(root_label, Some("Pran gri App"));
    let child_label = tree.nodes[1].1.label();
    assert!(
        child_label.is_some_and(|l| l.starts_with("Pay ") && l.contains("[REDACTED:secret]")),
        "unexpected child label: {child_label:?}"
    );
    if let Some(label) = child_label {
        for forbidden in [
            '\u{00AD}',
            '\u{034F}',
            '\u{061C}',
            '\u{206A}',
            '\u{FE00}',
            '\u{FFF9}',
            '\u{E0041}',
            '\u{E0100}',
            '\x1b',
            '\n',
            '\t',
        ] {
            assert!(
                !label.contains(forbidden),
                "a11y child label leaked forbidden char {forbidden:?}: {label:?}"
            );
        }
    }
}

#[test]
fn shaper_strips_unsafe_unicode_before_cache_key_and_preserves_zwj_vs16() {
    let Ok(mut host) = DesktopHost::new(64, 64, 0xFF00_0000, "shaper-san-test") else {
        panic!("host init failed");
    };
    let clean = host.shape_text_run("Prangri Hello", 14.0);
    let polluted = host.shape_text_run(
        "Prangri\u{202E}\u{061C}\u{200B}\x1b\u{206A}\u{FE00}\u{FFF9}\u{E0041} Hello",
        14.0,
    );
    assert_eq!(polluted, clean);
    assert_eq!(host.shaper().misses(), 1);
    assert_eq!(host.shaper().hits(), 1);

    let zwj_vs16 = host.shape_text_run("\u{2764}\u{FE0F}\u{200D}\u{1F525}", 14.0);
    let plain_no_zwj = host.shape_text_run("\u{2764}\u{1F525}", 14.0);
    assert_ne!(zwj_vs16.run_id, plain_no_zwj.run_id);
}

#[test]
fn first_hour_receipt_sanitizes_unsafe_unicode_scrubs_secrets_and_hardens_atomic_write() {
    let dirty = "0.1\u{202E}\u{061C}\u{200B}\u{FE00}\u{FFF9}\u{E0041}-sk-secret123456";
    let receipt = FirstHourReceipt::fail(
        dirty,
        FirstHourArtifact::PnKit,
        FirstHourInput::None,
        None,
        FirstHourErrorClass::WindowInit,
        dirty,
    );
    let json = receipt.to_json();
    for forbidden in [
        '\u{202E}',
        '\u{061C}',
        '\u{200B}',
        '\u{FE00}',
        '\u{FFF9}',
        '\u{E0041}',
    ] {
        assert!(!json.contains(forbidden), "receipt leaked {forbidden:?}");
    }
    assert!(!json.contains("sk-secret123456"));
    assert_eq!(json.matches("[REDACTED:secret]").count(), 2);

    // Empty or all-unsafe tokens fail closed to canonical placeholders.
    let blank = FirstHourReceipt::fail(
        "\u{202E}\u{200B}\x1b ",
        FirstHourArtifact::PnKit,
        FirstHourInput::None,
        None,
        FirstHourErrorClass::WindowInit,
        "\u{202E}\u{E0041}\t",
    );
    let blank_json = blank.to_json();
    assert!(blank_json.contains("\"version\": \"unknown\""));
    assert!(blank_json.contains("\"error_code\": \"PN-FH-UNKNOWN\""));

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!(
        "pn-desktop-receipt-hardening-{}-{nanos}",
        std::process::id()
    ));
    assert!(std::fs::create_dir_all(&dir).is_ok());

    let out_path = dir.join("receipt.json");
    assert!(receipt.write_to_path(&out_path).is_ok());
    let Ok(written) = std::fs::read_to_string(&out_path) else {
        panic!("failed reading receipt");
    };
    assert_eq!(written, json);

    // Reject directory target.
    let sub_dir = dir.join("subdir");
    assert!(std::fs::create_dir_all(&sub_dir).is_ok());
    assert!(receipt.write_to_path(&sub_dir).is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let mode = std::fs::metadata(&out_path)
            .ok()
            .map(|m| m.permissions().mode() & 0o777);
        assert_eq!(mode, Some(0o600));

        let sym_target = dir.join("sym.json");
        assert!(symlink(&out_path, &sym_target).is_ok());
        assert!(receipt.write_to_path(&sym_target).is_err());

        let sym_dir = dir.join("symdir");
        assert!(symlink(&sub_dir, &sym_dir).is_ok());
        assert!(receipt.write_to_path(&sym_dir.join("r.json")).is_err());
    }

    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            assert!(!name.contains(".tmp."), "leftover temp file {name}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn window_title_sanitizer_bounds_strips_unsafe_unicode_and_scrubs_secrets() {
    use pn_desktop::window::{MAX_WINDOW_TITLE_BYTES, sanitize_window_title};

    let cleaned = sanitize_window_title("Prangri\u{202E}\u{061C}\u{200B}\x1b sk-secret123456");
    assert!(!cleaned.contains("sk-secret123456"));
    assert!(cleaned.contains("[REDACTED:secret]"));
    for forbidden in ['\u{202E}', '\u{061C}', '\u{200B}', '\x1b'] {
        assert!(!cleaned.contains(forbidden));
    }

    let huge = "🦀".repeat(100);
    let capped = sanitize_window_title(&huge);
    assert_eq!(capped.len(), MAX_WINDOW_TITLE_BYTES);

    assert_eq!(sanitize_window_title(""), "Prangri");
    assert_eq!(sanitize_window_title("  \u{202E}\u{200B}\x1b  "), "Prangri");
}

#[test]
fn dormancy_clock_skew_does_not_rewind_sleep_baseline_or_double_count() {
    let Ok(mut host) = DesktopHost::new(32, 32, 0xFF10_2030, "dormancy-skew") else {
        panic!("host init failed");
    };
    assert_eq!(host.clear_argb(), 0xFF10_2030);

    assert_eq!(host.next_wait_deadline_us(1_000, false), None);
    assert_eq!(host.dormancy().sleep_enter_us, 1_000);
    assert_eq!(host.dormancy().dormant_duration_us, 0);

    // Non-monotonic timestamp during sleep must not rewind sleep_enter_us.
    assert_eq!(host.next_wait_deadline_us(400, false), None);
    assert_eq!(host.dormancy().noop_wakes, 1);
    assert_eq!(host.dormancy().sleep_enter_us, 1_000);
    assert_eq!(host.dormancy().dormant_duration_us, 0);

    // Waking at t = 2_000 must attribute exactly 1_000 us, not 1_600 us.
    assert!(host.next_wait_deadline_us(2_000, true).is_some());
    assert_eq!(host.dormancy().event_loop_wakes, 1);
    assert_eq!(host.dormancy().dormant_duration_us, 1_000);
}

#[test]
fn shaper_quantized_font_size_measurement_is_order_independent() {
    let Ok(mut host_a) = DesktopHost::new(64, 64, 0xFF00_0000, "shaper-det-a") else {
        panic!("host init failed");
    };
    let Ok(mut host_b) = DesktopHost::new(64, 64, 0xFF00_0000, "shaper-det-b") else {
        panic!("host init failed");
    };
    let sample = "Deterministic shaping run 0123456789";

    let a_first = host_a.shape_text_run(sample, 14.04);
    let a_second = host_a.shape_text_run(sample, 13.96);
    let b_first = host_b.shape_text_run(sample, 13.96);
    let b_second = host_b.shape_text_run(sample, 14.04);
    let b_nan = host_b.shape_text_run(sample, f32::NAN);

    assert_eq!(a_first, a_second);
    assert_eq!(a_first, b_first);
    assert_eq!(b_first, b_second);
    assert_eq!(b_first, b_nan);
    assert_eq!(host_a.shaper().misses(), 1);
    assert_eq!(host_a.shaper().hits(), 1);
    assert_eq!(host_b.shaper().misses(), 1);
    assert_eq!(host_b.shaper().hits(), 2);
}

#[test]
fn first_hour_receipt_records_bounded_input_events() {
    use pn_core::{KeyModifiers, WidgetKey};
    use pn_desktop::{
        FirstHourInputEvent, FirstHourInputSource, MAX_RECEIPT_INPUT_EVENTS, input_events_json,
    };

    let click = WidgetEvent::PointerDown {
        x: 312,
        y: 104,
        button: PointerButton::Primary,
        now_ms: 7,
    };
    let key = WidgetEvent::Key {
        key: WidgetKey::Char('"'),
        modifiers: KeyModifiers::none(),
        now_ms: 8,
    };
    let focus = WidgetEvent::FocusChanged {
        focused: Some(WidgetId(2)),
    };
    let Some(click_ev) = FirstHourInputEvent::from_widget_event(&click, FirstHourInputSource::Os)
    else {
        panic!("PointerDown must map onto a receipt input event");
    };
    let Some(key_ev) = FirstHourInputEvent::from_widget_event(&key, FirstHourInputSource::Os)
    else {
        panic!("ASCII Key must map onto a receipt input event");
    };
    assert_eq!(
        FirstHourInputEvent::from_widget_event(&focus, FirstHourInputSource::Os),
        None
    );
    let non_ascii = WidgetEvent::Key {
        key: WidgetKey::Char('\u{202E}'),
        modifiers: KeyModifiers::none(),
        now_ms: 9,
    };
    assert_eq!(
        FirstHourInputEvent::from_widget_event(&non_ascii, FirstHourInputSource::Synthetic),
        None
    );

    let receipt = FirstHourReceipt::live_ok(
        "0.0.1",
        FirstHourArtifact::PnKit,
        FirstHourInput::Ascii,
        0x1,
    )
    .with_input_events(&[click_ev, key_ev]);
    let json = receipt.to_json();
    assert!(json.contains(
        "\"input_events\": [\n    {\"kind\": \"pointer\", \"source\": \"os\", \"button\": \"primary\", \"x\": 312, \"y\": 104},\n    {\"kind\": \"key\", \"source\": \"os\", \"key\": \"\\\"\"}\n  ]"
    ), "json={json}");

    let empty = FirstHourReceipt::headless_smoke("0.0.1", FirstHourArtifact::PnGui, None);
    assert!(empty.to_json().contains("\"input_events\": []"));

    let many = vec![click_ev; MAX_RECEIPT_INPUT_EVENTS + 10];
    let rendered = input_events_json(&many);
    assert_eq!(
        rendered.matches("\"kind\"").count(),
        MAX_RECEIPT_INPUT_EVENTS
    );
}

#[test]
fn receipt_rejects_nested_symlink_ancestors_and_scrubs_split_secrets() {
    use pn_desktop::window::sanitize_window_title;

    let receipt = FirstHourReceipt::fail(
        "ver sk-\u{200B}topsecret999",
        FirstHourArtifact::PnKit,
        FirstHourInput::None,
        None,
        FirstHourErrorClass::WindowInit,
        "Bearer tok_line1secret\n nextword",
    );
    let json = receipt.to_json();
    assert!(
        !json.contains("topsecret999"),
        "split secret leaked: {json}"
    );
    assert!(
        !json.contains("tok_line1secret"),
        "bearer secret leaked: {json}"
    );
    assert!(json.contains("nextword"), "safe suffix dropped: {json}");
    let title = sanitize_window_title("App sk-\u{200B}titlesecret777");
    assert!(
        !title.contains("titlesecret777"),
        "title split secret leaked: {title}"
    );
    assert!(
        title.contains("[REDACTED:secret]"),
        "title missing redaction marker: {title}"
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!(
            "pn-desktop-receipt-nested-{}-{nanos}",
            std::process::id()
        ));
        let real = dir.join("real");
        let real_sub = real.join("sub");
        let link = dir.join("link");
        assert!(std::fs::create_dir_all(&real_sub).is_ok());
        assert!(symlink(&real, &link).is_ok());
        assert!(
            receipt
                .write_to_path(&link.join("sub/receipt.json"))
                .is_err()
        );
        assert!(!real_sub.join("receipt.json").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn m34_a11y_bridge_blocks_zero_width_and_bidi_split_secrets() {
    use pn_core::is_unsafe_ui_char;
    use pn_desktop::a11y_bridge::MAX_A11Y_LABEL_BYTES;

    let Ok(host) = DesktopHost::new(64, 64, 0xFF00_0000, "a11y-m34-test") else {
        panic!("host init failed");
    };
    let mut huge = concat!(
        "sk-\u{200B}m34desk12345 ",
        "pass\u{200C}word=m34deskpass ",
        "Bea\u{202E}rer m34desktok ",
        "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
    )
    .to_owned();
    huge.push_str(&"x".repeat(128 * 1024));

    let tree = host.build_accesskit_tree(&huge, false, &[(2, A11yRole::TextInput, &huge)]);
    assert_eq!(tree.nodes.len(), 2);
    for (_, node) in &tree.nodes {
        let Some(label) = node.label() else {
            panic!("expected label");
        };
        assert!(label.len() <= MAX_A11Y_LABEL_BYTES);
        assert!(!label.chars().any(is_unsafe_ui_char));
        for leak in ["m34desk12345", "m34deskpass", "m34desktok"] {
            assert!(!label.contains(leak), "leaked {leak} in label: {label}");
        }
    }

    let ml = host.build_accesskit_tree("Authorization: topsecret99\nnext_word", false, &[]);
    assert_eq!(
        ml.nodes[0].1.label(),
        Some("Authorization: [REDACTED:secret]")
    );
}

#[test]
fn m35_window_title_blocks_ansi_csi_and_c1_split_secrets() {
    use pn_core::is_unsafe_ui_char;
    use pn_desktop::window::{MAX_WINDOW_TITLE_BYTES, sanitize_window_title};

    assert_eq!(sanitize_window_title("App\x1b[31mTitle"), "AppTitle");

    let mut hostile = concat!(
        "sk-\x1b[31mm35winsec123456 ",
        "Bea\x1b[31mrer m35wintok ",
        "SRX-PQC-\x1b[31mSK1:m35wincanary ",
        "\u{009B}2J ",
        "\x1b]0;SRX-SECRET:m35winosc\x07"
    )
    .to_owned();
    hostile.push_str(&"x".repeat(128 * 1024));

    let cleaned = sanitize_window_title(&hostile);
    assert!(cleaned.len() <= MAX_WINDOW_TITLE_BYTES);
    assert!(!cleaned.chars().any(is_unsafe_ui_char));
    for forbidden in [
        "[31m",
        "2J",
        "m35winsec123456",
        "m35wintok",
        "m35wincanary",
        "m35winosc",
    ] {
        assert!(
            !cleaned.contains(forbidden),
            "leaked {forbidden:?} in window title: {cleaned:?}"
        );
    }
}
