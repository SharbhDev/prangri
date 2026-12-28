//! Optional Milestone `M3B` chrome bundle (Batches 1–3) for [`PrangriWorkbench`](crate::PrangriWorkbench).

use pn_core::{DisplayListError, Rect, WidgetEvent, WidgetId};
use pn_sbc::{GLYPH_HEIGHT, SbcThemeId};
use pn_widgets::{
    ActionItem, BreadcrumbSegment, BreadcrumbTrail, ContextMenu, LogEntry, LogLevel,
    LogStreamViewer, MenuItem, PaintContext, ProgressMeter, SelectControl, ShortcutEntry,
    ShortcutHelpSheet, StatusSegment, StatusToastBar, ThemeCvdPicker, ToastItem, ToastSeverity,
    ToggleControl, TreeNode, TreeView, WidgetAction,
};

/// Stable widget ID for the workbench `M3B` explorer [`TreeView`].
pub const M3B_TREE_ID: WidgetId = WidgetId(5101);
/// Stable widget ID for the workbench `M3B` [`StatusToastBar`].
pub const M3B_STATUS_ID: WidgetId = WidgetId(5102);
/// Stable widget ID for the workbench `M3B` [`ThemeCvdPicker`].
pub const M3B_THEME_PICKER_ID: WidgetId = WidgetId(5103);
/// Stable widget ID for the workbench `M3B` backend [`SelectControl`].
pub const M3B_SELECT_ID: WidgetId = WidgetId(5104);
/// Stable widget ID for the workbench `M3B` strict-mode [`ToggleControl`].
pub const M3B_TOGGLE_ID: WidgetId = WidgetId(5105);
/// Stable widget ID for the workbench `M3B` [`BreadcrumbTrail`].
pub const M3B_BREADCRUMB_ID: WidgetId = WidgetId(5106);
/// Stable widget ID for the workbench `M3B` [`ProgressMeter`].
pub const M3B_PROGRESS_ID: WidgetId = WidgetId(5107);
/// Stable widget ID for the workbench `M3B` [`LogStreamViewer`].
pub const M3B_LOG_STREAM_ID: WidgetId = WidgetId(5108);
/// Stable widget ID for the workbench `M3B` [`ContextMenu`].
pub const M3B_CONTEXT_MENU_ID: WidgetId = WidgetId(5109);
/// Stable widget ID for the workbench `M3B` [`ShortcutHelpSheet`].
pub const M3B_SHORTCUT_SHEET_ID: WidgetId = WidgetId(5110);

/// Retained bundle of `M3B` Batches 1–3 controls rendered inside `Rail`, bottom strip, and viewport.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkbenchM3bChrome {
    pub tree: TreeView,
    pub status: StatusToastBar,
    pub theme_picker: ThemeCvdPicker,
    pub backend_select: SelectControl,
    pub strict_toggle: ToggleControl,
    pub breadcrumb: BreadcrumbTrail,
    pub progress: ProgressMeter,
    pub log_stream: LogStreamViewer,
    pub context_menu: ContextMenu,
    pub shortcut_sheet: ShortcutHelpSheet,
}

impl WorkbenchM3bChrome {
    /// Builds deterministic demo chrome seeded with the active `(theme, cvd_safe)` state.
    #[must_use]
    pub fn demo(theme: SbcThemeId, cvd_safe: bool) -> Self {
        let tree = TreeView::new(
            M3B_TREE_ID,
            "Explorer",
            vec![
                TreeNode::branch(5201, None, 0, "prangri", true),
                TreeNode::leaf(5202, Some(0), 1, "pn-core"),
                TreeNode::leaf(5203, Some(0), 1, "pn-widgets"),
                TreeNode::leaf(5204, Some(0), 1, "pn-shell"),
            ],
            GLYPH_HEIGHT as u32,
            96,
        );
        let mut status = StatusToastBar::new(
            M3B_STATUS_ID,
            "Status",
            vec![
                StatusSegment::new(5211, "GATES 23/23", ToastSeverity::Pass),
                StatusSegment::new(5212, "0 Hz", ToastSeverity::Info),
            ],
        );
        status.push_toast(ToastItem::new(
            5213,
            "M3B chrome active",
            ToastSeverity::Info,
            0,
            5_000,
        ));
        let theme_picker = ThemeCvdPicker::new(M3B_THEME_PICKER_ID, "Theme", theme, cvd_safe);
        let backend_select = SelectControl::new(
            M3B_SELECT_ID,
            "Backend",
            "Select backend",
            vec![
                ActionItem::new(5221, "Rust"),
                ActionItem::new(5222, "Shulni"),
            ],
        )
        .with_selected(0);
        let strict_toggle = ToggleControl::checkbox(M3B_TOGGLE_ID, "Strict", true);
        let breadcrumb = BreadcrumbTrail::new(
            M3B_BREADCRUMB_ID,
            "Path",
            vec![
                BreadcrumbSegment::new(5231, "prangri"),
                BreadcrumbSegment::new(5232, "crates"),
                BreadcrumbSegment::new(5233, "pn-widgets"),
            ],
        );
        let mut progress = ProgressMeter::new(M3B_PROGRESS_ID, "Gates", 10_000);
        for sample in [5_000u16, 7_500, 9_000, 10_000] {
            progress.push_sample(sample);
        }
        let mut log_stream =
            LogStreamViewer::new(M3B_LOG_STREAM_ID, "Logs", GLYPH_HEIGHT as u32, 48);
        log_stream.push_entry(LogEntry::new(5241, 0, LogLevel::Info, "pn-shell", "ready"));
        log_stream.push_entry(LogEntry::new(
            5242,
            10,
            LogLevel::Info,
            "pn-core",
            "0 Hz idle",
        ));
        let context_menu = ContextMenu::new(
            M3B_CONTEXT_MENU_ID,
            "Actions",
            vec![
                MenuItem::action(5251, "Run Gates").with_shortcut("Ctrl+G"),
                MenuItem::separator(5252),
                MenuItem::action(5253, "Shortcuts").with_shortcut("?"),
            ],
            16,
            24,
            false,
        );
        let shortcut_sheet = ShortcutHelpSheet::new(
            M3B_SHORTCUT_SHEET_ID,
            "Shortcuts",
            vec![
                ShortcutEntry::new(5261, "Nav", "Ctrl+P", "Open Palette"),
                ShortcutEntry::new(5262, "Safety", "Esc", "Close Modal"),
                ShortcutEntry::new(5263, "Logs", "End", "Follow Tail"),
            ],
            GLYPH_HEIGHT as u32,
            96,
            false,
        );
        Self {
            tree,
            status,
            theme_picker,
            backend_select,
            strict_toggle,
            breadcrumb,
            progress,
            log_stream,
            context_menu,
            shortcut_sheet,
        }
    }

