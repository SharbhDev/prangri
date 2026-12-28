//! Structured [`EmptyStateCard`] composite (`ADR-0010`, `M3B` Batch 6).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp,
    PointerButton, Rect, RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12,
    strip_unsafe_ui_chars,
};

use crate::composites::ToastSeverity;
use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for empty-state text fields.
pub const MAX_EMPTY_STATE_TEXT_BYTES: usize = 256;

fn sanitize_empty_state_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_EMPTY_STATE_TEXT_BYTES {
        let mut end = MAX_EMPTY_STATE_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

const fn synthetic_child_id(base: u64, offset: u64) -> u64 {
    if base <= u64::MAX - 7_000_000 {
        base + offset
    } else {
        offset
    }
}

const fn severity_tag(severity: ToastSeverity) -> &'static str {
    match severity {
        ToastSeverity::Info => "[i]",
        ToastSeverity::Pass => "[v]",
        ToastSeverity::Warn => "[!]",
        ToastSeverity::Fail => "[X]",
    }
}

/// Zero-data, offline, or error [`EmptyStateCard`] with optional CTA (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmptyStateCard {
    widget_id: WidgetId,
    severity: ToastSeverity,
    title: String,
    body: String,
    action_label: Option<String>,
    action_disabled: bool,
    focused: bool,
}

