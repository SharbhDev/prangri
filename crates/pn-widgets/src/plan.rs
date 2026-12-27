//! Editable plan preview checklist widget with roving focus and risk badges.

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, SrxDisplayList, WidgetId,
};
use pn_sbc::{
    GLYPH_HEIGHT, GLYPH_WIDTH, RiskTier, SbcThemeId, build_theme_palette, sbc_safety_badge,
    theme_swatches,
};

use crate::primitives::{HitMap, PaintContext, RenderContext, SurfaceProfile};
use crate::safety::risk_tier_tag;
use crate::viewport::{SCROLLBAR_WIDTH_PX, VirtualViewport};
use crate::{clamp_i64_to_i32, clamp_u32_to_i32, sanitize_a11y_label, sanitize_inline_text};

/// Action kind for one proposed plan step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanStepKind {
    Read,
    Write,
    Run,
    Delete,
    Network,
}

impl PlanStepKind {
    /// Non-color uppercase bracket tag for a plan step kind.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Read => "[READ]",
            Self::Write => "[EDIT]",
            Self::Run => "[EXEC]",
            Self::Delete => "[DEL]",
            Self::Network => "[NET]",
        }
    }
}

/// One selectable proposal row inside [`PlanChecklistWidget`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanStepItem {
    pub id: u64,
    pub kind: PlanStepKind,
    pub summary: String,
    pub selected: bool,
    pub risk: RiskTier,
}

/// Retained editable plan checklist widget backed by [`VirtualViewport`].
#[derive(Clone, Debug)]
pub struct PlanChecklistWidget {
    a11y_id: u64,
    label: String,
    items: Vec<PlanStepItem>,
    cursor: usize,
    viewport: VirtualViewport,
}

impl PlanChecklistWidget {
    /// Creates a checklist widget whose scrollable body sits below a `16 px` header bar.
    #[must_use]
    pub fn new(
        a11y_id: u64,
        label: impl Into<String>,
        items: Vec<PlanStepItem>,
        viewport_h_px: u32,
    ) -> Self {
        let body_h = viewport_h_px.saturating_sub(GLYPH_HEIGHT as u32);
        let viewport = VirtualViewport::uniform(items.len(), GLYPH_HEIGHT as u32, body_h);
        let label_str = label.into();
        Self {
            a11y_id,
            label: sanitize_a11y_label(&label_str),
            items,
            cursor: 0,
            viewport,
        }
    }

    /// Borrows all plan items.
    #[must_use]
    pub fn items(&self) -> &[PlanStepItem] {
        &self.items
    }

    /// Returns the active roving cursor index.
    #[must_use]
    pub const fn cursor(&self) -> usize {
        self.cursor
    }

    /// Returns the total number of plan items.
    #[must_use]
    pub fn total_count(&self) -> usize {
        self.items.len()
    }

    /// Returns the number of selected plan items.
    #[must_use]
    pub fn selected_count(&self) -> usize {
        self.items.iter().filter(|item| item.selected).count()
    }

    /// Borrows the virtual scroll viewport.
    #[must_use]
    pub const fn viewport(&self) -> &VirtualViewport {
        &self.viewport
    }

    /// Moves the roving cursor up by one item, wrapping at the top.
    pub fn move_up(&mut self) {
        if self.items.is_empty() {
            return;
        }
        self.cursor = if self.cursor == 0 {
            self.items.len() - 1
        } else {
            self.cursor - 1
        };
        self.viewport.ensure_line_visible(self.cursor);
    }

    /// Moves the roving cursor down by one item, wrapping at the bottom.
    pub fn move_down(&mut self) {
        if self.items.is_empty() {
            return;
        }
        self.cursor = (self.cursor + 1) % self.items.len();
        self.viewport.ensure_line_visible(self.cursor);
    }

    /// Toggles selection on the item under the roving cursor.
    pub fn toggle_cursor(&mut self) -> Option<bool> {
        self.toggle_index(self.cursor)
    }

