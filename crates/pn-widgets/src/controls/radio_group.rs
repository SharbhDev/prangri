//! Mutually exclusive [`RadioGroup`] control (`ADR-0010`, `M3B` Batch 4).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, RovingFocus, WidgetAction};

/// Hard upper bound on options retained inside one [`RadioGroup`].
pub const MAX_RADIO_OPTIONS: usize = 32;

/// Hard upper bound on UTF-8 bytes retained for radio labels.
pub const MAX_RADIO_LABEL_BYTES: usize = 256;

fn sanitize_radio_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_RADIO_LABEL_BYTES {
        let mut end = MAX_RADIO_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Layout orientation for a [`RadioGroup`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RadioOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// One mutually exclusive choice inside a [`RadioGroup`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadioOption {
    pub id: u64,
    pub label: String,
    pub disabled: bool,
}

impl RadioOption {
    /// Creates a sanitized enabled [`RadioOption`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: sanitize_radio_text(&label.into()),
            disabled: false,
        }
    }

    /// Marks this option disabled so keyboard roving and selection skip it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn format_marker(&self, selected: bool) -> String {
        let mark = if self.disabled {
            "(-)"
        } else if selected {
            "(o)"
        } else {
            "( )"
        };
        if self.label.is_empty() {
            mark.to_owned()
        } else {
            format!("{mark} {}", self.label)
        }
    }
}

/// Keyboard-roving mutually exclusive radio group (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadioGroup {
    widget_id: WidgetId,
    label: String,
    options: Vec<RadioOption>,
    orientation: RadioOrientation,
    selected_index: Option<usize>,
    focus: RovingFocus,
    focused: bool,
}

