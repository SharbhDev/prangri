//! Multi-line bounded [`TextArea`] control (`ADR-0010`, `M3B` Batch 5).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, sanitize_bounded_ui_text, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, VirtualViewport, WidgetAction};

/// Hard upper bound on lines retained inside one [`TextArea`].
pub const MAX_TEXT_AREA_LINES: usize = 512;

/// Hard upper bound on UTF-8 bytes retained for one line.
pub const MAX_TEXT_AREA_LINE_BYTES: usize = 512;

/// Hard upper bound on total UTF-8 bytes across all lines (excluding `\n` joins).
pub const MAX_TEXT_AREA_TOTAL_BYTES: usize = 16_384;

fn sanitize_line(raw: &str, max_bytes: usize) -> String {
    sanitize_bounded_ui_text(raw, max_bytes)
}

fn char_to_byte(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map_or(s.len(), |(idx, _)| idx)
}

/// Virtualized multi-line text input (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextArea {
    widget_id: WidgetId,
    label: String,
    placeholder: String,
    lines: Vec<String>,
    total_bytes: usize,
    cursor_line: usize,
    cursor_col: usize,
    viewport: VirtualViewport,
    line_height_px: u32,
    disabled: bool,
    read_only: bool,
    focused: bool,
}

impl TextArea {
    /// Creates an empty [`TextArea`].
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        placeholder: impl Into<String>,
        line_height_px: u32,
        viewport_h_px: u32,
    ) -> Self {
        let lh = line_height_px.max(1);
        Self {
            widget_id,
            label: sanitize_line(&label.into(), MAX_TEXT_AREA_LINE_BYTES),
            placeholder: sanitize_line(&placeholder.into(), MAX_TEXT_AREA_LINE_BYTES),
            lines: vec![String::new()],
            total_bytes: 0,
            cursor_line: 0,
            cursor_col: 0,
            viewport: VirtualViewport::uniform(1, lh, viewport_h_px),
            line_height_px: lh,
            disabled: false,
            read_only: false,
            focused: false,
        }
    }

    /// Populates initial multi-line content, sanitized and capped.
    #[must_use]
    pub fn with_text(mut self, raw: &str) -> Self {
        self.set_text(raw);
        self
    }

    /// Marks this text area disabled.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks this text area read-only.
    #[must_use]
    pub const fn with_read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows retained lines.
    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Returns joined text using `\n`.
    #[must_use]
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    /// Returns `(cursor_line, cursor_col_char)`.
    #[must_use]
    pub const fn cursor(&self) -> (usize, usize) {
        (self.cursor_line, self.cursor_col)
    }

    /// Returns the line count (`>= 1`).
    #[must_use]
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// Returns retained UTF-8 byte count across all lines.
    #[must_use]
    pub const fn total_bytes(&self) -> usize {
        self.total_bytes
    }

    /// Borrows the underlying [`VirtualViewport`].
    #[must_use]
    pub const fn viewport(&self) -> &VirtualViewport {
        &self.viewport
    }

    /// Replaces content with sanitized lines capped at `MAX_TEXT_AREA_LINES` and `MAX_TEXT_AREA_TOTAL_BYTES`.
    pub fn set_text(&mut self, raw: &str) {
        let mut out = Vec::new();
        let mut used = 0usize;
        for part in raw.split('\n').take(MAX_TEXT_AREA_LINES) {
            let rem = MAX_TEXT_AREA_TOTAL_BYTES.saturating_sub(used);
            if rem == 0 {
                break;
            }
            let cap = rem.min(MAX_TEXT_AREA_LINE_BYTES);
            let cleaned = sanitize_line(part, cap);
            used = used.saturating_add(cleaned.len());
            out.push(cleaned);
        }
        if out.is_empty() {
            out.push(String::new());
        }
        self.lines = out;
        self.total_bytes = used;
        self.cursor_line = self.cursor_line.min(self.lines.len().saturating_sub(1));
        self.cursor_col = self.cursor_col.min(
            self.lines
                .get(self.cursor_line)
                .map_or(0, |l| l.chars().count()),
        );
        self.sync_viewport();
    }

    fn sync_viewport(&mut self) {
        let vp_h = self.viewport.viewport_h_px();
        let prev = self.viewport.scroll_y_px();
        self.viewport = VirtualViewport::uniform(self.lines.len(), self.line_height_px, vp_h);
        self.viewport.set_scroll_y(prev);
        self.viewport.ensure_line_visible(self.cursor_line);
    }

    fn clamp_col(&mut self) {
        let len = self
            .lines
            .get(self.cursor_line)
            .map_or(0, |l| l.chars().count());
        self.cursor_col = self.cursor_col.min(len);
    }

    fn insert_char(&mut self, ch: char) -> bool {
        if ch.is_control() || self.read_only {
            return false;
        }
        let mut buf = [0u8; 4];
        let s = ch.encode_utf8(&mut buf);
        let cleaned = strip_unsafe_ui_chars(s);
        if cleaned.is_empty() {
            return false;
        }
        let add_len = cleaned.len();
        if self.total_bytes.saturating_add(add_len) > MAX_TEXT_AREA_TOTAL_BYTES {
            return false;
        }
        let Some(line) = self.lines.get_mut(self.cursor_line) else {
            return false;
        };
        if line.len().saturating_add(add_len) > MAX_TEXT_AREA_LINE_BYTES {
            return false;
        }
        let byte_idx = char_to_byte(line, self.cursor_col);
        line.insert_str(byte_idx, &cleaned);
        self.total_bytes = self.total_bytes.saturating_add(add_len);
        self.cursor_col = self.cursor_col.saturating_add(cleaned.chars().count());
        true
    }

    fn split_line(&mut self) -> bool {
        if self.read_only || self.lines.len() >= MAX_TEXT_AREA_LINES {
            return false;
        }
        let Some(line) = self.lines.get_mut(self.cursor_line) else {
            return false;
        };
        let byte_idx = char_to_byte(line, self.cursor_col);
        let tail = line.split_off(byte_idx);
        self.cursor_line = self.cursor_line.saturating_add(1);
        self.cursor_col = 0;
        self.lines.insert(self.cursor_line, tail);
        self.sync_viewport();
        true
    }

    fn backspace(&mut self) -> bool {
        if self.read_only {
            return false;
        }
        if self.cursor_col > 0 {
            let Some(line) = self.lines.get_mut(self.cursor_line) else {
                return false;
            };
            let prev_col = self.cursor_col - 1;
            let start = char_to_byte(line, prev_col);
            let end = char_to_byte(line, self.cursor_col);
            if end > start {
                line.replace_range(start..end, "");
                self.total_bytes = self.total_bytes.saturating_sub(end - start);
                self.cursor_col = prev_col;
                return true;
            }
            return false;
        }
        if self.cursor_line == 0 {
            return false;
        }
        let cur_len = self.lines.get(self.cursor_line).map_or(0, String::len);
        let prev_len = self.lines.get(self.cursor_line - 1).map_or(0, String::len);
        if prev_len.saturating_add(cur_len) > MAX_TEXT_AREA_LINE_BYTES {
            return false;
        }
        let removed = self.lines.remove(self.cursor_line);
        self.cursor_line -= 1;
        if let Some(prev) = self.lines.get_mut(self.cursor_line) {
            self.cursor_col = prev.chars().count();
            prev.push_str(&removed);
        }
        self.sync_viewport();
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
        if !self.focused || self.disabled {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        let page_rows = (self.viewport.viewport_h_px() / self.line_height_px).max(1) as usize;
        match key {
            WidgetKey::Left => {
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                    WidgetAction::Redraw
                } else if self.cursor_line > 0 {
                    self.cursor_line -= 1;
                    self.cursor_col = self
                        .lines
                        .get(self.cursor_line)
                        .map_or(0, |l| l.chars().count());
                    self.viewport.ensure_line_visible(self.cursor_line);
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Right => {
                let len = self
                    .lines
                    .get(self.cursor_line)
                    .map_or(0, |l| l.chars().count());
                if self.cursor_col < len {
                    self.cursor_col += 1;
                    WidgetAction::Redraw
                } else if self.cursor_line.saturating_add(1) < self.lines.len() {
                    self.cursor_line += 1;
                    self.cursor_col = 0;
                    self.viewport.ensure_line_visible(self.cursor_line);
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Up => {
                if self.cursor_line > 0 {
                    self.cursor_line -= 1;
                    self.clamp_col();
                    self.viewport.ensure_line_visible(self.cursor_line);
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Down => {
                if self.cursor_line.saturating_add(1) < self.lines.len() {
                    self.cursor_line += 1;
                    self.clamp_col();
                    self.viewport.ensure_line_visible(self.cursor_line);
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::PageUp => {
                let next = self.cursor_line.saturating_sub(page_rows);
                if next != self.cursor_line {
                    self.cursor_line = next;
                    self.clamp_col();
                    self.viewport.ensure_line_visible(self.cursor_line);
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::PageDown => {
                let max_l = self.lines.len().saturating_sub(1);
                let next = self.cursor_line.saturating_add(page_rows).min(max_l);
                if next != self.cursor_line {
                    self.cursor_line = next;
                    self.clamp_col();
                    self.viewport.ensure_line_visible(self.cursor_line);
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Home => {
                if self.cursor_col != 0 {
                    self.cursor_col = 0;
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::End => {
                let end = self
                    .lines
                    .get(self.cursor_line)
                    .map_or(0, |l| l.chars().count());
                if self.cursor_col != end {
                    self.cursor_col = end;
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Enter => {
                if self.split_line() {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Backspace => {
                if self.backspace() {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Char(ch) => {
                if self.insert_char(*ch) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits `O(visible)` text rows, scrollbar, hit entry, and `TextInput` ARIA (`0` Band 2).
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
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;
        if self.focused && !self.disabled {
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

        let is_empty = self.total_bytes == 0 && self.lines.len() == 1;
        let max_rows = (bounds.height / row_h).clamp(1, 256) as usize;
        let first_vis = (self.viewport.scroll_y_px() / row_h) as usize;
        let end_vis = first_vis.saturating_add(max_rows).min(self.lines.len());
        let range = first_vis.min(self.lines.len())..end_vis;

        for (slot, line_idx) in range.enumerate() {
            let ry = bounds.y.saturating_add(
                i32::try_from(u32::try_from(slot).unwrap_or(0).saturating_mul(row_h))
                    .unwrap_or(i32::MAX),
            );
            let is_cur = self.focused && line_idx == self.cursor_line;
            let rbg = if is_cur { tokens.selection_bg } else { bg };
            let rrect = Rect::new(bounds.x, ry, body_w, row_h.min(bounds.height));
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: rrect,
                color_argb: rbg,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            })?;
            if inner_w > 0 && bounds.height > 0 {
                let owned_line = if is_empty && line_idx == 0 {
                    None
                } else {
                    self.lines
                        .get(line_idx)
                        .map(|raw| sanitize_line(raw, MAX_TEXT_AREA_LINE_BYTES))
                };
                let text = if is_empty && line_idx == 0 {
                    self.placeholder.as_str()
                } else {
                    owned_line.as_deref().unwrap_or("")
                };
                let rfg = if self.disabled || is_empty {
                    tokens.disabled_fg
                } else if is_cur {
                    tokens.selection_fg
                } else {
                    tokens.status_info
                };
                if !text.is_empty() {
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
                        text,
                    )?;
                }
            }
        }

        if self.lines.len() > max_rows && bounds.width >= 8 && bounds.height >= 8 {
            self.viewport
                .emit_scrollbar_with_context(bounds, bg, tokens.focus_ring, ctx)?;
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            if self.disabled {
                flags = flags.with(A11yStateFlags::DISABLED);
            }
            if self.read_only {
                flags = flags.with(A11yStateFlags::READ_ONLY);
            }
            let first = self
                .lines
                .first()
                .map(|raw| sanitize_line(raw, MAX_TEXT_AREA_LINE_BYTES))
                .unwrap_or_default();
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::TextInput,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                &first,
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for TextArea {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::TextInput
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_area_bounds_oversized_line_and_redacts_split_secrets() {
        let mut area = TextArea::new(WidgetId(7), "Notes", "Type here", 16, 128);
        let mut hostile = "pass\u{200C}word=taleak99 \u{202E}".to_owned();
        hostile.push_str(&"z".repeat(128 * 1024));
        area.set_text(&hostile);
        let text = area.text();
        assert!(text.len() <= MAX_TEXT_AREA_LINE_BYTES);
        assert!(!text.contains("taleak99"));
        assert!(!text.chars().any(pn_core::is_unsafe_ui_char));
    }
}
