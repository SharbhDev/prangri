//! Generic [`ActionList`] control and [`ButtonBar`] type alias (`ADR-0010`, Milestone `M2`).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp,
    PointerButton, Rect, RenderBand, WidgetEvent, WidgetId, WidgetKey, sanitize_bounded_ui_text,
};

use crate::primitives::{PaintContext, RovingFocus, SelectionModel, SurfaceMetrics, WidgetAction};

/// Hard upper bound on items retained inside one [`ActionList`].
pub const MAX_ACTION_LIST_ITEMS: usize = 1_024;

/// Hard upper bound on UTF-8 bytes retained for action list and item labels/details.
pub const MAX_ACTION_LABEL_BYTES: usize = 512;

fn sanitize_bounded(raw: &str, max_bytes: usize) -> String {
    sanitize_bounded_ui_text(raw, max_bytes)
}

/// Layout axis for an [`ActionList`] (or [`ButtonBar`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ActionListOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// One interactive row or button inside an [`ActionList`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionItem {
    pub id: u64,
    pub label: String,
    pub disabled: bool,
    pub detail: Option<String>,
}

impl ActionItem {
    /// Creates a sanitized enabled [`ActionItem`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: sanitize_bounded(&label.into(), MAX_ACTION_LABEL_BYTES),
            disabled: false,
            detail: None,
        }
    }

    /// Marks this item disabled so roving focus and activation skip it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches sanitized secondary description text.
    #[must_use]
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(sanitize_bounded(&detail.into(), MAX_ACTION_LABEL_BYTES));
        self
    }
}

/// Reusable horizontal button strip sharing [`ActionList`] focus and activation rules.
pub type ButtonBar = ActionList;

/// Keyboard-roving action list / button bar wrapping [`RovingFocus`] and [`SelectionModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionList {
    widget_id: WidgetId,
    label: String,
    items: Vec<ActionItem>,
    orientation: ActionListOrientation,
    focus: RovingFocus,
    selection: SelectionModel,
    focused: bool,
}

