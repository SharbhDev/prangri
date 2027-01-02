//! NativeSelect must use the full signed step distance.

use pn_core::WidgetId;
use pn_widgets::{NativeSelect, WidgetAction};

const ID: WidgetId = WidgetId(42);

fn select() -> NativeSelect {
    NativeSelect::new(ID, "Size", vec!["S".into(), "M".into(), "L".into()])
}

#[test]
fn zero_step_preserves_selection_without_activation() {
    let mut field = select();
    field.step(1);
    assert_eq!(field.step(0), WidgetAction::None);
    assert_eq!(field.selected(), 1);
}

#[test]
fn signed_steps_wrap_from_the_current_selection() {
    let mut field = select();
    for (delta, expected) in [(2, 2), (-4, 1), (7, 2), (i32::MAX, 0), (i32::MIN, 1)] {
        assert_eq!(
            field.step(delta),
            WidgetAction::Activated {
                widget_id: ID,
                item_index: expected,
            },
            "delta {delta}"
        );
        assert_eq!(field.selected(), expected);
    }
}
