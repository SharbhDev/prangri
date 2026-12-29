//! Single-choice dropdown [`SelectControl`] with fail-closed seal suppression (`ADR-0010`, `M3B`).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::controls::ActionItem;
use crate::primitives::{
    PaintContext, RovingFocus, SurfaceMetrics, WidgetAction, synthetic_aria_child_id,
};

/// Hard upper bound on options retained inside one [`SelectControl`].
pub const MAX_SELECT_OPTIONS: usize = 256;

/// Hard upper bound on UTF-8 bytes retained for select labels and placeholders.
pub const MAX_SELECT_LABEL_BYTES: usize = 512;

/// Maximum visible rows painted inside the open dropdown popup before clipping.
const MAX_VISIBLE_POPUP_ROWS: usize = 8;

fn sanitize_select_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_SELECT_LABEL_BYTES {
        let mut end = MAX_SELECT_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

fn sanitize_option(mut item: ActionItem) -> ActionItem {
    item.label = sanitize_select_text(&item.label);
    item.detail = item.detail.map(|d| sanitize_select_text(&d));
    item
}

const fn redraw_if(changed: bool) -> WidgetAction {
    if changed {
        WidgetAction::Redraw
    } else {
        WidgetAction::None
    }
}

/// Accessible single-choice dropdown control (`0` Band 2 ops).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectControl {
    widget_id: WidgetId,
    label: String,
    placeholder: String,
    options: Vec<ActionItem>,
    selected_index: Option<usize>,
    focus: RovingFocus,
    open: bool,
    disabled: bool,
    focused: bool,
}

