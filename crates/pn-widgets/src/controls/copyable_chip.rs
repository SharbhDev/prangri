//! Secret-safe [`CopyableCodeChip`] control (`ADR-0010`, `M3B` Batch 11).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, sanitize_bounded_ui_text, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for copy-chip labels.
pub const MAX_COPY_LABEL_BYTES: usize = 64;

/// Hard upper bound on UTF-8 bytes retained for copy-chip values.
pub const MAX_COPY_VALUE_BYTES: usize = 256;

fn strip_bounded(raw: &str, max_bytes: usize) -> String {
    let raw_cap = max_bytes.saturating_mul(4).max(512);
    let mut raw_end = raw.len().min(raw_cap);
    while raw_end > 0 && !raw.is_char_boundary(raw_end) {
        raw_end -= 1;
    }
    let mut cleaned = strip_unsafe_ui_chars(&raw[..raw_end]);
    if cleaned.len() > max_bytes {
        let mut end = max_bytes;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

fn scrub_bounded(raw: &str, max_bytes: usize) -> String {
    sanitize_bounded_ui_text(raw, max_bytes)
}

/// Monospace copyable token/command chip with optional masking (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyableCodeChip {
    widget_id: WidgetId,
    label: String,
    raw_value: String,
    masked: bool,
    revealed: bool,
    copied: bool,
    disabled: bool,
    focused: bool,
}

impl CopyableCodeChip {
    /// Creates a [`CopyableCodeChip`] sanitizing unsafe UI characters from `label` and `value`.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            widget_id,
            label: scrub_bounded(&label.into(), MAX_COPY_LABEL_BYTES),
            raw_value: strip_bounded(&value.into(), MAX_COPY_VALUE_BYTES),
            masked: false,
            revealed: false,
            copied: false,
            disabled: false,
            focused: false,
        }
    }

    /// Masks the displayed value and suppresses raw ARIA value text when `true`.
    #[must_use]
    pub const fn with_masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// Disables copy and reveal actions when `true`.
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

    /// Borrows the sanitized label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows the raw value for host clipboard dispatch.
    #[must_use]
    pub fn raw_value(&self) -> &str {
        &self.raw_value
    }

    /// Reports whether masking is enabled.
    #[must_use]
    pub const fn is_masked(&self) -> bool {
        self.masked
    }

    /// Reports whether a masked value is currently revealed on screen.
    #[must_use]
    pub const fn is_revealed(&self) -> bool {
        self.revealed
    }

    /// Reports whether the chip displays the `[COPIED]` confirmation state.
    #[must_use]
    pub const fn is_copied(&self) -> bool {
        self.copied
    }

    /// Clears the `[COPIED]` confirmation state.
    pub fn reset_copied(&mut self) {
        self.copied = false;
    }

    /// Toggles visual reveal state when masking is enabled.
    pub fn toggle_reveal(&mut self) {
        if self.masked {
            self.revealed = !self.revealed;
        }
    }

    /// Returns the string shown inside the visual chip.
    #[must_use]
    pub fn display_value(&self) -> String {
        if self.masked && !self.revealed {
            "********".to_owned()
        } else {
            self.raw_value.clone()
        }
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
                        self.copied = true;
                        WidgetAction::Activated {
                            widget_id: self.widget_id,
                            item_index: 1,
                        }
                    }
                    WidgetKey::Char('r' | 'R') if self.masked => {
                        self.revealed = !self.revealed;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Escape if self.copied => {
                        self.copied = false;
                        WidgetAction::Redraw
                    }
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits framed chip text with `[COPY]`/`[COPIED]` tag and scrubbed ARIA (`0` Band 2).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let swatches = pn_sbc::theme_swatches(render.theme);
        let bg = swatches.bg_recessed;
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

        let inner_w = bounds.width.saturating_sub(8);
        if inner_w > 0 {
            let tag = if self.copied { "[COPIED]" } else { "[COPY]" };
            let fg = if self.disabled {
                tokens.disabled_fg
            } else if self.copied {
                tokens.status_pass
            } else {
                swatches.fg_primary
            };
            let text = if self.label.is_empty() {
                format!("{tag} {}", self.display_value())
            } else {
                format!("{tag} {}: {}", self.label, self.display_value())
            };
            let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
            let th = cell_h.min(bounds.height);
            let ty = bounds
                .y
                .saturating_add(i32::try_from(bounds.height.saturating_sub(th) / 2).unwrap_or(0));
            let _ = ctx.push_glyph_slab_text(
                Rect::new(bounds.x.saturating_add(4), ty, inner_w, th),
                cols,
                1,
                fg,
                bg,
                &text,
            )?;
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused && !self.disabled {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            if self.disabled {
                flags = flags.with(A11yStateFlags::DISABLED);
            }
            if self.copied {
                flags = flags.with(A11yStateFlags::PRESSED);
            }
            let aria_val = if self.masked {
                "masked".to_owned()
            } else {
                sanitize_bounded_ui_text(&self.raw_value, MAX_COPY_VALUE_BYTES)
            };
            let desc = if self.copied { "[COPIED]" } else { "[COPY]" };
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Button,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                &aria_val,
                desc,
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for CopyableCodeChip {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Button
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pn_core::is_unsafe_ui_char;

    #[test]
    fn copyable_chip_bounds_128k_hostile_value_and_preserves_masked_token() {
        let mut huge = "\u{200B}\u{202E}val-".to_owned();
        huge.push_str(&"x".repeat(128 * 1024));
        let chip = CopyableCodeChip::new(WidgetId(1), "API Key", huge);
        assert!(chip.raw_value().len() <= MAX_COPY_VALUE_BYTES);
        assert!(!chip.raw_value().chars().any(is_unsafe_ui_char));

        let masked =
            CopyableCodeChip::new(WidgetId(2), "Token", "sk-1234567890abcdef").with_masked(true);
        assert_eq!(masked.raw_value(), "sk-1234567890abcdef");
        assert_eq!(masked.display_value(), "********");
    }
}
