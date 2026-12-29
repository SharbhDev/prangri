//! Closed `0.x` horizontal [`ButtonBar`] facade wrapping `pn_widgets::ActionList`.

#![forbid(unsafe_code)]

use pn_core::{WidgetEvent, WidgetId};
use pn_widgets::{ActionItem, ActionList, ActionListOrientation, WidgetAction};

/// Horizontal button bar exposed on the closed `0.x` `pn-kit` API.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ButtonBar {
    inner: ActionList,
}

impl ButtonBar {
    /// Creates a horizontal [`ButtonBar`] focused on its first enabled item.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, items: Vec<ActionItem>) -> Self {
        Self {
            inner: ActionList::new(widget_id, label, items, ActionListOrientation::Horizontal),
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.inner.widget_id()
    }

    /// Borrows the configured button items.
    #[must_use]
    pub fn items(&self) -> &[ActionItem] {
        self.inner.items()
    }

    /// Returns the currently active enabled button index, if any.
    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        self.inner.active_index()
    }

    /// Reports whether this button bar currently owns keyboard focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.inner.is_focused()
    }

    /// Updates keyboard focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.inner.set_focused(focused);
    }

    /// Selects and activates `index` when enabled.
    pub fn activate_index(&mut self, index: usize) -> WidgetAction {
        self.inner.activate_index(index)
    }

    /// Handles normalized focus, keyboard, and primary pointer-down events.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        self.inner.handle_event(event)
    }

    /// Borrows the wrapped `pn_widgets::ActionList` for internal hosts.
    #[doc(hidden)]
    #[must_use]
    pub const fn as_action_list(&self) -> &ActionList {
        &self.inner
    }
}