impl SelectControl {
    /// Creates a [`SelectControl`] capped at `MAX_SELECT_OPTIONS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        placeholder: impl Into<String>,
        options: Vec<ActionItem>,
    ) -> Self {
        let cleaned_opts: Vec<ActionItem> = options
            .into_iter()
            .take(MAX_SELECT_OPTIONS)
            .map(sanitize_option)
            .collect();
        let mut ctrl = Self {
            widget_id,
            label: sanitize_select_text(&label.into()),
            placeholder: sanitize_select_text(&placeholder.into()),
            focus: RovingFocus::new(cleaned_opts.len()),
            options: cleaned_opts,
            selected_index: None,
            open: false,
            disabled: false,
            focused: false,
        };
        ctrl.focus_first_enabled();
        ctrl
    }

    /// Pre-selects an option index when in range and enabled.
    #[must_use]
    pub fn with_selected(mut self, index: usize) -> Self {
        if self.options.get(index).is_some_and(|i| !i.disabled) {
            self.selected_index = Some(index);
            self.move_focus_to(index);
        }
        self
    }

    /// Marks this control disabled.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        if disabled {
            self.open = false;
        }
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns the sanitized control label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows configured options.
    #[must_use]
    pub fn options(&self) -> &[ActionItem] {
        &self.options
    }

    /// Returns the committed option index, if any.
    #[must_use]
    pub const fn selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    /// Returns the committed option reference, if any.
    #[must_use]
    pub fn selected_item(&self) -> Option<&ActionItem> {
        self.selected_index.and_then(|idx| self.options.get(idx))
    }

    /// Returns the roving active option index when an enabled option exists.
    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        let idx = self.focus.index();
        self.options.get(idx).filter(|i| !i.disabled).map(|_| idx)
    }

    /// Reports whether the popup list is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Reports whether this control owns focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Reports whether this control is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Opens the popup when enabled and an enabled option exists.
    pub fn open(&mut self) -> bool {
        if self.disabled || self.active_index().is_none() {
            return false;
        }
        let changed = !self.open;
        self.open = true;
        if let Some(sel) = self.selected_index {
            self.move_focus_to(sel);
        }
        changed
    }

    /// Closes the popup.
    pub fn close(&mut self) -> bool {
        let changed = self.open;
        self.open = false;
        changed
    }

    /// Sets the selected option index.
    pub fn set_selected(&mut self, index: Option<usize>) {
        match index {
            Some(idx) if self.options.get(idx).is_some_and(|i| !i.disabled) => {
                self.selected_index = Some(idx);
                self.move_focus_to(idx);
            }
            None => self.selected_index = None,
            _ => {}
        }
    }

    /// Updates focus ownership (closes popup when losing focus).
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        if !focused {
            self.open = false;
        }
    }

    /// Computes the trigger row rect within `bounds`.
    #[must_use]
    pub fn trigger_rect(&self, bounds: Rect, metrics: &SurfaceMetrics) -> Rect {
        let row_h = u32::from(metrics.min_target_pt.max(metrics.cell_h)).min(bounds.height.max(1));
        Rect::new(bounds.x, bounds.y, bounds.width, row_h)
    }

    /// Computes the popup list rect below the trigger within `bounds`.
    #[must_use]
    pub fn popup_rect(&self, bounds: Rect, metrics: &SurfaceMetrics) -> Rect {
        let trigger = self.trigger_rect(bounds, metrics);
        let row_h = u32::from(metrics.cell_h.max(1));
        let count = u32::try_from(self.options.len().min(MAX_VISIBLE_POPUP_ROWS)).unwrap_or(0);
        let avail_h = bounds.height.saturating_sub(trigger.height);
        let popup_h = count.saturating_mul(row_h).min(avail_h);
        let y = trigger
            .y
            .saturating_add(i32::try_from(trigger.height).unwrap_or(i32::MAX));
        Rect::new(bounds.x, y, bounds.width, popup_h)
    }

    /// Handles normalized keyboard and focus events.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if let WidgetEvent::FocusChanged { focused } = event {
            let now_focused = *focused == Some(self.widget_id);
            let was_open = self.open;
            let changed = self.focused != now_focused || (!now_focused && was_open);
            self.focused = now_focused;
            if !now_focused {
                self.open = false;
            }
            return if changed {
                WidgetAction::Redraw
            } else {
                WidgetAction::None
            };
        }
        if !self.focused || self.disabled {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        if !self.open {
            return match key {
                WidgetKey::Enter | WidgetKey::Char(' ') | WidgetKey::Down | WidgetKey::Up => {
                    if self.open() {
                        WidgetAction::Redraw
                    } else {
                        WidgetAction::None
                    }
                }
                _ => WidgetAction::None,
            };
        }
        match key {
            WidgetKey::Escape => {
                self.open = false;
                WidgetAction::Redraw
            }
            WidgetKey::Down => {
                let moved = self.move_enabled(true);
                redraw_if(moved)
            }
            WidgetKey::Up => {
                let moved = self.move_enabled(false);
                redraw_if(moved)
            }
            WidgetKey::Home => {
                let moved = self.focus_first_enabled();
                redraw_if(moved)
            }
            WidgetKey::End => {
                let moved = self.focus_last_enabled();
                redraw_if(moved)
            }
            WidgetKey::Enter | WidgetKey::Char(' ') => {
                if let Some(idx) = self.active_index() {
                    self.selected_index = Some(idx);
                    self.open = false;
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

    fn move_focus_to(&mut self, index: usize) {
        self.focus.move_home();
        for _ in 0..index {
            let _ = self.focus.move_next();
        }
    }

    fn focus_first_enabled(&mut self) -> bool {
        let Some(first) = self.options.iter().position(|i| !i.disabled) else {
            return false;
        };
        self.move_focus_to(first);
        true
    }

    fn focus_last_enabled(&mut self) -> bool {
        let Some(last) = self.options.iter().rposition(|i| !i.disabled) else {
            return false;
        };
        self.move_focus_to(last);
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
            if self.options.get(next).is_some_and(|i| !i.disabled) {
                return next != start || !self.options[start].disabled;
            }
        }
        false
    }

    /// Emits trigger and fail-closed popup (`0` Band 2 ops; suppressed when safety-sealed).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let trigger = self.trigger_rect(bounds, &render.metrics);
        let sealed = ctx.is_safety_sealed();
        let show_popup = self.open && !self.disabled && !sealed;
        let value_text = self
            .selected_item()
            .map_or(self.placeholder.as_str(), |i| i.label.as_str());
        let inner_w = trigger.width.saturating_sub(4);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;

        if !sealed {
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: trigger,
                color_argb: bg,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
                border_width_px: 0,
                border_argb: 0,
            })?;
            if self.focused && !self.disabled {
                let y1 = trigger
                    .y
                    .saturating_add(i32::try_from(trigger.height).unwrap_or(i32::MAX));
                let x1 = trigger
                    .x
                    .saturating_add(i32::try_from(trigger.width).unwrap_or(i32::MAX));
                ctx.push_chrome_op(DisplayOp::HairlineRule {
                    x0: trigger.x,
                    y0: y1,
                    x1,
                    y1,
                    color_argb: tokens.focus_ring,
                })?;
            }

            let arrow = if show_popup { "[^]" } else { "[v]" };
            let trigger_text = format!("{arrow} {value_text}");
            let trigger_fg = if self.disabled {
                tokens.disabled_fg
            } else if self.focused {
                tokens.focus_ring
            } else {
                tokens.status_info
            };
            let pad_y = trigger.height.saturating_sub(cell_h) / 2;
            let text_rect = Rect::new(
                trigger.x.saturating_add(2),
                trigger
                    .y
                    .saturating_add(i32::try_from(pad_y).unwrap_or(i32::MAX)),
                inner_w,
                cell_h.min(trigger.height),
            );
            let _ = ctx.push_glyph_slab_text(text_rect, cols, 1, trigger_fg, bg, &trigger_text)?;
            let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, trigger);
        }

        let popup = if show_popup {
            let p = self.popup_rect(bounds, &render.metrics);
            if p.height > 0 {
                if !render.flatten_shadows() {
                    ctx.push_chrome_op(DisplayOp::ShadowRect {
                        rect: p,
                        spread_px: 1,
                        blur_px: 4,
                        radius_px: 0,
                        color_argb: 0x6600_0000,
                    })?;
                }
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: p,
                    color_argb: bg,
                    radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
                let active = self.active_index();
                let max_rows = (p.height / cell_h)
                    .min(u32::try_from(MAX_VISIBLE_POPUP_ROWS).unwrap_or(8))
                    as usize;
                let mut rows_drawn = Vec::with_capacity(max_rows);
                for (idx, item) in self.options.iter().take(max_rows).enumerate() {
                    let ry = p.y.saturating_add(
                        i32::try_from(u32::try_from(idx).unwrap_or(0).saturating_mul(cell_h))
                            .unwrap_or(i32::MAX),
                    );
                    let r = Rect::new(p.x, ry, p.width, cell_h);
                    let is_active = active == Some(idx);
                    let is_sel = self.selected_index == Some(idx);
                    let rbg = if is_active && !item.disabled {
                        tokens.selection_bg
                    } else {
                        bg
                    };
                    let rfg = if item.disabled {
                        tokens.disabled_fg
                    } else if is_active {
                        tokens.selection_fg
                    } else if is_sel {
                        tokens.status_pass
                    } else {
                        tokens.status_info
                    };
                    let mark = if item.disabled {
                        "[-]"
                    } else if is_sel {
                        " * "
                    } else if is_active {
                        " > "
                    } else {
                        "   "
                    };
                    ctx.push_chrome_op(DisplayOp::FillRect {
                        rect: r,
                        color_argb: rbg,
                        radius_px: 0,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                    let row_text = format!("{mark} {}", item.label);
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(
                            r.x.saturating_add(2),
                            r.y,
                            r.width.saturating_sub(4),
                            r.height,
                        ),
                        cols,
                        1,
                        rfg,
                        rbg,
                        &row_text,
                    )?;
                    rows_drawn.push((idx, item, r, is_sel));
                }
                let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, p);
                Some((p, rows_drawn))
            } else {
                None
            }
        } else {
            None
        };

        if let Some(aria) = ctx.aria_mut() {
            let mut tflags = A11yStateFlags::default();
            if show_popup {
                tflags = tflags.with(A11yStateFlags::EXPANDED);
            }
            if self.focused {
                tflags = tflags.with(A11yStateFlags::FOCUSED);
            }
            if self.disabled {
                tflags = tflags.with(A11yStateFlags::DISABLED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Button,
                trigger,
                tflags,
                A11yLivePoliteness::Off,
                &self.label,
                value_text,
                "",
            );
            if let Some((p_rect, rows)) = popup {
                let list_id = synthetic_aria_child_id(self.widget_id.0, 1);
                let _ = aria.push_node(
                    list_id,
                    Some(self.widget_id.0),
                    A11yRole::ListBox,
                    p_rect,
                    A11yStateFlags::default(),
                    A11yLivePoliteness::Off,
                    &self.label,
                    "",
                    "",
                );
                for (_idx, item, r, is_sel) in rows {
                    if item.id == 0 {
                        continue;
                    }
                    let mut flags = A11yStateFlags::default();
                    if is_sel {
                        flags = flags.with(A11yStateFlags::SELECTED);
                    }
                    if item.disabled {
                        flags = flags.with(A11yStateFlags::DISABLED);
                    }
                    let _ = aria.push_node(
                        item.id,
                        Some(list_id),
                        A11yRole::Option,
                        r,
                        flags,
                        A11yLivePoliteness::Off,
                        &item.label,
                        "",
                        item.detail.as_deref().unwrap_or(""),
                    );
                }
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for SelectControl {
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
