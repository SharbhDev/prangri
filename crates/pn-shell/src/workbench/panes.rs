//! Pane geometry, pane text, focus order, and workspace morph.

use pn_core::{DirtyReason, Rect, WidgetId};
use pn_layout::{FlexDirection, split_pane_rects_pair};
use pn_sbc::{PaneId, WorkspaceKind};
use pn_seam::sanitize_lane_b_text;

use super::{
    HEADER_HEIGHT_PX, MAX_WORKBENCH_PANE_TEXT_BYTES, PrangriWorkbench, truncate_utf8_prefix,
};

impl PrangriWorkbench {
    pub(super) fn sync_focus_scope(&mut self) {
        let mut widgets = Vec::with_capacity(4);
        for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
            if self.pane_rect(pane).is_some() {
                widgets.push(WidgetId(pane as u64 + 1));
            }
        }
        self.focus_scope.set_widgets(widgets);
        let _ = self.focus_scope.focus(WidgetId(self.focused as u64 + 1));
    }

    /// Computes non-overlapping pixel geometry for `pane` below the `16 px` header bar.
    #[must_use]
    pub fn pane_rect(&self, pane: PaneId) -> Option<Rect> {
        let body_y = HEADER_HEIGHT_PX.min(self.height);
        let body_h = self.height.saturating_sub(body_y);
        if self.width < 16 || body_h < 16 {
            return None;
        }
        let body = Rect::new(0, body_y as i32, self.width, body_h);
        match self.workspace {
            WorkspaceKind::IdeFull => {
                let (rail, main) = if self.left_rail_open {
                    let [r, m] = split_pane_rects_pair(body, FlexDirection::Row, 0.2, 0.8, 0);
                    (Some(r), m)
                } else {
                    (None, body)
                };
                let [top, term] = split_pane_rects_pair(main, FlexDirection::Column, 0.67, 0.33, 0);
                let [editor, diff] = split_pane_rects_pair(top, FlexDirection::Row, 0.5, 0.5, 0);
                match pane {
                    PaneId::Rail => rail,
                    PaneId::Editor => Some(editor),
                    PaneId::Diff => Some(diff),
                    PaneId::Terminal => Some(term),
                }
            }
            WorkspaceKind::ThreadFirst => {
                let [editor, term] =
                    split_pane_rects_pair(body, FlexDirection::Column, 0.67, 0.33, 0);
                match pane {
                    PaneId::Rail | PaneId::Diff => None,
                    PaneId::Editor => Some(editor),
                    PaneId::Terminal => Some(term),
                }
            }
        }
    }

    /// Replaces the text in `pane` in place (reusing buffer capacity) and marks only that pane dirty.
    pub fn set_pane_text_str(&mut self, pane: PaneId, text: &str) {
        self.apply_pending_intents();
        let bounded = truncate_utf8_prefix(text, MAX_WORKBENCH_PANE_TEXT_BYTES);
        let slot = &mut self.pane_text[pane as usize];
        slot.clear();
        slot.push_str(bounded);
        self.dirty_panes[pane as usize] = true;
    }

    /// Replaces the text in `pane` (bounded to [`MAX_WORKBENCH_PANE_TEXT_BYTES`]) and marks only that pane dirty.
    pub fn set_pane_text(&mut self, pane: PaneId, text: impl Into<String>) {
        self.apply_pending_intents();
        let mut owned = text.into();
        if owned.len() > MAX_WORKBENCH_PANE_TEXT_BYTES {
            let end = truncate_utf8_prefix(&owned, MAX_WORKBENCH_PANE_TEXT_BYTES).len();
            owned.truncate(end);
        }
        self.pane_text[pane as usize] = owned;
        self.dirty_panes[pane as usize] = true;
    }

    /// Sanitizes untrusted Lane B text before placing it into `pane`.
    pub fn set_pane_text_sanitized(&mut self, pane: PaneId, raw: &str) {
        let sanitized = sanitize_lane_b_text(raw);
        if sanitized != raw {
            self.telemetry.record_sanitized_payload();
        }
        self.set_pane_text(pane, sanitized);
    }

    /// Switches workspace mode while swap-reclaiming all pane observers cleanly (`VER-SURF-26`).
    pub fn morph_workspace(&mut self, next: WorkspaceKind) {
        self.apply_pending_intents();
        self.apply_workspace(next);
    }

    pub(super) fn apply_workspace(&mut self, next: WorkspaceKind) {
        self.workspace = next;
        let _ = self.pane_epochs.morph_workspace(next);
        for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
            if self.pane_rect(pane).is_some() {
                let _ = self.pane_epochs.register_observer(pane);
            }
        }
        if self.pane_rect(self.focused).is_none() {
            self.focused = PaneId::Editor;
        }
        self.sync_focus_scope();
        self.telemetry.record_dirty_source(DirtyReason::Resize, 0);
        self.chrome_dirty = true;
        self.overlay_dirty = true;
        self.dirty_panes = [true, true, true, true];
    }

    /// Returns the visible pane after (or before) the focused pane.
    pub(super) fn next_focus(&self, forward: bool) -> Option<PaneId> {
        let mut visible = Vec::with_capacity(4);
        for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
            if self.pane_rect(pane).is_some() {
                visible.push(pane);
            }
        }
        if visible.is_empty() {
            return None;
        }
        let pos = visible.iter().position(|&p| p == self.focused).unwrap_or(0);
        let next = if forward {
            (pos + 1) % visible.len()
        } else if pos == 0 {
            visible.len() - 1
        } else {
            pos - 1
        };
        Some(visible[next])
    }
}
