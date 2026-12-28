//! Horizontal integer [`MetricBarChart`] composite (`ADR-0010`, `M3B` Batch 8).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::composites::ToastSeverity;
use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on bars retained inside one [`MetricBarChart`].
pub const MAX_CHART_BARS: usize = 32;

/// Hard upper bound on UTF-8 bytes retained for chart labels and units.
pub const MAX_CHART_LABEL_BYTES: usize = 64;

fn sanitize_chart_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_CHART_LABEL_BYTES {
        let mut end = MAX_CHART_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

const fn synthetic_child_id(base: u64, offset: u64) -> u64 {
    if base <= u64::MAX - 13_000_000 {
        base + offset
    } else {
        offset
    }
}

const fn severity_tag(severity: ToastSeverity) -> &'static str {
    match severity {
        ToastSeverity::Info => "[i]",
        ToastSeverity::Pass => "[v]",
        ToastSeverity::Warn => "[!]",
        ToastSeverity::Fail => "[X]",
    }
}

/// Single horizontal bar datum inside [`MetricBarChart`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChartBar {
    pub id: u64,
    pub label: String,
    pub value: u64,
    pub severity: ToastSeverity,
}

impl ChartBar {
    /// Creates a sanitized [`ChartBar`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>, value: u64, severity: ToastSeverity) -> Self {
        Self {
            id,
            label: sanitize_chart_text(&label.into()),
            value,
            severity,
        }
    }
}

/// Overflow-safe horizontal bar chart using `u128` ratio scaling (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetricBarChart {
    widget_id: WidgetId,
    label: String,
    unit: String,
    bars: Vec<ChartBar>,
    max_value_override: Option<u64>,
    active: usize,
    focused: bool,
}

