//! Date picker keyboard interaction and selection boundaries.
use pn_core::{KeyModifiers, WidgetEvent, WidgetId, WidgetKey};
use pn_widgets::{CalendarDate, DatePickerField, SurfaceProfile, WidgetAction};

const ID: WidgetId = WidgetId(31);

fn press(picker: &mut DatePickerField, key: WidgetKey) -> WidgetAction {
    picker.handle_event(&WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::none(),
        now_ms: 0,
    })
}

fn focus(picker: &mut DatePickerField) {
    picker.handle_event(&WidgetEvent::FocusChanged { focused: Some(ID) });
}

#[test]
fn navigation_previews_dates_and_only_confirmation_commits_them() {
    let start = CalendarDate::new(2024, 1, 31);
    let mut picker = DatePickerField::new(ID, "Due", start);
    assert_eq!(press(&mut picker, WidgetKey::Enter), WidgetAction::None);
    focus(&mut picker);
    assert_eq!(press(&mut picker, WidgetKey::Right), WidgetAction::None);
    assert_eq!(press(&mut picker, WidgetKey::Enter), WidgetAction::Redraw);
    for (key, expected) in [
        (WidgetKey::PageDown, "2024-02-29"),
        (WidgetKey::Right, "2024-03-01"),
        (WidgetKey::Up, "2024-02-23"),
        (WidgetKey::Down, "2024-03-01"),
        (WidgetKey::Left, "2024-02-29"),
    ] {
        assert_eq!(press(&mut picker, key), WidgetAction::Redraw);
        assert_eq!(picker.date(), start);
        for profile in [SurfaceProfile::Desktop, SurfaceProfile::MobileTablet] {
            assert!(picker.format_for_surface(profile).contains(expected));
        }
    }
    assert_eq!(
        press(&mut picker, WidgetKey::Char(' ')),
        WidgetAction::Activated {
            widget_id: ID,
            item_index: 29
        }
    );
    assert_eq!(picker.date(), CalendarDate::new(2024, 2, 29));
    assert_eq!(press(&mut picker, WidgetKey::Right), WidgetAction::None);
}

#[test]
fn escape_and_focus_loss_both_discard_the_preview() {
    let start = CalendarDate::new(2025, 1, 1);
    let mut picker = DatePickerField::new(ID, "Due", start);
    focus(&mut picker);
    for blur in [false, true] {
        press(&mut picker, WidgetKey::Char(' '));
        press(&mut picker, WidgetKey::Left);
        assert!(
            picker
                .format_for_surface(SurfaceProfile::Desktop)
                .contains("2024-12-31")
        );
        if blur {
            picker.handle_event(&WidgetEvent::FocusChanged { focused: None });
            focus(&mut picker);
        } else {
            assert_eq!(press(&mut picker, WidgetKey::Escape), WidgetAction::Redraw);
        }
        assert_eq!(picker.date(), start);
        assert!(
            picker
                .format_for_surface(SurfaceProfile::Desktop)
                .contains("2025-01-01")
        );
        assert_eq!(press(&mut picker, WidgetKey::Left), WidgetAction::None);
    }
    press(&mut picker, WidgetKey::Enter);
    press(&mut picker, WidgetKey::Left);
    press(&mut picker, WidgetKey::Enter);
    assert_eq!(picker.date(), CalendarDate::new(2024, 12, 31));
}
