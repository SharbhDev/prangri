//! Virtualized sortable [`DataTable`] composite backed by [`VirtualViewport`] (`M3B`).

use core::cmp::Ordering;

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, fold_char, folded_contains, scrub_k_inv_12,
    strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, VirtualViewport, WidgetAction};

/// Hard upper bound on columns retained inside one [`DataTable`].
pub const MAX_TABLE_COLUMNS: usize = 16;

/// Hard upper bound on rows retained inside one [`DataTable`].
pub const MAX_TABLE_ROWS: usize = 4_096;

/// Hard upper bound on UTF-8 bytes retained for one table cell or header title.
pub const MAX_TABLE_CELL_BYTES: usize = 128;

fn sanitize_cell_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_TABLE_CELL_BYTES {
        let mut end = MAX_TABLE_CELL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

fn folded_sort_key(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        let (buf, len) = fold_char(ch);
        for &mapped in &buf[..usize::from(len)] {
            out.push(mapped);
        }
    }
    out
}

/// Column sort direction for [`DataTable`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SortOrder {
    #[default]
    None,
    Ascending,
    Descending,
}

impl SortOrder {
    const fn marker(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Ascending => " [^]",
            Self::Descending => " [v]",
        }
    }
}

/// Header column definition for [`DataTable`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableColumn {
    pub id: u64,
    pub title: String,
    pub width_chars: u16,
}

impl TableColumn {
    /// Creates a sanitized [`TableColumn`].
    #[must_use]
    pub fn new(id: u64, title: impl Into<String>, width_chars: u16) -> Self {
        Self {
            id,
            title: sanitize_cell_text(&title.into()),
            width_chars: width_chars.max(4),
        }
    }
}

/// One row record inside [`DataTable`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableRow {
    pub id: u64,
    pub cells: Vec<String>,
    pub disabled: bool,
}

impl TableRow {
    /// Creates a sanitized enabled [`TableRow`].
    #[must_use]
    pub fn new(id: u64, cells: Vec<String>) -> Self {
        Self {
            id,
            cells: cells
                .into_iter()
                .take(MAX_TABLE_COLUMNS)
                .map(|c| sanitize_cell_text(&c))
                .collect(),
            disabled: false,
        }
    }

    /// Marks this row disabled so navigation and activation skip it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Flat virtualized table with deterministic folded sort permutation (`0` Band 2 ops).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataTable {
    widget_id: WidgetId,
    label: String,
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    sort_column: Option<usize>,
    sort_order: SortOrder,
    display_order: Vec<usize>,
    active_row: usize,
    viewport: VirtualViewport,
    line_height_px: u32,
    focused: bool,
}