impl RadioGroup {
    /// Creates a [`RadioGroup`] capped at `MAX_RADIO_OPTIONS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut options: Vec<RadioOption>,
        orientation: RadioOrientation,
    ) -> Self {
        options.truncate(MAX_RADIO_OPTIONS);
        for opt in &mut options {
            opt.label = sanitize_radio_text(&opt.label);
        }
        let mut group = Self {
            widget_id,
            label: sanitize_radio_text(&label.into()),
            focus: RovingFocus::new(options.len()),
            options,
            orientation,
            selected_index: None,
            focused: false,
        };
        let _ = group.focus_first_enabled();
        group
    }

    /// Selects `index` initially when it exists and is enabled.
    #[must_use]
    pub fn with_selected(mut self, index: usize) -> Self {
        if self.options.get(index).is_some_and(|o| !o.disabled) {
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

    /// Borrows retained options.
    #[must_use]
    pub fn options(&self) -> &[RadioOption] {
        &self.options
    }

    /// Returns the selected option index, if any.
    #[must_use]
    pub const fn selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    /// Returns the focused enabled option index, if any.
    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        let idx = self.focus.index();
        self.options.get(idx).filter(|o| !o.disabled).map(|_| idx)
    }

    /// Selects an enabled option index and returns `WidgetAction::Activated`.
    pub fn select(&mut self, index: usize) -> WidgetAction {
        if !self.options.get(index).is_some_and(|o| !o.disabled) {
            return WidgetAction::None;
        }
        self.selected_index = Some(index);
        self.focus.move_home();
        for _ in 0..index {
            let _ = self.focus.move_next();
        }
        WidgetAction::Activated {
            widget_id: self.widget_id,
            item_index: index,
        }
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
        if !self.focused || self.options.is_empty() {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        match key {
            WidgetKey::Down | WidgetKey::Right => {
                if self.move_enabled(true) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Up | WidgetKey::Left => {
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
                    self.select(idx)
                } else {
                    WidgetAction::None
                }
            }
            _ => WidgetAction::None,
        }
    }

    fn focus_first_enabled(&mut self) -> bool {
        let Some(first) = self.options.iter().position(|o| !o.disabled) else {
            return false;
        };
        self.focus.move_home();
        for _ in 0..first {
            let _ = self.focus.move_next();
        }
        true
    }

    fn focus_last_enabled(&mut self) -> bool {
        let Some(last) = self.options.iter().rposition(|o| !o.disabled) else {
            return false;
        };
        self.focus.move_home();
        for _ in 0..last {
            let _ = self.focus.move_next();
        }
        true
    }

    fn move_enabled(&mut self, forward: bool) -> bool {
        let len = self.options.len();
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
            if self.options.get(next).is_some_and(|o| !o.disabled) {
                return next != start || !self.options[start].disabled;
            }
        }
        false
    }

    /// Emits vertical or horizontal radio choices with `ListBox` + `Option` ARIA (`0` Band 2).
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

        let mut drawn = Vec::new();
        match self.orientation {
            RadioOrientation::Vertical => {
                let row_h = cell_h.min(bounds.height);
                let bottom = bounds
                    .y
                    .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
                let mut cursor_y = bounds.y;
                let inner_w = bounds.width.saturating_sub(4);
                for (idx, opt) in self.options.iter().enumerate() {
                    if row_h == 0
                        || cursor_y.saturating_add(i32::try_from(row_h).unwrap_or(i32::MAX))
                            > bottom
                    {
                        break;
                    }
                    let is_selected = self.selected_index == Some(idx);
                    let is_active = active == Some(idx);
                    let rbg = if is_selected && !opt.disabled {
                        tokens.selection_bg
                    } else {
                        bg
                    };
                    let rfg = if opt.disabled {
                        tokens.disabled_fg
                    } else if is_selected {
                        tokens.selection_fg
                    } else if self.focused && is_active {
                        tokens.focus_ring
                    } else {
                        tokens.status_info
                    };
                    let rect = Rect::new(bounds.x, cursor_y, bounds.width, row_h);
                    ctx.push_chrome_op(DisplayOp::FillRect {
                        rect,
                        color_argb: rbg,
                        radius_px: 0,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                    if self.focused && is_active && !opt.disabled {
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
                    if inner_w > 0 {
                        let text = opt.format_marker(is_selected);
                        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                        let _ = ctx.push_glyph_slab_text(
                            Rect::new(rect.x.saturating_add(2), rect.y, inner_w, row_h),
                            cols,
                            1,
                            rfg,
                            rbg,
                            &text,
                        )?;
                    }
                    drawn.push((opt, rect, is_selected, is_active));
                    cursor_y = cursor_y.saturating_add(i32::try_from(row_h).unwrap_or(i32::MAX));
                }
            }
            RadioOrientation::Horizontal => {
                let row_h = cell_h.min(bounds.height);
                let right_edge = bounds
                    .x
                    .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX));
                let mut cursor_x = bounds.x.saturating_add(2);
                for (idx, opt) in self.options.iter().enumerate() {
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
                    let text = opt.format_marker(is_selected);
                    let desired_w = (text.chars().count() as u32)
                        .saturating_mul(cell_w)
                        .saturating_add(4);
                    let item_w = desired_w.min(avail_w);
                    let rect = Rect::new(cursor_x, bounds.y, item_w, row_h);
                    let rbg = if is_selected && !opt.disabled {
                        tokens.selection_bg
                    } else {
                        bg
                    };
                    let rfg = if opt.disabled {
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
                        color_argb: rbg,
                        radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                    let slab_w = item_w.saturating_sub(2);
                    if slab_w > 0 && row_h > 0 {
                        let cols = (slab_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                        let _ = ctx.push_glyph_slab_text(
                            Rect::new(rect.x.saturating_add(1), rect.y, slab_w, row_h),
                            cols,
                            1,
                            rfg,
                            rbg,
                            &text,
                        )?;
                    }
                    drawn.push((opt, rect, is_selected, is_active));
                    cursor_x = cursor_x.saturating_add(
                        i32::try_from(item_w.saturating_add(4)).unwrap_or(i32::MAX),
                    );
                }
            }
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
                A11yRole::ListBox,
                bounds,
                cflags,
                A11yLivePoliteness::Off,
                &self.label,
                "",
                "",
            );
            for (opt, rect, is_selected, is_active) in drawn {
                if opt.id == 0 {
                    continue;
                }
                let mut flags = A11yStateFlags::default();
                if is_selected {
                    flags = flags.with(A11yStateFlags::SELECTED);
                }
                if opt.disabled {
                    flags = flags.with(A11yStateFlags::DISABLED);
                }
                if self.focused && is_active {
                    flags = flags.with(A11yStateFlags::FOCUSED);
                }
                let _ = aria.push_node(
                    opt.id,
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    rect,
                    flags,
                    A11yLivePoliteness::Off,
                    &opt.label,
                    "",
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for RadioGroup {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::ListBox
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
