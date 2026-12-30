//! Virtualized pure-Rust [`MarkdownViewer`] composite (`ADR-0010`, `M3B` Batch 9).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, sanitize_bounded_ui_text,
};

use crate::primitives::{PaintContext, SurfaceMetrics, VirtualViewport, WidgetAction};

/// Hard upper bound on parsed lines retained inside one [`MarkdownViewer`].
pub const MAX_MARKDOWN_LINES: usize = 1_024;

/// Hard upper bound on UTF-8 bytes retained for one markdown line or viewer title.
pub const MAX_MARKDOWN_LINE_BYTES: usize = 256;

fn truncate_md_bytes(mut text: String) -> String {
    if text.len() > MAX_MARKDOWN_LINE_BYTES {
        let mut end = MAX_MARKDOWN_LINE_BYTES;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
    text
}

fn sanitize_md_text(raw: &str) -> String {
    sanitize_bounded_ui_text(raw, MAX_MARKDOWN_LINE_BYTES)
}

/// Structural block classification for one rendered markdown row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MarkdownBlockKind {
    Heading1,
    Heading2,
    Heading3,
    Bullet,
    Quote,
    Code,
    Rule,
    #[default]
    Paragraph,
}

impl MarkdownBlockKind {
    const fn prefix(self) -> &'static str {
        match self {
            Self::Heading1 => "# ",
            Self::Heading2 => "## ",
            Self::Heading3 => "### ",
            Self::Bullet => "* ",
            Self::Quote => "> ",
            Self::Code => "| ",
            Self::Rule => "---",
            Self::Paragraph => "  ",
        }
    }
}

/// One sanitized, line-oriented markdown block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownLine {
    pub kind: MarkdownBlockKind,
    pub text: String,
}

/// Parses bounded CommonMark-subset source into sanitized [`MarkdownLine`] rows.
#[must_use]
pub fn parse_markdown_lines(source: &str) -> Vec<MarkdownLine> {
    let mut out = Vec::new();
    let mut in_code = false;
    for raw in source.lines() {
        if out.len() >= MAX_MARKDOWN_LINES {
            break;
        }
        let clean_raw = sanitize_bounded_ui_text(raw, MAX_MARKDOWN_LINE_BYTES + 4);
        let trimmed = clean_raw.trim_start();
        if trimmed.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            out.push(MarkdownLine {
                kind: MarkdownBlockKind::Code,
                text: truncate_md_bytes(clean_raw),
            });
            continue;
        }
        let (kind, body) = if let Some(rest) = trimmed.strip_prefix("### ") {
            (MarkdownBlockKind::Heading3, rest)
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            (MarkdownBlockKind::Heading2, rest)
        } else if let Some(rest) = trimmed.strip_prefix("# ") {
            (MarkdownBlockKind::Heading1, rest)
        } else if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            (MarkdownBlockKind::Bullet, rest)
        } else if let Some(rest) = trimmed.strip_prefix("> ") {
            (MarkdownBlockKind::Quote, rest)
        } else if trimmed.trim_end() == "---" || trimmed.trim_end() == "***" {
            (MarkdownBlockKind::Rule, "")
        } else {
            (MarkdownBlockKind::Paragraph, clean_raw.as_str())
        };
        out.push(MarkdownLine {
            kind,
            text: truncate_md_bytes(body.to_owned()),
        });
    }
    out
}

/// Read-only virtualized markdown document viewer (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownViewer {
    widget_id: WidgetId,
    title: String,
    lines: Vec<MarkdownLine>,
    viewport: VirtualViewport,
    focused: bool,
    row_h_px: u32,
    viewport_h_px: u32,
}

