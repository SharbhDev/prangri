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
