//! Dual-list [`TransferList`] shuttle composite (`ADR-0010`, `M3B` Batch 11).

use std::collections::BTreeSet;

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction, synthetic_aria_child_id};

/// Hard upper bound on combined items across both columns of [`TransferList`].
pub const MAX_TRANSFER_ITEMS: usize = 64;

/// Hard upper bound on UTF-8 bytes retained for transfer item and widget labels.
pub const MAX_TRANSFER_LABEL_BYTES: usize = 64;

fn sanitize_bounded(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_TRANSFER_LABEL_BYTES {
        let mut end = MAX_TRANSFER_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Active column side inside [`TransferList`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TransferSide {
    #[default]
    Available,
    Selected,
}

/// Single selectable item inside [`TransferList`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferItem {
    pub id: u64,
    pub label: String,
}

impl TransferItem {
    /// Creates a sanitized [`TransferItem`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: sanitize_bounded(&label.into()),
        }
    }
}

/// Two-column keyboard-driven item shuttle composite (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferList {
    widget_id: WidgetId,
    label: String,
    available: Vec<TransferItem>,
    selected: Vec<TransferItem>,
    active_side: TransferSide,
    active_avail: usize,
    active_sel: usize,
    focused: bool,
}

impl TransferList {
    /// Creates a [`TransferList`] deduplicating by `id` and capping total items at `MAX_TRANSFER_ITEMS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        available: Vec<TransferItem>,
        selected: Vec<TransferItem>,
    ) -> Self {
        let mut seen = BTreeSet::new();
        let mut clean_avail = Vec::new();
        let mut clean_sel = Vec::new();
        for mut item in available {
            if clean_avail.len() >= MAX_TRANSFER_ITEMS {
                break;
            }
            if seen.insert(item.id) {
                item.label = sanitize_bounded(&item.label);
                clean_avail.push(item);
            }
        }
        for mut item in selected {
            if clean_avail.len() + clean_sel.len() >= MAX_TRANSFER_ITEMS {
                break;
            }
            if seen.insert(item.id) {
                item.label = sanitize_bounded(&item.label);
                clean_sel.push(item);
            }
        }
        Self {
            widget_id,
            label: sanitize_bounded(&label.into()),
            available: clean_avail,
            selected: clean_sel,
            active_side: TransferSide::Available,
            active_avail: 0,
            active_sel: 0,
            focused: false,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows items in the available column.
    #[must_use]
    pub fn available(&self) -> &[TransferItem] {
        &self.available
    }

    /// Borrows items in the selected column.
    #[must_use]
    pub fn selected(&self) -> &[TransferItem] {
        &self.selected
    }

    /// Returns the active column side.
    #[must_use]
    pub const fn active_side(&self) -> TransferSide {
        self.active_side
    }

    /// Returns the active row index inside the active column.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        match self.active_side {
            TransferSide::Available => self.active_avail,
            TransferSide::Selected => self.active_sel,
        }
    }

    /// Moves the active item to the opposite column, returning its `id`.
    pub fn transfer_active(&mut self) -> Option<u64> {
        match self.active_side {
            TransferSide::Available => {
                if self.available.is_empty() {
                    return None;
                }
                let idx = self.active_avail.min(self.available.len() - 1);
                let item = self.available.remove(idx);
                let moved_id = item.id;
                self.selected.push(item);
                if !self.available.is_empty() {
                    self.active_avail = idx.min(self.available.len() - 1);
                } else {
                    self.active_avail = 0;
                }
                self.active_sel = self.selected.len() - 1;
                Some(moved_id)
            }
            TransferSide::Selected => {
                if self.selected.is_empty() {
                    return None;
                }
                let idx = self.active_sel.min(self.selected.len() - 1);
                let item = self.selected.remove(idx);
                let moved_id = item.id;
                self.available.push(item);
                if !self.selected.is_empty() {
                    self.active_sel = idx.min(self.selected.len() - 1);
                } else {
                    self.active_sel = 0;
                }
                self.active_avail = self.available.len() - 1;
                Some(moved_id)
            }
        }
    }

    fn move_row(&mut self, forward: bool) -> bool {
        let (len, cursor) = match self.active_side {
            TransferSide::Available => (self.available.len(), &mut self.active_avail),
            TransferSide::Selected => (self.selected.len(), &mut self.active_sel),
        };
        if len == 0 {
            return false;
        }
        let next = if forward {
            (*cursor + 1).min(len - 1)
        } else {
            cursor.saturating_sub(1)
        };
        let changed = next != *cursor;
        *cursor = next;
        changed
    }

    /// Handles normalized keyboard and focus events.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        match event {
            WidgetEvent::FocusChanged { focused } => {
                let now_focused = *focused == Some(self.widget_id);
                let changed = self.focused != now_focused;
                self.focused = now_focused;
                if changed {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetEvent::Key { key, modifiers, .. }
                if self.focused && !modifiers.alt && !modifiers.meta =>
            {
                if modifiers.ctrl {
                    let should_move = matches!(
                        (key, self.active_side),
                        (WidgetKey::Right, TransferSide::Available)
                            | (WidgetKey::Left, TransferSide::Selected)
                    );
                    if should_move && let Some(moved_id) = self.transfer_active() {
                        return WidgetAction::Activated {
                            widget_id: self.widget_id,
                            item_index: moved_id as usize,
                        };
                    }
                    return WidgetAction::None;
                }
                match key {
                    WidgetKey::Left => {
                        if self.active_side != TransferSide::Available {
                            self.active_side = TransferSide::Available;
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Right => {
                        if self.active_side != TransferSide::Selected {
                            self.active_side = TransferSide::Selected;
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Up => {
                        if self.move_row(false) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Down => {
                        if self.move_row(true) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Home => {
                        let cursor = match self.active_side {
                            TransferSide::Available => &mut self.active_avail,
                            TransferSide::Selected => &mut self.active_sel,
                        };
                        if *cursor != 0 {
                            *cursor = 0;
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::End => {
                        let (len, cursor) = match self.active_side {
                            TransferSide::Available => {
                                (self.available.len(), &mut self.active_avail)
                            }
                            TransferSide::Selected => (self.selected.len(), &mut self.active_sel),
                        };
                        if len > 0 && *cursor + 1 != len {
                            *cursor = len - 1;
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Enter | WidgetKey::Char(' ') => {
                        if let Some(moved_id) = self.transfer_active() {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: moved_id as usize,
                            }
                        } else {
                            WidgetAction::None
                        }
                    }
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits side-by-side available/selected columns and `ListBox`/`Option` ARIA (`0` Band 2).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let swatches = pn_sbc::theme_swatches(render.theme);
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let border = if self.focused {
            tokens.focus_ring
        } else {
            swatches.border
        };

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: 0,
            border_width_px: 1,
            border_argb: border,
        })?;

        let hdr_h = cell_h.saturating_add(2).min(bounds.height);
        let half_w = bounds.width / 2;
        let right_x = bounds
            .x
            .saturating_add(i32::try_from(half_w).unwrap_or(i32::MAX));
        let right_w = bounds.width.saturating_sub(half_w);
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: Rect::new(bounds.x, bounds.y, bounds.width, hdr_h),
            color_argb: swatches.bg_recessed,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;

        if half_w > 4 && hdr_h > 0 {
            let cols = (half_w.saturating_sub(4) / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
            let left_hdr = format!("Avail ({})", self.available.len());
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    bounds.x.saturating_add(2),
                    bounds.y.saturating_add(1),
                    half_w.saturating_sub(4),
                    cell_h.min(hdr_h),
                ),
                cols,
                1,
                if self.active_side == TransferSide::Available && self.focused {
                    swatches.accent
                } else {
                    swatches.fg_muted
                },
                swatches.bg_recessed,
                &left_hdr,
            )?;
        }
        if right_w > 4 && hdr_h > 0 {
            let cols = (right_w.saturating_sub(4) / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
            let right_hdr = format!("Sel ({})", self.selected.len());
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    right_x.saturating_add(2),
                    bounds.y.saturating_add(1),
                    right_w.saturating_sub(4),
                    cell_h.min(hdr_h),
                ),
                cols,
                1,
                if self.active_side == TransferSide::Selected && self.focused {
                    swatches.accent
                } else {
                    swatches.fg_muted
                },
                swatches.bg_recessed,
                &right_hdr,
            )?;
        }

        let body_y = bounds
            .y
            .saturating_add(i32::try_from(hdr_h).unwrap_or(i32::MAX));
        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let body_h = bounds.height.saturating_sub(hdr_h);
        if body_h > 0 && half_w > 0 {
            let max_rows = (body_h / cell_h).clamp(1, 256) as usize;
            let paint_col = |ctx: &mut PaintContext<'_>,
                             items: &[TransferItem],
                             col_x: i32,
                             col_w: u32,
                             is_active_col: bool,
                             active_idx: usize,
                             prefix: &str|
             -> Result<(), DisplayListError> {
                let inner_w = col_w.saturating_sub(4);
                if inner_w == 0 {
                    return Ok(());
                }
                let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
                for (idx, item) in items.iter().take(max_rows).enumerate() {
                    let ry = body_y.saturating_add(
                        i32::try_from((idx as u32).saturating_mul(cell_h)).unwrap_or(i32::MAX),
                    );
                    let avail_i32 = bottom.saturating_sub(ry);
                    if avail_i32 <= 0 {
                        break;
                    }
                    let rh = cell_h.min(avail_i32 as u32);
                    let highlighted = is_active_col && self.focused && idx == active_idx;
                    let rbg = if highlighted { tokens.selection_bg } else { bg };
                    let rfg = if highlighted {
                        tokens.selection_fg
                    } else {
                        swatches.fg_primary
                    };
                    if highlighted {
                        ctx.push_chrome_op(DisplayOp::FillRect {
                            rect: Rect::new(col_x, ry, col_w, rh),
                            color_argb: rbg,
                            radius_px: 0,
                            border_width_px: 0,
                            border_argb: 0,
                        })?;
                    }
                    let text = format!("{prefix} {}", item.label);
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(col_x.saturating_add(2), ry, inner_w, rh),
                        cols,
                        1,
                        rfg,
                        rbg,
                        &text,
                    )?;
                }
                Ok(())
            };

            paint_col(
                ctx,
                &self.available,
                bounds.x,
                half_w,
                self.active_side == TransferSide::Available,
                self.active_avail,
                "[ ]",
            )?;
            paint_col(
                ctx,
                &self.selected,
                right_x,
                right_w,
                self.active_side == TransferSide::Selected,
                self.active_sel,
                "[x]",
            )?;
            ctx.push_chrome_op(DisplayOp::HairlineRule {
                x0: right_x,
                y0: bounds.y,
                x1: right_x,
                y1: bottom,
                color_argb: swatches.border,
            })?;
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let val = format!(
                "{} available, {} selected",
                self.available.len(),
                self.selected.len()
            );
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::ListBox,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                &val,
                "",
            );
            for (idx, item) in self.available.iter().enumerate() {
                let mut iflags = A11yStateFlags::default();
                if self.focused
                    && self.active_side == TransferSide::Available
                    && idx == self.active_avail
                {
                    iflags = iflags.with(A11yStateFlags::FOCUSED);
                }
                let _ = aria.push_node(
                    synthetic_aria_child_id(self.widget_id.0, 1 + idx as u16),
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    bounds,
                    iflags,
                    A11yLivePoliteness::Off,
                    &item.label,
                    "available",
                    "",
                );
            }
            for (idx, item) in self.selected.iter().enumerate() {
                let mut iflags = A11yStateFlags::default().with(A11yStateFlags::SELECTED);
                if self.focused
                    && self.active_side == TransferSide::Selected
                    && idx == self.active_sel
                {
                    iflags = iflags.with(A11yStateFlags::FOCUSED);
                }
                let _ = aria.push_node(
                    synthetic_aria_child_id(self.widget_id.0, 1025 + idx as u16),
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    bounds,
                    iflags,
                    A11yLivePoliteness::Off,
                    &item.label,
                    "selected",
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for TransferList {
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
