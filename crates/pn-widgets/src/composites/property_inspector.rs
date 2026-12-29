//! Virtualized key/value [`PropertyInspector`] composite (`ADR-0010`, `M3B` Batch 4).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, folded_contains, scrub_k_inv_12,
    strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, VirtualViewport, WidgetAction};

/// Hard upper bound on rows retained inside one [`PropertyInspector`].
pub const MAX_INSPECTOR_ROWS: usize = 512;

/// Hard upper bound on UTF-8 bytes retained for inspector fields.
pub const MAX_INSPECTOR_TEXT_BYTES: usize = 256;

fn sanitize_inspector_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_INSPECTOR_TEXT_BYTES {
        let mut end = MAX_INSPECTOR_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// One sanitized section/key/value row inside a [`PropertyInspector`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyEntry {
    pub id: u64,
    pub section: String,
    pub key: String,
    pub value: String,
    pub read_only: bool,
}

impl PropertyEntry {
    /// Creates an editable sanitized [`PropertyEntry`].
    #[must_use]
    pub fn new(
        id: u64,
        section: impl Into<String>,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        Self {
            id,
            section: sanitize_inspector_text(&section.into()),
            key: sanitize_inspector_text(&key.into()),
            value: sanitize_inspector_text(&value.into()),
            read_only: false,
        }
    }

    /// Marks this property read-only so `Enter`/`Space` skips activation.
    #[must_use]
    pub const fn with_read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }
}

/// Filterable virtualized key/value property inspector (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyInspector {
    widget_id: WidgetId,
    label: String,
    entries: Vec<PropertyEntry>,
    filter_query: String,
    filtered_count: usize,
    active_filtered_idx: usize,
    viewport: VirtualViewport,
    line_height_px: u32,
    focused: bool,
}

