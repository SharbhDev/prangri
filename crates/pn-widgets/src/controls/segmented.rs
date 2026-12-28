//! Horizontal [`SegmentedControl`] mode switcher (`ADR-0010`, `M3B` Batch 5).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, RovingFocus, WidgetAction};

/// Hard upper bound on segments retained inside one [`SegmentedControl`].
pub const MAX_SEGMENTS: usize = 12;

/// Hard upper bound on UTF-8 bytes retained for one segment label.
pub const MAX_SEGMENT_LABEL_BYTES: usize = 64;

fn sanitize_seg_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_SEGMENT_LABEL_BYTES {
        let mut end = MAX_SEGMENT_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// One selectable option inside a [`SegmentedControl`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentItem {
    pub id: u64,
    pub label: String,
    pub disabled: bool,
}

impl SegmentItem {
    /// Creates a sanitized enabled [`SegmentItem`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: sanitize_seg_text(&label.into()),
            disabled: false,
        }
    }

    /// Marks this segment disabled.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn format_marker(&self, selected: bool) -> String {
        if self.disabled {
            if self.label.is_empty() {
                "[-]".to_owned()
            } else {
                format!("[-] {}", self.label)
            }
        } else if selected {
            if self.label.is_empty() {
                "[*]".to_owned()
            } else {
                format!("[*{}*]", self.label)
            }
        } else {
            self.label.clone()
        }
    }
}

/// Compact horizontal mode switcher (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentedControl {
    widget_id: WidgetId,
    label: String,
    items: Vec<SegmentItem>,
    selected_index: Option<usize>,
    focus: RovingFocus,
    focused: bool,
}

impl SegmentedControl {
    /// Creates a [`SegmentedControl`] capped at `MAX_SEGMENTS`.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, mut items: Vec<SegmentItem>) -> Self {
        items.truncate(MAX_SEGMENTS);
        for item in &mut items {
            item.label = sanitize_seg_text(&item.label);
        }
        let mut ctrl = Self {
            widget_id,
            label: sanitize_seg_text(&label.into()),
            focus: RovingFocus::new(items.len()),
            items,
            selected_index: None,
            focused: false,
        };
        let _ = ctrl.focus_first_enabled();
        ctrl
    }

    /// Selects an enabled segment index initially.
    #[must_use]
    pub fn with_selected(mut self, index: usize) -> Self {
        if self.items.get(index).is_some_and(|i| !i.disabled) {
            self.selected_index = Some(index);
            self.focus.move_home();
            for _ in 0..index {
                let _ = self.focus.move_next();
            }
        }
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows retained segments.
    #[must_use]
    pub fn items(&self) -> &[SegmentItem] {
        &self.items
    }

    /// Returns the selected segment index, if any.
    #[must_use]
    pub const fn selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    /// Returns the active enabled segment index, if any.
    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        let idx = self.focus.index();
        self.items.get(idx).filter(|i| !i.disabled).map(|_| idx)
    }

    /// Handles normalized keyboard and focus events.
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
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        match key {
            WidgetKey::Right => {
                if self.move_enabled(true) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Left => {
                if self.move_enabled(false) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Home => {
                if self.focus_first_enabled() {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::End => {
                if self.focus_last_enabled() {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Enter | WidgetKey::Char(' ') => {
                if let Some(idx) = self.active_index() {
                    self.selected_index = Some(idx);
                    WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: idx,
                    }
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

    /// Emits segmented horizontal strip with `TabList` + `Tab` ARIA (`0` Band 2 ops).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let row_h = cell_h.min(bounds.height);
        let active = self.active_index();

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;

        let right_edge = bounds
            .x
            .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX));
        let mut cursor_x = bounds.x.saturating_add(2);
        let mut drawn = Vec::new();
        for (idx, item) in self.items.iter().enumerate() {
            if cursor_x >= right_edge {
                break;
            }
            let avail_i32 = right_edge.saturating_sub(cursor_x);
            if avail_i32 <= 0 {
                break;
            }
            let avail_w = avail_i32 as u32;
            if avail_w < cell_w {
                break;
            }
            let is_selected = self.selected_index == Some(idx);
            let is_active = active == Some(idx);
            let text = item.format_marker(is_selected);
            let desired_w = (text.chars().count().max(1) as u32)
                .saturating_mul(cell_w)
                .saturating_add(4);
            let seg_w = desired_w.min(avail_w);
            let rect = Rect::new(cursor_x, bounds.y, seg_w, row_h);
            let sbg = if is_selected && !item.disabled {
                tokens.selection_bg
            } else {
                bg
            };
            let sfg = if item.disabled {
                tokens.disabled_fg
            } else if is_selected {
                tokens.selection_fg
            } else if self.focused && is_active {
                tokens.focus_ring
            } else {
                tokens.status_info
            };
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect,
                color_argb: sbg,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
                border_width_px: 0,
                border_argb: 0,
            })?;
            if self.focused && is_active && !item.disabled {
                let y1 = rect
                    .y
                    .saturating_add(i32::try_from(rect.height).unwrap_or(i32::MAX));
                let x1 = rect
                    .x
                    .saturating_add(i32::try_from(rect.width).unwrap_or(i32::MAX));
                ctx.push_chrome_op(DisplayOp::HairlineRule {
                    x0: rect.x,
                    y0: y1,
                    x1,
                    y1,
                    color_argb: tokens.focus_ring,
                })?;
            }
            let slab_w = seg_w.saturating_sub(2);
            if slab_w > 0 && row_h > 0 && !text.is_empty() {
                let cols = (slab_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(rect.x.saturating_add(1), rect.y, slab_w, row_h),
                    cols,
                    1,
                    sfg,
                    sbg,
                    &text,
                )?;
            }
            drawn.push((item, rect, is_selected, is_active));
            cursor_x =
                cursor_x.saturating_add(i32::try_from(seg_w.saturating_add(4)).unwrap_or(i32::MAX));
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut cflags = A11yStateFlags::default();
            if self.focused {
                cflags = cflags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::TabList,
                bounds,
                cflags,
                A11yLivePoliteness::Off,
                &self.label,
                "",
                "",
            );
            for (item, rect, is_selected, is_active) in drawn {
                if item.id == 0 {
                    continue;
                }
                let mut flags = A11yStateFlags::default();
                if is_selected {
                    flags = flags.with(A11yStateFlags::SELECTED);
                }
                if item.disabled {
                    flags = flags.with(A11yStateFlags::DISABLED);
                }
                if self.focused && is_active {
                    flags = flags.with(A11yStateFlags::FOCUSED);
                }
                let _ = aria.push_node(
                    item.id,
                    Some(self.widget_id.0),
                    A11yRole::Tab,
                    rect,
                    flags,
                    A11yLivePoliteness::Off,
                    &item.label,
                    "",
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for SegmentedControl {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::TabList
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
