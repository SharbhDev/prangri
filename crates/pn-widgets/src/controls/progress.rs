//! Determinate [`ProgressMeter`] and bounded sparkline trend strip (`ADR-0010`, `M3B`).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetId, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::PaintContext;

/// Hard upper bound on UTF-8 bytes retained for progress labels and static status tags.
pub const MAX_PROGRESS_LABEL_BYTES: usize = 256;

/// Hard upper bound on sparkline samples retained inside one [`ProgressMeter`].
pub const MAX_SPARKLINE_SAMPLES: usize = 32;

/// Maximum basis-point progress value (`100.00%`).
pub const MAX_PROGRESS_BPS: u16 = 10_000;

fn sanitize_progress_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_PROGRESS_LABEL_BYTES {
        let mut end = MAX_PROGRESS_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Tickless determinate progress meter with optional FIFO sparkline samples (`0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgressMeter {
    widget_id: WidgetId,
    label: String,
    value_bps: u16,
    samples: Vec<u16>,
    indeterminate_label: Option<String>,
}

impl ProgressMeter {
    /// Creates a determinate [`ProgressMeter`] clamped to `0..=MAX_PROGRESS_BPS`.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, value_bps: u16) -> Self {
        Self {
            widget_id,
            label: sanitize_progress_text(&label.into()),
            value_bps: value_bps.min(MAX_PROGRESS_BPS),
            samples: Vec::new(),
            indeterminate_label: None,
        }
    }

    /// Attaches a static non-animated status tag (zero internal timers).
    #[must_use]
    pub fn with_status_tag(mut self, tag: impl Into<String>) -> Self {
        self.indeterminate_label = Some(sanitize_progress_text(&tag.into()));
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns the sanitized label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns the clamped progress in basis points (`0..=10_000`).
    #[must_use]
    pub const fn value_bps(&self) -> u16 {
        self.value_bps
    }

    /// Returns integer progress percentage (`0..=100`).
    #[must_use]
    pub const fn percent(&self) -> u8 {
        (self.value_bps / 100) as u8
    }

    /// Sets progress value, clamped to `0..=MAX_PROGRESS_BPS`.
    pub fn set_value_bps(&mut self, value_bps: u16) {
        self.value_bps = value_bps.min(MAX_PROGRESS_BPS);
    }

    /// Borrows retained FIFO sparkline samples (`0..=10_000`).
    #[must_use]
    pub fn samples(&self) -> &[u16] {
        &self.samples
    }

    /// Appends one clamped sparkline sample, dropping the oldest when full.
    pub fn push_sample(&mut self, sample_bps: u16) {
        if self.samples.len() >= MAX_SPARKLINE_SAMPLES {
            let _ = self.samples.remove(0);
        }
        self.samples.push(sample_bps.min(MAX_PROGRESS_BPS));
    }

    /// Formats the non-color ASCII progress bar and percentage.
    #[must_use]
    pub fn format_ascii_bar(&self) -> String {
        const SLOTS: usize = 8;
        let filled = (usize::from(self.value_bps) * SLOTS) / usize::from(MAX_PROGRESS_BPS);
        let mut bar = String::with_capacity(SLOTS + 8);
        bar.push('[');
        for i in 0..SLOTS {
            bar.push(if i < filled { '#' } else { '.' });
        }
        bar.push(']');
        if let Some(tag) = &self.indeterminate_label {
            format!("{bar} {tag}")
        } else {
            format!("{bar} {}%", self.percent())
        }
    }

    /// Emits ASCII bar, track/fill rects, optional sparkline, hit entry, and ARIA (`0` Band 2 ops).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let fill_fg = if self.value_bps >= MAX_PROGRESS_BPS {
            tokens.status_pass
        } else {
            tokens.focus_ring
        };

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;

        let value_text = self.format_ascii_bar();
        let label_line = format!("{} {value_text}", self.label);
        let inner_w = bounds.width.saturating_sub(4);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
        let label_h = cell_h.min(bounds.height);
        let _ = ctx.push_glyph_slab_text(
            Rect::new(bounds.x.saturating_add(2), bounds.y, inner_w, label_h),
            cols,
            1,
            fill_fg,
            bg,
            &label_line,
        )?;

        let bar_y = bounds
            .y
            .saturating_add(i32::try_from(label_h.saturating_add(2)).unwrap_or(i32::MAX));
        let rem_h = bounds.height.saturating_sub(label_h.saturating_add(2));
        if rem_h >= 4 && inner_w > 0 {
            let track_h = 6u32.min(rem_h);
            let track_rect = Rect::new(bounds.x.saturating_add(2), bar_y, inner_w, track_h);
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: track_rect,
                color_argb: tokens.selection_bg,
                radius_px: 2,
                border_width_px: 0,
                border_argb: 0,
            })?;
            let fill_w = (u64::from(inner_w).saturating_mul(u64::from(self.value_bps))
                / u64::from(MAX_PROGRESS_BPS)) as u32;
            if fill_w > 0 {
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(track_rect.x, track_rect.y, fill_w.min(inner_w), track_h),
                    color_argb: fill_fg,
                    radius_px: 2,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
            }

            let spark_y =
                bar_y.saturating_add(i32::try_from(track_h.saturating_add(2)).unwrap_or(8));
            let spark_h = rem_h.saturating_sub(track_h.saturating_add(2));
            if !self.samples.is_empty() && spark_h >= 4 {
                let count = u32::try_from(self.samples.len()).unwrap_or(1).max(1);
                let col_w = (inner_w / count).max(2);
                for (idx, &sample) in self.samples.iter().enumerate() {
                    let x_off = u32::try_from(idx).unwrap_or(u32::MAX).saturating_mul(col_w);
                    if x_off >= inner_w {
                        break;
                    }
                    let bar_w = col_w.saturating_sub(1).max(1).min(inner_w - x_off);
                    let h = ((u64::from(spark_h).saturating_mul(u64::from(sample)))
                        / u64::from(MAX_PROGRESS_BPS)) as u32;
                    let bh = h.max(1).min(spark_h);
                    let x = bounds
                        .x
                        .saturating_add(2)
                        .saturating_add(i32::try_from(x_off).unwrap_or(i32::MAX));
                    let y = spark_y.saturating_add(
                        i32::try_from(spark_h.saturating_sub(bh)).unwrap_or(i32::MAX),
                    );
                    ctx.push_chrome_op(DisplayOp::FillRect {
                        rect: Rect::new(x, y, bar_w, bh),
                        color_argb: tokens.status_info,
                        radius_px: 0,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                }
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let pct_text = format!("{}%", self.percent());
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Status,
                bounds,
                A11yStateFlags::default(),
                A11yLivePoliteness::Polite,
                &self.label,
                &pct_text,
                self.indeterminate_label.as_deref().unwrap_or(""),
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for ProgressMeter {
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