impl EmptyStateCard {
    /// Creates a sanitized [`EmptyStateCard`].
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        severity: ToastSeverity,
        title: impl Into<String>,
        body: impl Into<String>,
    ) -> Self {
        Self {
            widget_id,
            severity,
            title: sanitize_empty_state_text(&title.into()),
            body: sanitize_empty_state_text(&body.into()),
            action_label: None,
            action_disabled: false,
            focused: false,
        }
    }

    /// Attaches a sanitized primary CTA button label.
    #[must_use]
    pub fn with_action(mut self, label: impl Into<String>) -> Self {
        let cleaned = sanitize_empty_state_text(&label.into());
        self.action_label = if cleaned.is_empty() {
            None
        } else {
            Some(cleaned)
        };
        self
    }

    /// Disables CTA activation when `true`.
    #[must_use]
    pub const fn with_action_disabled(mut self, disabled: bool) -> Self {
        self.action_disabled = disabled;
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns the severity tier.
    #[must_use]
    pub const fn severity(&self) -> ToastSeverity {
        self.severity
    }

    /// Borrows the sanitized title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Borrows the sanitized body text.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }

    /// Borrows the optional CTA button label.
    #[must_use]
    pub fn action_label(&self) -> Option<&str> {
        self.action_label.as_deref()
    }

    /// Reports whether the CTA button is disabled.
    #[must_use]
    pub const fn is_action_disabled(&self) -> bool {
        self.action_disabled
    }

    /// Reports whether this card holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    fn cta_rect(&self, bounds: Rect, cell_w: u32, cell_h: u32) -> Option<Rect> {
        let label = self.action_label.as_deref()?;
        let btn_h = cell_h.saturating_add(6);
        let min_h = cell_h
            .saturating_mul(2)
            .saturating_add(btn_h)
            .saturating_add(16);
        if bounds.height < min_h || bounds.width < 40 {
            return None;
        }
        let max_w = bounds.width.saturating_sub(16);
        let wanted_w = (label.chars().count() as u32)
            .saturating_mul(cell_w)
            .saturating_add(16)
            .clamp(32, max_w.max(32));
        let btn_w = wanted_w.min(max_w);
        if btn_w == 0 {
            return None;
        }
        let bx = bounds.x.saturating_add(8);
        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let by = bottom.saturating_sub(i32::try_from(btn_h.saturating_add(6)).unwrap_or(i32::MAX));
        Some(Rect::new(bx, by, btn_w, btn_h))
    }

    /// Handles normalized keyboard, pointer, and focus events.
    pub fn handle_event(&mut self, event: &WidgetEvent, bounds: Rect) -> WidgetAction {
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
            WidgetEvent::PointerDown {
                x,
                y,
                button: PointerButton::Primary,
                ..
            } if self.action_label.is_some() && !self.action_disabled => {
                if let Some(btn) = self.cta_rect(bounds, 8, 16)
                    && btn.contains(*x, *y)
                {
                    WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: 0,
                    }
                } else {
                    WidgetAction::None
                }
            }
            WidgetEvent::Key { key, modifiers, .. }
                if self.focused
                    && self.action_label.is_some()
                    && !self.action_disabled
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.meta
                    && matches!(key, WidgetKey::Enter | WidgetKey::Char(' ')) =>
            {
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: 0,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits card, optional shadow, top stripe, copy, CTA pill, and `Region`/`Button` ARIA.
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
        let accent = match self.severity {
            ToastSeverity::Info => tokens.status_info,
            ToastSeverity::Pass => tokens.status_pass,
            ToastSeverity::Warn => tokens.status_warn,
            ToastSeverity::Fail => tokens.status_fail,
        };
        let border = if self.focused {
            tokens.focus_ring
        } else {
            swatches.border
        };

        if !render.flatten_shadows() {
            ctx.push_chrome_op(DisplayOp::ShadowRect {
                rect: Rect::new(
                    bounds.x.saturating_add(2),
                    bounds.y.saturating_add(2),
                    bounds.width,
                    bounds.height,
                ),
                spread_px: 1,
                blur_px: 4,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                color_argb: 0x6600_0000,
            })?;
        }
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 1,
            border_argb: border,
        })?;
        let stripe_h = 3u32.min(bounds.height);
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: Rect::new(bounds.x, bounds.y, bounds.width, stripe_h),
            color_argb: accent,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;

        let inner_w = bounds.width.saturating_sub(16);
        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let mut cy = bounds
            .y
            .saturating_add(i32::try_from(stripe_h.saturating_add(5)).unwrap_or(8));

        if inner_w > 0 && cy < bottom {
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let h = cell_h.min(bottom.saturating_sub(cy) as u32);
            if h > 0 {
                let headline = format!("{} {}", severity_tag(self.severity), self.title);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(bounds.x.saturating_add(8), cy, inner_w, h),
                    cols,
                    1,
                    accent,
                    bg,
                    &headline,
                )?;
                cy = cy.saturating_add(i32::try_from(h.saturating_add(2)).unwrap_or(i32::MAX));
            }
        }
        if inner_w > 0 && cy < bottom && !self.body.is_empty() {
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let h = cell_h.min(bottom.saturating_sub(cy) as u32);
            if h > 0 {
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(bounds.x.saturating_add(8), cy, inner_w, h),
                    cols,
                    1,
                    swatches.fg_primary,
                    bg,
                    &self.body,
                )?;
            }
        }

        let cta = self.cta_rect(bounds, cell_w, cell_h);
        if let (Some(btn), Some(label)) = (cta, self.action_label.as_deref()) {
            let bbg = if self.action_disabled {
                swatches.bg_recessed
            } else {
                accent
            };
            let bfg = if self.action_disabled {
                tokens.disabled_fg
            } else {
                bg
            };
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: btn,
                color_argb: bbg,
                radius_px: 3,
                border_width_px: 0,
                border_argb: 0,
            })?;
            let bw = btn.width.saturating_sub(8);
            if bw > 0 && btn.height > 0 {
                let cols = (bw / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                let th = cell_h.min(btn.height);
                let ty = btn
                    .y
                    .saturating_add(i32::try_from(btn.height.saturating_sub(th) / 2).unwrap_or(0));
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(btn.x.saturating_add(4), ty, bw, th),
                    cols,
                    1,
                    bfg,
                    bbg,
                    label,
                )?;
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Region,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.title,
                &self.body,
                "",
            );
            if let Some(label) = self.action_label.as_deref() {
                let mut bflags = A11yStateFlags::default();
                if self.focused {
                    bflags = bflags.with(A11yStateFlags::FOCUSED);
                }
                if self.action_disabled {
                    bflags = bflags.with(A11yStateFlags::DISABLED);
                }
                let _ = aria.push_node(
                    synthetic_child_id(self.widget_id.0, 1),
                    Some(self.widget_id.0),
                    A11yRole::Button,
                    cta.unwrap_or(bounds),
                    bflags,
                    A11yLivePoliteness::Off,
                    label,
                    "",
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for EmptyStateCard {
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