impl PropertyInspector {
    /// Creates a [`PropertyInspector`] capped at `MAX_INSPECTOR_ROWS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut entries: Vec<PropertyEntry>,
        line_height_px: u32,
        viewport_h_px: u32,
    ) -> Self {
        entries.truncate(MAX_INSPECTOR_ROWS);
        for e in &mut entries {
            e.section = sanitize_inspector_text(&e.section);
            e.key = sanitize_inspector_text(&e.key);
            e.value = sanitize_inspector_text(&e.value);
        }
        let lh = line_height_px.max(1);
        let count = entries.len();
        Self {
            widget_id,
            label: sanitize_inspector_text(&label.into()),
            entries,
            filter_query: String::new(),
            filtered_count: count,
            active_filtered_idx: 0,
            viewport: VirtualViewport::uniform(count, lh, viewport_h_px),
            line_height_px: lh,
            focused: false,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows retained entries.
    #[must_use]
    pub fn entries(&self) -> &[PropertyEntry] {
        &self.entries
    }

    /// Borrows the underlying [`VirtualViewport`].
    #[must_use]
    pub const fn viewport(&self) -> &VirtualViewport {
        &self.viewport
    }

    /// Returns the active filtered row index.
    #[must_use]
    pub const fn active_filtered_index(&self) -> usize {
        self.active_filtered_idx
    }

    fn matches_entry(&self, entry: &PropertyEntry) -> bool {
        self.filter_query.is_empty()
            || folded_contains(&entry.section, &self.filter_query)
            || folded_contains(&entry.key, &self.filter_query)
            || folded_contains(&entry.value, &self.filter_query)
    }

    /// Appends a sanitized entry when below `MAX_INSPECTOR_ROWS`, maintaining `filtered_count` in O(1).
    pub fn push_entry(&mut self, mut entry: PropertyEntry) -> bool {
        if self.entries.len() >= MAX_INSPECTOR_ROWS {
            return false;
        }
        entry.section = sanitize_inspector_text(&entry.section);
        entry.key = sanitize_inspector_text(&entry.key);
        entry.value = sanitize_inspector_text(&entry.value);
        if self.matches_entry(&entry) {
            self.filtered_count = self.filtered_count.saturating_add(1);
        }
        self.entries.push(entry);
        self.sync_viewport();
        true
    }

    /// Updates Unicode-folded filter query across section, key, and value.
    pub fn set_filter_query(&mut self, query: impl Into<String>) {
        self.filter_query = sanitize_inspector_text(&query.into());
        self.filtered_count = self
            .entries
            .iter()
            .filter(|e| self.matches_entry(e))
            .count();
        self.active_filtered_idx = 0;
        self.sync_viewport();
        self.viewport.set_scroll_y(0);
    }

    /// Returns raw indices of entries matching `filter_query`.
    #[must_use]
    pub fn filtered_indices(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for (idx, entry) in self.entries.iter().enumerate() {
            if self.matches_entry(entry) {
                out.push(idx);
            }
        }
        out
    }

    fn sync_viewport(&mut self) {
        let prev_scroll = self.viewport.scroll_y_px();
        let vp_h = self.viewport.viewport_h_px();
        self.viewport = VirtualViewport::uniform(self.filtered_count, self.line_height_px, vp_h);
        if self.filtered_count == 0 {
            self.active_filtered_idx = 0;
        } else {
            self.active_filtered_idx = self.active_filtered_idx.min(self.filtered_count - 1);
            self.viewport.set_scroll_y(prev_scroll);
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
        if !self.focused || self.filtered_count == 0 {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        let prev = self.active_filtered_idx;
        let max_idx = self.filtered_count.saturating_sub(1);
        let page_rows = (self.viewport.viewport_h_px() / self.line_height_px).max(1) as usize;
        match key {
            WidgetKey::Down => self.active_filtered_idx = (prev + 1).min(max_idx),
            WidgetKey::Up => self.active_filtered_idx = prev.saturating_sub(1),
            WidgetKey::PageDown => {
                self.active_filtered_idx = prev.saturating_add(page_rows).min(max_idx);
            }
            WidgetKey::PageUp => {
                self.active_filtered_idx = prev.saturating_sub(page_rows);
            }
            WidgetKey::Home => self.active_filtered_idx = 0,
            WidgetKey::End => self.active_filtered_idx = max_idx,
            WidgetKey::Enter | WidgetKey::Char(' ') => {
                let filtered = self.filtered_indices();
                let Some(&raw_idx) = filtered.get(self.active_filtered_idx) else {
                    return WidgetAction::None;
                };
                if self.entries.get(raw_idx).is_some_and(|e| e.read_only) {
                    return WidgetAction::None;
                }
                return WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: raw_idx,
                };
            }
            _ => return WidgetAction::None,
        }
        if self.active_filtered_idx != prev {
            self.viewport.ensure_line_visible(self.active_filtered_idx);
            WidgetAction::Redraw
        } else {
            WidgetAction::None
        }
    }

    /// Emits `O(visible)` inspector rows, scrollbar, hit entry, and `ListBox` ARIA (`0` Band 2).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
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
        if self.focused {
            let y1 = bounds
                .y
                .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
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

        let filtered = self.filtered_indices();
        let max_rows = (bounds.height / row_h).clamp(1, 256) as usize;
        let first_vis = (self.viewport.scroll_y_px() / row_h) as usize;
        let end_vis = first_vis.saturating_add(max_rows).min(filtered.len());
        let range = first_vis.min(filtered.len())..end_vis;

        let mut aria_rows = Vec::with_capacity(range.len());
        for (slot, f_idx) in range.enumerate() {
            let Some(&entry_idx) = filtered.get(f_idx) else {
                continue;
            };
            let Some(entry) = self.entries.get(entry_idx) else {
                continue;
            };
            let ry = bounds.y.saturating_add(
                i32::try_from(u32::try_from(slot).unwrap_or(0).saturating_mul(row_h))
                    .unwrap_or(i32::MAX),
            );
            let rrect = Rect::new(bounds.x, ry, body_w, row_h.min(bounds.height));
            let is_active = self.focused && f_idx == self.active_filtered_idx;
            let rbg = if is_active { tokens.selection_bg } else { bg };
            let rfg = if entry.read_only {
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
            if inner_w > 0 && bounds.height > 0 {
                let tag = if entry.read_only { "[RO]" } else { "[ED]" };
                let line = format!("{tag} {}.{} = {}", entry.section, entry.key, entry.value);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(
                        rrect.x.saturating_add(2),
                        rrect.y,
                        inner_w,
                        cell_h.min(bounds.height),
                    ),
                    cols,
                    1,
                    rfg,
                    rbg,
                    &line,
                )?;
            }
            aria_rows.push((entry, rrect, is_active));
        }

        if filtered.len() > max_rows && bounds.width >= 8 && bounds.height >= 8 {
            self.viewport
                .emit_scrollbar_with_context(bounds, bg, tokens.focus_ring, ctx)?;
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
            for (entry, rrect, is_active) in aria_rows {
                if entry.id == 0 {
                    continue;
                }
                let mut flags = A11yStateFlags::default();
                if is_active {
                    flags = flags.with(A11yStateFlags::SELECTED);
                    if self.focused {
                        flags = flags.with(A11yStateFlags::FOCUSED);
                    }
                }
                if entry.read_only {
                    flags = flags.with(A11yStateFlags::READ_ONLY);
                }
                let _ = aria.push_node(
                    entry.id,
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    rrect,
                    flags,
                    A11yLivePoliteness::Off,
                    &entry.key,
                    &entry.value,
                    &entry.section,
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for PropertyInspector {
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
