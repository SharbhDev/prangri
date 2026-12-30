//! Virtualized ring-buffered [`TerminalPane`] composite (`ADR-0010`, `M3B` Batch 7).

use std::collections::VecDeque;

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, sanitize_bounded_ui_text,
};

use crate::primitives::{PaintContext, SurfaceMetrics, VirtualViewport, WidgetAction};

/// Hard upper bound on scrollback lines retained inside one [`TerminalPane`].
pub const MAX_TERMINAL_LINES: usize = 2_048;

/// Hard upper bound on UTF-8 bytes retained for one terminal line.
pub const MAX_TERMINAL_LINE_BYTES: usize = 512;

fn sanitize_terminal_text(raw: &str) -> String {
    sanitize_bounded_ui_text(raw, MAX_TERMINAL_LINE_BYTES)
}

/// Non-color line kind prefix for [`TerminalPane`] rows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TerminalLineKind {
    #[default]
    Output,
    Command,
    Error,
}

impl TerminalLineKind {
    /// Returns the non-color ASCII row prefix.
    #[must_use]
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Output => "  ",
            Self::Command => "$ ",
            Self::Error => "! ",
        }
    }
}

/// Single sanitized line retained in a [`TerminalPane`] ring buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalLine {
    pub id: u64,
    pub kind: TerminalLineKind,
    pub text: String,
}

impl TerminalLine {
    /// Creates a sanitized [`TerminalLine`].
    #[must_use]
    pub fn new(id: u64, kind: TerminalLineKind, text: impl Into<String>) -> Self {
        Self {
            id,
            kind,
            text: sanitize_terminal_text(&text.into()),
        }
    }

    fn format_row(&self) -> String {
        format!("{}{}", self.kind.prefix(), self.text)
    }
}

/// Virtualized scrollback pane with `[TAIL]`/`[HOLD]` state (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalPane {
    widget_id: WidgetId,
    label: String,
    lines: VecDeque<TerminalLine>,
    viewport: VirtualViewport,
    follow_tail: bool,
    selected_line: Option<usize>,
    focused: bool,
    line_h_px: u32,
}

