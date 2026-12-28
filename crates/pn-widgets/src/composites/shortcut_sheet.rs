//! Filterable Band-1 [`ShortcutHelpSheet`] composite (`ADR-0010`, `M3B` Batch 3).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, folded_contains, scrub_k_inv_12,
    strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, VirtualViewport, WidgetAction};

/// Hard upper bound on entries retained inside one [`ShortcutHelpSheet`].
pub const MAX_SHORTCUT_ENTRIES: usize = 128;

/// Hard upper bound on UTF-8 bytes retained for shortcut fields.
pub const MAX_SHORTCUT_TEXT_BYTES: usize = 128;

fn sanitize_shortcut_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_SHORTCUT_TEXT_BYTES {
        let mut end = MAX_SHORTCUT_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// One documented keybinding row inside [`ShortcutHelpSheet`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutEntry {
    pub id: u64,
    pub category: String,
    pub chord: String,
    pub description: String,
}

impl ShortcutEntry {
    /// Creates a sanitized [`ShortcutEntry`].
    #[must_use]
    pub fn new(
        id: u64,
        category: impl Into<String>,
        chord: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            id,
            category: sanitize_shortcut_text(&category.into()),
            chord: sanitize_shortcut_text(&chord.into()),
            description: sanitize_shortcut_text(&description.into()),
        }
    }
}

/// Filterable virtualized keybinding reference sheet (`0` Band 2 ops; suppressed when sealed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutHelpSheet {
    widget_id: WidgetId,
    title: String,
    entries: Vec<ShortcutEntry>,
    filter_query: String,
    viewport: VirtualViewport,
    line_height_px: u32,
    open: bool,
    focused: bool,
}

