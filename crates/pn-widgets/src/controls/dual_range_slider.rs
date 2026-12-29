//! Two-thumb signed integer [`DualRangeSlider`] control (`ADR-0010`, `M3B` Batch 11).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction, synthetic_aria_child_id};

/// Hard upper bound on UTF-8 bytes retained for dual-slider labels.
pub const MAX_DUAL_SLIDER_LABEL_BYTES: usize = 96;

/// Hard upper bound on UTF-8 bytes retained for dual-slider units.
pub const MAX_DUAL_SLIDER_UNIT_BYTES: usize = 16;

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

/// Active endpoint thumb inside [`DualRangeSlider`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RangeThumb {
    #[default]
    Low,
    High,
}

/// Keyboard-driven dual-thumb signed integer interval slider (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DualRangeSlider {
    widget_id: WidgetId,
    label: String,
    unit: String,
    min: i64,
    max: i64,
    low: i64,
    high: i64,
    step: u64,
    active_thumb: RangeThumb,
    disabled: bool,
    focused: bool,
}

impl DualRangeSlider {
    /// Creates a [`DualRangeSlider`] normalizing `min <= max` and `min <= low <= high <= max`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        min: i64,
        max: i64,
        low: i64,
        high: i64,
        step: u64,
    ) -> Self {
        let lo_bound = min.min(max);
        let hi_bound = min.max(max);
        let clamped_low = low.clamp(lo_bound, hi_bound);
        let clamped_high = high.clamp(lo_bound, hi_bound);
        let (norm_low, norm_high) = if clamped_low <= clamped_high {
            (clamped_low, clamped_high)
        } else {
            (clamped_high, clamped_low)
        };
        Self {
            widget_id,
            label: sanitize_bounded(&label.into(), MAX_DUAL_SLIDER_LABEL_BYTES),
            unit: String::new(),
            min: lo_bound,
            max: hi_bound,
            low: norm_low,
            high: norm_high,
            step: step.max(1),
            active_thumb: RangeThumb::Low,
            disabled: false,
            focused: false,
        }
    }

    /// Attaches a sanitized unit suffix such as `"ms"` or `"C"`.
    #[must_use]
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = sanitize_bounded(&unit.into(), MAX_DUAL_SLIDER_UNIT_BYTES);
        self
    }

    /// Disables keyboard interaction when `true`.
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

    /// Returns the minimum bound.
    #[must_use]
    pub const fn min(&self) -> i64 {
        self.min
    }

    /// Returns the maximum bound.
    #[must_use]
    pub const fn max(&self) -> i64 {
        self.max
    }

    /// Returns the lower selected bound.
    #[must_use]
    pub const fn low(&self) -> i64 {
        self.low
    }

    /// Returns the upper selected bound.
    #[must_use]
    pub const fn high(&self) -> i64 {
        self.high
    }

    /// Returns the active thumb.
    #[must_use]
    pub const fn active_thumb(&self) -> RangeThumb {
        self.active_thumb
    }

    /// Replaces the selected interval clamped and normalized to `min..=max`.
    pub fn set_range(&mut self, low: i64, high: i64) {
        let clamped_low = low.clamp(self.min, self.max);
        let clamped_high = high.clamp(self.min, self.max);
        if clamped_low <= clamped_high {
            self.low = clamped_low;
            self.high = clamped_high;
        } else {
            self.low = clamped_high;
            self.high = clamped_low;
        }
    }

    const fn ratio_bps_for(&self, val: i64) -> u16 {
        let span = self.max.abs_diff(self.min);
        if span == 0 {
            return 0;
        }
        let dist = val.abs_diff(self.min);
        let bps = (dist as u128 * 10_000) / (span as u128);
        if bps > 10_000 { 10_000 } else { bps as u16 }
    }

    /// Returns the normalized lower thumb position in basis points (`0..=10_000`).
    #[must_use]
    pub const fn low_ratio_bps(&self) -> u16 {
        self.ratio_bps_for(self.low)
    }

    /// Returns the normalized upper thumb position in basis points (`0..=10_000`).
    #[must_use]
    pub const fn high_ratio_bps(&self) -> u16 {
        self.ratio_bps_for(self.high)
    }

    fn adjust_active(&mut self, delta: u64, forward: bool) -> bool {
        match self.active_thumb {
            RangeThumb::Low => {
                let next = if forward {
                    self.low.saturating_add_unsigned(delta)
                } else {
                    self.low.saturating_sub_unsigned(delta)
                }
                .clamp(self.min, self.high);
                let changed = next != self.low;
                self.low = next;
                changed
            }
            RangeThumb::High => {
                let next = if forward {
                    self.high.saturating_add_unsigned(delta)
                } else {
                    self.high.saturating_sub_unsigned(delta)
                }
                .clamp(self.low, self.max);
                let changed = next != self.high;
                self.high = next;
                changed
            }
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
                let item_index = usize::from(matches!(self.active_thumb, RangeThumb::High));
                match key {
                    WidgetKey::Up | WidgetKey::Down | WidgetKey::Tab => {
                        self.active_thumb = match self.active_thumb {
                            RangeThumb::Low => RangeThumb::High,
                            RangeThumb::High => RangeThumb::Low,
                        };
                        WidgetAction::Redraw
                    }
                    WidgetKey::Left => {
                        if self.adjust_active(self.step, false) {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index,
                            }
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Right => {
                        if self.adjust_active(self.step, true) {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index,
                            }
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::PageDown => {
                        if self.adjust_active(self.step.saturating_mul(10), false) {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index,
                            }
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::PageUp => {
                        if self.adjust_active(self.step.saturating_mul(10), true) {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index,
                            }
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Home => {
                        let changed = match self.active_thumb {
                            RangeThumb::Low => {
                                let prev = self.low;
                                self.low = self.min;
                                prev != self.low
                            }
                            RangeThumb::High => {
                                let prev = self.high;
                                self.high = self.low;
                                prev != self.high
                            }
                        };
                        if changed {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index,
                            }
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::End => {
                        let changed = match self.active_thumb {
                            RangeThumb::Low => {
                                let prev = self.low;
                                self.low = self.high;
                                prev != self.low
                            }
                            RangeThumb::High => {
                                let prev = self.high;
                                self.high = self.max;
                                prev != self.high
                            }
                        };
                        if changed {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index,
                            }
                        } else {
                            WidgetAction::None
                        }
                    }
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits framed interval readout, highlighted track span, and `Slider` ARIA (`0` Band 2).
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
        let mut cursor_y = bounds.y.saturating_add(2);
        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        if inner_w > 0 && cursor_y < bottom {
            let th = cell_h.min(bottom.saturating_sub(cursor_y) as u32);
            let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
            let active_tag = match self.active_thumb {
                RangeThumb::Low => "[L]",
                RangeThumb::High => "[H]",
            };
            let text = if self.label.is_empty() {
                format!(
                    "{active_tag} [{}{}..{}{}]",
                    self.low, self.unit, self.high, self.unit
                )
            } else {
                format!(
                    "{active_tag} {} [{}{}..{}{}]",
                    self.label, self.low, self.unit, self.high, self.unit
                )
            };
            let fg = if self.disabled {
                tokens.disabled_fg
            } else {
                swatches.fg_primary
            };
            let _ = ctx.push_glyph_slab_text(
                Rect::new(bounds.x.saturating_add(4), cursor_y, inner_w, th),
                cols,
                1,
                fg,
                bg,
                &text,
            )?;
            cursor_y = cursor_y.saturating_add(i32::try_from(th.saturating_add(2)).unwrap_or(0));
        }

        let avail = bottom.saturating_sub(cursor_y).saturating_sub(2);
        if inner_w > 0 && avail >= 2 {
            let bh = (avail as u32).clamp(2, 6);
            let track_x = bounds.x.saturating_add(4);
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: Rect::new(track_x, cursor_y, inner_w, bh),
                color_argb: swatches.bg_recessed,
                radius_px: 1,
                border_width_px: 0,
                border_argb: 0,
            })?;
            let start_px = ((u128::from(inner_w) * u128::from(self.low_ratio_bps())) / 10_000)
                .min(u128::from(inner_w)) as u32;
            let end_px = ((u128::from(inner_w) * u128::from(self.high_ratio_bps())) / 10_000)
                .min(u128::from(inner_w)) as u32;
            let span_w = end_px
                .saturating_sub(start_px)
                .max(2)
                .min(inner_w.saturating_sub(start_px));
            if span_w > 0 {
                let fill_color = if self.disabled {
                    tokens.disabled_fg
                } else {
                    swatches.accent
                };
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(
                        track_x.saturating_add(i32::try_from(start_px).unwrap_or(i32::MAX)),
                        cursor_y,
                        span_w,
                        bh,
                    ),
                    color_argb: fill_color,
                    radius_px: 1,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
            }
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
            let val = format!("{}{}..{}{}", self.low, self.unit, self.high, self.unit);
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
            let mut low_flags = A11yStateFlags::default();
            let mut high_flags = A11yStateFlags::default();
            if self.disabled {
                low_flags = low_flags.with(A11yStateFlags::DISABLED);
                high_flags = high_flags.with(A11yStateFlags::DISABLED);
            }
            if self.focused && !self.disabled {
                match self.active_thumb {
                    RangeThumb::Low => low_flags = low_flags.with(A11yStateFlags::FOCUSED),
                    RangeThumb::High => high_flags = high_flags.with(A11yStateFlags::FOCUSED),
                }
            }
            let low_val = format!("{}{}", self.low, self.unit);
            let high_val = format!("{}{}", self.high, self.unit);
            let _ = aria.push_node(
                synthetic_aria_child_id(self.widget_id.0, 1),
                Some(self.widget_id.0),
                A11yRole::Slider,
                bounds,
                low_flags,
                A11yLivePoliteness::Off,
                "Low",
                &low_val,
                "",
            );
            let _ = aria.push_node(
                synthetic_aria_child_id(self.widget_id.0, 2),
                Some(self.widget_id.0),
                A11yRole::Slider,
                bounds,
                high_flags,
                A11yLivePoliteness::Off,
                "High",
                &high_val,
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for DualRangeSlider {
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
