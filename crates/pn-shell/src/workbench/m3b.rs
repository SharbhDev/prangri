//! Optional `M3B` chrome bundle integration.

use pn_core::WidgetEvent;
use pn_widgets::WidgetAction;

use super::PrangriWorkbench;
use crate::m3b_chrome::WorkbenchM3bChrome;

impl PrangriWorkbench {
    /// Attaches or clears the optional `M3B` chrome bundle and marks chrome dirty.
    pub fn set_m3b_chrome(&mut self, chrome: Option<WorkbenchM3bChrome>) {
        self.m3b_chrome = chrome;
        self.chrome_dirty = true;
    }

    /// Borrows the attached `M3B` chrome bundle, if any.
    #[must_use]
    pub const fn m3b_chrome(&self) -> Option<&WorkbenchM3bChrome> {
        self.m3b_chrome.as_ref()
    }

    /// Mutably borrows the attached `M3B` chrome bundle and marks chrome dirty.
    pub fn m3b_chrome_mut(&mut self) -> Option<&mut WorkbenchM3bChrome> {
        if self.m3b_chrome.is_some() {
            self.chrome_dirty = true;
        }
        self.m3b_chrome.as_mut()
    }

    /// Returns the earliest `M3B` toast expiry deadline in ms, or `None` when idle (`0 Hz`).
    #[must_use]
    pub fn next_m3b_deadline_ms(&self) -> Option<u64> {
        self.m3b_chrome
            .as_ref()
            .and_then(WorkbenchM3bChrome::next_deadline_ms)
    }

    /// Prunes expired `M3B` toasts at monotonic `now_ms`, marking chrome dirty if any expired.
    pub fn prune_m3b_toasts(&mut self, now_ms: u64) -> bool {
        let pruned = self
            .m3b_chrome
            .as_mut()
            .is_some_and(|chrome| chrome.prune_expired(now_ms));
        if pruned {
            self.chrome_dirty = true;
        }
        pruned
    }

    /// Dispatches a normalized [`WidgetEvent`] into attached `M3B` chrome and syncs theme/CVD.
    pub fn dispatch_m3b_event(&mut self, event: &WidgetEvent, now_ms: u64) -> WidgetAction {
        let Some(chrome) = &mut self.m3b_chrome else {
            return WidgetAction::None;
        };
        let action = chrome.handle_event(event);
        let next_theme = chrome.theme_picker.selected_theme();
        let next_cvd = chrome.theme_picker.cvd_safe();
        if next_theme != self.theme {
            self.set_theme(next_theme, now_ms);
        }
        if next_cvd != self.cvd_safe {
            self.cvd_safe = next_cvd;
            self.chrome_dirty = true;
        }
        if action != WidgetAction::None {
            self.chrome_dirty = true;
        }
        action
    }
}
