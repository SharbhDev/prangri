//! Disclosure [`CollapsibleSection`] control (`ADR-0010`, `M3B` Batch 10).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on body lines retained inside one [`CollapsibleSection`].
pub const MAX_COLLAPSIBLE_LINES: usize = 64;

/// Hard upper bound on UTF-8 bytes retained for summary or body lines.
pub const MAX_COLLAPSIBLE_TEXT_BYTES: usize = 256;

fn sanitize_collapsible_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_COLLAPSIBLE_TEXT_BYTES {
        let mut end = MAX_COLLAPSIBLE_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Single-section expandable disclosure widget (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollapsibleSection {
    widget_id: WidgetId,
    summary: String,
    lines: Vec<String>,
    expanded: bool,
    disabled: bool,
    focused: bool,
}

impl CollapsibleSection {
    /// Creates a [`CollapsibleSection`] capped at `MAX_COLLAPSIBLE_LINES`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        summary: impl Into<String>,
        lines: Vec<String>,
        expanded: bool,
    ) -> Self {
        let clean_lines = lines
            .into_iter()
            .take(MAX_COLLAPSIBLE_LINES)
            .map(|l| sanitize_collapsible_text(&l))
            .collect();
        Self {
            widget_id,
            summary: sanitize_collapsible_text(&summary.into()),
            lines: clean_lines,
            expanded,
            disabled: false,
            focused: false,
        }
    }

    /// Disables toggling when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows the sanitized summary heading.
    #[must_use]
    pub fn summary(&self) -> &str {
        &self.summary
    }

    /// Borrows retained body lines.
    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Reports whether body lines are expanded.
    #[must_use]
    pub const fn is_expanded(&self) -> bool {
        self.expanded
    }

    /// Sets expanded state explicitly.
    pub fn set_expanded(&mut self, expanded: bool) {
        self.expanded = expanded;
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
                if self.focused
                    && !self.disabled
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.meta =>
            {
                match key {
                    WidgetKey::Enter | WidgetKey::Char(' ') => {
                        self.expanded = !self.expanded;
                        WidgetAction::Activated {
                            widget_id: self.widget_id,
                            item_index: usize::from(self.expanded),
                        }
                    }
                    WidgetKey::Right if !self.expanded => {
                        self.expanded = true;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Left if self.expanded => {
                        self.expanded = false;
                        WidgetAction::Redraw
                    }
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits disclosure header, optional body lines, and `Button` ARIA (`0` Band 2 ops).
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
        let border = if self.focused && !self.disabled {
            tokens.focus_ring
        } else {
            swatches.border
        };

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 1,
            border_argb: border,
        })?;

        let hdr_h = cell_h.saturating_add(4).min(bounds.height);
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: Rect::new(bounds.x, bounds.y, bounds.width, hdr_h),
            color_argb: swatches.bg_recessed,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;
        let inner_w = bounds.width.saturating_sub(8);
        if inner_w > 0 && hdr_h > 0 {
            let marker = if self.expanded { "[v]" } else { "[>]" };
            let fg = if self.disabled {
                tokens.disabled_fg
            } else {
                swatches.accent
            };
            let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
            let text = format!("{marker} {}", self.summary);
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    bounds.x.saturating_add(4),
                    bounds.y.saturating_add(2),
                    inner_w,
                    cell_h.min(hdr_h),
                ),
                cols,
                1,
                fg,
                swatches.bg_recessed,
                &text,
            )?;
        }

        if self.expanded && inner_w > 0 {
            let bottom = bounds
                .y
                .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
            let mut ry = bounds
                .y
                .saturating_add(i32::try_from(hdr_h.saturating_add(2)).unwrap_or(i32::MAX));
            let row_h = cell_h.saturating_add(2).max(1);
            let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
            for line in &self.lines {
                let avail_i32 = bottom.saturating_sub(ry);
                if avail_i32 <= 0 {
                    break;
                }
                let th = cell_h.min(avail_i32 as u32);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(bounds.x.saturating_add(4), ry, inner_w, th),
                    cols,
                    1,
                    swatches.fg_primary,
                    bg,
                    line,
                )?;
                ry = ry.saturating_add(i32::try_from(row_h).unwrap_or(i32::MAX));
            }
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
            if self.expanded {
                flags = flags.with(A11yStateFlags::EXPANDED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Button,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.summary,
                "",
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for CollapsibleSection {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Button
    }

    fn a11y_label(&self) -> &str {
        &self.summary
    }
}