impl TerminalPane {
    /// Creates an empty [`TerminalPane`] with tail-following enabled.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        line_h_px: u32,
        viewport_h_px: u32,
    ) -> Self {
        let lh = line_h_px.max(1);
        Self {
            widget_id,
            label: sanitize_terminal_text(&label.into()),
            lines: VecDeque::new(),
            viewport: VirtualViewport::uniform(0, lh, viewport_h_px),
            follow_tail: true,
            selected_line: None,
            focused: false,
            line_h_px: lh,
        }
    }

    /// Appends one sanitized line, evicting oldest when exceeding `MAX_TERMINAL_LINES`.
    pub fn push_line(&mut self, mut line: TerminalLine) {
        line.text = sanitize_terminal_text(&line.text);
        if self.lines.len() >= MAX_TERMINAL_LINES {
            let _ = self.lines.pop_front();
            self.selected_line = self.selected_line.and_then(|idx| idx.checked_sub(1));
        }
        self.lines.push_back(line);
        self.sync_viewport(self.viewport.viewport_h_px(), self.line_h_px);
        if self.follow_tail {
            self.viewport.set_scroll_y(self.viewport.max_scroll_y_px());
        }
    }

    /// Clears all buffered scrollback lines.
    pub fn clear(&mut self) {
        self.lines.clear();
        self.selected_line = None;
        self.viewport = VirtualViewport::uniform(0, self.line_h_px, self.viewport.viewport_h_px());
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows buffered terminal lines.
    #[must_use]
    pub fn lines(&self) -> &VecDeque<TerminalLine> {
        &self.lines
    }

    /// Reports whether new lines snap scroll to the bottom.
    #[must_use]
    pub const fn follow_tail(&self) -> bool {
        self.follow_tail
    }

    /// Enables or disables tail-following mode.
    pub fn set_follow_tail(&mut self, follow: bool) {
        self.follow_tail = follow;
        if follow {
            self.viewport.set_scroll_y(self.viewport.max_scroll_y_px());
        }
    }

    /// Returns the selected line index, if any.
    #[must_use]
    pub const fn selected_line(&self) -> Option<usize> {
        self.selected_line
    }

    /// Borrows the internal [`VirtualViewport`].
    #[must_use]
    pub const fn viewport(&self) -> &VirtualViewport {
        &self.viewport
    }

    fn sync_viewport(&mut self, body_h: u32, cell_h: u32) {
        let prev = self.viewport.scroll_y_px();
        self.viewport = VirtualViewport::uniform(self.lines.len(), cell_h.max(1), body_h);
        self.viewport.set_scroll_y(prev);
    }

    /// Handles normalized keyboard, wheel, and focus events.
    pub fn handle_event(
        &mut self,
        event: &WidgetEvent,
        bounds: Rect,
        metrics: SurfaceMetrics,
    ) -> WidgetAction {
        let cell_h = u32::from(metrics.cell_h.max(1));
        let hdr_h = cell_h.saturating_add(2).min(bounds.height);
        let body_h = bounds.height.saturating_sub(hdr_h);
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
            WidgetEvent::Wheel { delta_y, .. } if self.focused => {
                self.sync_viewport(body_h, cell_h);
                let prev = self.viewport.scroll_y_px();
                self.viewport.scroll_by(*delta_y);
                if *delta_y < 0 {
                    self.follow_tail = false;
                } else if self.viewport.scroll_y_px() == self.viewport.max_scroll_y_px() {
                    self.follow_tail = true;
                }
                if self.viewport.scroll_y_px() != prev {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetEvent::Key { key, modifiers, .. }
                if self.focused && !modifiers.ctrl && !modifiers.alt && !modifiers.meta =>
            {
                self.sync_viewport(body_h, cell_h);
                let prev = self.viewport.scroll_y_px();
                match key {
                    WidgetKey::Up => {
                        self.follow_tail = false;
                        self.viewport
                            .scroll_by(-(i32::try_from(cell_h).unwrap_or(16)));
                        if let Some(sel) = self.selected_line {
                            self.selected_line = Some(sel.saturating_sub(1));
                        } else if !self.lines.is_empty() {
                            self.selected_line = Some(self.lines.len() - 1);
                        }
                        WidgetAction::Redraw
                    }
                    WidgetKey::PageUp => {
                        self.follow_tail = false;
                        self.viewport
                            .scroll_by(-(i32::try_from(body_h.max(cell_h)).unwrap_or(i32::MAX)));
                        if self.viewport.scroll_y_px() != prev {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Home => {
                        self.follow_tail = false;
                        self.viewport.set_scroll_y(0);
                        self.selected_line = if self.lines.is_empty() { None } else { Some(0) };
                        WidgetAction::Redraw
                    }
                    WidgetKey::Down => {
                        self.viewport.scroll_by(i32::try_from(cell_h).unwrap_or(16));
                        if self.viewport.scroll_y_px() == self.viewport.max_scroll_y_px() {
                            self.follow_tail = true;
                        }
                        if self.viewport.scroll_y_px() != prev {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::PageDown => {
                        self.viewport
                            .scroll_by(i32::try_from(body_h.max(cell_h)).unwrap_or(i32::MAX));
                        if self.viewport.scroll_y_px() == self.viewport.max_scroll_y_px() {
                            self.follow_tail = true;
                        }
                        if self.viewport.scroll_y_px() != prev {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::End => {
                        self.follow_tail = true;
                        self.viewport.set_scroll_y(self.viewport.max_scroll_y_px());
                        self.selected_line = self.lines.len().checked_sub(1);
                        WidgetAction::Redraw
                    }
                    WidgetKey::Enter => {
                        if let Some(idx) = self.selected_line
                            && idx < self.lines.len()
                        {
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
            _ => WidgetAction::None,
        }
    }

    /// Emits header status tag, clipped virtualized terminal rows, and `Terminal` ARIA.
    pub fn paint(
        &mut self,
        ctx: &mut PaintContext<'_>,
        bounds: Rect,
    ) -> Result<(), DisplayListError> {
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
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: Rect::new(bounds.x, bounds.y, bounds.width, hdr_h),
            color_argb: swatches.bg_recessed,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;
        let inner_w = bounds.width.saturating_sub(6);
        if inner_w > 0 && hdr_h > 0 {
            let tag = if self.follow_tail { "[TAIL]" } else { "[HOLD]" };
            let hdr_text = format!("{} {tag} ({})", self.label, self.lines.len());
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let th = cell_h.min(hdr_h);
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    bounds.x.saturating_add(3),
                    bounds.y.saturating_add(1),
                    inner_w,
                    th,
                ),
                cols,
                1,
                swatches.accent,
                swatches.bg_recessed,
                &hdr_text,
            )?;
        }

        let body_y = bounds
            .y
            .saturating_add(i32::try_from(hdr_h).unwrap_or(i32::MAX));
        let body_h = bounds.height.saturating_sub(hdr_h);
        if body_h > 0 {
            self.sync_viewport(body_h, cell_h);
            let show_scrollbar = bounds.width >= 8;
            let text_w = if show_scrollbar {
                bounds.width.saturating_sub(10)
            } else {
                inner_w
            };
            let visible = self.viewport.visible_range();
            let max_rows = ((body_h / cell_h).saturating_add(1)).clamp(1, 256) as usize;
            let end = visible.end.min(visible.start.saturating_add(max_rows));
            let bottom = bounds
                .y
                .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
            if text_w > 0 {
                let cols = (text_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                for (offset, idx) in (visible.start..end).enumerate() {
                    let Some(line) = self.lines.get(idx) else {
                        break;
                    };
                    let ry = body_y.saturating_add(
                        i32::try_from((offset as u32).saturating_mul(cell_h)).unwrap_or(i32::MAX),
                    );
                    let avail_i32 = bottom.saturating_sub(ry);
                    if avail_i32 <= 0 {
                        break;
                    }
                    let rh = cell_h.min(avail_i32 as u32);
                    let fg = match line.kind {
                        TerminalLineKind::Output => swatches.fg_primary,
                        TerminalLineKind::Command => swatches.accent,
                        TerminalLineKind::Error => tokens.status_fail,
                    };
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(bounds.x.saturating_add(3), ry, text_w, rh),
                        cols,
                        1,
                        fg,
                        bg,
                        &line.format_row(),
                    )?;
                }
            }
            if show_scrollbar {
                self.viewport.emit_scrollbar_with_context(
                    Rect::new(bounds.x, body_y, bounds.width, body_h),
                    swatches.bg_recessed,
                    swatches.border,
                    ctx,
                )?;
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let val = format!("{} lines", self.lines.len());
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Terminal,
                bounds,
                flags,
                A11yLivePoliteness::Polite,
                &self.label,
                &val,
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for TerminalPane {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Terminal
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_pane_bounds_raw_scan_and_redacts_split_secrets() {
        let mut hostile = "pass\u{200C}word=termleak99 \u{202E}\u{1BCA0}".to_owned();
        hostile.push_str(&"t".repeat(128 * 1024));
        let line = TerminalLine::new(1, TerminalLineKind::Output, &hostile);
        assert!(line.text.len() <= MAX_TERMINAL_LINE_BYTES);
        assert!(!line.text.contains("termleak99"));
        assert!(!line.text.chars().any(pn_core::is_unsafe_ui_char));
    }
}
