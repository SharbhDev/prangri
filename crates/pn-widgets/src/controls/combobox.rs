//! Searchable [`Combobox`] control (`ADR-0010`, `M3B` Batch 5).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, folded_contains, scrub_k_inv_12,
    strip_unsafe_ui_chars,
};

use crate::controls::ActionItem;
use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on options retained inside one [`Combobox`].
pub const MAX_COMBOBOX_OPTIONS: usize = 256;

/// Hard upper bound on UTF-8 bytes retained for combobox query/labels.
pub const MAX_COMBOBOX_QUERY_BYTES: usize = 128;

fn sanitize_combo_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_COMBOBOX_QUERY_BYTES {
        let mut end = MAX_COMBOBOX_QUERY_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Filterable single-choice combobox (`0` Band 2 ops; popup suppressed when sealed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Combobox {
    widget_id: WidgetId,
    label: String,
    placeholder: String,
    options: Vec<ActionItem>,
    query: String,
    filtered: Vec<usize>,
    selected_raw: Option<usize>,
    active_filtered: usize,
    open: bool,
    focused: bool,
}

impl Combobox {
    /// Creates a [`Combobox`] capped at `MAX_COMBOBOX_OPTIONS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        placeholder: impl Into<String>,
        mut options: Vec<ActionItem>,
    ) -> Self {
        options.truncate(MAX_COMBOBOX_OPTIONS);
        for opt in &mut options {
            opt.label = sanitize_combo_text(&opt.label);
        }
        let filtered: Vec<usize> = (0..options.len()).collect();
        let mut combo = Self {
            widget_id,
            label: sanitize_combo_text(&label.into()),
            placeholder: sanitize_combo_text(&placeholder.into()),
            options,
            query: String::new(),
            filtered,
            selected_raw: None,
            active_filtered: 0,
            open: false,
            focused: false,
        };
        let _ = combo.focus_first_enabled();
        combo
    }

    /// Selects an enabled raw option index initially.
    #[must_use]
    pub fn with_selected(mut self, raw_index: usize) -> Self {
        if self.options.get(raw_index).is_some_and(|o| !o.disabled) {
            self.selected_raw = Some(raw_index);
        }
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows current filter query.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Updates filter query using Unicode-folded matching.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = sanitize_combo_text(&query.into());
        self.refilter();
    }

    /// Reports whether the dropdown list is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Opens the dropdown list.
    pub fn open(&mut self) {
        self.open = true;
    }

    /// Closes the dropdown list.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Returns the committed raw option index, if any.
    #[must_use]
    pub const fn selected_index(&self) -> Option<usize> {
        self.selected_raw
    }

    /// Borrows raw indices matching the current query.
    #[must_use]
    pub fn filtered_indices(&self) -> &[usize] {
        &self.filtered
    }

    fn refilter(&mut self) {
        self.filtered.clear();
        for (idx, opt) in self.options.iter().enumerate() {
            if self.query.is_empty() || folded_contains(&opt.label, &self.query) {
                self.filtered.push(idx);
            }
        }
        self.active_filtered = 0;
        let _ = self.focus_first_enabled();
    }

    fn is_enabled_at_filtered(&self, f_idx: usize) -> bool {
        self.filtered
            .get(f_idx)
            .and_then(|&raw| self.options.get(raw))
            .is_some_and(|o| !o.disabled)
    }

    fn focus_first_enabled(&mut self) -> bool {
        if let Some(pos) = (0..self.filtered.len()).find(|&i| self.is_enabled_at_filtered(i)) {
            self.active_filtered = pos;
            true
        } else {
            false
        }
    }

    fn focus_last_enabled(&mut self) -> bool {
        if let Some(pos) = (0..self.filtered.len())
            .rev()
            .find(|&i| self.is_enabled_at_filtered(i))
        {
            self.active_filtered = pos;
            true
        } else {
            false
        }
    }

    fn move_enabled(&mut self, forward: bool) -> bool {
        let len = self.filtered.len();
        if len == 0 {
            return false;
        }
        let start = self.active_filtered.min(len - 1);
        for step in 1..=len {
            let cand = if forward {
                (start + step) % len
            } else {
                (start + len - (step % len)) % len
            };
            if self.is_enabled_at_filtered(cand) {
                let changed = cand != self.active_filtered;
                self.active_filtered = cand;
                return changed;
            }
        }
        false
    }

    /// Handles normalized keyboard and focus events.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if let WidgetEvent::FocusChanged { focused } = event {
            let now_focused = *focused == Some(self.widget_id);
            let changed = self.focused != now_focused || (!now_focused && self.open);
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
        if !self.focused {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        match key {
            WidgetKey::Escape => {
                if self.open {
                    self.open = false;
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Char(ch) if !ch.is_control() => {
                let mut buf = [0u8; 4];
                let cleaned = strip_unsafe_ui_chars(ch.encode_utf8(&mut buf));
                if cleaned.is_empty()
                    || self.query.len().saturating_add(cleaned.len()) > MAX_COMBOBOX_QUERY_BYTES
                {
                    return WidgetAction::None;
                }
                self.query.push_str(&cleaned);
                self.open = true;
                self.refilter();
                WidgetAction::Redraw
            }
            WidgetKey::Backspace => {
                if self.query.pop().is_some() {
                    self.refilter();
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Down => {
                let was_closed = !self.open;
                self.open = true;
                if was_closed || self.move_enabled(true) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Up => {
                let was_closed = !self.open;
                self.open = true;
                if was_closed || self.move_enabled(false) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Home => {
                self.open = true;
                if self.focus_first_enabled() {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::End => {
                self.open = true;
                if self.focus_last_enabled() {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Enter => {
                if !self.open {
                    self.open = true;
                    return WidgetAction::Redraw;
                }
                let Some(&raw) = self.filtered.get(self.active_filtered) else {
                    return WidgetAction::None;
                };
                if !self.options.get(raw).is_some_and(|o| !o.disabled) {
                    return WidgetAction::None;
                }
                self.selected_raw = Some(raw);
                self.open = false;
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: raw,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits trigger and optional dropdown (`0` Band 2 ops; popup suppressed when sealed).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let trig_h = cell_h.saturating_add(4).min(bounds.height);
        let inner_w = bounds.width.saturating_sub(4);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
        let sealed = ctx.is_safety_sealed();
        let popup_visible = self.open && !sealed;
        let safe_query = sanitize_combo_text(&self.query);

        if !sealed {
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: Rect::new(bounds.x, bounds.y, bounds.width, trig_h),
                color_argb: bg,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
                border_width_px: 0,
                border_argb: 0,
            })?;
            if self.focused {
                let y1 = bounds
                    .y
                    .saturating_add(i32::try_from(trig_h).unwrap_or(i32::MAX));
                let x1 = bounds
                    .x
                    .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX));
                ctx.push_chrome_op(DisplayOp::HairlineRule {
                    x0: bounds.x,
                    y0: y1,
                    x1,
                    y1,
                    color_argb: tokens.focus_ring,
                })?;
            }

            if inner_w > 0 && trig_h > 0 {
                let shown = if !safe_query.is_empty() {
                    safe_query.as_str()
                } else if let Some(sel) = self.selected_raw.and_then(|i| self.options.get(i)) {
                    sel.label.as_str()
                } else {
                    self.placeholder.as_str()
                };
                let arrow = if popup_visible { "^" } else { "v" };
                let trig_text = format!("[{}] {} [{arrow}]", self.label, shown);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(
                        bounds.x.saturating_add(2),
                        bounds.y,
                        inner_w,
                        cell_h.min(trig_h),
                    ),
                    cols,
                    1,
                    if self.focused {
                        tokens.focus_ring
                    } else {
                        tokens.status_info
                    },
                    bg,
                    &trig_text,
                )?;
            }
        }

        let mut aria_opts = Vec::new();
        let rem_h = bounds.height.saturating_sub(trig_h);
        if popup_visible && rem_h >= cell_h {
            let pop_y = bounds
                .y
                .saturating_add(i32::try_from(trig_h).unwrap_or(i32::MAX));
            let max_rows = (rem_h / cell_h).clamp(1, 256) as usize;
            let count = self.filtered.len().min(max_rows);
            let pop_h = (count.max(1) as u32).saturating_mul(cell_h).min(rem_h);
            let pop_rect = Rect::new(bounds.x, pop_y, bounds.width, pop_h);
            if !render.flatten_shadows() {
                ctx.push_chrome_op(DisplayOp::ShadowRect {
                    rect: pop_rect,
                    spread_px: 1,
                    blur_px: 4,
                    radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                    color_argb: 0x6600_0000,
                })?;
            }
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: pop_rect,
                color_argb: bg,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                border_width_px: 0,
                border_argb: 0,
            })?;
            for (slot, &raw_idx) in self.filtered.iter().take(max_rows).enumerate() {
                let Some(opt) = self.options.get(raw_idx) else {
                    continue;
                };
                let ry = pop_y.saturating_add(
                    i32::try_from(u32::try_from(slot).unwrap_or(0).saturating_mul(cell_h))
                        .unwrap_or(i32::MAX),
                );
                let rrect = Rect::new(bounds.x, ry, bounds.width, cell_h.min(pop_h));
                let is_active = slot == self.active_filtered;
                let is_selected = self.selected_raw == Some(raw_idx);
                let rbg = if is_active && !opt.disabled {
                    tokens.selection_bg
                } else {
                    bg
                };
                let rfg = if opt.disabled {
                    tokens.disabled_fg
                } else if is_active {
                    tokens.selection_fg
                } else {
                    tokens.status_info
                };
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: rrect,
                    color_argb: rbg,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
                if inner_w > 0 {
                    let mark = if opt.disabled {
                        "[-]"
                    } else if is_selected {
                        "[*]"
                    } else {
                        "   "
                    };
                    let line = format!("{mark} {}", opt.label);
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(rrect.x.saturating_add(2), rrect.y, inner_w, rrect.height),
                        cols,
                        1,
                        rfg,
                        rbg,
                        &line,
                    )?;
                }
                aria_opts.push((opt, rrect, is_selected, is_active));
            }
        }

        if !sealed {
            let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        }
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            if popup_visible {
                flags = flags.with(A11yStateFlags::EXPANDED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::ListBox,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                safe_query.as_str(),
                "",
            );
            for (opt, rrect, is_selected, is_active) in aria_opts {
                if opt.id == 0 {
                    continue;
                }
                let mut oflags = A11yStateFlags::default();
                if is_selected {
                    oflags = oflags.with(A11yStateFlags::SELECTED);
                }
                if opt.disabled {
                    oflags = oflags.with(A11yStateFlags::DISABLED);
                }
                if self.focused && is_active && !opt.disabled {
                    oflags = oflags.with(A11yStateFlags::FOCUSED);
                }
                let _ = aria.push_node(
                    opt.id,
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    rrect,
                    oflags,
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

impl A11yNodeSpec for Combobox {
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
