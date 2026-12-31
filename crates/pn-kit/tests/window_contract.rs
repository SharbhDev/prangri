//! Closed `0.x` contract tests for `pn-kit --features window`.

#![forbid(unsafe_code)]

use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use pn_kit::{
    ActionItem, ButtonBar, KeyModifiers, KitError, PnWindow, PointerButton, Rect, SrxDisplayList,
    TextField, WidgetAction, WidgetEvent, WidgetId, WidgetKey,
};

#[test]
fn pn_window_routes_pointer_click_ascii_keys_and_receipt_safely() -> Result<(), KitError> {
    assert_eq!(
        PnWindow::open("", 0, 200).err(),
        Some(KitError::InvalidSurface)
    );

    let mut win = PnWindow::open("Prangri Hello\u{202E}", 320, 200)?;
    assert_eq!(win.title(), "Prangri Hello");
    assert_eq!(win.dimensions(), (320, 200));
    assert!(!win.close_requested());

    let list = SrxDisplayList::new();
    let d1 = win.present(&list)?;
    let d2 = win.present(&list)?;
    assert_ne!(d1, 0);
    assert_eq!(d1, d2);
    assert_eq!(win.last_frame_digest(), Some(d1));

    let bar_id = WidgetId(10);
    let mut bar = ButtonBar::new(bar_id, "Hello", vec![ActionItem::new(1, "Hello")]);
    assert!(win.register_hit_rect(bar_id, Rect::new(10, 10, 120, 40)));
    win.route_pointer_click(24, 24, PointerButton::Primary, 100);
    assert_eq!(win.focused_widget(), Some(bar_id));

    let Some(focus_ev) = win.poll() else {
        panic!("expected FocusChanged event");
    };
    assert_eq!(
        focus_ev,
        WidgetEvent::FocusChanged {
            focused: Some(bar_id),
        }
    );
    assert_eq!(bar.handle_event(&focus_ev), WidgetAction::Redraw);

    let Some(down_ev) = win.poll() else {
        panic!("expected PointerDown event");
    };
    assert_eq!(
        bar.handle_event(&down_ev),
        WidgetAction::Activated {
            widget_id: bar_id,
            item_index: 0,
        }
    );

    let field_id = WidgetId(20);
    let mut field = TextField::new(field_id, "Input", "Type", 64);
    assert_eq!(
        field.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(field_id),
        }),
        WidgetAction::Redraw
    );
    assert!(!win.push_ascii_key('é', KeyModifiers::none(), 110));
    assert!(!win.push_ascii_key('\x1b', KeyModifiers::none(), 111));
    assert!(win.push_ascii_key('O', KeyModifiers::none(), 112));
    assert!(win.push_ascii_key('K', KeyModifiers::none(), 113));
    while let Some(ev) = win.poll() {
        assert!(matches!(
            ev,
            WidgetEvent::Key {
                key: WidgetKey::Char(_),
                ..
            }
        ));
        let _ = field.handle_event(&ev);
    }
    assert_eq!(field.text(), "OK");

    win.request_close();
    assert!(win.close_requested());

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("pn-kit-win-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).map_err(|_| KitError::WindowFailed)?;
    let receipt_path = dir.join("pn-first-hour.json");
    win.write_receipt(&receipt_path)?;
    let raw = fs::read_to_string(&receipt_path).map_err(|_| KitError::WindowFailed)?;
    assert!(raw.contains("\"schema\": \"pn.first-hour.v1\""));
    assert!(raw.contains("\"status\": \"fail\""));
    assert!(raw.contains("\"error_class\": \"missing_display\""));
    assert!(raw.contains("\"backend\": \"pn-desktop\""));
    assert!(
        raw.contains(
            "{\"kind\": \"pointer\", \"source\": \"synthetic\", \"button\": \"primary\", \"x\": 24, \"y\": 24}"
        ),
        "raw={raw}"
    );
    assert!(raw.contains("{\"kind\": \"key\", \"source\": \"synthetic\", \"key\": \"O\"}"));
    assert!(raw.contains("{\"kind\": \"key\", \"source\": \"synthetic\", \"key\": \"K\"}"));
    assert_eq!(win.input_events().len(), 3);

    win.record_input_failure("PN-FH-INPUT-TIMEOUT");
    win.write_receipt(&receipt_path)?;
    let failed = fs::read_to_string(&receipt_path).map_err(|_| KitError::WindowFailed)?;
    assert!(failed.contains("\"status\": \"fail\""));
    assert!(failed.contains("\"error_class\": \"input_unhandled\""));
    assert!(failed.contains("\"error_code\": \"PN-FH-INPUT-TIMEOUT\""));

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let link = dir.join("link-receipt.json");
        symlink(&receipt_path, &link).map_err(|_| KitError::WindowFailed)?;
        assert_eq!(win.write_receipt(&link), Err(KitError::WindowFailed));
    }

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn pn_window_bounds_scrubs_title_caps_events_and_hardens_atomic_receipt_writes()
-> Result<(), KitError> {
    use pn_kit::window::{MAX_WINDOW_EVENTS, MAX_WINDOW_TITLE_BYTES};

    let scrubbed = PnWindow::open(
        "Prangri\u{202E}\u{061C}\u{200B}\x1b sk-secret123456",
        160,
        120,
    )?;
    assert!(!scrubbed.title().contains("sk-secret123456"));
    assert!(scrubbed.title().contains("[REDACTED:secret]"));
    for forbidden in ['\u{202E}', '\u{061C}', '\u{200B}', '\x1b'] {
        assert!(!scrubbed.title().contains(forbidden));
    }

    let huge = "🦀".repeat(100);
    let capped = PnWindow::open(&huge, 160, 120)?;
    assert_eq!(capped.title().len(), MAX_WINDOW_TITLE_BYTES);

    let fallback = PnWindow::open("  \u{202E}\u{200B}\x1b  ", 160, 120)?;
    assert_eq!(fallback.title(), "Prangri");

    let mut win = PnWindow::open("Cap Test", 160, 120)?;
    for idx in 0..300u64 {
        let ch = if idx < 44 { b'a' } else { b'z' } as char;
        assert!(win.push_ascii_key(ch, KeyModifiers::none(), idx));
    }
    let mut polled = 0usize;
    while let Some(ev) = win.poll() {
        assert_eq!(
            ev,
            WidgetEvent::Key {
                key: WidgetKey::Char('z'),
                modifiers: KeyModifiers::none(),
                now_ms: 44 + (polled as u64),
            }
        );
        polled += 1;
    }
    assert_eq!(polled, MAX_WINDOW_EVENTS);

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("pn-kit-win-hard-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).map_err(|_| KitError::WindowFailed)?;
    let receipt_path = dir.join("receipt.json");
    win.write_receipt(&receipt_path)?;

    let sub_dir = dir.join("subdir");
    fs::create_dir_all(&sub_dir).map_err(|_| KitError::WindowFailed)?;
    assert_eq!(win.write_receipt(&sub_dir), Err(KitError::WindowFailed));

    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let mode = fs::metadata(&receipt_path)
            .ok()
            .map(|m| m.permissions().mode() & 0o777);
        assert_eq!(mode, Some(0o600));

        let sym_target = dir.join("sym.json");
        symlink(&receipt_path, &sym_target).map_err(|_| KitError::WindowFailed)?;
        assert_eq!(win.write_receipt(&sym_target), Err(KitError::WindowFailed));

        let sym_dir = dir.join("symdir");
        symlink(&sub_dir, &sym_dir).map_err(|_| KitError::WindowFailed)?;
        assert_eq!(
            win.write_receipt(&sym_dir.join("r.json")),
            Err(KitError::WindowFailed)
        );
    }

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn m33_window_rejects_nested_symlink_ancestors_and_split_secret_titles() -> Result<(), KitError> {
    let mut hostile_title = concat!(
        "sk-\u{200B}m33winleak12 ",
        "pass\u{200C}word=m33winpass ",
        "Bea\u{202E}rer m33wintok ",
        "sk-\nm33winnl ",
        "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
    )
    .to_owned();
    hostile_title.push_str(&"x".repeat(128 * 1024));

    use pn_kit::internal::is_unsafe_ui_char;
    use pn_kit::window::MAX_WINDOW_TITLE_BYTES;

    let win = PnWindow::open(&hostile_title, 160, 120)?;
    assert!(win.title().len() <= MAX_WINDOW_TITLE_BYTES);
    assert!(!win.title().chars().any(is_unsafe_ui_char));
    for leak in ["m33winleak12", "m33winpass", "m33wintok", "m33winnl"] {
        assert!(!win.title().contains(leak), "leaked {leak} in window title");
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir =
            std::env::temp_dir().join(format!("pn-kit-m33-sym-{}-{nanos}", std::process::id()));
        let nested = dir.join("real").join("nested");
        fs::create_dir_all(&nested).map_err(|_| KitError::WindowFailed)?;
        let sym_root = dir.join("sym_root");
        symlink(dir.join("real"), &sym_root).map_err(|_| KitError::WindowFailed)?;
        assert_eq!(
            win.write_receipt(&sym_root.join("nested").join("r.json")),
            Err(KitError::WindowFailed)
        );
        let _ = fs::remove_dir_all(&dir);
    }

    Ok(())
}

#[test]
fn m35_pn_window_title_blocks_ansi_csi_split_secrets() -> Result<(), KitError> {
    use pn_kit::internal::is_unsafe_ui_char;
    use pn_kit::window::MAX_WINDOW_TITLE_BYTES;

    let mut hostile_title = concat!(
        "sk-\x1b[31mm35kitsec123456 ",
        "Bea\x1b[31mrer m35kittok ",
        "\u{009B}2J ",
    )
    .to_owned();
    hostile_title.push_str(&"x".repeat(128 * 1024));

    let win = PnWindow::open(&hostile_title, 160, 120)?;
    assert!(win.title().len() <= MAX_WINDOW_TITLE_BYTES);
    assert!(!win.title().chars().any(is_unsafe_ui_char));
    for forbidden in ["[31m", "2J", "m35kitsec123456", "m35kittok"] {
        assert!(
            !win.title().contains(forbidden),
            "leaked {forbidden:?} in pn-kit window title: {:?}",
            win.title()
        );
    }
    Ok(())
}