    /// Closes all transient Band-1 popups inside this chrome bundle.
    pub fn close_popups(&mut self) {
        let _ = self.backend_select.close();
        self.context_menu.set_open(false);
        self.shortcut_sheet.set_open(false);
    }

    /// Dispatches a normalized [`WidgetEvent`] across the ten `M3B` controls.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if matches!(event, WidgetEvent::FocusChanged { .. }) {
            let results = [
                self.shortcut_sheet.handle_event(event),
                self.context_menu.handle_event(event),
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
        for action in [
            self.shortcut_sheet.handle_event(event),
            self.context_menu.handle_event(event),
            self.strict_toggle.handle_event(event),
            self.backend_select.handle_event(event),
            self.breadcrumb.handle_event(event),
            self.tree.handle_event(event),
            self.theme_picker.handle_event(event),
            self.log_stream.handle_event(event),
            self.status.handle_event(event),
        ] {
            if action != WidgetAction::None {
                return action;
            }
        }
        WidgetAction::None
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

    /// Paints status/toast bar, `Rail`-scoped `M3B` controls, and unsealed popups (`0` Band 2 ops).
    pub fn paint(
        &self,
        ctx: &mut PaintContext<'_>,
        width: u32,
        height: u32,
        hdr_h: u32,
        rail_rect: Option<Rect>,
        safety_modal_active: bool,
    ) -> Result<(), DisplayListError> {
        let cell_h = GLYPH_HEIGHT as u32;
        let max_strip = height.saturating_sub(hdr_h);
        let strip_h = if safety_modal_active {
            cell_h.min(max_strip)
        } else {
            cell_h.saturating_mul(2).saturating_add(4).min(max_strip)
        };
        if strip_h > 0 {
            let strip_y = height.saturating_sub(strip_h) as i32;
            self.status
                .paint(ctx, Rect::new(0, strip_y, width, strip_h))?;
        }

        if let Some(rail) = rail_rect {
            let status_top = height.saturating_sub(strip_h) as i32;
            let rail_bottom = rail
                .y
                .saturating_add(i32::try_from(rail.height).unwrap_or(i32::MAX))
                .min(status_top);
            let avail_h = rail_bottom.saturating_sub(rail.y);
            if avail_h > 16 && rail.width > 0 {
                let avail_u32 = avail_h as u32;
                let mut cursor_y = rail.y;
                let mut rem_h = avail_u32;

                // BreadcrumbTrail header row.
                if rem_h >= cell_h {
                    let crumb_h = cell_h.saturating_add(2).min(rem_h);
                    self.breadcrumb
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, crumb_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(crumb_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(crumb_h);
                }

                // Explorer TreeView (~28% of rail height).
                if rem_h >= cell_h {
                    let tree_h = (avail_u32 * 7 / 25).max(cell_h).min(rem_h);
                    self.tree
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, tree_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(tree_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(tree_h);
                }

                // ProgressMeter row.
                if rem_h >= cell_h {
                    let meter_h = cell_h.saturating_add(16).min(rem_h);
                    self.progress
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, meter_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(meter_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(meter_h);
                }

                // Strict-mode ToggleControl.
                if rem_h >= cell_h {
                    let toggle_h = cell_h.saturating_add(4).min(rem_h);
                    self.strict_toggle
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, toggle_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(toggle_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(toggle_h);
                }

                // ThemeCvdPicker.
                if rem_h >= cell_h {
                    let picker_h = cell_h.saturating_mul(2).saturating_add(4).min(rem_h);
                    self.theme_picker
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, picker_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(picker_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(picker_h);
                }

                // Backend SelectControl (split remaining height with LogStreamViewer when room exists).
                if rem_h >= cell_h {
                    let log_reserve = if rem_h >= cell_h.saturating_mul(3) {
                        rem_h / 2
                    } else {
                        0
                    };
                    let select_h = rem_h.saturating_sub(log_reserve);
                    self.backend_select
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, select_h))?;
                    cursor_y = cursor_y.saturating_add(i32::try_from(select_h).unwrap_or(0));
                    rem_h = rem_h.saturating_sub(select_h);
                }

                // Diagnostic LogStreamViewer.
                if rem_h >= cell_h {
                    self.log_stream
                        .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, rem_h))?;
                }
            }
        }

        if !safety_modal_active && !ctx.is_safety_sealed() {
            let vp_h = height.saturating_sub(hdr_h.saturating_add(strip_h));
            if vp_h > 0 && width > 0 {
                let vp = Rect::new(0, hdr_h as i32, width, vp_h);
                self.context_menu.paint(ctx, vp)?;
                self.shortcut_sheet.paint(ctx, vp)?;
            }
        }
        Ok(())
    }
}
