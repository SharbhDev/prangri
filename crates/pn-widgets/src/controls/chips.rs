//! Selectable and removable [`ChipGroup`] control (`ADR-0010`, `M3B` Batch 3).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, RovingFocus, WidgetAction};

/// Hard upper bound on chips retained inside one [`ChipGroup`].
pub const MAX_CHIPS: usize = 64;

/// Hard upper bound on UTF-8 bytes retained for one chip label.
pub const MAX_CHIP_LABEL_BYTES: usize = 128;

fn sanitize_chip_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_CHIP_LABEL_BYTES {
        let mut end = MAX_CHIP_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// One toggleable or removable chip inside a [`ChipGroup`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChipItem {
    pub id: u64,
    pub label: String,
    pub selected: bool,
    pub removable: bool,
    pub disabled: bool,
}

impl ChipItem {
    /// Creates a sanitized enabled [`ChipItem`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: sanitize_chip_text(&label.into()),
            selected: false,
            removable: false,
            disabled: false,
        }
    }

    /// Marks this chip initially selected.
    #[must_use]
    pub const fn with_selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Allows keyboard `Backspace` removal when enabled.
    #[must_use]
    pub const fn with_removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// Marks this chip disabled so focus, toggle, and removal skip it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn format_marker(&self) -> String {
        let prefix = if self.disabled {
            "[-"
        } else if self.selected {
            "[*"
        } else {
            "[ "
        };
        if self.label.is_empty() {
            if self.removable && !self.disabled {
                format!("{prefix} x]")
            } else {
                format!("{prefix}]")
            }
        } else if self.removable && !self.disabled {
            format!("{prefix} {} x]", self.label)
        } else {
            format!("{prefix} {}]", self.label)
        }
    }
}

/// Keyboard-roving horizontal chip group (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChipGroup {
    widget_id: WidgetId,
    label: String,
    chips: Vec<ChipItem>,
    multi_select: bool,
    focus: RovingFocus,
    focused: bool,
}

