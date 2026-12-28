//! Inline persistent [`AlertBanner`] composite (`ADR-0010`, `M3B` Batch 4).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::composites::ToastSeverity;
use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for alert banner fields.
pub const MAX_ALERT_TEXT_BYTES: usize = 512;

fn sanitize_alert_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_ALERT_TEXT_BYTES {
        let mut end = MAX_ALERT_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Inline status banner with non-color severity tag and optional action (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlertBanner {
    widget_id: WidgetId,
    severity: ToastSeverity,
    title: String,
    message: String,
    action_label: Option<String>,
    dismissible: bool,
    dismissed: bool,
    focused: bool,
}

impl AlertBanner {
    /// Creates a visible sanitized [`AlertBanner`].
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        severity: ToastSeverity,
        title: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            widget_id,
            severity,
            title: sanitize_alert_text(&title.into()),
            message: sanitize_alert_text(&message.into()),
            action_label: None,
            dismissible: false,
            dismissed: false,
            focused: false,
        }
    }

    /// Attaches an optional action button label (dropped when empty after sanitization).
    #[must_use]
    pub fn with_action_label(mut self, label: impl Into<String>) -> Self {
        let cleaned = sanitize_alert_text(&label.into());
        self.action_label = if cleaned.is_empty() {
            None
        } else {
            Some(cleaned)
        };
        self
    }

    /// Marks this banner dismissible via `Escape`.
    #[must_use]
    pub const fn with_dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns banner severity.
    #[must_use]
    pub const fn severity(&self) -> ToastSeverity {
        self.severity
    }

    /// Reports whether the banner has been dismissed.
    #[must_use]
    pub const fn is_dismissed(&self) -> bool {
        self.dismissed
    }

    /// Dismisses the banner (no-op if `!dismissible`).
    pub fn dismiss(&mut self) -> bool {
        if !self.dismissible || self.dismissed {
            return false;
        }
        self.dismissed = true;
        true
    }

    /// Reopens a dismissed banner.
    pub fn reopen(&mut self) {
        self.dismissed = false;
    }

    /// Formats the non-color inline alert banner text.
    #[must_use]
    pub fn format_banner(&self) -> String {
        let tag = match self.severity {
            ToastSeverity::Info => "[INFO]",
            ToastSeverity::Pass => "[OK]",
            ToastSeverity::Warn => "[WARN]",
            ToastSeverity::Fail => "[FAIL]",
        };
        let mut out = if self.message.is_empty() {
            format!("{tag} {}", self.title)
        } else if self.title.is_empty() {
            format!("{tag} {}", self.message)
        } else {
            format!("{tag} {}: {}", self.title, self.message)
        };
        if let Some(action) = &self.action_label {
            out.push_str(" [");
            out.push_str(action);
            out.push(']');
        }
        if self.dismissible {
            out.push_str(" [Esc]");
        }
        out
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
        if self.dismissed || !self.focused {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        match key {
            WidgetKey::Escape if self.dismissible => {
                self.dismissed = true;
                WidgetAction::Redraw
            }
            WidgetKey::Enter | WidgetKey::Char(' ') if self.action_label.is_some() => {
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: 0,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits left severity stripe, message slab, and `Status` ARIA (`0` Band 2 ops).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if self.dismissed || bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let accent = match self.severity {
            ToastSeverity::Info => tokens.status_info,
            ToastSeverity::Pass => tokens.status_pass,
            ToastSeverity::Warn => tokens.status_warn,
            ToastSeverity::Fail => tokens.status_fail,
        };

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;
        let stripe_w = 3u32.min(bounds.width);
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: Rect::new(bounds.x, bounds.y, stripe_w, bounds.height),
            color_argb: accent,
            radius_px: 0,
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

        let inner_w = bounds.width.saturating_sub(stripe_w.saturating_add(4));
        if inner_w > 0 {
            let text = self.format_banner();
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let pad_y = bounds.height.saturating_sub(cell_h) / 2;
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    bounds
                        .x
                        .saturating_add(i32::try_from(stripe_w.saturating_add(2)).unwrap_or(5)),
                    bounds
                        .y
                        .saturating_add(i32::try_from(pad_y).unwrap_or(i32::MAX)),
                    inner_w,
                    cell_h.min(bounds.height),
                ),
                cols,
                1,
                accent,
                bg,
                &text,
            )?;
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let live = match self.severity {
                ToastSeverity::Fail => A11yLivePoliteness::Assertive,
                _ => A11yLivePoliteness::Polite,
            };
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Status,
                bounds,
                flags,
                live,
                &self.title,
                &self.message,
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for AlertBanner {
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
