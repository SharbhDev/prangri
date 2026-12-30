//! Popup dismissal, event dispatch, toast deadlines, and trusted-modal guards.

use pn_core::{Rect, WidgetEvent};
use pn_widgets::{SurfaceMetrics, SurfaceProfile, WidgetAction};

use super::WorkbenchM3bChrome;

impl WorkbenchM3bChrome {
    /// Closes all transient Band-1 popups and reverts uncommitted drags inside this chrome bundle.
    pub fn close_popups(&mut self) {
        let _ = self.backend_select.close();
        self.context_menu.set_open(false);
        self.shortcut_sheet.set_open(false);
        self.tooltip.set_open(false);
        self.drawer_sheet.set_open(false);
        self.hotkey_recorder.cancel_recording();
        self.split_divider.revert_drag();
    }

    /// Dispatches a normalized [`WidgetEvent`] across the thirty-four `M3B` controls.
    ///
    /// Use [`Self::handle_event_guarded`] when an active `TrustedChrome` safety modal owns focus.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        let metrics = SurfaceMetrics::for_profile(
            SurfaceProfile::Desktop,
            self.theme_picker.selected_theme(),
        );
        if matches!(event, WidgetEvent::FocusChanged { .. }) {
            let results = [
                self.tooltip.handle_event(event),
                self.shortcut_sheet.handle_event(event),
                self.context_menu.handle_event(event),
                self.drawer_sheet
                    .handle_event(event, self.last_drawer_rect, metrics),
                self.alert_banner.handle_event(event),
                self.command_bar.handle_event(event),
                self.avatar_badge.handle_event(event),
                self.markdown_viewer
                    .handle_event(event, self.last_markdown_rect, metrics),
                self.file_drop_zone.handle_event(event),
                self.timeline_feed
                    .handle_event(event, self.last_timeline_rect, metrics),
                self.copy_chip.handle_event(event),
                self.link_button.handle_event(event),
                self.json_inspector
                    .handle_event(event, self.last_json_rect, metrics),
                self.compare_matrix.handle_event(event),
                self.pipeline_flow.handle_event(event),
                self.search_bar.handle_event(event, self.last_search_rect),
                self.split_divider
                    .handle_event(event, self.last_container_rect),
                self.tab_panel
                    .handle_event(event, self.last_tab_panel_rect, metrics),
                self.hotkey_recorder.handle_event(event),
                self.terminal_pane
                    .handle_event(event, self.last_terminal_rect, metrics),
                self.notifications
                    .handle_event(event, self.last_notifications_rect, metrics),
                self.metric_chart.handle_event(event),
                self.kanban_board.handle_event(event),
                self.kpi_card.handle_event(event),
                self.strict_toggle.handle_event(event),
                self.backend_select.handle_event(event),
                self.breadcrumb.handle_event(event),
                self.tree.handle_event(event),
                self.theme_picker.handle_event(event),
                self.log_stream.handle_event(event),
                self.status.handle_event(event),
            ];
            return if results.into_iter().any(|a| a != WidgetAction::None) {
                WidgetAction::Redraw
            } else {
                WidgetAction::None
            };
        }
        macro_rules! dispatch_first {
            ($($expr:expr),+ $(,)?) => {{
                $(
                    let action = $expr;
                    if action != WidgetAction::None {
                        return action;
                    }
                )+
                WidgetAction::None
            }};
        }
        dispatch_first!(
            self.tooltip.handle_event(event),
            self.shortcut_sheet.handle_event(event),
            self.context_menu.handle_event(event),
            self.drawer_sheet
                .handle_event(event, self.last_drawer_rect, metrics),
            self.alert_banner.handle_event(event),
            self.command_bar.handle_event(event),
            self.avatar_badge.handle_event(event),
            self.markdown_viewer
                .handle_event(event, self.last_markdown_rect, metrics),
            self.file_drop_zone.handle_event(event),
            self.timeline_feed
                .handle_event(event, self.last_timeline_rect, metrics),
            self.copy_chip.handle_event(event),
            self.link_button.handle_event(event),
            self.json_inspector
                .handle_event(event, self.last_json_rect, metrics),
            self.compare_matrix.handle_event(event),
            self.pipeline_flow.handle_event(event),
            self.search_bar.handle_event(event, self.last_search_rect),
            self.split_divider
                .handle_event(event, self.last_container_rect),
            self.tab_panel
                .handle_event(event, self.last_tab_panel_rect, metrics),
            self.hotkey_recorder.handle_event(event),
            self.terminal_pane
                .handle_event(event, self.last_terminal_rect, metrics),
            self.notifications
                .handle_event(event, self.last_notifications_rect, metrics),
            self.metric_chart.handle_event(event),
            self.kanban_board.handle_event(event),
            self.kpi_card.handle_event(event),
            self.strict_toggle.handle_event(event),
            self.backend_select.handle_event(event),
            self.breadcrumb.handle_event(event),
            self.tree.handle_event(event),
            self.theme_picker.handle_event(event),
            self.log_stream.handle_event(event),
            self.status.handle_event(event),
        )
    }

    /// Returns the earliest toast expiry deadline in milliseconds, or `None` when idle (`0 Hz`).
    #[must_use]
    pub fn next_deadline_ms(&self) -> Option<u64> {
        self.status.next_deadline_ms()
    }

    /// Drops expired toasts at monotonic `now_ms`, returning `true` if state changed.
    pub fn prune_expired(&mut self, now_ms: u64) -> bool {
        self.status.prune_expired(now_ms)
    }

    /// Clips an untrusted slot rectangle against active `TrustedChrome` modal bounds (`PN-ASSURE-01`).
    #[must_use]
    pub fn clip_untrusted_slot(slot: Rect, trusted_bounds: &[Rect]) -> Option<Rect> {
        pn_core::clip_untrusted_rect_against_trusted(slot, trusted_bounds)
    }

    /// Drops untrusted chrome events while a `TrustedChrome` safety modal is active (`PN-ASSURE-01`).
    pub fn handle_event_guarded(
        &mut self,
        event: &WidgetEvent,
        safety_modal_active: bool,
    ) -> WidgetAction {
        if safety_modal_active {
            return WidgetAction::None;
        }
        self.handle_event(event)
    }
}
