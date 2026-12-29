//! Horizontal [`RadialGaugeStrip`] status metric control (`ADR-0010`, `M3B` Batch 12).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetId, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, synthetic_aria_child_id};

/// Hard upper bound on metric cards retained inside one [`RadialGaugeStrip`].
pub const MAX_GAUGE_METRICS: usize = 8;

/// Hard upper bound on UTF-8 bytes retained for gauge text fields.
pub const MAX_GAUGE_TEXT_BYTES: usize = 64;

fn sanitize_bounded(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_GAUGE_TEXT_BYTES {
        let mut end = MAX_GAUGE_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Shared non-color semantic tone for website component widgets (`M3B` Batch 12).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GaugeTone {
    #[default]
    Ok,
    Info,
    Warn,
    Danger,
    Accent,
}

impl GaugeTone {
    /// Returns the non-color ASCII tag for this semantic tone.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Ok => "[OK]",
            Self::Info => "[INFO]",
            Self::Warn => "[WRN]",
            Self::Danger => "[CRIT]",
            Self::Accent => "[ACC]",
        }
    }
}

/// Single metric card inside [`RadialGaugeStrip`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GaugeMetric {
    pub id: u64,
    pub value: String,
    pub label: String,
    pub status: String,
    pub pct: u8,
    pub tone: GaugeTone,
}

impl GaugeMetric {
    /// Creates a sanitized [`GaugeMetric`] clamping `pct` to `0..=100`.
    #[must_use]
    pub fn new(
        id: u64,
        value: impl Into<String>,
        label: impl Into<String>,
        status: impl Into<String>,
        pct: u8,
        tone: GaugeTone,
    ) -> Self {
        Self {
            id,
            value: sanitize_bounded(&value.into()),
            label: sanitize_bounded(&label.into()),
            status: sanitize_bounded(&status.into()),
            pct: pct.min(100),
            tone,
        }
    }
}

/// Horizontal strip of percentage-bar metric gauges (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadialGaugeStrip {
    widget_id: WidgetId,
    label: String,
    metrics: Vec<GaugeMetric>,
}

impl RadialGaugeStrip {
    /// Creates a [`RadialGaugeStrip`] capped at `MAX_GAUGE_METRICS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut metrics: Vec<GaugeMetric>,
    ) -> Self {
        metrics.truncate(MAX_GAUGE_METRICS);
        for m in &mut metrics {
            m.value = sanitize_bounded(&m.value);
            m.label = sanitize_bounded(&m.label);
            m.status = sanitize_bounded(&m.status);
            m.pct = m.pct.min(100);
        }
        Self {
            widget_id,
            label: sanitize_bounded(&label.into()),
            metrics,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows retained metrics.
    #[must_use]
    pub fn metrics(&self) -> &[GaugeMetric] {
        &self.metrics
    }

    /// Emits framed metric cards, proportional bars, and `Region`/`Status` ARIA (`0` Band 2).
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

        let count = self.metrics.len().max(1) as u32;
        let gap = if count > 1 && bounds.width > count * 4 {
            2u32
        } else {
            0
        };
        let total_gap = gap.saturating_mul(count.saturating_sub(1));
        let card_w = bounds.width.saturating_sub(total_gap) / count;
        let mut aria_cards: Vec<(usize, Rect, String, String, String)> = Vec::new();

        for (idx, metric) in self.metrics.iter().enumerate() {
            let step = card_w.saturating_add(gap);
            let cx = bounds.x.saturating_add(
                i32::try_from((idx as u32).saturating_mul(step)).unwrap_or(i32::MAX),
            );
            let cw = if idx + 1 == self.metrics.len() {
                bounds
                    .x
                    .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX))
                    .saturating_sub(cx)
                    .max(0) as u32
            } else {
                card_w
            };
            if cw == 0 {
                continue;
            }
            let card_rect = Rect::new(cx, bounds.y, cw, bounds.height);
            let tone_color = match metric.tone {
                GaugeTone::Ok => tokens.status_pass,
                GaugeTone::Info => tokens.status_info,
                GaugeTone::Warn => tokens.status_warn,
                GaugeTone::Danger => tokens.status_fail,
                GaugeTone::Accent => swatches.accent,
            };
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: card_rect,
                color_argb: bg,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                border_width_px: 1,
                border_argb: swatches.border,
            })?;

            let inner_w = cw.saturating_sub(6);
            let bottom = bounds
                .y
                .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
            let mut ry = bounds.y.saturating_add(2);
            if inner_w > 0 && ry < bottom {
                let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
                let th = cell_h.min(bottom.saturating_sub(ry) as u32);
                let line = format!("{} {}", metric.value, metric.label);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(cx.saturating_add(3), ry, inner_w, th),
                    cols,
                    1,
                    swatches.fg_primary,
                    bg,
                    &line,
                )?;
                ry = ry.saturating_add(i32::try_from(th.saturating_add(2)).unwrap_or(0));
            }
            if inner_w > 0 && bottom.saturating_sub(ry) >= 4 {
                let bh = (bottom.saturating_sub(ry).saturating_sub(2) as u32).clamp(2, 6);
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(cx.saturating_add(3), ry, inner_w, bh),
                    color_argb: swatches.bg_recessed,
                    radius_px: 1,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
                let fill_w = ((u64::from(metric.pct) * u64::from(inner_w)) / 100)
                    .min(u64::from(inner_w)) as u32;
                if fill_w > 0 {
                    ctx.push_chrome_op(DisplayOp::FillRect {
                        rect: Rect::new(cx.saturating_add(3), ry, fill_w, bh),
                        color_argb: tone_color,
                        radius_px: 1,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                }
                ry = ry.saturating_add(i32::try_from(bh.saturating_add(2)).unwrap_or(0));
            }
            let badge = format!("{} {}", metric.tone.tag(), metric.status);
            if inner_w > 0 && ry < bottom {
                let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
                let th = cell_h.min(bottom.saturating_sub(ry) as u32);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(cx.saturating_add(3), ry, inner_w, th),
                    cols,
                    1,
                    tone_color,
                    bg,
                    &badge,
                )?;
            }
            aria_cards.push((
                idx,
                card_rect,
                metric.label.clone(),
                metric.value.clone(),
                badge,
            ));
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Region,
                bounds,
                A11yStateFlags::default(),
                A11yLivePoliteness::Off,
                &self.label,
                "",
                "",
            );
            for (idx, rect, label, val, desc) in aria_cards {
                let _ = aria.push_node(
                    synthetic_aria_child_id(self.widget_id.0, 1 + idx as u16),
                    Some(self.widget_id.0),
                    A11yRole::Status,
                    rect,
                    A11yStateFlags::default(),
                    A11yLivePoliteness::Off,
                    &label,
                    &val,
                    &desc,
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for RadialGaugeStrip {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Region
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