impl MetricBarChart {
    /// Creates a [`MetricBarChart`] capped at `MAX_CHART_BARS`.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, mut bars: Vec<ChartBar>) -> Self {
        bars.truncate(MAX_CHART_BARS);
        for bar in &mut bars {
            bar.label = sanitize_chart_text(&bar.label);
        }
        Self {
            widget_id,
            label: sanitize_chart_text(&label.into()),
            unit: String::new(),
            bars,
            max_value_override: None,
            active: 0,
            focused: false,
        }
    }

    /// Attaches a sanitized unit suffix such as `"us"` or `"KB"`.
    #[must_use]
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = sanitize_chart_text(&unit.into());
        self
    }

    /// Overrides the scaling maximum (`0` treated as `1` fail-closed).
    #[must_use]
    pub const fn with_max_value(mut self, max_value: u64) -> Self {
        self.max_value_override = Some(if max_value == 0 { 1 } else { max_value });
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows retained bars.
    #[must_use]
    pub fn bars(&self) -> &[ChartBar] {
        &self.bars
    }

    /// Returns the active keyboard bar index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Returns the positive denominator used for bar scaling.
    #[must_use]
    pub fn effective_max_value(&self) -> u64 {
        if let Some(m) = self.max_value_override {
            return m.max(1);
        }
        self.bars.iter().map(|b| b.value).max().unwrap_or(1).max(1)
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
                    && !self.bars.is_empty()
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.meta =>
            {
                match key {
                    WidgetKey::Down if self.active + 1 < self.bars.len() => {
                        self.active += 1;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Up if self.active > 0 => {
                        self.active -= 1;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Home if self.active != 0 => {
                        self.active = 0;
                        WidgetAction::Redraw
                    }
                    WidgetKey::End if self.active + 1 != self.bars.len() => {
                        self.active = self.bars.len() - 1;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Enter | WidgetKey::Char(' ') => WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: self.active,
                    },
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits title, proportional horizontal bars (`u128` safe), and `Region`/`Option` ARIA.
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
        let border = if self.focused {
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

        let hdr_h = cell_h.saturating_add(2).min(bounds.height);
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: Rect::new(bounds.x, bounds.y, bounds.width, hdr_h),
            color_argb: swatches.bg_recessed,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;
        let inner_w = bounds.width.saturating_sub(8);
        if inner_w > 0 && hdr_h > 0 {
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    bounds.x.saturating_add(4),
                    bounds.y.saturating_add(1),
                    inner_w,
                    cell_h.min(hdr_h),
                ),
                cols,
                1,
                swatches.accent,
                swatches.bg_recessed,
                &self.label,
            )?;
        }

        let max_val = u128::from(self.effective_max_value());
        let row_h = cell_h.saturating_add(4).max(1);
        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let start_y = bounds
            .y
            .saturating_add(i32::try_from(hdr_h.saturating_add(2)).unwrap_or(i32::MAX));

        for (idx, bar) in self.bars.iter().enumerate() {
            let ry = start_y.saturating_add(
                i32::try_from((idx as u32).saturating_mul(row_h)).unwrap_or(i32::MAX),
            );
            let avail_i32 = bottom.saturating_sub(ry);
            if avail_i32 <= 0 {
                break;
            }
            let rh = row_h.min(avail_i32 as u32);
            let is_active = idx == self.active && self.focused;
            let accent = match bar.severity {
                ToastSeverity::Info => tokens.status_info,
                ToastSeverity::Pass => tokens.status_pass,
                ToastSeverity::Warn => tokens.status_warn,
                ToastSeverity::Fail => tokens.status_fail,
            };
            let track_x = bounds.x.saturating_add(4);
            let row_w = inner_w;
            if row_w > 0 {
                let rbg = if is_active { tokens.selection_bg } else { bg };
                let bar_zone_w = row_w / 2;
                let text_zone_w = row_w.saturating_sub(bar_zone_w);
                if text_zone_w > 0 {
                    let cols = (text_zone_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                    let text = format!(
                        "{} {} {}{}",
                        severity_tag(bar.severity),
                        bar.label,
                        bar.value,
                        self.unit
                    );
                    let fg = if is_active {
                        tokens.selection_fg
                    } else {
                        swatches.fg_primary
                    };
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(track_x, ry, text_zone_w, cell_h.min(rh)),
                        cols,
                        1,
                        fg,
                        rbg,
                        &text,
                    )?;
                }
                if bar_zone_w >= 4 && rh >= 4 {
                    let bx = track_x.saturating_add(i32::try_from(text_zone_w).unwrap_or(i32::MAX));
                    let bh = rh.saturating_sub(4).max(2);
                    let by = ry.saturating_add(2);
                    ctx.push_chrome_op(DisplayOp::FillRect {
                        rect: Rect::new(bx, by, bar_zone_w, bh),
                        color_argb: swatches.bg_recessed,
                        radius_px: 1,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                    let filled_w = ((u128::from(bar.value.min(self.effective_max_value()))
                        .saturating_mul(u128::from(bar_zone_w)))
                        / max_val)
                        .min(u128::from(bar_zone_w)) as u32;
                    if filled_w > 0 {
                        ctx.push_chrome_op(DisplayOp::FillRect {
                            rect: Rect::new(bx, by, filled_w, bh),
                            color_argb: accent,
                            radius_px: 1,
                            border_width_px: 0,
                            border_argb: 0,
                        })?;
                    }
                }
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Region,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                "",
                "",
            );
            for (idx, bar) in self.bars.iter().enumerate() {
                let mut bflags = A11yStateFlags::default();
                if idx == self.active {
                    bflags = bflags.with(A11yStateFlags::SELECTED);
                    if self.focused {
                        bflags = bflags.with(A11yStateFlags::FOCUSED);
                    }
                }
                let val = format!("{}{}", bar.value, self.unit);
                let _ = aria.push_node(
                    synthetic_child_id(self.widget_id.0, 1 + idx as u64),
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    bounds,
                    bflags,
                    A11yLivePoliteness::Off,
                    &bar.label,
                    &val,
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for MetricBarChart {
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
