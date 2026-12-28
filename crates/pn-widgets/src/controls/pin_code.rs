//! Segmented [`PinCodeInput`] verification control (`ADR-0010`, `M3B` Batch 9).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction};

/// Minimum number of PIN/OTP cells.
pub const MIN_PIN_CELLS: usize = 4;

/// Maximum number of PIN/OTP cells.
pub const MAX_PIN_CELLS: usize = 8;

/// Hard upper bound on UTF-8 bytes retained for PIN input labels.
pub const MAX_PIN_LABEL_BYTES: usize = 128;

fn sanitize_pin_label(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_PIN_LABEL_BYTES {
        let mut end = MAX_PIN_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Fixed-length OTP/PIN entry control with masking (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinCodeInput {
    widget_id: WidgetId,
    label: String,
    cells: Vec<Option<char>>,
    cursor: usize,
    masked: bool,
    alphanumeric: bool,
    disabled: bool,
    invalid: bool,
    focused: bool,
}

impl PinCodeInput {
    /// Creates a [`PinCodeInput`] clamped to `MIN_PIN_CELLS..=MAX_PIN_CELLS`.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, length: usize) -> Self {
        let len = length.clamp(MIN_PIN_CELLS, MAX_PIN_CELLS);
        Self {
            widget_id,
            label: sanitize_pin_label(&label.into()),
            cells: vec![None; len],
            cursor: 0,
            masked: true,
            alphanumeric: false,
            disabled: false,
            invalid: false,
            focused: false,
        }
    }

    /// Controls whether filled cells render as `[*]` and hide raw values from ARIA.
    #[must_use]
    pub const fn with_masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// Allows ASCII letters (uppercased) in addition to digits when `true`.
    #[must_use]
    pub const fn with_alphanumeric(mut self, alphanumeric: bool) -> Self {
        self.alphanumeric = alphanumeric;
        self
    }

    /// Disables keyboard updates when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the entry invalid when `true`.
    #[must_use]
    pub const fn with_invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns the total number of cells.
    #[must_use]
    pub fn length(&self) -> usize {
        self.cells.len()
    }

    /// Returns the active cell index.
    #[must_use]
    pub const fn cursor(&self) -> usize {
        self.cursor
    }

    /// Returns how many cells currently hold a character.
    #[must_use]
    pub fn filled_count(&self) -> usize {
        self.cells.iter().filter(|c| c.is_some()).count()
    }

    /// Reports whether every cell is filled.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.filled_count() == self.cells.len()
    }

    /// Collects entered characters in cell order.
    #[must_use]
    pub fn value_string(&self) -> String {
        self.cells.iter().filter_map(|c| *c).collect()
    }

    /// Clears every cell and resets the cursor to `0`.
    pub fn clear(&mut self) {
        self.cells.fill(None);
        self.cursor = 0;
    }

    fn format_cells(&self) -> String {
        let mut out = String::with_capacity(self.cells.len() * 4);
        for (idx, cell) in self.cells.iter().enumerate() {
            if idx > 0 {
                out.push(' ');
            }
            let is_cur = self.focused && idx == self.cursor && !self.disabled;
            match cell {
                Some(_) if self.masked => {
                    if is_cur {
                        out.push_str("{*}");
                    } else {
                        out.push_str("[*]");
                    }
                }
                Some(ch) => {
                    if is_cur {
                        out.push('{');
                        out.push(*ch);
                        out.push('}');
                    } else {
                        out.push('[');
                        out.push(*ch);
                        out.push(']');
                    }
                }
                None => {
                    if is_cur {
                        out.push_str("{_}");
                    } else {
                        out.push_str("[ ]");
                    }
                }
            }
        }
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
                let max_idx = self.cells.len().saturating_sub(1);
                match key {
                    WidgetKey::Left if self.cursor > 0 => {
                        self.cursor -= 1;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Right if self.cursor < max_idx => {
                        self.cursor += 1;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Home if self.cursor != 0 => {
                        self.cursor = 0;
                        WidgetAction::Redraw
                    }
                    WidgetKey::End if self.cursor != max_idx => {
                        self.cursor = max_idx;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Backspace => {
                        if self.cells[self.cursor].take().is_some() {
                            WidgetAction::Redraw
                        } else if self.cursor > 0 {
                            self.cursor -= 1;
                            self.cells[self.cursor] = None;
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Enter if self.is_complete() => WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: self.filled_count(),
                    },
                    WidgetKey::Char(ch)
                        if ch.is_ascii_digit()
                            || (self.alphanumeric && ch.is_ascii_alphabetic()) =>
                    {
                        self.cells[self.cursor] = Some(ch.to_ascii_uppercase());
                        if self.cursor < max_idx {
                            self.cursor += 1;
                        }
                        WidgetAction::Redraw
                    }
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits framed masked/unmasked cells and `TextInput` ARIA (`0` Band 2 ops).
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
        let border = if self.invalid && !self.disabled {
            tokens.status_fail
        } else if self.focused && !self.disabled {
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
                swatches.fg_primary
            };
            let cell_text = self.format_cells();
            let text = if self.label.is_empty() {
                cell_text
            } else {
                format!("{}: {cell_text}", self.label)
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
            if self.invalid {
                flags = flags.with(A11yStateFlags::INVALID);
            }
            let val = if self.masked {
                format!("{}/{} masked", self.filled_count(), self.cells.len())
            } else {
                self.value_string()
            };
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::TextInput,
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

impl A11yNodeSpec for PinCodeInput {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::TextInput
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