impl ShortcutHelpSheet {
    /// Creates a [`ShortcutHelpSheet`] capped at `MAX_SHORTCUT_ENTRIES`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        title: impl Into<String>,
        mut entries: Vec<ShortcutEntry>,
        line_height_px: u32,
        viewport_h_px: u32,
        open: bool,
    ) -> Self {
        entries.truncate(MAX_SHORTCUT_ENTRIES);
        for e in &mut entries {
            e.category = sanitize_shortcut_text(&e.category);
            e.chord = sanitize_shortcut_text(&e.chord);
            e.description = sanitize_shortcut_text(&e.description);
        }
        let lh = line_height_px.max(1);
        let mut sheet = Self {
            widget_id,
            title: sanitize_shortcut_text(&title.into()),
            entries,
            filter_query: String::new(),
            viewport: VirtualViewport::uniform(0, lh, viewport_h_px),
            line_height_px: lh,
            open,
            focused: false,
        };
        sheet.sync_viewport();
        sheet
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Reports whether the help sheet is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or closes the help sheet.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    /// Updates Unicode-folded filter query across category, chord, and description.
    pub fn set_filter_query(&mut self, query: impl Into<String>) {
        self.filter_query = sanitize_shortcut_text(&query.into());
        self.sync_viewport();
    }

    /// Returns indices of entries matching `filter_query`.
    #[must_use]
    pub fn filtered_indices(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for (idx, e) in self.entries.iter().enumerate() {
            if self.filter_query.is_empty()
                || folded_contains(&e.category, &self.filter_query)
                || folded_contains(&e.chord, &self.filter_query)
                || folded_contains(&e.description, &self.filter_query)
            {
                out.push(idx);
            }
        }
        out
    }

    /// Computes inset sheet bounds strictly inside `bounds`.
    #[must_use]
    pub fn sheet_rect(&self, bounds: Rect) -> Rect {
        if bounds.width == 0 || bounds.height == 0 {
            return Rect::new(bounds.x, bounds.y, 0, 0);
        }
        let pad_x = (bounds.width / 12).min(16);
        let pad_y = (bounds.height / 12).min(12);
        let w = bounds.width.saturating_sub(pad_x.saturating_mul(2)).max(1);
        let h = bounds.height.saturating_sub(pad_y.saturating_mul(2)).max(1);
        Rect::new(
            bounds.x.saturating_add(i32::try_from(pad_x).unwrap_or(0)),
            bounds.y.saturating_add(i32::try_from(pad_y).unwrap_or(0)),
            w,
            h,
        )
    }

    fn sync_viewport(&mut self) {
        let count = self.filtered_indices().len();
        let vp_h = self.viewport.viewport_h_px();
        self.viewport = VirtualViewport::uniform(count, self.line_height_px, vp_h);
    }

    /// Handles normalized keyboard and focus events (`Esc` closes; arrows/page scroll).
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
        if !self.open || !self.focused {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        let lh = i32::try_from(self.line_height_px).unwrap_or(16);
        let page =
            i32::try_from(self.viewport.viewport_h_px().max(self.line_height_px)).unwrap_or(lh);
        match key {
            WidgetKey::Escape => {
                self.open = false;
                WidgetAction::Redraw
            }
            WidgetKey::Down => {
                self.viewport.scroll_by(lh);
                WidgetAction::Redraw
            }
            WidgetKey::Up => {
                self.viewport.scroll_by(lh.saturating_neg());
                WidgetAction::Redraw
            }
            WidgetKey::PageDown => {
                self.viewport.scroll_by(page);
                WidgetAction::Redraw
            }
            WidgetKey::PageUp => {
                self.viewport.scroll_by(page.saturating_neg());
                WidgetAction::Redraw
            }
            WidgetKey::Home => {
                self.viewport.set_scroll_y(0);
                WidgetAction::Redraw
            }
            WidgetKey::End => {
                self.viewport.set_scroll_y(self.viewport.max_scroll_y_px());
                WidgetAction::Redraw
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits header, `O(visible)` rows, and scrollbar (`0` Band 2 ops; suppressed when sealed).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if !self.open || ctx.is_safety_sealed() || bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let row_h = self.line_height_px.max(cell_h);
        let sheet = self.sheet_rect(bounds);
        if sheet.width == 0 || sheet.height == 0 {
            return Ok(());
        }

        if !render.flatten_shadows() {
            ctx.push_chrome_op(DisplayOp::ShadowRect {
                rect: sheet,
                spread_px: 2,
                blur_px: 6,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                color_argb: 0x6600_0000,
            })?;
        }
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: sheet,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;

        let header_h = cell_h.min(sheet.height);
        let body_w = sheet.width.saturating_sub(8);
        let inner_w = body_w.saturating_sub(4);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
        if inner_w > 0 && header_h > 0 {
            let _ = ctx.push_glyph_slab_text(
                Rect::new(sheet.x.saturating_add(2), sheet.y, inner_w, header_h),
                cols,
                1,
                tokens.focus_ring,
                bg,
                &self.title,
            )?;
        }

        let body_y = sheet.y.saturating_add(i32::try_from(header_h).unwrap_or(0));
        let body_h = sheet.height.saturating_sub(header_h);
        let filtered = self.filtered_indices();
        let max_rows = (body_h / row_h) as usize;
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
            let ry = body_y.saturating_add(
                i32::try_from(u32::try_from(slot).unwrap_or(0).saturating_mul(row_h))
                    .unwrap_or(i32::MAX),
            );
            let rrect = Rect::new(sheet.x, ry, body_w, row_h);
            let line = format!(
                "[{}] {} — {}",
                entry.category, entry.chord, entry.description
            );
            if inner_w > 0 {
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(
                        rrect.x.saturating_add(2),
                        rrect.y,
                        inner_w,
                        cell_h.min(row_h),
                    ),
                    cols,
                    1,
                    tokens.status_info,
                    bg,
                    &line,
                )?;
            }
            aria_rows.push((entry, rrect));
        }

        if filtered.len() > max_rows && sheet.width >= 8 && body_h >= 8 {
            self.viewport.emit_scrollbar_with_context(
                Rect::new(sheet.x, body_y, sheet.width, body_h),
                bg,
                tokens.focus_ring,
                ctx,
            )?;
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, sheet);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Region,
                sheet,
                flags,
                A11yLivePoliteness::Off,
                &self.title,
                "",
                "",
            );
            for (entry, rrect) in aria_rows {
                if entry.id == 0 {
                    continue;
                }
                let _ = aria.push_node(
                    entry.id,
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    rrect,
                    A11yStateFlags::default(),
                    A11yLivePoliteness::Off,
                    &entry.description,
                    &entry.chord,
                    &entry.category,
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for ShortcutHelpSheet {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Region
    }

    fn a11y_label(&self) -> &str {
        &self.title
    }
}