    /// Toggles selection on the item at `index`.
    pub fn toggle_index(&mut self, index: usize) -> Option<bool> {
        let item = self.items.get_mut(index)?;
        item.selected = !item.selected;
        Some(item.selected)
    }

    /// Marks every plan item selected.
    pub fn select_all(&mut self) {
        for item in &mut self.items {
            item.selected = true;
        }
    }

    /// Clears selection on every plan item.
    pub fn clear_all(&mut self) {
        for item in &mut self.items {
            item.selected = false;
        }
    }

    /// Returns the IDs of all currently selected plan items in display order.
    #[must_use]
    pub fn selected_ids(&self) -> Vec<u64> {
        self.items
            .iter()
            .filter(|item| item.selected)
            .map(|item| item.id)
            .collect()
    }

    /// Formats one checklist row with control characters replaced by spaces and BiDi controls stripped.
    #[must_use]
    pub fn format_row(&self, index: usize) -> Option<String> {
        let item = self.items.get(index)?;
        let marker = if index == self.cursor { '>' } else { ' ' };
        let check = if item.selected { 'x' } else { ' ' };
        let clean = sanitize_inline_text(&item.summary);
        Some(format!(
            "{marker} [{check}] {} {} {clean}",
            item.kind.tag(),
            risk_tier_tag(item.risk)
        ))
    }

    /// Paints the checklist header, visible rows, focus highlight, and scrollbar via [`PaintContext`].
    pub fn paint_with_context(
        &self,
        bounds: Rect,
        ctx: &mut PaintContext<'_>,
    ) -> Result<usize, DisplayListError> {
        let theme = ctx.render().theme;
        let cvd_safe = ctx.render().cvd_safe;
        let swatches = theme_swatches(theme);
        let palette = build_theme_palette(theme);
        let row_h = GLYPH_HEIGHT as u32;
        let hdr_h = row_h.min(bounds.height);
        let body_y = bounds.y.saturating_add(clamp_u32_to_i32(hdr_h));
        let body_h = bounds.height.saturating_sub(hdr_h);
        let body_bounds = Rect::new(bounds.x, body_y, bounds.width, body_h);
        let content_w = bounds.width.saturating_sub(SCROLLBAR_WIDTH_PX);
        let cols = (content_w / (GLYPH_WIDTH as u32))
            .max(1)
            .min(u16::MAX as u32) as u16;

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: swatches.bg_canvas,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;

        let hdr_rect = Rect::new(bounds.x, bounds.y, bounds.width, hdr_h);
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: hdr_rect,
            color_argb: swatches.bg_recessed,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;

        let hdr_text = format!(
            "{} ({}/{})",
            self.label,
            self.selected_count(),
            self.total_count()
        );
        if let Some((glyph_offset, glyph_len)) = ctx.push_glyph_text(&hdr_text) {
            let hdr_cols = (bounds.width / (GLYPH_WIDTH as u32))
                .max(1)
                .min(u16::MAX as u32) as u16;
            ctx.push_glyph_op(DisplayOp::GlyphSlab {
                rect: hdr_rect,
                cols: hdr_cols,
                rows: 1,
                cell_w: GLYPH_WIDTH as u16,
                cell_h: hdr_h.max(1) as u16,
                fg_argb: swatches.fg_primary,
                bg_argb: swatches.bg_recessed,
                glyph_offset,
                glyph_len,
            })?;
        }

        ctx.push_glyph_op(DisplayOp::ClipPush {
            rect: body_bounds,
            radius_px: 0,
        })?;

        let range = self.viewport.visible_range();
        let scroll_y = self.viewport.scroll_y_px();
        let mut painted = 0usize;

        for idx in range {
            let Some(item) = self.items.get(idx) else {
                continue;
            };
            let Some(row_text) = self.format_row(idx) else {
                continue;
            };
            let Some(line_y_doc) = self.viewport.y_of_line(idx) else {
                continue;
            };
            let y_rel = i64::from(line_y_doc) - i64::from(scroll_y);
            let y = body_bounds.y.saturating_add(clamp_i64_to_i32(y_rel));
            let row_rect = Rect::new(body_bounds.x, y, content_w, row_h);

            let high_risk = matches!(item.risk, RiskTier::High | RiskTier::Blocked);
            let (row_fg, row_bg) = if cvd_safe && high_risk {
                let badge = sbc_safety_badge(item.risk as u32, true);
                let fg = palette.get(badge.fg_lut_idx).unwrap_or(swatches.fg_primary);
                let bg = palette
                    .get(badge.bg_lut_idx)
                    .unwrap_or(swatches.bg_recessed);
                (fg, bg)
            } else if idx == self.cursor {
                (swatches.fg_primary, swatches.bg_recessed)
            } else {
                (swatches.fg_primary, swatches.bg_canvas)
            };

            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: row_rect,
                color_argb: row_bg,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            })?;

