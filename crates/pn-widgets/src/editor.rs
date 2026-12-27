//! Pull-based virtualized code editor widget with complex-script promotion and `AccessKit` spec.

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, SrxDisplayList, WidgetId,
};
use pn_layout::{ByteOffset, LineRenderPath, classify_line};
use pn_sbc::{GLYPH_HEIGHT, GLYPH_WIDTH, SbcThemeId, theme_swatches};

use crate::primitives::{HitMap, PaintContext, RenderContext, SurfaceProfile};
use crate::viewport::{SCROLLBAR_WIDTH_PX, VirtualViewport};
use crate::{clamp_i64_to_i32, clamp_u32_to_i32, sanitize_a11y_label};

const GUTTER_WIDTH_PX: u32 = 40;

fn floor_char_boundary_safe(s: &str, idx: usize) -> usize {
    let mut i = idx.min(s.len());
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// Line and UTF-8 byte column caret coordinate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaretPos {
    pub line: usize,
    pub byte_col: ByteOffset,
}

/// Telemetry emitted after painting visible rows of [`CodeEditorWidget`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditorPaintStats {
    pub visible_lines: usize,
    pub glyph_slab_lines: usize,
    pub shaped_run_lines: usize,
    pub ime_underline_emitted: bool,
}

/// Retained pull-based code editor painting only lines inside [`VirtualViewport::visible_range`].
#[derive(Clone, Debug)]
pub struct CodeEditorWidget {
    a11y_id: u64,
    label: String,
    lines: Vec<String>,
    viewport: VirtualViewport,
    caret: CaretPos,
    selection_anchor: Option<CaretPos>,
    ime_preedit_active: bool,
    buffer_rev: u64,
    line_height_px: u32,
}

impl CodeEditorWidget {
    /// Creates an editor widget using the default `8 x 16` cell height.
    #[must_use]
    pub fn new(
        a11y_id: u64,
        label: impl Into<String>,
        lines: Vec<String>,
        viewport_h_px: u32,
    ) -> Self {
        let line_height_px = GLYPH_HEIGHT as u32;
        let viewport = VirtualViewport::uniform(lines.len(), line_height_px, viewport_h_px);
        let label_str = label.into();
        Self {
            a11y_id,
            label: sanitize_a11y_label(&label_str),
            lines,
            viewport,
            caret: CaretPos {
                line: 0,
                byte_col: ByteOffset(0),
            },
            selection_anchor: None,
            ime_preedit_active: false,
            buffer_rev: 0,
            line_height_px,
        }
    }

    /// Moves the caret if `line` and UTF-8 `byte_col` are valid, scrolling the line into view.
    pub fn set_caret(&mut self, line: usize, byte_col: ByteOffset) -> bool {
        let Some(text) = self.lines.get(line) else {
            return false;
        };
        if !text.is_char_boundary(byte_col.0) {
            return false;
        }
        self.caret = CaretPos { line, byte_col };
        self.viewport.ensure_line_visible(line);
        true
    }

    /// Sets the optional selection anchor coordinate.
    pub fn set_selection_anchor(&mut self, anchor: Option<CaretPos>) {
        self.selection_anchor = anchor;
    }

    /// Returns the optional selection anchor coordinate.
    #[must_use]
    pub const fn selection_anchor(&self) -> Option<CaretPos> {
        self.selection_anchor
    }

    /// Updates IME preedit composition state.
    pub fn set_ime_preedit(&mut self, active: bool) {
        self.ime_preedit_active = active;
    }

    /// Updates the monotonic `BufferRev` revision counter.
    pub fn set_buffer_rev(&mut self, rev: u64) {
        self.buffer_rev = rev;
    }

    /// Borrows the virtual scroll viewport.
    #[must_use]
    pub const fn viewport(&self) -> &VirtualViewport {
        &self.viewport
    }

    /// Mutably borrows the virtual scroll viewport.
    pub fn viewport_mut(&mut self) -> &mut VirtualViewport {
        &mut self.viewport
    }

    /// Returns the active caret position.
    #[must_use]
    pub const fn caret(&self) -> CaretPos {
        self.caret
    }

    /// Returns the current `BufferRev` counter.
    #[must_use]
    pub const fn buffer_rev(&self) -> u64 {
        self.buffer_rev
    }

