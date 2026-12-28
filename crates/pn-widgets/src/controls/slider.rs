//! Bounded single/dual-thumb [`RangeSlider`] control (`ADR-0010`, `M3B` Batch 4).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for slider labels.
pub const MAX_SLIDER_LABEL_BYTES: usize = 256;

/// Hard upper bound on UTF-8 bytes retained for slider unit suffixes.
pub const MAX_SLIDER_UNIT_BYTES: usize = 32;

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

/// Active thumb selector for dual-thumb [`RangeSlider`] keyboard control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SliderThumb {
    Low,
    #[default]
    High,
}

/// Bounded single- or dual-thumb integer slider (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeSlider {
    widget_id: WidgetId,
    label: String,
    unit: String,
    min: i64,
    max: i64,
    step: i64,
    page_step: i64,
    low: i64,
    high: i64,
    is_range: bool,
    active_thumb: SliderThumb,
    disabled: bool,
    read_only: bool,
    focused: bool,
}

impl RangeSlider {
    /// Creates a single-thumb [`RangeSlider`]; normalizes inverted `min > max` fail-closed.
    #[must_use]
    pub fn single(
        widget_id: WidgetId,
        label: impl Into<String>,
        min: i64,
        max: i64,
        step: i64,
        value: i64,
    ) -> Self {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        let clean_step = step.max(1);
        let clamped = value.clamp(lo, hi);
        Self {
            widget_id,
            label: sanitize_bounded(&label.into(), MAX_SLIDER_LABEL_BYTES),
            unit: String::new(),
            min: lo,
            max: hi,
            step: clean_step,
            page_step: clean_step.saturating_mul(10),
            low: clamped,
            high: clamped,
            is_range: false,
            active_thumb: SliderThumb::High,
            disabled: false,
            read_only: false,
            focused: false,
        }
    }