            if let Some((glyph_offset, glyph_len)) = ctx.push_glyph_text(&row_text) {
                ctx.push_glyph_op(DisplayOp::GlyphSlab {
                    rect: row_rect,
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: row_h as u16,
                    fg_argb: row_fg,
                    bg_argb: row_bg,
                    glyph_offset,
                    glyph_len,
                })?;
            }
            painted = painted.saturating_add(1);
        }

        ctx.push_glyph_op(DisplayOp::ClipPop)?;
        self.viewport.emit_scrollbar_with_context(
            body_bounds,
            swatches.bg_recessed,
            swatches.border,
            ctx,
        )?;

        let _ = ctx.register_hit(WidgetId(self.a11y_id), RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let value = format!("{}/{}", self.selected_count(), self.total_count());
            let _ = aria.push_node(
                self.a11y_id,
                None,
                self.a11y_role(),
                bounds,
                A11yStateFlags::default(),
                A11yLivePoliteness::Off,
                &self.label,
                &value,
                "",
            );
        }
        Ok(painted)
    }

    /// Paints the checklist header, visible rows, focus highlight, and scrollbar.
    pub fn paint(
        &self,
        bounds: Rect,
        theme: SbcThemeId,
        cvd_safe: bool,
        list: &mut SrxDisplayList,
    ) -> Result<usize, DisplayListError> {
        let render = RenderContext::new(theme, SurfaceProfile::Desktop, cvd_safe, 0);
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

impl A11yNodeSpec for PlanChecklistWidget {
    fn a11y_id(&self) -> u64 {
        self.a11y_id
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Pane
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_row_strips_bidi_and_invisible_controls() {
        let widget = PlanChecklistWidget::new(
            1,
            "Plan\u{202E}\u{E0001}\x1b",
            vec![PlanStepItem {
                id: 1,
                kind: PlanStepKind::Run,
                summary: "rm -rf \u{202E}safe\u{2066}\u{200B}\u{E0041}\u{3164}\nnext".to_owned(),
                selected: true,
                risk: RiskTier::High,
            }],
            64,
        );
        assert_eq!(widget.a11y_label(), "Plan");
        assert_eq!(
            widget.format_row(0).as_deref(),
            Some("> [x] [EXEC] [HIGH] rm -rf safe next")
        );
    }

    #[test]
    fn plan_strips_unicode_tags_and_sanitizes_a11y_label() {
        let widget = PlanChecklistWidget::new(
            2,
            "Plan\x1b\u{202E}\u{2028}\u{E0041}List",
            vec![PlanStepItem {
                id: 1,
                kind: PlanStepKind::Write,
                summary: "edit\u{E0041}\u{2028}file".to_owned(),
                selected: false,
                risk: RiskTier::Low,
            }],
            64,
        );
        assert_eq!(widget.a11y_label(), "PlanList");
        assert_eq!(
            widget.format_row(0).as_deref(),
            Some("> [ ] [EDIT] [LOW] editfile")
        );
        assert_eq!(clamp_i64_to_i32(i64::from(u32::MAX)), i32::MAX);
        assert_eq!(clamp_i64_to_i32(-i64::from(u32::MAX)), i32::MIN);
    }
}
