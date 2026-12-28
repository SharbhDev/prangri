//! Bounded integer [`NumericStepper`] control (`ADR-0010`, `M3B` Batch 3).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for stepper labels.
pub const MAX_STEPPER_LABEL_BYTES: usize = 256;

/// Hard upper bound on UTF-8 bytes retained for stepper unit suffixes.
pub const MAX_STEPPER_UNIT_BYTES: usize = 32;

fn sanitize_bounded(raw: &str, max_bytes: usize) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > max_bytes {
        let mut end = max_bytes;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Fail-closed integer stepper reusing `A11yRole::Slider` (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumericStepper {
    widget_id: WidgetId,
    label: String,
    unit: String,
    min: i64,
    max: i64,
    step: i64,
    page_step: i64,
    value: i64,
    disabled: bool,
    read_only: bool,
    focused: bool,
}

impl NumericStepper {
    /// Creates a [`NumericStepper`]; normalizes inverted `min > max` fail-closed.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        min: i64,
        max: i64,
        step: i64,
        value: i64,
    ) -> Self {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        let clean_step = step.max(1);
        Self {
            widget_id,
            label: sanitize_bounded(&label.into(), MAX_STEPPER_LABEL_BYTES),
            unit: String::new(),
            min: lo,
            max: hi,
            step: clean_step,
            page_step: clean_step.saturating_mul(10),
            value: value.clamp(lo, hi),
            disabled: false,
            read_only: false,
            focused: false,
        }
    }

    /// Sets the `PageUp`/`PageDown` step magnitude (clamped `>= step`).
    #[must_use]
    pub fn with_page_step(mut self, page_step: i64) -> Self {
        self.page_step = page_step.max(self.step);
        self
    }

    /// Sets a sanitized unit suffix such as `"ms"`, `"px"`, or `"%"`.
    #[must_use]
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = sanitize_bounded(&unit.into(), MAX_STEPPER_UNIT_BYTES);
        self
    }

    /// Marks this stepper disabled.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks this stepper read-only.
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

    /// Returns normalized `(min, max)` bounds.
    #[must_use]
    pub const fn bounds_range(&self) -> (i64, i64) {
        (self.min, self.max)
    }

    /// Returns the current clamped value.
    #[must_use]
    pub const fn value(&self) -> i64 {
        self.value
    }

    /// Returns the step magnitude.
    #[must_use]
    pub const fn step(&self) -> i64 {
        self.step
    }

    /// Sets the value clamped to `min..=max`.
    pub fn set_value(&mut self, value: i64) {
        self.value = value.clamp(self.min, self.max);
    }

    /// Adjusts `value` by saturating `delta` clamped to `min..=max`.
    pub fn step_by(&mut self, delta: i64) -> WidgetAction {
        if self.disabled || self.read_only {
            return WidgetAction::None;
        }
        let next = self.value.saturating_add(delta).clamp(self.min, self.max);
        if next == self.value {
            return WidgetAction::None;
        }
        self.value = next;
        WidgetAction::Redraw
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
        if !self.focused || self.disabled {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        match key {
            WidgetKey::Up | WidgetKey::Right => self.step_by(self.step),
            WidgetKey::Down | WidgetKey::Left => self.step_by(self.step.saturating_neg()),
            WidgetKey::PageUp => self.step_by(self.page_step),
            WidgetKey::PageDown => self.step_by(self.page_step.saturating_neg()),
            WidgetKey::Home => {
                if self.read_only || self.value == self.min {
                    WidgetAction::None
                } else {
                    self.value = self.min;
                    WidgetAction::Redraw
                }
            }
            WidgetKey::End => {
                if self.read_only || self.value == self.max {
                    WidgetAction::None
                } else {
                    self.value = self.max;
                    WidgetAction::Redraw
                }
            }
            WidgetKey::Enter => {
                let offset = self
                    .value
                    .saturating_sub(self.min)
                    .clamp(0, i64::try_from(usize::MAX).unwrap_or(i64::MAX))
                    as usize;
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: offset,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Formats the non-color display readout.
    #[must_use]
    pub fn format_readout(&self) -> String {
        if self.disabled {
            format!("{}: [DIS] {}{}", self.label, self.value, self.unit)
        } else if self.read_only {
            format!("{}: [RO] {}{}", self.label, self.value, self.unit)
        } else {
            format!("{}: [-] {}{} [+]", self.label, self.value, self.unit)
        }
    }

    /// Emits `Chrome` and `GlyphGrid` ops, hit entry, and `Slider` ARIA (`0` Band 2 ops).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let fg = if self.disabled {
            tokens.disabled_fg
        } else if self.focused {
            tokens.focus_ring
        } else {
            tokens.status_info
        };

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;
        if self.focused && !self.disabled {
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

        let readout = self.format_readout();
        let inner_w = bounds.width.saturating_sub(4);
        if inner_w > 0 {
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let pad_y = bounds.height.saturating_sub(cell_h) / 2;
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    bounds.x.saturating_add(2),
                    bounds
                        .y
                        .saturating_add(i32::try_from(pad_y).unwrap_or(i32::MAX)),
                    inner_w,
                    cell_h.min(bounds.height),
                ),
                cols,
                1,
                fg,
                bg,
                &readout,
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
            let val_text = format!("{}{}", self.value, self.unit);
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Slider,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                &val_text,
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for NumericStepper {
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