impl DataTable {
    /// Creates a [`DataTable`] capped at `MAX_TABLE_COLUMNS` and `MAX_TABLE_ROWS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut columns: Vec<TableColumn>,
        mut rows: Vec<TableRow>,
        line_height_px: u32,
        viewport_h_px: u32,
    ) -> Self {
        columns.truncate(MAX_TABLE_COLUMNS);
        rows.truncate(MAX_TABLE_ROWS);
        for col in &mut columns {
            col.title = sanitize_cell_text(&col.title);
        }
        for row in &mut rows {
            row.cells.truncate(MAX_TABLE_COLUMNS);
            for cell in &mut row.cells {
                *cell = sanitize_cell_text(cell);
            }
        }
        let lh = line_height_px.max(1);
        let display_order: Vec<usize> = (0..rows.len()).collect();
        let viewport = VirtualViewport::uniform(rows.len(), lh, viewport_h_px.saturating_sub(lh));
        Self {
            widget_id,
            label: sanitize_cell_text(&label.into()),
            columns,
            rows,
            sort_column: None,
            sort_order: SortOrder::None,
            display_order,
            active_row: 0,
            viewport,
            line_height_px: lh,
            focused: false,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows column definitions.
    #[must_use]
    pub fn columns(&self) -> &[TableColumn] {
        &self.columns
    }

    /// Borrows raw row records.
    #[must_use]
    pub fn rows(&self) -> &[TableRow] {
        &self.rows
    }

    /// Borrows current display index permutation into `rows()`.
    #[must_use]
    pub fn display_order(&self) -> &[usize] {
        &self.display_order
    }

    /// Returns the active sort column and direction.
    #[must_use]
    pub const fn sort_state(&self) -> (Option<usize>, SortOrder) {
        (self.sort_column, self.sort_order)
    }

    /// Returns the active display row index.
    #[must_use]
    pub const fn active_display_row(&self) -> usize {
        self.active_row
    }

    /// Returns the raw row index currently focused, if any.
    #[must_use]
    pub fn active_raw_row_index(&self) -> Option<usize> {
        self.display_order.get(self.active_row).copied()
    }

    /// Reports whether this table owns keyboard focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Deterministically sorts `display_order` using folded cell text with row-index tie-breaker.
    pub fn sort_by_column(&mut self, col_idx: usize, order: SortOrder) {
        if col_idx >= self.columns.len() || order == SortOrder::None {
            self.sort_column = None;
            self.sort_order = SortOrder::None;
            self.display_order = (0..self.rows.len()).collect();
            self.active_row = 0;
            self.viewport.set_scroll_y(0);
            return;
        }
        self.sort_column = Some(col_idx);
        self.sort_order = order;
        let rows = &self.rows;
        self.display_order.sort_by(|&a, &b| {
            let ka = folded_sort_key(
                rows.get(a)
                    .and_then(|r| r.cells.get(col_idx))
                    .map_or("", String::as_str),
            );
            let kb = folded_sort_key(
                rows.get(b)
                    .and_then(|r| r.cells.get(col_idx))
                    .map_or("", String::as_str),
            );
            let cmp = ka.cmp(&kb);
            let ordered = match order {
                SortOrder::Ascending => cmp,
                SortOrder::Descending => cmp.reverse(),
                SortOrder::None => Ordering::Equal,
            };
            ordered.then_with(|| a.cmp(&b))
        });
        self.active_row = 0;
        self.viewport.set_scroll_y(0);
    }

    /// Writes raw row indices whose cells match `query` under Unicode folding.
    pub fn matching_row_indices(&self, query: &str, out: &mut Vec<usize>) {
        out.clear();
        for (idx, row) in self.rows.iter().enumerate() {
            if row.cells.iter().any(|c| folded_contains(c, query)) {
                out.push(idx);
            }
        }
    }

    fn move_enabled(&mut self, forward: bool) -> bool {
        let len = self.display_order.len();
        if len == 0 {
            return false;
        }
        let start = self.active_row.min(len - 1);
        for step in 1..=len {
            let next = if forward {
                (start + step) % len
            } else {
                (start + len - step) % len
            };
            if self
                .rows
                .get(self.display_order[next])
                .is_some_and(|r| !r.disabled)
            {
                let changed = next != start;
                self.active_row = next;
                self.viewport.ensure_line_visible(next);
                return changed;
            }
        }
        false
    }

    fn jump_edge(&mut self, last: bool) -> bool {
        let target = if last {
            self.display_order
                .iter()
                .rposition(|&ri| self.rows.get(ri).is_some_and(|r| !r.disabled))
        } else {
            self.display_order
                .iter()
                .position(|&ri| self.rows.get(ri).is_some_and(|r| !r.disabled))
        };
        let Some(pos) = target else {
            return false;
        };
        let changed = pos != self.active_row;
        self.active_row = pos;
        self.viewport.ensure_line_visible(pos);
        changed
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
        if !self.focused || self.rows.is_empty() {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        match key {
            WidgetKey::Down => {
                if self.move_enabled(true) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Up => {
                if self.move_enabled(false) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Home => {
                if self.jump_edge(false) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::End => {
                if self.jump_edge(true) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Enter | WidgetKey::Char(' ') => {
                if let Some(raw_idx) = self.active_raw_row_index()
                    && self.rows.get(raw_idx).is_some_and(|r| !r.disabled)
                {
                    WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: raw_idx,
                    }
                } else {
                    WidgetAction::None
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits sticky header, `O(visible)` body rows, scrollbar, hit entry, and ARIA (`0` Band 2 ops).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let row_h = self.line_height_px.max(cell_h);
        let body_w = bounds.width.saturating_sub(8);
        let inner_w = body_w.saturating_sub(4);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;

        // Sticky header row.
        let header_h = row_h.min(bounds.height);
        let header_rect = Rect::new(bounds.x, bounds.y, body_w, header_h);
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: header_rect,
            color_argb: tokens.selection_bg,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;
        let mut header_text = String::new();
        for (cidx, col) in self.columns.iter().enumerate() {
            if cidx > 0 {
                header_text.push_str(" | ");
            }
            header_text.push_str(&col.title);
            if self.sort_column == Some(cidx) {
                header_text.push_str(self.sort_order.marker());
            }
        }
        let _ = ctx.push_glyph_slab_text(
            Rect::new(
                bounds.x.saturating_add(2),
                bounds.y,
                inner_w,
                cell_h.min(header_h),
            ),
            cols,
            1,
            tokens.selection_fg,
            tokens.selection_bg,
            &header_text,
        )?;

        let body_y = bounds
            .y
            .saturating_add(i32::try_from(header_h).unwrap_or(i32::MAX));
        let body_h = bounds.height.saturating_sub(header_h);
        let max_rows = (body_h / row_h) as usize;
        let first_vis = (self.viewport.scroll_y_px() / row_h) as usize;
        let end_vis = first_vis
            .saturating_add(max_rows)
            .min(self.display_order.len());
        let range = first_vis.min(self.display_order.len())..end_vis;

        let mut aria_rows = Vec::with_capacity(range.len());
        for (slot, disp_idx) in range.enumerate() {
            let Some(&raw_idx) = self.display_order.get(disp_idx) else {
                continue;
            };
            let Some(row) = self.rows.get(raw_idx) else {
                continue;
            };
            let is_active = disp_idx == self.active_row;
            let ry = body_y.saturating_add(
                i32::try_from(u32::try_from(slot).unwrap_or(0).saturating_mul(row_h))
                    .unwrap_or(i32::MAX),
            );
            let rrect = Rect::new(bounds.x, ry, body_w, row_h);
            let rbg = if is_active && !row.disabled {
                tokens.selection_bg
            } else {
                bg
            };
            let rfg = if row.disabled {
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
            if self.focused && is_active && !row.disabled {
                let y1 = rrect
                    .y
                    .saturating_add(i32::try_from(rrect.height).unwrap_or(i32::MAX));
                let x1 = rrect
                    .x
                    .saturating_add(i32::try_from(rrect.width).unwrap_or(i32::MAX));
                ctx.push_chrome_op(DisplayOp::HairlineRule {
                    x0: rrect.x,
                    y0: y1,
                    x1,
                    y1,
                    color_argb: tokens.focus_ring,
                })?;
            }
            let row_text = row.cells.join(" | ");
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    rrect.x.saturating_add(2),
                    rrect.y,
                    inner_w,
                    cell_h.min(rrect.height),
                ),
                cols,
                1,
                rfg,
                rbg,
                &row_text,
            )?;
            aria_rows.push((row, rrect, is_active, row_text));
        }

        if self.display_order.len() > max_rows && body_h > 0 {
            let sb_bounds = Rect::new(bounds.x, body_y, bounds.width, body_h);
            self.viewport
                .emit_scrollbar_with_context(sb_bounds, bg, tokens.focus_ring, ctx)?;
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
                &header_text,
                "",
            );
            for (row, rrect, is_active, row_text) in aria_rows {
                if row.id == 0 {
                    continue;
                }
                let mut flags = A11yStateFlags::default();
                if is_active {
                    flags = flags.with(A11yStateFlags::SELECTED);
                }
                if row.disabled {
                    flags = flags.with(A11yStateFlags::DISABLED);
                }
                let _ = aria.push_node(
                    row.id,
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    rrect,
                    flags,
                    A11yLivePoliteness::Off,
                    &row_text,
                    "",
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for DataTable {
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
