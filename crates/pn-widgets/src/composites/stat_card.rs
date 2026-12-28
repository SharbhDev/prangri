//! Telemetry [`KpiStatCard`] composite (`ADR-0010`, `M3B` Batch 5).

use std::collections::VecDeque;

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::composites::ToastSeverity;
use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for KPI text fields.
pub const MAX_STAT_TEXT_BYTES: usize = 128;

/// Hard upper bound on sparkline samples retained inside one [`KpiStatCard`].
pub const MAX_STAT_SAMPLES: usize = 24;

fn sanitize_stat_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_STAT_TEXT_BYTES {
        let mut end = MAX_STAT_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Compact KPI stat card with trend delta and clipped sparkline (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KpiStatCard {
    widget_id: WidgetId,
    title: String,
    value: String,
    unit: String,
    severity: ToastSeverity,
    delta_bps: i32,
    samples: VecDeque<u16>,
    focused: bool,
}

impl KpiStatCard {
    /// Creates a sanitized [`KpiStatCard`].
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        title: impl Into<String>,
        value: impl Into<String>,
        severity: ToastSeverity,
    ) -> Self {
        Self {
            widget_id,
            title: sanitize_stat_text(&title.into()),
            value: sanitize_stat_text(&value.into()),
            unit: String::new(),
            severity,
            delta_bps: 0,
            samples: VecDeque::new(),
            focused: false,
        }
    }

    /// Attaches a sanitized unit suffix such as `"us"` or `"%"`.
    #[must_use]
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = sanitize_stat_text(&unit.into());
        self
    }

    /// Sets the trend delta in basis points (`100` bps = `1.0%`), clamped to `-100_000..=100_000`.
    #[must_use]
    pub fn with_delta_bps(mut self, delta_bps: i32) -> Self {
        self.delta_bps = delta_bps.clamp(-100_000, 100_000);
        self
    }

    /// Appends a clamped sparkline sample (`0..=10_000`), evicting oldest when full.
    pub fn push_sample(&mut self, sample_bps: u16) {
        if self.samples.len() >= MAX_STAT_SAMPLES {
            let _ = self.samples.pop_front();
        }
        self.samples.push_back(sample_bps.min(10_000));
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows card title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Borrows formatted primary value.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Returns signed delta in basis points.
    #[must_use]
    pub const fn delta_bps(&self) -> i32 {
        self.delta_bps
    }

    /// Borrows sparkline samples.
    #[must_use]
    pub fn samples(&self) -> &VecDeque<u16> {
        &self.samples
    }

    fn format_delta(&self) -> String {
        let abs = self.delta_bps.unsigned_abs();
        let whole = abs / 100;
        let frac = (abs % 100) / 10;
        if self.delta_bps > 0 {
            format!("[+{whole}.{frac}%]")
        } else if self.delta_bps < 0 {
            format!("[-{whole}.{frac}%]")
        } else {
            "[ 0.0%]".to_owned()
        }
    }

    /// Formats a single-line summary string.
    #[must_use]
    pub fn format_summary(&self) -> String {
        format!(
            "{}: {}{} {}",
            self.title,
            self.value,
            self.unit,
            self.format_delta()
        )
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
        if !self.focused {
            return WidgetAction::None;
        }
        if let WidgetEvent::Key { key, modifiers, .. } = event
            && !modifiers.ctrl
            && !modifiers.alt
            && !modifiers.meta
            && matches!(key, WidgetKey::Enter | WidgetKey::Char(' '))
        {
            return WidgetAction::Activated {
                widget_id: self.widget_id,
                item_index: 0,
            };
        }
        WidgetAction::None
    }

    /// Emits card, accent bar, text lines, clipped sparkline, and `Status` ARIA (`0` Band 2).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if bounds.width == 0 || bounds.height == 0 {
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
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;
        let top_h = 2u32.min(bounds.height);
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: Rect::new(bounds.x, bounds.y, bounds.width, top_h),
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

        let inner_w = bounds.width.saturating_sub(6);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let mut cy = bounds
            .y
            .saturating_add(i32::try_from(top_h.saturating_add(2)).unwrap_or(4));

        if inner_w > 0 && cy < bottom {
            let h = cell_h.min(bottom.saturating_sub(cy) as u32);
            if h > 0 {
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(bounds.x.saturating_add(3), cy, inner_w, h),
                    cols,
                    1,
                    tokens.disabled_fg,
                    bg,
                    &self.title,
                )?;
                cy = cy.saturating_add(i32::try_from(h).unwrap_or(i32::MAX));
            }
        }
        if inner_w > 0 && cy < bottom {
            let h = cell_h.min(bottom.saturating_sub(cy) as u32);
            if h > 0 {
                let val_line = format!("{}{} {}", self.value, self.unit, self.format_delta());
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(bounds.x.saturating_add(3), cy, inner_w, h),
                    cols,
                    1,
                    accent,
                    bg,
                    &val_line,
                )?;
                cy = cy.saturating_add(i32::try_from(h).unwrap_or(i32::MAX));
            }
        }

        let spark_avail_i32 = bottom.saturating_sub(cy);
        if !self.samples.is_empty() && inner_w >= 4 && spark_avail_i32 >= 4 {
            let spark_h = (spark_avail_i32 as u32).saturating_sub(2).min(24);
            let n = self.samples.len() as u32;
            let bar_w = (inner_w / n).max(1);
            let right = bounds
                .x
                .saturating_add(3)
                .saturating_add(i32::try_from(inner_w).unwrap_or(i32::MAX));
            for (idx, &sample) in self.samples.iter().enumerate() {
                let bx = bounds.x.saturating_add(3).saturating_add(
                    i32::try_from((idx as u32).saturating_mul(bar_w)).unwrap_or(i32::MAX),
                );
                if bx >= right {
                    break;
                }
                let avail_w = right.saturating_sub(bx) as u32;
                let w = bar_w.saturating_sub(1).max(1).min(avail_w);
                let bh = ((u32::from(sample) * spark_h) / 10_000).max(1).min(spark_h);
                let by = cy.saturating_add(i32::try_from(spark_h.saturating_sub(bh)).unwrap_or(0));
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(bx, by, w, bh),
                    color_argb: accent,
                    radius_px: 0,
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
            let val_text = format!("{}{} {}", self.value, self.unit, self.format_delta());
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Status,
                bounds,
                flags,
                A11yLivePoliteness::Polite,
                &self.title,
                &val_text,
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for KpiStatCard {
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
