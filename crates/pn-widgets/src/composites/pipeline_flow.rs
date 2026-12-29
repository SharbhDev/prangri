//! Horizontal [`PipelineFlowDiagram`] composite (`ADR-0010`, `M3B` Batch 12).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::controls::GaugeTone;
use crate::primitives::{PaintContext, WidgetAction, synthetic_aria_child_id};

/// Hard upper bound on stages retained inside one [`PipelineFlowDiagram`].
pub const MAX_PIPELINE_STAGES: usize = 6;

/// Hard upper bound on UTF-8 bytes retained for stage text fields.
pub const MAX_STAGE_TEXT_BYTES: usize = 64;

fn sanitize_bounded(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_STAGE_TEXT_BYTES {
        let mut end = MAX_STAGE_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// One node inside [`PipelineFlowDiagram`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PipelineStage {
    pub id: u64,
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub tone: GaugeTone,
}

impl PipelineStage {
    /// Creates a sanitized [`PipelineStage`].
    #[must_use]
    pub fn new(
        id: u64,
        eyebrow: impl Into<String>,
        title: impl Into<String>,
        subtitle: impl Into<String>,
        tone: GaugeTone,
    ) -> Self {
        Self {
            id,
            eyebrow: sanitize_bounded(&eyebrow.into()),
            title: sanitize_bounded(&title.into()),
            subtitle: sanitize_bounded(&subtitle.into()),
            tone,
        }
    }
}

/// Horizontal multi-stage pipeline diagram with connector rules (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PipelineFlowDiagram {
    widget_id: WidgetId,
    label: String,
    stages: Vec<PipelineStage>,
    active: usize,
    focused: bool,
}

impl PipelineFlowDiagram {
    /// Creates a [`PipelineFlowDiagram`] capped at `MAX_PIPELINE_STAGES`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut stages: Vec<PipelineStage>,
    ) -> Self {
        stages.truncate(MAX_PIPELINE_STAGES);
        for s in &mut stages {
            s.eyebrow = sanitize_bounded(&s.eyebrow);
            s.title = sanitize_bounded(&s.title);
            s.subtitle = sanitize_bounded(&s.subtitle);
        }
        Self {
            widget_id,
            label: sanitize_bounded(&label.into()),
            stages,
            active: 0,
            focused: false,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows retained stages.
    #[must_use]
    pub fn stages(&self) -> &[PipelineStage] {
        &self.stages
    }

    /// Returns the active stage index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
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
                let count = self.stages.len();
                if count == 0 {
                    return WidgetAction::None;
                }
                match key {
                    WidgetKey::Right if self.active + 1 < count => {
                        self.active += 1;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Left if self.active > 0 => {
                        self.active -= 1;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Home if self.active != 0 => {
                        self.active = 0;
                        WidgetAction::Redraw
                    }
                    WidgetKey::End if self.active + 1 != count => {
                        self.active = count - 1;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Enter | WidgetKey::Char(' ') => WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: self.stages[self.active].id as usize,
                    },
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits stage boxes, connector hairlines, and `Region`/`Option` ARIA (`0` Band 2).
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

        let count = self.stages.len().max(1) as u32;
        let gap = if count > 1 && bounds.width > count * 8 {
            8u32
        } else {
            0
        };
        let box_w = bounds
            .width
            .saturating_sub(gap.saturating_mul(count.saturating_sub(1)))
            / count;
        let mid_y = bounds
            .y
            .saturating_add(i32::try_from(bounds.height / 2).unwrap_or(0));
        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let mut aria_stages: Vec<(usize, Rect, &PipelineStage)> = Vec::new();

        for (idx, stage) in self.stages.iter().enumerate() {
            let step = box_w.saturating_add(gap);
            let sx = bounds.x.saturating_add(
                i32::try_from((idx as u32).saturating_mul(step)).unwrap_or(i32::MAX),
            );
            let sw = if idx + 1 == self.stages.len() {
                bounds
                    .x
                    .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX))
                    .saturating_sub(sx)
                    .max(0) as u32
            } else {
                box_w
            };
            if sw == 0 {
                continue;
            }
            let rect = Rect::new(sx, bounds.y, sw, bounds.height);
            let tone_color = match stage.tone {
                GaugeTone::Ok => tokens.status_pass,
                GaugeTone::Info => tokens.status_info,
                GaugeTone::Warn => tokens.status_warn,
                GaugeTone::Danger => tokens.status_fail,
                GaugeTone::Accent => swatches.accent,
            };
            let border = if self.focused && idx == self.active {
                tokens.focus_ring
            } else {
                tone_color
            };
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect,
                color_argb: bg,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                border_width_px: 1,
                border_argb: border,
            })?;

            let inner_w = sw.saturating_sub(6);
            if inner_w > 0 {
                let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
                let mut ry = bounds.y.saturating_add(2);
                if ry < bottom {
                    let th = cell_h.min(bottom.saturating_sub(ry) as u32);
                    let line1 = format!("{} {}", stage.tone.tag(), stage.eyebrow);
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(sx.saturating_add(3), ry, inner_w, th),
                        cols,
                        1,
                        tone_color,
                        bg,
                        &line1,
                    )?;
                    ry = ry.saturating_add(i32::try_from(th.saturating_add(1)).unwrap_or(0));
                }
                if ry < bottom {
                    let th = cell_h.min(bottom.saturating_sub(ry) as u32);
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(sx.saturating_add(3), ry, inner_w, th),
                        cols,
                        1,
                        swatches.fg_primary,
                        bg,
                        &stage.title,
                    )?;
                    ry = ry.saturating_add(i32::try_from(th.saturating_add(1)).unwrap_or(0));
                }
                if ry < bottom {
                    let th = cell_h.min(bottom.saturating_sub(ry) as u32);
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(sx.saturating_add(3), ry, inner_w, th),
                        cols,
                        1,
                        swatches.fg_muted,
                        bg,
                        &stage.subtitle,
                    )?;
                }
            }
            if idx + 1 < self.stages.len() && gap > 0 {
                let x0 = sx.saturating_add(i32::try_from(sw).unwrap_or(i32::MAX));
                let x1 = x0.saturating_add(i32::try_from(gap).unwrap_or(0));
                ctx.push_chrome_op(DisplayOp::HairlineRule {
                    x0,
                    y0: mid_y,
                    x1,
                    y1: mid_y,
                    color_argb: swatches.border,
                })?;
            }
            aria_stages.push((idx, rect, stage));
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
            for (idx, rect, stage) in aria_stages {
                let mut sflags = A11yStateFlags::default();
                if self.focused && idx == self.active {
                    sflags = sflags
                        .with(A11yStateFlags::FOCUSED)
                        .with(A11yStateFlags::SELECTED);
                }
                let _ = aria.push_node(
                    synthetic_aria_child_id(self.widget_id.0, 1 + idx as u16),
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    rect,
                    sflags,
                    A11yLivePoliteness::Off,
                    &stage.title,
                    &stage.subtitle,
                    &stage.eyebrow,
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for PipelineFlowDiagram {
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
