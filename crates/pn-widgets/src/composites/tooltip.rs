//! Clamped Band-1 [`TooltipPopover`] composite (`ADR-0010`, `M3B` Batch 5).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, SurfaceMetrics, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for tooltip title/body text.
pub const MAX_TOOLTIP_BYTES: usize = 512;

fn sanitize_tooltip_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_TOOLTIP_BYTES {
        let mut end = MAX_TOOLTIP_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Anchored non-blocking tooltip popover (`0` Band 2 ops; suppressed when sealed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TooltipPopover {
    widget_id: WidgetId,
    title: String,
    body: String,
    anchor_x: i32,
    anchor_y: i32,
    open: bool,
    focused: bool,
}

impl TooltipPopover {
    /// Creates a sanitized [`TooltipPopover`].
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        title: impl Into<String>,
        body: impl Into<String>,
        anchor_x: i32,
        anchor_y: i32,
        open: bool,
    ) -> Self {
        Self {
            widget_id,
            title: sanitize_tooltip_text(&title.into()),
            body: sanitize_tooltip_text(&body.into()),
            anchor_x,
            anchor_y,
            open,
            focused: false,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Reports whether the popover is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or closes the popover.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    /// Updates anchor position.
    pub fn set_anchor(&mut self, x: i32, y: i32) {
        self.anchor_x = x;
        self.anchor_y = y;
    }

    /// Computes a clamped popover rectangle strictly inside `bounds`.
    #[must_use]
    pub fn popover_rect(&self, bounds: Rect, metrics: &SurfaceMetrics) -> Rect {
        if bounds.width == 0 || bounds.height == 0 {
            return Rect::new(bounds.x, bounds.y, 0, 0);
        }
        let cell_w = u32::from(metrics.cell_w.max(1));
        let cell_h = u32::from(metrics.cell_h.max(1));
        let max_chars = self
            .title
            .chars()
            .count()
            .max(self.body.chars().count())
            .max(8) as u32;
        let want_w = max_chars.saturating_mul(cell_w).saturating_add(8);
        let rows = u32::from(!self.title.is_empty()) + u32::from(!self.body.is_empty());
        let want_h = rows.max(1).saturating_mul(cell_h).saturating_add(6);
        let w = want_w.min(bounds.width);
        let h = want_h.min(bounds.height);
        let max_x = bounds
            .x
            .saturating_add(i32::try_from(bounds.width.saturating_sub(w)).unwrap_or(i32::MAX));
        let max_y = bounds
            .y
            .saturating_add(i32::try_from(bounds.height.saturating_sub(h)).unwrap_or(i32::MAX));
        let x = self.anchor_x.clamp(bounds.x, max_x.max(bounds.x));
        let y = self.anchor_y.clamp(bounds.y, max_y.max(bounds.y));
        Rect::new(x, y, w, h)
    }

    /// Handles focus loss and `Escape` dismissal.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if let WidgetEvent::FocusChanged { focused } = event {
            let now_focused = *focused == Some(self.widget_id);
            let changed = self.focused != now_focused || (!now_focused && self.open);
            self.focused = now_focused;
            if !now_focused {
                self.open = false;
            }
            return if changed {
                WidgetAction::Redraw
            } else {
                WidgetAction::None
            };
        }
        if !self.open || !self.focused {
            return WidgetAction::None;
        }
        if let WidgetEvent::Key {
            key: WidgetKey::Escape,
            modifiers,
            ..
        } = event
            && !modifiers.ctrl
            && !modifiers.alt
            && !modifiers.meta
        {
            self.open = false;
            return WidgetAction::Redraw;
        }
        WidgetAction::None
    }

    /// Emits clamped tooltip card and `Status` ARIA (`0` Band 2 ops; suppressed when sealed).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if !self.open || ctx.is_safety_sealed() || bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let prect = self.popover_rect(bounds, &render.metrics);
        if prect.width == 0 || prect.height == 0 {
            return Ok(());
        }

        if !render.flatten_shadows() {
            ctx.push_chrome_op(DisplayOp::ShadowRect {
                rect: prect,
                spread_px: 1,
                blur_px: 4,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                color_argb: 0x6600_0000,
            })?;
        }
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: prect,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;

        let inner_w = prect.width.saturating_sub(6);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
        let bottom = prect
            .y
            .saturating_add(i32::try_from(prect.height).unwrap_or(i32::MAX));
        let mut cy = prect.y.saturating_add(2);
        if inner_w > 0 && !self.title.is_empty() && cy < bottom {
            let h = cell_h.min(bottom.saturating_sub(cy) as u32);
            if h > 0 {
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(prect.x.saturating_add(3), cy, inner_w, h),
                    cols,
                    1,
                    tokens.focus_ring,
                    bg,
                    &self.title,
                )?;
                cy = cy.saturating_add(i32::try_from(h).unwrap_or(i32::MAX));
            }
        }
        if inner_w > 0 && !self.body.is_empty() && cy < bottom {
            let h = cell_h.min(bottom.saturating_sub(cy) as u32);
            if h > 0 {
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(prect.x.saturating_add(3), cy, inner_w, h),
                    cols,
                    1,
                    tokens.status_info,
                    bg,
                    &self.body,
                )?;
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, prect);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Status,
                prect,
                flags,
                A11yLivePoliteness::Polite,
                &self.title,
                &self.body,
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for TooltipPopover {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Status
    }

    fn a11y_label(&self) -> &str {
        &self.title
    }
}
