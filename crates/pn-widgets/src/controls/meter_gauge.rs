//! Threshold-aware integer [`MeterGauge`] control (`ADR-0010`, `M3B` Batch 10).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetId, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::PaintContext;

/// Hard upper bound on UTF-8 bytes retained for meter labels.
pub const MAX_METER_LABEL_BYTES: usize = 96;

/// Hard upper bound on UTF-8 bytes retained for meter units.
pub const MAX_METER_UNIT_BYTES: usize = 16;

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

const fn clamp_i64(value: i64, lo: i64, hi: i64) -> i64 {
    if value < lo {
        lo
    } else if value > hi {
        hi
    } else {
        value
    }
}

/// Non-color threshold zone for [`MeterGauge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GaugeZone {
    #[default]
    Optimum,
    Suboptimal,
    Critical,
}

impl GaugeZone {
    /// Returns the non-color ASCII tag for this zone.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Optimum => "[OK]",
            Self::Suboptimal => "[WRN]",
            Self::Critical => "[CRIT]",
        }
    }
}

/// Read-only signed integer gauge with HTML `<meter>` threshold semantics (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeterGauge {
    widget_id: WidgetId,
    label: String,
    unit: String,
    min: i64,
    max: i64,
    value: i64,
    low: Option<i64>,
    high: Option<i64>,
    optimum: Option<i64>,
}

impl MeterGauge {
    /// Creates a [`MeterGauge`] normalizing `min <= max` and clamping `value`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        min: i64,
        max: i64,
        value: i64,
    ) -> Self {
        let lo = min.min(max);
        let hi = min.max(max);
        Self {
            widget_id,
            label: sanitize_bounded(&label.into(), MAX_METER_LABEL_BYTES),
            unit: String::new(),
            min: lo,
            max: hi,
            value: value.clamp(lo, hi),
            low: None,
            high: None,
            optimum: None,
        }
    }

    /// Attaches a sanitized unit suffix such as `"%"` or `"C"`.
    #[must_use]
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = sanitize_bounded(&unit.into(), MAX_METER_UNIT_BYTES);
        self
    }

    /// Configures `low`, `high`, and `optimum` threshold bands clamped into `[min, max]`.
    #[must_use]
    pub const fn with_thresholds(mut self, low: i64, high: i64, optimum: i64) -> Self {
        let clamped_low = clamp_i64(low, self.min, self.max);
        let clamped_high = clamp_i64(high, self.min, self.max);
        self.low = Some(if clamped_low <= clamped_high {
            clamped_low
        } else {
            clamped_high
        });
        self.high = Some(if clamped_low <= clamped_high {
            clamped_high
        } else {
            clamped_low
        });
        self.optimum = Some(clamp_i64(optimum, self.min, self.max));
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns the current clamped value.
    #[must_use]
    pub const fn value(&self) -> i64 {
        self.value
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

    /// Updates the current value clamped to `min..=max`.
    pub fn set_value(&mut self, value: i64) {
        self.value = value.clamp(self.min, self.max);
    }

    /// Returns the normalized fill ratio in basis points (`0..=10_000`) without overflow.
    #[must_use]
    pub const fn ratio_bps(&self) -> u16 {
        let span = self.max.abs_diff(self.min);
        if span == 0 {
            return 0;
        }
        let dist = self.value.abs_diff(self.min);
        let bps = (dist as u128 * 10_000) / (span as u128);
        if bps > 10_000 { 10_000 } else { bps as u16 }
    }

    /// Classifies the current value into a [`GaugeZone`].
    #[must_use]
    pub const fn zone(&self) -> GaugeZone {
        match (self.low, self.high, self.optimum) {
            (Some(lo), Some(hi), Some(opt)) => {
                if opt < lo {
                    if self.value <= lo {
                        GaugeZone::Optimum
                    } else if self.value <= hi {
                        GaugeZone::Suboptimal
                    } else {
                        GaugeZone::Critical
                    }
                } else if opt > hi {
                    if self.value >= hi {
                        GaugeZone::Optimum
                    } else if self.value >= lo {
                        GaugeZone::Suboptimal
                    } else {
                        GaugeZone::Critical
                    }
                } else if self.value >= lo && self.value <= hi {
                    GaugeZone::Optimum
                } else {
                    GaugeZone::Suboptimal
                }
            }
            _ => GaugeZone::Optimum,
        }
    }

    /// Emits framed gauge readout, proportional bar, and `Status` ARIA (`0` Band 2 ops).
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
        let zone = self.zone();
        let accent = match zone {
            GaugeZone::Optimum => tokens.status_pass,
            GaugeZone::Suboptimal => tokens.status_warn,
            GaugeZone::Critical => tokens.status_fail,
        };

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 1,
            border_argb: swatches.border,
        })?;

        let inner_w = bounds.width.saturating_sub(8);
        let mut cursor_y = bounds.y.saturating_add(2);
        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        if inner_w > 0 && cursor_y < bottom {
            let th = cell_h.min(bottom.saturating_sub(cursor_y) as u32);
            let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
            let text = if self.label.is_empty() {
                format!("{} {}{}", zone.tag(), self.value, self.unit)
            } else {
                format!("{} {} {}{}", zone.tag(), self.label, self.value, self.unit)
            };
            let _ = ctx.push_glyph_slab_text(
                Rect::new(bounds.x.saturating_add(4), cursor_y, inner_w, th),
                cols,
                1,
                accent,
                bg,
                &text,
            )?;
            cursor_y =
                cursor_y.saturating_add(i32::try_from(th.saturating_add(2)).unwrap_or(i32::MAX));
        }

        let avail = bottom.saturating_sub(cursor_y).saturating_sub(2);
        if inner_w > 0 && avail >= 2 {
            let bh = (avail as u32).clamp(2, 8);
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: Rect::new(bounds.x.saturating_add(4), cursor_y, inner_w, bh),
                color_argb: swatches.bg_recessed,
                radius_px: 1,
                border_width_px: 0,
                border_argb: 0,
            })?;
            let fill_w = ((u128::from(inner_w) * u128::from(self.ratio_bps())) / 10_000)
                .min(u128::from(inner_w)) as u32;
            if fill_w > 0 {
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(bounds.x.saturating_add(4), cursor_y, fill_w, bh),
                    color_argb: accent,
                    radius_px: 1,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let val = format!("{}{}", self.value, self.unit);
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Status,
                bounds,
                A11yStateFlags::default(),
                A11yLivePoliteness::Off,
                &self.label,
                &val,
                zone.tag(),
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for MeterGauge {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Status
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