    /// Emits display-list ops strictly for visible lines inside `bounds` through [`PaintContext`].
    ///
    /// Each complex-script row registers its text in the shared shaped-run table and emits
    /// `ShapedRun` with the returned table id. Hosts register each table entry with the
    /// compositor before `submit_frame`. When the table is full, the row degrades to `GlyphSlab`.
    pub fn paint_with_context(
        &self,
        bounds: Rect,
        ctx: &mut PaintContext<'_>,
    ) -> Result<EditorPaintStats, DisplayListError> {
        let theme = ctx.render().theme;
        let swatches = theme_swatches(theme);
        let gutter_w = GUTTER_WIDTH_PX.min(bounds.width / 4);
        let text_x = bounds.x.saturating_add(clamp_u32_to_i32(gutter_w));
        let text_w = bounds
            .width
            .saturating_sub(gutter_w)
            .saturating_sub(SCROLLBAR_WIDTH_PX);

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: swatches.bg_canvas,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;
        ctx.push_chrome_op(DisplayOp::HairlineRule {
            x0: text_x,
            y0: bounds.y,
            x1: text_x,
            y1: bounds.y.saturating_add(clamp_u32_to_i32(bounds.height)),
            color_argb: swatches.border,
        })?;

        ctx.push_glyph_op(DisplayOp::ClipPush {
            rect: bounds,
            radius_px: 0,
        })?;

        let range = self.viewport.visible_range();
        let scroll_y = self.viewport.scroll_y_px();
        let mut visible_lines = 0usize;
        let mut glyph_slab_lines = 0usize;
        let mut shaped_run_lines = 0usize;
        let mut ime_underline_emitted = false;

        for line_idx in range {
            let Some(line) = self.lines.get(line_idx) else {
                continue;
            };
            let Some(line_y_doc) = self.viewport.y_of_line(line_idx) else {
                continue;
            };
            let y_rel = i64::from(line_y_doc) - i64::from(scroll_y);
            let y = bounds.y.saturating_add(clamp_i64_to_i32(y_rel));
            let row_rect = Rect::new(text_x, y, text_w, self.line_height_px);
            let is_caret_line = line_idx == self.caret.line;
            let row_bg = if is_caret_line {
                swatches.bg_recessed
            } else {
                swatches.bg_canvas
            };

            if is_caret_line {
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: row_rect,
                    color_argb: swatches.bg_recessed,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
            }

            visible_lines = visible_lines.saturating_add(1);
            // `draw_shaped_run` resolves text only by the table id, so the op must carry the
            // id that `push_shaped_run_text` returns. A full table degrades to `GlyphSlab`.
            let shaped_run_id = match classify_line(line) {
                LineRenderPath::ShapedComplex => ctx.push_shaped_run_text(line),
                LineRenderPath::MonospaceGlyphGrid => None,
            };
            if let Some(run_id) = shaped_run_id {
                ctx.push_glyph_op(DisplayOp::ShapedRun {
                    rect: row_rect,
                    fg_argb: swatches.fg_primary,
                    run_id,
                })?;
                shaped_run_lines = shaped_run_lines.saturating_add(1);
            } else if let Some((glyph_offset, glyph_len)) = ctx.push_glyph_text(line) {
                let cols = (text_w / (GLYPH_WIDTH as u32)).max(1).min(u16::MAX as u32) as u16;
                ctx.push_glyph_op(DisplayOp::GlyphSlab {
                    rect: row_rect,
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: self.line_height_px as u16,
                    fg_argb: swatches.fg_primary,
                    bg_argb: row_bg,
                    glyph_offset,
                    glyph_len,
                })?;
                glyph_slab_lines = glyph_slab_lines.saturating_add(1);
            }

            if line_idx == self.caret.line {
                let col_end = floor_char_boundary_safe(line, self.caret.byte_col.0);
                let col_chars = i32::try_from(line[..col_end].chars().count()).unwrap_or(i32::MAX);
                let cx = text_x.saturating_add(col_chars.saturating_mul(GLYPH_WIDTH as i32));
                ctx.push_glyph_op(DisplayOp::FillRect {
                    rect: Rect::new(cx, y, 2, self.line_height_px),
                    color_argb: swatches.accent,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
                if self.ime_preedit_active {
                    let ime_off = clamp_u32_to_i32(self.line_height_px.saturating_sub(2));
                    ctx.push_glyph_op(DisplayOp::ImeUnderline {
                        x: cx,
                        y: y.saturating_add(ime_off),
                        width: (GLYPH_WIDTH as u32).saturating_mul(2),
                        color_argb: swatches.accent,
                        dashed: true,
                    })?;
                    ime_underline_emitted = true;
                }
            }
        }

        ctx.push_glyph_op(DisplayOp::ClipPop)?;
        self.viewport.emit_scrollbar_with_context(
            bounds,
            swatches.bg_recessed,
            swatches.border,
            ctx,
        )?;

        let _ = ctx.register_hit(WidgetId(self.a11y_id), RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let value = self.lines.get(self.caret.line).map_or("", String::as_str);
            let _ = aria.push_node(
                self.a11y_id,
                None,
                self.a11y_role(),
                bounds,
                A11yStateFlags::default(),
                A11yLivePoliteness::Off,
                &self.label,
                value,
                "",
            );
        }

        Ok(EditorPaintStats {
            visible_lines,
            glyph_slab_lines,
            shaped_run_lines,
            ime_underline_emitted,
        })
    }

    /// Emits display-list ops strictly for visible lines inside `bounds`.
    pub fn paint(
        &self,
        bounds: Rect,
        theme: SbcThemeId,
        list: &mut SrxDisplayList,
    ) -> Result<EditorPaintStats, DisplayListError> {
        let render = RenderContext::new(theme, SurfaceProfile::Desktop, false, 0);
        let mut glyph_buf = String::new();
        let mut shaped_runs = Vec::new();
        let mut hit_map = HitMap::new();
        let mut ctx = PaintContext::new(
            list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            None,
            &render,
        );
        self.paint_with_context(bounds, &mut ctx)
    }
}

impl A11yNodeSpec for CodeEditorWidget {
    fn a11y_id(&self) -> u64 {
        self.a11y_id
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
    fn active_caret_line_emits_recessed_highlight_fill() {
        let editor = CodeEditorWidget::new(
            1,
            "Editor",
            vec!["line zero".to_owned(), "line one".to_owned()],
            64,
        );
        let bounds = Rect::new(0, 0, 320, 64);
        let swatches = theme_swatches(SbcThemeId::SharbhDark);
        let mut list = SrxDisplayList::new();
        let Ok(stats) = editor.paint(bounds, SbcThemeId::SharbhDark, &mut list) else {
            panic!("editor paint failed");
        };
        assert_eq!(stats.visible_lines, 2);
        assert_eq!(stats.glyph_slab_lines, 2);
        let has_active_fill = list.ops().iter().any(|t| {
            t.band == RenderBand::Chrome
                && matches!(
                    t.op,
                    DisplayOp::FillRect {
                        rect,
                        color_argb,
                        radius_px: 0,
                        ..
                    } if rect.y == bounds.y && color_argb == swatches.bg_recessed
                )
        });
        assert!(has_active_fill, "missing active caret-line highlight fill");
    }

    #[test]
    fn sanitizes_a11y_label_and_clamps_large_coordinates_without_wrapping() {
        let editor = CodeEditorWidget::new(
            2,
            "Code\x1b[31m\u{202E}Editor\u{200B}",
            vec!["alpha".to_owned()],
            64,
        );
        assert_eq!(editor.a11y_label(), "Code[31mEditor");

        let bounds = Rect::new(0, 10, 320, u32::MAX);
        let mut list = SrxDisplayList::new();
        let res = editor.paint(bounds, SbcThemeId::SharbhDark, &mut list);
        assert!(res.is_ok());
        let has_positive_rule = list.ops().iter().any(|t| {
            matches!(
                t.op,
                DisplayOp::HairlineRule { y0, y1, .. } if y0 == 10 && y1 == i32::MAX
            )
        });
        assert!(has_positive_rule, "large height must saturate to i32::MAX");
        assert_eq!(clamp_i64_to_i32(i64::from(u32::MAX)), i32::MAX);
        assert_eq!(clamp_i64_to_i32(-i64::from(u32::MAX)), i32::MIN);
        assert_eq!(floor_char_boundary_safe("a中b", 2), 1);
    }
}
