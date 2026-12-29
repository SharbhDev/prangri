//! Three-mode [`ComparisonMatrix`] composite (`ADR-0010`, `M3B` Batch 12).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::controls::GaugeTone;
use crate::primitives::{PaintContext, WidgetAction, synthetic_aria_child_id};

/// Hard upper bound on metric rows retained inside one [`ComparisonMatrix`].
pub const MAX_COMPARE_ROWS: usize = 16;

/// Hard upper bound on UTF-8 bytes retained for comparison text fields.
pub const MAX_COMPARE_TEXT_BYTES: usize = 96;

fn sanitize_bounded(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_COMPARE_TEXT_BYTES {
        let mut end = MAX_COMPARE_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Active view mode inside [`ComparisonMatrix`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ComparisonMode {
    #[default]
    Split,
    Baseline,
    Native,
}

/// Single comparison metric row inside [`ComparisonMatrix`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComparisonRow {
    pub id: u64,
    pub metric: String,
    pub baseline_label: String,
    pub baseline_pct: u8,
    pub native_label: String,
    pub native_pct: u8,
    pub delta: String,
    pub tone: GaugeTone,
}

impl ComparisonRow {
    /// Creates a sanitized [`ComparisonRow`] clamping percentages to `0..=100`.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: u64,
        metric: impl Into<String>,
        baseline_label: impl Into<String>,
        baseline_pct: u8,
        native_label: impl Into<String>,
        native_pct: u8,
        delta: impl Into<String>,
        tone: GaugeTone,
    ) -> Self {
        Self {
            id,
            metric: sanitize_bounded(&metric.into()),
            baseline_label: sanitize_bounded(&baseline_label.into()),
            baseline_pct: baseline_pct.min(100),
            native_label: sanitize_bounded(&native_label.into()),
            native_pct: native_pct.min(100),
            delta: sanitize_bounded(&delta.into()),
            tone,
        }
    }
}

/// Interactive three-way comparison matrix (`Split` / `Baseline` / `Native`, `0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComparisonMatrix {
    widget_id: WidgetId,
    label: String,
    baseline_name: String,
    native_name: String,
    rows: Vec<ComparisonRow>,
    mode: ComparisonMode,
    evidence_summary: Option<String>,
    evidence_body: Option<String>,
    evidence_open: bool,
    focused: bool,
}

