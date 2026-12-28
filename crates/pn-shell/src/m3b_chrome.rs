//! Optional Milestone `M3B` Batch 1 chrome bundle for [`PrangriWorkbench`](crate::PrangriWorkbench).

use pn_core::{DisplayListError, Rect, WidgetEvent, WidgetId};
use pn_sbc::{GLYPH_HEIGHT, SbcThemeId};
use pn_widgets::{
    ActionItem, PaintContext, SelectControl, StatusSegment, StatusToastBar, ThemeCvdPicker,
    ToastItem, ToastSeverity, ToggleControl, TreeNode, TreeView, WidgetAction,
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

/// Retained bundle of the five `M3B` Batch 1 controls rendered inside `Rail` and bottom chrome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkbenchM3bChrome {
    pub tree: TreeView,
    pub status: StatusToastBar,
    pub theme_picker: ThemeCvdPicker,
    pub backend_select: SelectControl,
    pub strict_toggle: ToggleControl,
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
        Self {
            tree,
            status,
            theme_picker,
            backend_select,
            strict_toggle,
        }
    }

    /// Dispatches a normalized [`WidgetEvent`] across the five `M3B` controls.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if matches!(event, WidgetEvent::FocusChanged { .. }) {
            let a = self.strict_toggle.handle_event(event);
            let b = self.backend_select.handle_event(event);
            let c = self.tree.handle_event(event);
            let d = self.theme_picker.handle_event(event);
            let e = self.status.handle_event(event);
            return if a != WidgetAction::None
                || b != WidgetAction::None
                || c != WidgetAction::None
                || d != WidgetAction::None
                || e != WidgetAction::None
            {
                WidgetAction::Redraw
            } else {
                WidgetAction::None
            };
        }
        for action in [
            self.strict_toggle.handle_event(event),
            self.backend_select.handle_event(event),
            self.tree.handle_event(event),
            self.theme_picker.handle_event(event),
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

    /// Paints status/toast bar and `Rail`-scoped `M3B` controls (`0` Band 2 ops).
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

        let Some(rail) = rail_rect else {
            return Ok(());
        };
        let status_top = height.saturating_sub(strip_h) as i32;
        let rail_bottom = rail
            .y
            .saturating_add(i32::try_from(rail.height).unwrap_or(i32::MAX))
            .min(status_top);
        let avail_h = rail_bottom.saturating_sub(rail.y);
        if avail_h <= 16 || rail.width == 0 {
            return Ok(());
        }
        let avail_u32 = avail_h as u32;
        let mut cursor_y = rail.y;
        let mut rem_h = avail_u32;

        // Top ~40%: explorer TreeView.
        let tree_h = (avail_u32 * 2 / 5).max(cell_h.min(rem_h)).min(rem_h);
        if tree_h > 0 {
            self.tree
                .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, tree_h))?;
            cursor_y = cursor_y.saturating_add(i32::try_from(tree_h).unwrap_or(0));
            rem_h = rem_h.saturating_sub(tree_h);
        }

        // Next row: strict-mode ToggleControl.
        let toggle_h = cell_h.saturating_add(4).min(rem_h);
        if toggle_h > 0 {
            self.strict_toggle
                .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, toggle_h))?;
            cursor_y = cursor_y.saturating_add(i32::try_from(toggle_h).unwrap_or(0));
            rem_h = rem_h.saturating_sub(toggle_h);
        }

        // Next section: ThemeCvdPicker.
        let picker_h = cell_h.saturating_mul(2).saturating_add(4).min(rem_h);
        if picker_h > 0 {
            self.theme_picker
                .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, picker_h))?;
            cursor_y = cursor_y.saturating_add(i32::try_from(picker_h).unwrap_or(0));
            rem_h = rem_h.saturating_sub(picker_h);
        }

        // Remaining Rail height: backend SelectControl (popup closed when SafetyModal active).
        if rem_h >= cell_h {
            self.backend_select
                .paint(ctx, Rect::new(rail.x, cursor_y, rail.width, rem_h))?;
        }
        Ok(())
    }
}
