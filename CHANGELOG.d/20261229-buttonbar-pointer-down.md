**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `ActionList::handle_pointer_down_in` to hit-test `(x, y)`, focus the widget, and activate enabled items on primary pointer press.
* Add unit and integration tests for `ButtonBar` primary `PointerDown` activation and `TextField` ASCII input in `crates/pn-widgets`.

### Changed

* Emit `WidgetAction::Activated` from `ActionList::handle_event` when a focused `ButtonBar` or `ActionList` receives a primary `WidgetEvent::PointerDown`.
