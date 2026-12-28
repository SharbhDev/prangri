//! Bounded integer [`RatingControl`] (`ADR-0010`, `M3B` Batch 8).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction};

/// Maximum selectable rating scale (`1..=10`).
pub const MAX_RATING_STARS: u8 = 10;

/// Hard upper bound on UTF-8 bytes retained for rating labels.
pub const MAX_RATING_LABEL_BYTES: usize = 128;

fn sanitize_rating_label(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_RATING_LABEL_BYTES {
        let mut end = MAX_RATING_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Accessible star/score rating selector (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RatingControl {
    widget_id: WidgetId,
    label: String,
    value: u8,
    max_stars: u8,
    allow_clear: bool,
    disabled: bool,
    read_only: bool,
    focused: bool,
}

impl RatingControl {
    /// Creates a [`RatingControl`] clamped to `1..=MAX_RATING_STARS`.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, max_stars: u8, value: u8) -> Self {
        let max = max_stars.clamp(1, MAX_RATING_STARS);
        Self {
            widget_id,
            label: sanitize_rating_label(&label.into()),
            value: value.min(max),
            max_stars: max,
            allow_clear: true,
            disabled: false,
            read_only: false,
            focused: false,
        }
    }

    /// Controls whether rating may drop to `0`.
    #[must_use]
    pub const fn with_allow_clear(mut self, allow_clear: bool) -> Self {
        self.allow_clear = allow_clear;
        if !allow_clear && self.value == 0 {
            self.value = 1;
        }
        self
    }

    /// Disables keyboard updates when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the control read-only when `true`.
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

    /// Returns the active score (`0..=max_stars`).
    #[must_use]
    pub const fn value(&self) -> u8 {
        self.value
    }

    /// Returns the maximum star count.
    #[must_use]
    pub const fn max_stars(&self) -> u8 {
        self.max_stars
    }

    /// Sets the score clamped to `min_value..=max_stars`.
    pub fn set_value(&mut self, value: u8) {
        let min_v = u8::from(!self.allow_clear);
        self.value = value.clamp(min_v, self.max_stars);
    }

    /// Formats non-color ASCII star cells plus numeric fraction.
    #[must_use]
    pub fn format_stars(&self) -> String {
        let mut out = String::new();
        for i in 1..=self.max_stars {
            if self.disabled {
                out.push_str("[-]");
            } else if i <= self.value {
                out.push_str("[*]");
            } else {
                out.push_str("[ ]");
            }
        }
        out.push_str(&format!(" ({}/{})", self.value, self.max_stars));
        out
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
                if matches!(key, WidgetKey::Enter | WidgetKey::Char(' ')) {
                    return WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: usize::from(self.value),
                    };
                }
                if self.read_only {
                    return WidgetAction::None;
                }
                let prev = self.value;
                let min_v = u8::from(!self.allow_clear);
                match key {
                    WidgetKey::Left | WidgetKey::Down => {
                        self.value = self.value.saturating_sub(1).max(min_v);
                    }
                    WidgetKey::Right | WidgetKey::Up => {
                        self.value = self.value.saturating_add(1).min(self.max_stars);
                    }
                    WidgetKey::Home => {
                        self.value = min_v;
                    }
                    WidgetKey::End => {
                        self.value = self.max_stars;
                    }
                    WidgetKey::Char(ch) if ch.is_ascii_digit() => {
                        let digit = (*ch as u8) - b'0';
                        self.value = digit.clamp(min_v, self.max_stars);
                    }
                    _ => return WidgetAction::None,
                }
                if self.value != prev {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits non-color star row and `Slider` ARIA (`0` Band 2 ops).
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

        let inner_w = bounds.width.saturating_sub(8);
        if inner_w > 0 {
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let th = cell_h.min(bounds.height);
            let ty = bounds
                .y
                .saturating_add(i32::try_from(bounds.height.saturating_sub(th) / 2).unwrap_or(0));
            let fg = if self.disabled {
                tokens.disabled_fg
            } else {
                swatches.accent
            };
            let text = if self.label.is_empty() {
                self.format_stars()
            } else {
                format!("{}: {}", self.label, self.format_stars())
            };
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
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            if self.disabled {
                flags = flags.with(A11yStateFlags::DISABLED);
            }
            if self.read_only {
                flags = flags.with(A11yStateFlags::READ_ONLY);
            }
            let val = format!("{} of {}", self.value, self.max_stars);
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Slider,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                &val,
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for RatingControl {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Slider
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
