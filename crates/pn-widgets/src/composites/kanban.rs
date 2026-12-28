//! Multi-column [`KanbanBoard`] composite (`ADR-0010`, `M3B` Batch 7).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction, synthetic_aria_child_id};

/// Hard upper bound on columns retained inside one [`KanbanBoard`].
pub const MAX_KANBAN_COLUMNS: usize = 8;

/// Hard upper bound on cards retained inside one [`KanbanColumn`].
pub const MAX_KANBAN_CARDS: usize = 64;

/// Hard upper bound on UTF-8 bytes retained for board, column, and card text.
pub const MAX_KANBAN_TEXT_BYTES: usize = 128;

fn sanitize_kanban_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_KANBAN_TEXT_BYTES {
        let mut end = MAX_KANBAN_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Non-color priority tag for one [`KanbanCard`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum KanbanPriority {
    P0,
    P1,
    #[default]
    P2,
    P3,
}

impl KanbanPriority {
    /// Returns the non-color ASCII priority badge.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::P0 => "[P0]",
            Self::P1 => "[P1]",
            Self::P2 => "[P2]",
            Self::P3 => "[P3]",
        }
    }
}

/// Single work item inside a [`KanbanColumn`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KanbanCard {
    pub id: u64,
    pub title: String,
    pub priority: KanbanPriority,
    pub disabled: bool,
}

impl KanbanCard {
    /// Creates an enabled sanitized [`KanbanCard`].
    #[must_use]
    pub fn new(id: u64, title: impl Into<String>, priority: KanbanPriority) -> Self {
        Self {
            id,
            title: sanitize_kanban_text(&title.into()),
            priority,
            disabled: false,
        }
    }

    /// Marks this card disabled so activation and moves ignore it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn format_row(&self, active: bool) -> String {
        let marker = if active { ">" } else { " " };
        format!("{marker}{} {}", self.priority.tag(), self.title)
    }
}

/// Named column holding bounded [`KanbanCard`] entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KanbanColumn {
    pub id: u64,
    pub title: String,
    pub cards: Vec<KanbanCard>,
}

impl KanbanColumn {
    /// Creates a sanitized [`KanbanColumn`] capped at `MAX_KANBAN_CARDS`.
    #[must_use]
    pub fn new(id: u64, title: impl Into<String>, mut cards: Vec<KanbanCard>) -> Self {
        cards.truncate(MAX_KANBAN_CARDS);
        for card in &mut cards {
            card.title = sanitize_kanban_text(&card.title);
        }
        Self {
            id,
            title: sanitize_kanban_text(&title.into()),
            cards,
        }
    }
}

/// Keyboard-driven multi-column [`KanbanBoard`] (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KanbanBoard {
    widget_id: WidgetId,
    label: String,
    columns: Vec<KanbanColumn>,
    active_col: usize,
    active_card: usize,
    focused: bool,
}