    /// Creates a dual-thumb [`RangeSlider`]; normalizes inverted `min > max` and `low > high`.
    #[must_use]
    pub fn range(
        widget_id: WidgetId,
        label: impl Into<String>,
        min: i64,
        max: i64,
        step: i64,
        low: i64,
        high: i64,
    ) -> Self {
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        let clean_step = step.max(1);
        let clamped_low = low.clamp(lo, hi);
        let clamped_high = high.clamp(lo, hi);
        let (thumb_lo, thumb_hi) = if clamped_low <= clamped_high {
            (clamped_low, clamped_high)
        } else {
            (clamped_high, clamped_low)
        };
        Self {
            widget_id,
            label: sanitize_bounded(&label.into(), MAX_SLIDER_LABEL_BYTES),
            unit: String::new(),
            min: lo,
            max: hi,
            step: clean_step,
            page_step: clean_step.saturating_mul(10),
            low: thumb_lo,
            high: thumb_hi,
            is_range: true,
            active_thumb: SliderThumb::Low,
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

    /// Sets a sanitized unit suffix such as `"%"` or `"ms"`.
    #[must_use]
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = sanitize_bounded(&unit.into(), MAX_SLIDER_UNIT_BYTES);
        self
    }

    /// Marks this slider disabled.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks this slider read-only.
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

    /// Reports whether this slider operates in dual-thumb range mode.
    #[must_use]
    pub const fn is_range(&self) -> bool {
        self.is_range
    }

    /// Returns the low thumb value (equals `high` in single-thumb mode).
    #[must_use]
    pub const fn low(&self) -> i64 {
        self.low
    }

    /// Returns the high thumb value.
    #[must_use]
    pub const fn high(&self) -> i64 {
        self.high
    }

    /// Returns the primary value (`high`).
    #[must_use]
    pub const fn value(&self) -> i64 {
        self.high
    }

    /// Returns the currently active thumb.
    #[must_use]
    pub const fn active_thumb(&self) -> SliderThumb {
        self.active_thumb
    }

    /// Sets the value in single-thumb mode (or updates `high` clamped `>= low` in range mode).
    pub fn set_value(&mut self, value: i64) {
        if self.is_range {
            self.high = value.clamp(self.low, self.max);
        } else {
            let clamped = value.clamp(self.min, self.max);
            self.low = clamped;
            self.high = clamped;
        }
    }

    /// Sets both thumbs clamped and ordered inside `min..=max`.
    pub fn set_range(&mut self, low: i64, high: i64) {
        let lo = low.clamp(self.min, self.max);
        let hi = high.clamp(self.min, self.max);
        if self.is_range {
            if lo <= hi {
                self.low = lo;
                self.high = hi;
            } else {
                self.low = hi;
                self.high = lo;
            }
        } else {
            self.low = hi;
            self.high = hi;
        }
    }

    fn step_active(&mut self, delta: i64) -> WidgetAction {
        if self.disabled || self.read_only {
            return WidgetAction::None;
        }
        if !self.is_range {
            let next = self.high.saturating_add(delta).clamp(self.min, self.max);
            if next == self.high {
                return WidgetAction::None;
            }
            self.low = next;
            self.high = next;
            return WidgetAction::Redraw;
        }
        match self.active_thumb {
            SliderThumb::Low => {
                let next = self.low.saturating_add(delta).clamp(self.min, self.high);
                if next == self.low {
                    WidgetAction::None
                } else {
                    self.low = next;
                    WidgetAction::Redraw
                }
            }
            SliderThumb::High => {
                let next = self.high.saturating_add(delta).clamp(self.low, self.max);
                if next == self.high {
                    WidgetAction::None
                } else {
                    self.high = next;
                    WidgetAction::Redraw
                }
            }
        }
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
            WidgetKey::Right | WidgetKey::Up => self.step_active(self.step),
            WidgetKey::Left | WidgetKey::Down => self.step_active(self.step.saturating_neg()),
            WidgetKey::PageUp => self.step_active(self.page_step),
            WidgetKey::PageDown => self.step_active(self.page_step.saturating_neg()),
            WidgetKey::Home => {
                if self.read_only {
                    return WidgetAction::None;
                }
                if self.is_range && self.active_thumb == SliderThumb::High {
                    if self.high == self.low {
                        WidgetAction::None
                    } else {
                        self.high = self.low;
                        WidgetAction::Redraw
                    }
                } else if self.low == self.min && self.high == self.min {
                    WidgetAction::None
                } else if self.is_range {
                    if self.low == self.min {
                        WidgetAction::None
                    } else {
                        self.low = self.min;
                        WidgetAction::Redraw
                    }
                } else {
                    self.low = self.min;
                    self.high = self.min;
                    WidgetAction::Redraw
                }
            }
            WidgetKey::End => {
                if self.read_only {
                    return WidgetAction::None;
                }
                if self.is_range && self.active_thumb == SliderThumb::Low {
                    if self.low == self.high {
                        WidgetAction::None
                    } else {
                        self.low = self.high;
                        WidgetAction::Redraw
                    }
                } else if self.high == self.max {
                    WidgetAction::None
                } else {
                    self.high = self.max;
                    if !self.is_range {
                        self.low = self.max;
                    }
                    WidgetAction::Redraw
                }
            }
            WidgetKey::Char(' ') if self.is_range => {
                self.active_thumb = match self.active_thumb {
                    SliderThumb::Low => SliderThumb::High,
                    SliderThumb::High => SliderThumb::Low,
                };
                WidgetAction::Redraw
            }
            WidgetKey::Enter => {
                let target = if self.is_range && self.active_thumb == SliderThumb::Low {
                    self.low
                } else {
                    self.high
                };
                let offset = (i128::from(target) - i128::from(self.min))
                    .clamp(0, usize::MAX as i128) as usize;
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: offset,
                }
            }
            _ => WidgetAction::None,
        }
    }

    fn ratio_px(&self, val: i64, track_w: u32) -> u32 {
        let span = i128::from(self.max) - i128::from(self.min);
        if span <= 0 || track_w == 0 {
            return 0;
        }
        let dist = (i128::from(val) - i128::from(self.min)).clamp(0, span);
        ((dist * i128::from(track_w)) / span).clamp(0, i128::from(track_w)) as u32
    }

    /// Formats the non-color slider readout string.
    #[must_use]
    pub fn format_readout(&self) -> String {
        let tag = if self.disabled {
            "[DIS] "
        } else if self.read_only {
            "[RO] "
        } else {
            ""
        };
        if self.is_range {
            let active = match self.active_thumb {
                SliderThumb::Low => "L",
                SliderThumb::High => "H",
            };
            format!(
                "{}: {tag}{}{}..{}{}[{active}]",
                self.label, self.low, self.unit, self.high, self.unit
            )
        } else {
            format!("{}: {tag}{}{}", self.label, self.high, self.unit)
        }
    }

    /// Emits track, active range fill, thumb marker(s), readout, and `Slider` ARIA (`0` Band 2).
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

        let inner_w = bounds.width.saturating_sub(4);
        let readout = self.format_readout();
        let text_h = cell_h.min(bounds.height);
        if inner_w > 0 && text_h > 0 {
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let _ = ctx.push_glyph_slab_text(
                Rect::new(bounds.x.saturating_add(2), bounds.y, inner_w, text_h),
                cols,
                1,
                fg,
                bg,
                &readout,
            )?;
        }

        let track_area_h = bounds.height.saturating_sub(text_h);
        if inner_w >= 4 && track_area_h >= 4 {
            let track_h = 4u32.min(track_area_h);
            let track_x = bounds.x.saturating_add(2);
            let track_y = bounds
                .y
                .saturating_add(i32::try_from(text_h).unwrap_or(i32::MAX))
                .saturating_add(i32::try_from((track_area_h - track_h) / 2).unwrap_or(0));
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: Rect::new(track_x, track_y, inner_w, track_h),
                color_argb: tokens.disabled_fg,
                radius_px: 2,
                border_width_px: 0,
                border_argb: 0,
            })?;
            let hi_x = self.ratio_px(self.high, inner_w);
            let (fill_off, fill_w) = if self.is_range {
                let lo_x = self.ratio_px(self.low, inner_w);
                (
                    lo_x,
                    hi_x.saturating_sub(lo_x)
                        .max(2)
                        .min(inner_w.saturating_sub(lo_x)),
                )
            } else {
                (0, hi_x)
            };
            if fill_w > 0 {
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(
                        track_x.saturating_add(i32::try_from(fill_off).unwrap_or(i32::MAX)),
                        track_y,
                        fill_w,
                        track_h,
                    ),
                    color_argb: fg,
                    radius_px: 2,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
            }
            let thumb_w = 4u32.min(inner_w);
            let hi_thumb_x = track_x.saturating_add(
                i32::try_from(hi_x.min(inner_w.saturating_sub(thumb_w))).unwrap_or(i32::MAX),
            );
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: Rect::new(hi_thumb_x, track_y, thumb_w, track_h),
                color_argb: if self.active_thumb == SliderThumb::High && self.focused {
                    tokens.selection_fg
                } else {
                    fg
                },
                radius_px: 2,
                border_width_px: 0,
                border_argb: 0,
            })?;
            if self.is_range {
                let lo_x = self.ratio_px(self.low, inner_w);
                let lo_thumb_x = track_x.saturating_add(
                    i32::try_from(lo_x.min(inner_w.saturating_sub(thumb_w))).unwrap_or(i32::MAX),
                );
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(lo_thumb_x, track_y, thumb_w, track_h),
                    color_argb: if self.active_thumb == SliderThumb::Low && self.focused {
                        tokens.selection_fg
                    } else {
                        fg
                    },
                    radius_px: 2,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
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
            if self.read_only {
                flags = flags.with(A11yStateFlags::READ_ONLY);
            }
            let val_text = if self.is_range {
                format!("{}{}..{}{}", self.low, self.unit, self.high, self.unit)
            } else {
                format!("{}{}", self.high, self.unit)
            };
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

impl A11yNodeSpec for RangeSlider {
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