impl ComparisonMatrix {
    /// Creates a [`ComparisonMatrix`] capped at `MAX_COMPARE_ROWS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        baseline_name: impl Into<String>,
        native_name: impl Into<String>,
        mut rows: Vec<ComparisonRow>,
    ) -> Self {
        rows.truncate(MAX_COMPARE_ROWS);
        for row in &mut rows {
            row.metric = sanitize_bounded(&row.metric);
            row.baseline_label = sanitize_bounded(&row.baseline_label);
            row.baseline_pct = row.baseline_pct.min(100);
            row.native_label = sanitize_bounded(&row.native_label);
            row.native_pct = row.native_pct.min(100);
            row.delta = sanitize_bounded(&row.delta);
        }
        Self {
            widget_id,
            label: sanitize_bounded(&label.into()),
            baseline_name: sanitize_bounded(&baseline_name.into()),
            native_name: sanitize_bounded(&native_name.into()),
            rows,
            mode: ComparisonMode::Split,
            evidence_summary: None,
            evidence_body: None,
            evidence_open: false,
            focused: false,
        }
    }

    /// Attaches optional expandable evidence copy.
    #[must_use]
    pub fn with_evidence(mut self, summary: impl Into<String>, body: impl Into<String>) -> Self {
        self.evidence_summary = Some(sanitize_bounded(&summary.into()));
        self.evidence_body = Some(sanitize_bounded(&body.into()));
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns the active comparison mode.
    #[must_use]
    pub const fn mode(&self) -> ComparisonMode {
        self.mode
    }

    /// Reports whether the optional evidence section is expanded.
    #[must_use]
    pub const fn is_evidence_open(&self) -> bool {
        self.evidence_open
    }

    /// Borrows retained rows.
    #[must_use]
    pub fn rows(&self) -> &[ComparisonRow] {
        &self.rows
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
                if self.focused && !modifiers.ctrl && !modifiers.alt && !modifiers.meta =>
            {
                match key {
                    WidgetKey::Right => {
                        self.mode = match self.mode {
                            ComparisonMode::Split => ComparisonMode::Baseline,
                            ComparisonMode::Baseline => ComparisonMode::Native,
                            ComparisonMode::Native => ComparisonMode::Split,
                        };
                        WidgetAction::Redraw
                    }
                    WidgetKey::Left => {
                        self.mode = match self.mode {
                            ComparisonMode::Split => ComparisonMode::Native,
                            ComparisonMode::Baseline => ComparisonMode::Split,
                            ComparisonMode::Native => ComparisonMode::Baseline,
                        };
                        WidgetAction::Redraw
                    }
                    WidgetKey::Char('1') => {
                        self.mode = ComparisonMode::Split;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Char('2') => {
                        self.mode = ComparisonMode::Baseline;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Char('3') => {
                        self.mode = ComparisonMode::Native;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Enter | WidgetKey::Char(' ') => {
                        if self.evidence_summary.is_some() {
                            self.evidence_open = !self.evidence_open;
                        }
                        WidgetAction::Activated {
                            widget_id: self.widget_id,
                            item_index: self.mode as usize,
                        }
                    }
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits mode header, comparison bars, optional evidence, and ARIA (`0` Band 2).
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

        let hdr_h = cell_h.saturating_add(4).min(bounds.height);
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: Rect::new(bounds.x, bounds.y, bounds.width, hdr_h),
            color_argb: swatches.bg_recessed,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;
        let inner_w = bounds.width.saturating_sub(8);
        if inner_w > 0 && hdr_h > 0 {
            let mode_str = match self.mode {
                ComparisonMode::Split => {
                    format!("[Split] {} {}", self.baseline_name, self.native_name)
                }
                ComparisonMode::Baseline => {
                    format!("Split [{}] {}", self.baseline_name, self.native_name)
                }
                ComparisonMode::Native => {
                    format!("Split {} [{}]", self.baseline_name, self.native_name)
                }
            };
            let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    bounds.x.saturating_add(4),
                    bounds.y.saturating_add(2),
                    inner_w,
                    cell_h.min(hdr_h),
                ),
                cols,
                1,
                swatches.accent,
                swatches.bg_recessed,
                &mode_str,
            )?;
        }

        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let mut ry = bounds
            .y
            .saturating_add(i32::try_from(hdr_h.saturating_add(2)).unwrap_or(i32::MAX));
        if inner_w > 0 {
            let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
            for row in &self.rows {
                let avail_i32 = bottom.saturating_sub(ry);
                if avail_i32 <= 0 {
                    break;
                }
                let tone_fg = match row.tone {
                    GaugeTone::Ok => tokens.status_pass,
                    GaugeTone::Info => tokens.status_info,
                    GaugeTone::Warn => tokens.status_warn,
                    GaugeTone::Danger => tokens.status_fail,
                    GaugeTone::Accent => swatches.accent,
                };
                let text = match self.mode {
                    ComparisonMode::Split => format!(
                        "{}: {} vs {} ({})",
                        row.metric, row.baseline_label, row.native_label, row.delta
                    ),
                    ComparisonMode::Baseline => {
                        format!(
                            "{}: {} ({}%)",
                            row.metric, row.baseline_label, row.baseline_pct
                        )
                    }
                    ComparisonMode::Native => {
                        format!("{}: {} ({})", row.metric, row.native_label, row.delta)
                    }
                };
                let th = cell_h.min(avail_i32 as u32);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(bounds.x.saturating_add(4), ry, inner_w, th),
                    cols,
                    1,
                    swatches.fg_primary,
                    bg,
                    &text,
                )?;
                ry = ry.saturating_add(i32::try_from(th.saturating_add(2)).unwrap_or(i32::MAX));
                if bottom.saturating_sub(ry) >= 4 {
                    let pct = match self.mode {
                        ComparisonMode::Baseline => row.baseline_pct,
                        ComparisonMode::Native | ComparisonMode::Split => row.native_pct,
                    };
                    let fill_w = ((u64::from(pct) * u64::from(inner_w)) / 100)
                        .min(u64::from(inner_w)) as u32;
                    ctx.push_chrome_op(DisplayOp::FillRect {
                        rect: Rect::new(bounds.x.saturating_add(4), ry, inner_w, 3),
                        color_argb: swatches.bg_recessed,
                        radius_px: 0,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                    if fill_w > 0 {
                        ctx.push_chrome_op(DisplayOp::FillRect {
                            rect: Rect::new(bounds.x.saturating_add(4), ry, fill_w, 3),
                            color_argb: tone_fg,
                            radius_px: 0,
                            border_width_px: 0,
                            border_argb: 0,
                        })?;
                    }
                    ry = ry.saturating_add(5);
                }
            }
            if self.evidence_open
                && let (Some(summary), Some(body)) = (&self.evidence_summary, &self.evidence_body)
            {
                let avail_i32 = bottom.saturating_sub(ry);
                if avail_i32 > 0 {
                    let th = cell_h.min(avail_i32 as u32);
                    let ev = format!("{summary}: {body}");
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(bounds.x.saturating_add(4), ry, inner_w, th),
                        cols,
                        1,
                        swatches.fg_muted,
                        bg,
                        &ev,
                    )?;
                }
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let mode_name = match self.mode {
                ComparisonMode::Split => "split",
                ComparisonMode::Baseline => "baseline",
                ComparisonMode::Native => "native",
            };
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Region,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                mode_name,
                "",
            );
            for (idx, row) in self.rows.iter().enumerate() {
                let _ = aria.push_node(
                    synthetic_aria_child_id(self.widget_id.0, 1 + idx as u16),
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    bounds,
                    A11yStateFlags::default(),
                    A11yLivePoliteness::Off,
                    &row.metric,
                    &row.native_label,
                    &row.delta,
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for ComparisonMatrix {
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