impl MarkdownViewer {
    /// Creates a [`MarkdownViewer`] parsed from `source`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        title: impl Into<String>,
        source: &str,
        row_h_px: u32,
        viewport_h_px: u32,
    ) -> Self {
        let rh = row_h_px.max(1);
        let lines = parse_markdown_lines(source);
        let len = lines.len();
        Self {
            widget_id,
            title: sanitize_md_text(&title.into()),
            lines,
            viewport: VirtualViewport::uniform(len, rh, viewport_h_px),
            focused: false,
            row_h_px: rh,
            viewport_h_px,
        }
    }

    /// Replaces parsed markdown content and resets scroll to top.
    pub fn set_source(&mut self, source: &str) {
        self.lines = parse_markdown_lines(source);
        self.viewport =
            VirtualViewport::uniform(self.lines.len(), self.row_h_px, self.viewport_h_px);
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows parsed markdown lines.
    #[must_use]
    pub fn lines(&self) -> &[MarkdownLine] {
        &self.lines
    }

    /// Borrows the internal [`VirtualViewport`].
    #[must_use]
    pub const fn viewport(&self) -> &VirtualViewport {
        &self.viewport
    }

    fn sync_viewport(&mut self, body_h: u32, cell_h: u32) {
        let prev = self.viewport.scroll_y_px();
        self.viewport =
            VirtualViewport::uniform(self.lines.len(), cell_h.max(1).max(self.row_h_px), body_h);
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
                let step = i32::try_from(cell_h.max(self.row_h_px)).unwrap_or(16);
                let page = i32::try_from(body_h.max(cell_h)).unwrap_or(i32::MAX);
                match key {
                    WidgetKey::Down => self.viewport.scroll_by(step),
                    WidgetKey::Up => self.viewport.scroll_by(-step),
                    WidgetKey::PageDown => self.viewport.scroll_by(page),
                    WidgetKey::PageUp => self.viewport.scroll_by(-page),
                    WidgetKey::Home => self.viewport.set_scroll_y(0),
                    WidgetKey::End => {
                        if let Some(last) = self.lines.len().checked_sub(1) {
                            self.viewport.ensure_line_visible(last);
                        }
                    }
                    _ => return WidgetAction::None,
                }
                if self.viewport.scroll_y_px() != prev {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits header, virtualized styled markdown rows, scrollbar, and `Region` ARIA.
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
            let hdr_text = format!("{} ({} lines)", self.title, self.lines.len());
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    bounds.x.saturating_add(3),
                    bounds.y.saturating_add(1),
                    inner_w,
                    cell_h.min(hdr_h),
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
        let row_h = cell_h.max(self.row_h_px);
        if body_h > 0 {
            self.sync_viewport(body_h, row_h);
            let show_scrollbar = bounds.width >= 8;
            let text_w = if show_scrollbar {
                bounds.width.saturating_sub(10)
            } else {
                inner_w
            };
            let visible = self.viewport.visible_range();
            let max_rows = ((body_h / row_h).saturating_add(1)).clamp(1, 256) as usize;
            let end = visible.end.min(visible.start.saturating_add(max_rows));
            let bottom = bounds
                .y
                .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));

            for (offset, idx) in (visible.start..end).enumerate() {
                let Some(line) = self.lines.get(idx) else {
                    break;
                };
                let ry = body_y.saturating_add(
                    i32::try_from((offset as u32).saturating_mul(row_h)).unwrap_or(i32::MAX),
                );
                let avail_i32 = bottom.saturating_sub(ry);
                if avail_i32 <= 0 {
                    break;
                }
                let rh = row_h.min(avail_i32 as u32);
                let (fg, rbg) = match line.kind {
                    MarkdownBlockKind::Heading1
                    | MarkdownBlockKind::Heading2
                    | MarkdownBlockKind::Heading3 => (swatches.accent, bg),
                    MarkdownBlockKind::Code => (swatches.fg_primary, swatches.bg_recessed),
                    MarkdownBlockKind::Quote | MarkdownBlockKind::Rule => (swatches.fg_muted, bg),
                    MarkdownBlockKind::Bullet => (tokens.status_info, bg),
                    MarkdownBlockKind::Paragraph => (swatches.fg_primary, bg),
                };
                if rbg != bg {
                    ctx.push_chrome_op(DisplayOp::FillRect {
                        rect: Rect::new(
                            bounds.x.saturating_add(1),
                            ry,
                            bounds.width.saturating_sub(2),
                            rh,
                        ),
                        color_argb: rbg,
                        radius_px: 0,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                }
                if text_w > 0 {
                    let cols = (text_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                    let text = if matches!(line.kind, MarkdownBlockKind::Rule) {
                        "---".to_owned()
                    } else {
                        format!("{}{}", line.kind.prefix(), line.text)
                    };
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(bounds.x.saturating_add(3), ry, text_w, cell_h.min(rh)),
                        cols,
                        1,
                        fg,
                        rbg,
                        &text,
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
            let mut flags = A11yStateFlags::default().with(A11yStateFlags::READ_ONLY);
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let val = format!("{} lines", self.lines.len());
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Region,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.title,
                &val,
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for MarkdownViewer {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_markdown_lines_bounds_oversized_line_and_redacts_split_secrets() {
        let mut raw = "### sk-\u{200B}mdleak12345 \u{202E}\u{E0041}".to_owned();
        raw.push_str(&"b".repeat(128 * 1024));
        let lines = parse_markdown_lines(&raw);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].kind, MarkdownBlockKind::Heading3);
        assert!(lines[0].text.len() <= MAX_MARKDOWN_LINE_BYTES);
        assert!(!lines[0].text.contains("mdleak12345"));
        assert!(!lines[0].text.chars().any(pn_core::is_unsafe_ui_char));
    }
}