impl ChipGroup {
    /// Creates a [`ChipGroup`] capped at `MAX_CHIPS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut chips: Vec<ChipItem>,
        multi_select: bool,
    ) -> Self {
        chips.truncate(MAX_CHIPS);
        for chip in &mut chips {
            chip.label = sanitize_chip_text(&chip.label);
        }
        let mut group = Self {
            widget_id,
            label: sanitize_chip_text(&label.into()),
            focus: RovingFocus::new(chips.len()),
            chips,
            multi_select,
            focused: false,
        };
        group.focus_first_enabled();
        group
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows retained chips.
    #[must_use]
    pub fn chips(&self) -> &[ChipItem] {
        &self.chips
    }

    /// Returns the active enabled chip index, if any.
    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        let idx = self.focus.index();
        self.chips.get(idx).filter(|c| !c.disabled).map(|_| idx)
    }

    /// Reports whether this chip group owns focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Toggles selection for `index`, clearing siblings when `!multi_select`.
    pub fn toggle_chip(&mut self, index: usize) -> WidgetAction {
        let Some(target) = self.chips.get(index) else {
            return WidgetAction::None;
        };
        if target.disabled {
            return WidgetAction::None;
        }
        let next = !target.selected;
        if next && !self.multi_select {
            for (i, chip) in self.chips.iter_mut().enumerate() {
                if i != index {
                    chip.selected = false;
                }
            }
        }
        if let Some(chip) = self.chips.get_mut(index) {
            chip.selected = next;
        }
        WidgetAction::Activated {
            widget_id: self.widget_id,
            item_index: index,
        }
    }

    /// Removes the active chip when enabled and marked `removable`.
    pub fn remove_active(&mut self) -> bool {
        let Some(idx) = self.active_index() else {
            return false;
        };
        if !self
            .chips
            .get(idx)
            .is_some_and(|c| c.removable && !c.disabled)
        {
            return false;
        }
        let _ = self.chips.remove(idx);
        self.focus.set_len(self.chips.len());
        if self.active_index().is_none() {
            let _ = self.focus_first_enabled();
        }
        true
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
        if !self.focused || self.chips.is_empty() {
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
                    self.toggle_chip(idx)
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Backspace => {
                if self.remove_active() {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            _ => WidgetAction::None,
        }
    }

    fn focus_first_enabled(&mut self) -> bool {
        let Some(first) = self.chips.iter().position(|c| !c.disabled) else {
            return false;
        };
        self.focus.move_home();
        for _ in 0..first {
            let _ = self.focus.move_next();
        }
        true
    }

    fn focus_last_enabled(&mut self) -> bool {
        let Some(last) = self.chips.iter().rposition(|c| !c.disabled) else {
            return false;
        };
        self.focus.move_home();
        for _ in 0..last {
            let _ = self.focus.move_next();
        }
        true
    }

    fn move_enabled(&mut self, forward: bool) -> bool {
        let len = self.chips.len();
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
            if self.chips.get(next).is_some_and(|c| !c.disabled) {
                return next != start || !self.chips[start].disabled;
            }
        }
        false
    }

    /// Emits bounded horizontal chip rects, hit entry, and ARIA (`0` Band 2 ops).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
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
        let row_h = cell_h.min(bounds.height);
        let mut drawn = Vec::new();

        for (idx, chip) in self.chips.iter().enumerate() {
            if cursor_x >= right_edge {
                break;
            }
            let text = chip.format_marker();
            let desired_w = (text.chars().count() as u32)
                .saturating_mul(cell_w)
                .saturating_add(4);
            let avail_i32 = right_edge.saturating_sub(cursor_x);
            if avail_i32 <= 0 {
                break;
            }
            let avail_w = avail_i32 as u32;
            if avail_w < cell_w {
                break;
            }
            let chip_w = desired_w.min(avail_w);
            let rect = Rect::new(cursor_x, bounds.y, chip_w, row_h);
            let is_active = active == Some(idx);
            let cbg = if chip.selected && !chip.disabled {
                tokens.selection_bg
            } else {
                bg
            };
            let cfg = if chip.disabled {
                tokens.disabled_fg
            } else if chip.selected {
                tokens.selection_fg
            } else if self.focused && is_active {
                tokens.focus_ring
            } else {
                tokens.status_info
            };

            ctx.push_chrome_op(DisplayOp::FillRect {
                rect,
                color_argb: cbg,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
                border_width_px: 0,
                border_argb: 0,
            })?;
            if self.focused && is_active && !chip.disabled {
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
            let slab_w = chip_w.saturating_sub(2);
            if slab_w > 0 {
                let cols = (slab_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(rect.x.saturating_add(1), rect.y, slab_w, row_h),
                    cols,
                    1,
                    cfg,
                    cbg,
                    &text,
                )?;
            }
            drawn.push((chip, rect, is_active));
            cursor_x = cursor_x
                .saturating_add(i32::try_from(chip_w.saturating_add(4)).unwrap_or(i32::MAX));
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
                A11yRole::Region,
                bounds,
                cflags,
                A11yLivePoliteness::Off,
                &self.label,
                "",
                "",
            );
            for (chip, rect, is_active) in drawn {
                if chip.id == 0 {
                    continue;
                }
                let mut flags = A11yStateFlags::default();
                if chip.selected {
                    flags = flags.with(A11yStateFlags::PRESSED);
                }
                if chip.disabled {
                    flags = flags.with(A11yStateFlags::DISABLED);
                }
                if self.focused && is_active {
                    flags = flags.with(A11yStateFlags::FOCUSED);
                }
                let _ = aria.push_node(
                    chip.id,
                    Some(self.widget_id.0),
                    A11yRole::Button,
                    rect,
                    flags,
                    A11yLivePoliteness::Off,
                    &chip.label,
                    "",
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for ChipGroup {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Region
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