impl KanbanBoard {
    /// Creates a [`KanbanBoard`] capped at `MAX_KANBAN_COLUMNS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut columns: Vec<KanbanColumn>,
    ) -> Self {
        columns.truncate(MAX_KANBAN_COLUMNS);
        for col in &mut columns {
            col.title = sanitize_kanban_text(&col.title);
            col.cards.truncate(MAX_KANBAN_CARDS);
            for card in &mut col.cards {
                card.title = sanitize_kanban_text(&card.title);
            }
        }
        Self {
            widget_id,
            label: sanitize_kanban_text(&label.into()),
            columns,
            active_col: 0,
            active_card: 0,
            focused: false,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows all columns.
    #[must_use]
    pub fn columns(&self) -> &[KanbanColumn] {
        &self.columns
    }

    /// Returns the active column index.
    #[must_use]
    pub const fn active_column(&self) -> usize {
        self.active_col
    }

    /// Returns the active card index inside the active column.
    #[must_use]
    pub const fn active_card(&self) -> usize {
        self.active_card
    }

    /// Moves the active enabled card by `delta_col` columns if destination has capacity.
    pub fn move_active_card(&mut self, delta_col: isize) -> bool {
        if self.columns.is_empty() {
            return false;
        }
        let Some(target_i) = (self.active_col as isize).checked_add(delta_col) else {
            return false;
        };
        if target_i < 0 || target_i >= self.columns.len() as isize {
            return false;
        }
        let target = target_i as usize;
        if target == self.active_col {
            return false;
        }
        if self.columns[target].cards.len() >= MAX_KANBAN_CARDS {
            return false;
        }
        let Some(card_ref) = self.columns[self.active_col].cards.get(self.active_card) else {
            return false;
        };
        if card_ref.disabled {
            return false;
        }
        let card = self.columns[self.active_col].cards.remove(self.active_card);
        let new_idx = self.columns[target].cards.len();
        self.columns[target].cards.push(card);
        self.active_col = target;
        self.active_card = new_idx;
        true
    }

    fn clamp_card_index(&mut self) {
        let len = self
            .columns
            .get(self.active_col)
            .map_or(0, |c| c.cards.len());
        self.active_card = if len == 0 {
            0
        } else {
            self.active_card.min(len - 1)
        };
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
            WidgetEvent::Key { key, modifiers, .. } if self.focused && !self.columns.is_empty() => {
                if modifiers.ctrl && !modifiers.alt && !modifiers.meta {
                    return match key {
                        WidgetKey::Left => {
                            if self.move_active_card(-1) {
                                WidgetAction::Activated {
                                    widget_id: self.widget_id,
                                    item_index: self.active_col,
                                }
                            } else {
                                WidgetAction::None
                            }
                        }
                        WidgetKey::Right => {
                            if self.move_active_card(1) {
                                WidgetAction::Activated {
                                    widget_id: self.widget_id,
                                    item_index: self.active_col,
                                }
                            } else {
                                WidgetAction::None
                            }
                        }
                        _ => WidgetAction::None,
                    };
                }
                if modifiers.alt || modifiers.meta {
                    return WidgetAction::None;
                }
                match key {
                    WidgetKey::Left => {
                        if self.active_col > 0 {
                            self.active_col -= 1;
                            self.clamp_card_index();
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Right => {
                        if self.active_col + 1 < self.columns.len() {
                            self.active_col += 1;
                            self.clamp_card_index();
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Up => {
                        if self.active_card > 0 {
                            self.active_card -= 1;
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Down => {
                        let len = self.columns[self.active_col].cards.len();
                        if self.active_card + 1 < len {
                            self.active_card += 1;
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Enter | WidgetKey::Char(' ') => {
                        if self.columns[self.active_col]
                            .cards
                            .get(self.active_card)
                            .is_some_and(|c| !c.disabled)
                        {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: self.active_card,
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

    /// Emits equal-width columns, card rows with priority badges, and `Region`/`ListBox`/`Option` ARIA.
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

        let col_count = self.columns.len();
        if col_count > 0 {
            let cw = (bounds.width / (col_count as u32)).max(1);
            let right = bounds
                .x
                .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX));
            let bottom = bounds
                .y
                .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
            let hdr_h = cell_h.saturating_add(4).min(bounds.height);
            let row_h = cell_h.saturating_add(4).max(1);

            for (cidx, col) in self.columns.iter().enumerate() {
                let cx = bounds.x.saturating_add(
                    i32::try_from((cidx as u32).saturating_mul(cw)).unwrap_or(i32::MAX),
                );
                if cx >= right {
                    break;
                }
                let rem_w = right.saturating_sub(cx) as u32;
                let w = if cidx + 1 == col_count {
                    rem_w
                } else {
                    cw.min(rem_w)
                };
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(cx, bounds.y, w, hdr_h),
                    color_argb: swatches.bg_recessed,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
                let iw = w.saturating_sub(6);
                if iw > 0 && hdr_h > 0 {
                    let cols = (iw / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                    let hdr = format!("{} ({})", col.title, col.cards.len());
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(
                            cx.saturating_add(3),
                            bounds.y.saturating_add(2),
                            iw,
                            cell_h.min(hdr_h),
                        ),
                        cols,
                        1,
                        if cidx == self.active_col && self.focused {
                            swatches.accent
                        } else {
                            swatches.fg_primary
                        },
                        swatches.bg_recessed,
                        &hdr,
                    )?;
                }

                for (ridx, card) in col.cards.iter().enumerate() {
                    let ry = bounds
                        .y
                        .saturating_add(i32::try_from(hdr_h.saturating_add(2)).unwrap_or(i32::MAX))
                        .saturating_add(
                            i32::try_from((ridx as u32).saturating_mul(row_h)).unwrap_or(i32::MAX),
                        );
                    let avail_i32 = bottom.saturating_sub(ry);
                    if avail_i32 <= 0 {
                        break;
                    }
                    let rh = row_h.min(avail_i32 as u32);
                    let is_active = cidx == self.active_col && ridx == self.active_card;
                    let card_bg = if is_active && self.focused {
                        tokens.selection_bg
                    } else {
                        bg
                    };
                    let card_fg = if card.disabled {
                        tokens.disabled_fg
                    } else if is_active && self.focused {
                        tokens.selection_fg
                    } else if card.priority == KanbanPriority::P0 {
                        tokens.status_fail
                    } else {
                        swatches.fg_primary
                    };
                    ctx.push_chrome_op(DisplayOp::FillRect {
                        rect: Rect::new(cx.saturating_add(1), ry, w.saturating_sub(2), rh),
                        color_argb: card_bg,
                        radius_px: 2,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                    if iw > 0 {
                        let cols = (iw / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                        let _ = ctx.push_glyph_slab_text(
                            Rect::new(
                                cx.saturating_add(3),
                                ry.saturating_add(1),
                                iw,
                                cell_h.min(rh),
                            ),
                            cols,
                            1,
                            card_fg,
                            card_bg,
                            &card.format_row(is_active),
                        )?;
                    }
                }
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Region,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                "",
                "",
            );
            for (cidx, col) in self.columns.iter().enumerate() {
                let col_id = synthetic_aria_child_id(self.widget_id.0, 1 + (cidx as u16) * 100);
                let _ = aria.push_node(
                    col_id,
                    Some(self.widget_id.0),
                    A11yRole::ListBox,
                    bounds,
                    A11yStateFlags::default(),
                    A11yLivePoliteness::Off,
                    &col.title,
                    "",
                    "",
                );
                for (ridx, card) in col.cards.iter().enumerate() {
                    let mut cflags = A11yStateFlags::default();
                    if card.disabled {
                        cflags = cflags.with(A11yStateFlags::DISABLED);
                    }
                    if cidx == self.active_col && ridx == self.active_card {
                        cflags = cflags.with(A11yStateFlags::SELECTED);
                        if self.focused {
                            cflags = cflags.with(A11yStateFlags::FOCUSED);
                        }
                    }
                    let _ = aria.push_node(
                        synthetic_aria_child_id(
                            self.widget_id.0,
                            2 + (cidx as u16) * 100 + (ridx as u16),
                        ),
                        Some(col_id),
                        A11yRole::Option,
                        bounds,
                        cflags,
                        A11yLivePoliteness::Off,
                        &card.format_row(cidx == self.active_col && ridx == self.active_card),
                        "",
                        "",
                    );
                }
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for KanbanBoard {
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