impl ActionList {
    /// Creates an [`ActionList`] and places roving focus on the first enabled item.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut items: Vec<ActionItem>,
        orientation: ActionListOrientation,
    ) -> Self {
        items.truncate(MAX_ACTION_LIST_ITEMS);
        let mut list = Self {
            widget_id,
            label: sanitize_bounded(&label.into(), MAX_ACTION_LABEL_BYTES),
            focus: RovingFocus::new(items.len()),
            selection: SelectionModel::new(),
            items,
            orientation,
            focused: false,
        };
        list.focus_first_enabled();
        list
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns the layout orientation.
    #[must_use]
    pub const fn orientation(&self) -> ActionListOrientation {
        self.orientation
    }

    /// Borrows the configured items.
    #[must_use]
    pub fn items(&self) -> &[ActionItem] {
        &self.items
    }

    /// Writes indices of items whose label or detail matches `query` under Unicode folding.
    pub fn matching_indices(&self, query: &str, out: &mut Vec<usize>) {
        out.clear();
        for (idx, item) in self.items.iter().enumerate() {
            let detail_hit = item
                .detail
                .as_deref()
                .is_some_and(|d| pn_core::folded_contains(d, query));
            if pn_core::folded_contains(&item.label, query) || detail_hit {
                out.push(idx);
            }
        }
    }

    /// Returns the currently focused item index, if any item is enabled.
    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        let idx = self.focus.index();
        self.items.get(idx).filter(|i| !i.disabled).map(|_| idx)
    }

    /// Borrows the underlying [`SelectionModel`].
    #[must_use]
    pub const fn selection(&self) -> &SelectionModel {
        &self.selection
    }

    /// Reports whether this list currently owns keyboard focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Replaces the item collection while keeping roving focus on an enabled item.
    pub fn set_items(&mut self, mut items: Vec<ActionItem>) {
        items.truncate(MAX_ACTION_LIST_ITEMS);
        self.items = items;
        self.focus.set_len(self.items.len());
        self.selection.clear();
        if self.active_index().is_none() {
            self.focus_first_enabled();
        }
    }

    /// Selects and activates `index` when enabled.
    pub fn activate_index(&mut self, index: usize) -> WidgetAction {
        let Some(item) = self.items.get(index) else {
            return WidgetAction::None;
        };
        if item.disabled {
            return WidgetAction::None;
        }
        self.focus.move_home();
        for _ in 0..index {
            let _ = self.focus.move_next();
        }
        if let Ok(sel_idx) = u32::try_from(index) {
            self.selection.select_single(sel_idx);
        }
        WidgetAction::Activated {
            widget_id: self.widget_id,
            item_index: index,
        }
    }

    /// Computes item rects honoring `metrics.min_target_pt`.
    #[must_use]
    pub fn item_rects(&self, bounds: Rect, metrics: &SurfaceMetrics) -> Vec<Rect> {
        let count = self.items.len();
        if count == 0 {
            return Vec::new();
        }
        let min_pt = u32::from(metrics.min_target_pt.max(metrics.cell_h));
        let mut rects = Vec::with_capacity(count);
        match self.orientation {
            ActionListOrientation::Vertical => {
                let row_h = (bounds.height / u32::try_from(count).unwrap_or(1).max(1)).max(min_pt);
                let mut y = bounds.y;
                for _ in 0..count {
                    rects.push(Rect::new(bounds.x, y, bounds.width, row_h));
                    y = y.saturating_add(i32::try_from(row_h).unwrap_or(i32::MAX));
                }
            }
            ActionListOrientation::Horizontal => {
                let btn_w = (bounds.width / u32::try_from(count).unwrap_or(1).max(1)).max(min_pt);
                let h = bounds.height.max(min_pt);
                let mut x = bounds.x;
                for _ in 0..count {
                    rects.push(Rect::new(x, bounds.y, btn_w, h));
                    x = x.saturating_add(i32::try_from(btn_w).unwrap_or(i32::MAX));
                }
            }
        }
        rects
    }

    /// Hit-tests `(x, y)` against computed item rects, returning an enabled item index.
    #[must_use]
    pub fn item_at(&self, x: i32, y: i32, bounds: Rect, metrics: &SurfaceMetrics) -> Option<usize> {
        self.item_rects(bounds, metrics)
            .into_iter()
            .enumerate()
            .find(|(idx, r)| r.contains(x, y) && self.items.get(*idx).is_some_and(|i| !i.disabled))
            .map(|(idx, _)| idx)
    }

    /// Hit-tests `(x, y)` and activates the enabled item under a primary pointer press.
    pub fn handle_pointer_down_in(
        &mut self,
        x: i32,
        y: i32,
        button: PointerButton,
        bounds: Rect,
        metrics: &SurfaceMetrics,
    ) -> WidgetAction {
        if button != PointerButton::Primary {
            return WidgetAction::None;
        }
        let Some(idx) = self.item_at(x, y, bounds, metrics) else {
            return WidgetAction::None;
        };
        self.focused = true;
        self.activate_index(idx)
    }

    /// Handles normalized keyboard, primary pointer, and focus events, skipping disabled items.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if let WidgetEvent::FocusChanged { focused } = event {
            let now_focused = *focused == Some(self.widget_id);
            let changed = self.focused != now_focused;
            self.focused = now_focused;
            return if changed {
                WidgetAction::Redraw
            } else {
                WidgetAction::None
            };
        }
        if !self.focused || self.items.is_empty() {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return match event {
                WidgetEvent::PointerDown {
                    button: PointerButton::Primary,
                    ..
                } => self
                    .active_index()
                    .map_or(WidgetAction::None, |idx| self.activate_index(idx)),
                _ => WidgetAction::None,
            };
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        match (self.orientation, key) {
            (ActionListOrientation::Vertical, WidgetKey::Down)
            | (ActionListOrientation::Horizontal, WidgetKey::Right) => {
                if self.move_enabled(true) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            (ActionListOrientation::Vertical, WidgetKey::Up)
            | (ActionListOrientation::Horizontal, WidgetKey::Left) => {
                if self.move_enabled(false) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            (_, WidgetKey::Home) => {
                if self.focus_first_enabled() {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            (_, WidgetKey::End) => {
                if self.focus_last_enabled() {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            (_, WidgetKey::Enter | WidgetKey::Char(' ')) => {
                if let Some(idx) = self.active_index() {
                    self.activate_index(idx)
                } else {
                    WidgetAction::None
                }
            }
            _ => WidgetAction::None,
        }
    }

    fn focus_first_enabled(&mut self) -> bool {
        let Some(first) = self.items.iter().position(|i| !i.disabled) else {
            return false;
        };
        self.focus.move_home();
        for _ in 0..first {
            let _ = self.focus.move_next();
        }
        true
    }

    fn focus_last_enabled(&mut self) -> bool {
        let Some(last) = self.items.iter().rposition(|i| !i.disabled) else {
            return false;
        };
        self.focus.move_home();
        for _ in 0..last {
            let _ = self.focus.move_next();
        }
        true
    }

    fn move_enabled(&mut self, forward: bool) -> bool {
        let len = self.items.len();
        if len == 0 {
            return false;
        }
        let start = self.focus.index();
        for _ in 0..len {
            let next = if forward {
                self.focus.move_next()
            } else {
                self.focus.move_prev()
            };
            if self.items.get(next).is_some_and(|i| !i.disabled) {
                return next != start || !self.items[start].disabled;
            }
        }
        false
    }

    /// Emits chrome, non-color markers (`>`, `*`, `[-]`), glyph text, hit entry, and ARIA nodes.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let rects = self.item_rects(bounds, &render.metrics);
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;
        let active = self.active_index();

        for (idx, (item, r)) in self.items.iter().zip(rects.iter().copied()).enumerate() {
            let is_active = active == Some(idx);
            let is_selected = u32::try_from(idx).is_ok_and(|u| self.selection.contains(u));
            let row_bg = if is_selected && !item.disabled {
                tokens.selection_bg
            } else {
                bg
            };
            let row_fg = if item.disabled {
                tokens.disabled_fg
            } else if is_selected {
                tokens.selection_fg
            } else if self.focused && is_active {
                tokens.focus_ring
            } else {
                tokens.status_info
            };

            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: r,
                color_argb: row_bg,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
                border_width_px: 0,
                border_argb: 0,
            })?;
            if self.focused && is_active && !item.disabled {
                let y1 =
                    r.y.saturating_add(i32::try_from(r.height).unwrap_or(i32::MAX));
                let x1 =
                    r.x.saturating_add(i32::try_from(r.width).unwrap_or(i32::MAX));
                ctx.push_chrome_op(DisplayOp::HairlineRule {
                    x0: r.x,
                    y0: y1,
                    x1,
                    y1,
                    color_argb: tokens.focus_ring,
                })?;
            }

            let marker = if item.disabled {
                "[-]"
            } else if is_selected {
                " * "
            } else if self.focused && is_active {
                " > "
            } else {
                "   "
            };
            let text = format!("{marker} {}", item.label);
            let inner_w = r.width.saturating_sub(4);
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let pad_y = r.height.saturating_sub(cell_h) / 2;
            let text_rect = Rect::new(
                r.x.saturating_add(2),
                r.y.saturating_add(i32::try_from(pad_y).unwrap_or(i32::MAX)),
                inner_w,
                cell_h.min(r.height),
            );
            let _ = ctx.push_glyph_slab_text(text_rect, cols, 1, row_fg, row_bg, &text)?;
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let (container_role, child_role) = match self.orientation {
                ActionListOrientation::Vertical => (A11yRole::ListBox, A11yRole::Option),
                ActionListOrientation::Horizontal => (A11yRole::Region, A11yRole::Button),
            };
            let mut cflags = A11yStateFlags::default();
            if self.focused {
                cflags = cflags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                container_role,
                bounds,
                cflags,
                A11yLivePoliteness::Off,
                &self.label,
                "",
                "",
            );
            for (idx, (item, r)) in self.items.iter().zip(rects.iter().copied()).enumerate() {
                if item.id == 0 {
                    continue;
                }
                let mut flags = A11yStateFlags::default();
                if item.disabled {
                    flags = flags.with(A11yStateFlags::DISABLED);
                }
                if u32::try_from(idx).is_ok_and(|u| self.selection.contains(u)) {
                    flags = flags.with(A11yStateFlags::SELECTED);
                }
                if self.focused && active == Some(idx) {
                    flags = flags.with(A11yStateFlags::FOCUSED);
                }
                let desc = item.detail.as_deref().unwrap_or("");
                let _ = aria.push_node(
                    item.id,
                    Some(self.widget_id.0),
                    child_role,
                    r,
                    flags,
                    A11yLivePoliteness::Off,
                    &item.label,
                    "",
                    desc,
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for ActionList {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        match self.orientation {
            ActionListOrientation::Vertical => A11yRole::ListBox,
            ActionListOrientation::Horizontal => A11yRole::Region,
        }
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::SurfaceProfile;

    #[test]
    fn action_list_caps_items_and_labels_and_handles_large_bounds() {
        // Miri sanitizes long labels too slowly. There, both inputs only just exceed
        // their caps, and only the first item has the long label and detail.
        let (emoji, excess) = if cfg!(miri) {
            (MAX_ACTION_LABEL_BYTES / 4, 1)
        } else {
            (MAX_ACTION_LABEL_BYTES, 64)
        };
        let huge_label = format!("a{}", "😀".repeat(emoji));
        assert!(huge_label.len() > MAX_ACTION_LABEL_BYTES);
        let many: Vec<ActionItem> = (0..MAX_ACTION_LIST_ITEMS + excess)
            .map(|i| {
                let id = i as u64 + 1;
                if cfg!(miri) && i > 0 {
                    ActionItem::new(id, "a")
                } else {
                    ActionItem::new(id, &huge_label).with_detail(&huge_label)
                }
            })
            .collect();
        let list = ActionList::new(
            WidgetId(20),
            &huge_label,
            many,
            ActionListOrientation::Vertical,
        );
        assert_eq!(list.items().len(), MAX_ACTION_LIST_ITEMS);
        assert!(list.a11y_label().len() <= MAX_ACTION_LABEL_BYTES);
        assert_eq!(list.a11y_label().len() % 4, 1);
        assert!(list.items()[0].label.len() <= MAX_ACTION_LABEL_BYTES);

        let two = ActionList::new(
            WidgetId(21),
            "Two",
            vec![ActionItem::new(1, "A"), ActionItem::new(2, "B")],
            ActionListOrientation::Vertical,
        );
        let metrics =
            SurfaceMetrics::for_profile(SurfaceProfile::Desktop, pn_sbc::SbcThemeId::PrangriDark);
        let rects = two.item_rects(Rect::new(0, 0, u32::MAX, u32::MAX), &metrics);
        assert_eq!(rects.len(), 2);
        assert!(rects[1].y > rects[0].y);
    }

    #[test]
    fn matching_indices_uses_unicode_folding_and_reuses_out_buffer() {
        let list = ActionList::new(
            WidgetId(21),
            "Actions",
            vec![
                ActionItem::new(1, "Café Menu"),
                ActionItem::new(2, "Open").with_detail("Straße map"),
                ActionItem::new(3, "Close ﬁle"),
            ],
            ActionListOrientation::Vertical,
        );
        let mut hits = Vec::with_capacity(4);
        list.matching_indices("cafe", &mut hits);
        assert_eq!(hits, vec![0]);
        list.matching_indices("strasse", &mut hits);
        assert_eq!(hits, vec![1]);
        list.matching_indices("file", &mut hits);
        assert_eq!(hits, vec![2]);
        list.matching_indices("nomatch", &mut hits);
        assert!(hits.is_empty());
    }

    #[test]
    fn button_bar_pointer_down_requires_focus_and_primary_button_and_skips_disabled() {
        let id = WidgetId(30);
        let mut bar = ButtonBar::new(
            id,
            "Hello",
            vec![
                ActionItem::new(1, "Disabled").with_disabled(true),
                ActionItem::new(2, "Run"),
            ],
            ActionListOrientation::Horizontal,
        );
        let primary = WidgetEvent::PointerDown {
            x: 12,
            y: 12,
            button: PointerButton::Primary,
            now_ms: 10,
        };
        assert_eq!(bar.handle_event(&primary), WidgetAction::None);

        assert_eq!(
            bar.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) }),
            WidgetAction::Redraw
        );
        assert_eq!(
            bar.handle_event(&WidgetEvent::PointerDown {
                x: 12,
                y: 12,
                button: PointerButton::Secondary,
                now_ms: 11,
            }),
            WidgetAction::None
        );
        assert_eq!(
            bar.handle_event(&WidgetEvent::PointerDown {
                x: 12,
                y: 12,
                button: PointerButton::Middle,
                now_ms: 12,
            }),
            WidgetAction::None
        );
        assert_eq!(
            bar.handle_event(&primary),
            WidgetAction::Activated {
                widget_id: id,
                item_index: 1,
            }
        );
        assert!(bar.selection().contains(1));

        let mut disabled_bar = ButtonBar::new(
            WidgetId(31),
            "Locked",
            vec![ActionItem::new(1, "Off").with_disabled(true)],
            ActionListOrientation::Horizontal,
        );
        assert_eq!(
            disabled_bar.handle_event(&WidgetEvent::FocusChanged {
                focused: Some(WidgetId(31)),
            }),
            WidgetAction::Redraw
        );
        assert_eq!(disabled_bar.handle_event(&primary), WidgetAction::None);
    }

    #[test]
    fn button_bar_handle_pointer_down_in_hits_and_activates_enabled_item() {
        let id = WidgetId(32);
        let mut bar = ButtonBar::new(
            id,
            "Actions",
            vec![
                ActionItem::new(1, "One"),
                ActionItem::new(2, "Two"),
                ActionItem::new(3, "Three").with_disabled(true),
            ],
            ActionListOrientation::Horizontal,
        );
        let bounds = Rect::new(10, 20, 300, 40);
        let metrics =
            SurfaceMetrics::for_profile(SurfaceProfile::Desktop, pn_sbc::SbcThemeId::PrangriDark);
        assert!(!bar.is_focused());
        assert_eq!(
            bar.handle_pointer_down_in(160, 30, PointerButton::Secondary, bounds, &metrics),
            WidgetAction::None
        );
        assert_eq!(
            bar.handle_pointer_down_in(0, 0, PointerButton::Primary, bounds, &metrics),
            WidgetAction::None
        );
        assert_eq!(
            bar.handle_pointer_down_in(260, 30, PointerButton::Primary, bounds, &metrics),
            WidgetAction::None
        );
        assert!(!bar.is_focused());

        assert_eq!(
            bar.handle_pointer_down_in(160, 30, PointerButton::Primary, bounds, &metrics),
            WidgetAction::Activated {
                widget_id: id,
                item_index: 1,
            }
        );
        assert!(bar.is_focused());
        assert_eq!(bar.active_index(), Some(1));
    }

    #[test]
    fn button_bar_focus_then_pointer_down_emits_activated() {
        let id = WidgetId(77);
        let mut bar = ButtonBar::new(
            id,
            "Hello",
            vec![ActionItem::new(1, "Hello")],
            ActionListOrientation::Horizontal,
        );
        assert_eq!(
            bar.handle_event(&WidgetEvent::PointerDown {
                x: 16,
                y: 16,
                button: PointerButton::Primary,
                now_ms: 5,
            }),
            WidgetAction::None
        );
        assert_eq!(
            bar.handle_event(&WidgetEvent::FocusChanged { focused: Some(id) }),
            WidgetAction::Redraw
        );
        assert!(bar.is_focused());
        assert_eq!(
            bar.handle_event(&WidgetEvent::PointerDown {
                x: 16,
                y: 16,
                button: PointerButton::Primary,
                now_ms: 10,
            }),
            WidgetAction::Activated {
                widget_id: id,
                item_index: 0,
            }
        );
        assert_eq!(
            bar.handle_event(&WidgetEvent::PointerDown {
                x: 16,
                y: 16,
                button: PointerButton::Secondary,
                now_ms: 12,
            }),
            WidgetAction::None
        );
    }
}
