//! Multi-step [`StepperWizard`] composite (`ADR-0010`, `M3B` Batch 6).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp,
    PointerButton, Rect, RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12,
    strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on steps retained inside one [`StepperWizard`].
pub const MAX_WIZARD_STEPS: usize = 16;

/// Hard upper bound on UTF-8 bytes retained for wizard text fields.
pub const MAX_WIZARD_TEXT_BYTES: usize = 160;

fn sanitize_wizard_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_WIZARD_TEXT_BYTES {
        let mut end = MAX_WIZARD_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

const fn synthetic_child_id(base: u64, offset: u64) -> u64 {
    if base <= u64::MAX - 5_000_000 {
        base + offset
    } else {
        offset
    }
}

/// Non-color progress state for one [`WizardStep`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WizardStepStatus {
    #[default]
    Pending,
    Active,
    Completed,
    Error,
    Skipped,
}

impl WizardStepStatus {
    /// Returns the ASCII non-color status marker.
    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::Pending => "[ ]",
            Self::Active => "[*]",
            Self::Completed => "[v]",
            Self::Error => "[!]",
            Self::Skipped => "[-]",
        }
    }
}

/// Layout orientation for [`StepperWizard`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WizardOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// Single step entry inside a [`StepperWizard`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WizardStep {
    pub id: u64,
    pub label: String,
    pub detail: String,
    pub status: WizardStepStatus,
    pub disabled: bool,
}

impl WizardStep {
    /// Creates a sanitized pending [`WizardStep`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            id,
            label: sanitize_wizard_text(&label.into()),
            detail: sanitize_wizard_text(&detail.into()),
            status: WizardStepStatus::Pending,
            disabled: false,
        }
    }

    /// Sets the step status marker.
    #[must_use]
    pub const fn with_status(mut self, status: WizardStepStatus) -> Self {
        self.status = status;
        self
    }

    /// Marks this step disabled so navigation skips it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn format_row(&self) -> String {
        if self.label.is_empty() {
            self.status.marker().to_owned()
        } else {
            format!("{} {}", self.status.marker(), self.label)
        }
    }
}

/// Multi-step workflow progress indicator (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepperWizard {
    widget_id: WidgetId,
    label: String,
    steps: Vec<WizardStep>,
    active: usize,
    orientation: WizardOrientation,
    focused: bool,
}

impl StepperWizard {
    /// Creates a [`StepperWizard`] capped at `MAX_WIZARD_STEPS`.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, mut steps: Vec<WizardStep>) -> Self {
        steps.truncate(MAX_WIZARD_STEPS);
        for step in &mut steps {
            step.label = sanitize_wizard_text(&step.label);
            step.detail = sanitize_wizard_text(&step.detail);
        }
        let active = steps
            .iter()
            .position(|s| !s.disabled && s.status == WizardStepStatus::Active)
            .or_else(|| steps.iter().position(|s| !s.disabled))
            .unwrap_or(0);
        Self {
            widget_id,
            label: sanitize_wizard_text(&label.into()),
            steps,
            active,
            orientation: WizardOrientation::Horizontal,
            focused: false,
        }
    }

    /// Selects horizontal or vertical step layout.
    #[must_use]
    pub const fn with_orientation(mut self, orientation: WizardOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the initial active enabled step index.
    #[must_use]
    pub fn with_active(mut self, idx: usize) -> Self {
        if self.steps.get(idx).is_some_and(|s| !s.disabled) {
            self.active = idx;
        }
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows retained wizard steps.
    #[must_use]
    pub fn steps(&self) -> &[WizardStep] {
        &self.steps
    }

    /// Returns the active step index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Borrows the active step, if any.
    #[must_use]
    pub fn active_step(&self) -> Option<&WizardStep> {
        self.steps.get(self.active)
    }

    /// Reports whether this wizard holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates the status of step `idx`.
    pub fn set_step_status(&mut self, idx: usize, status: WizardStepStatus) {
        if let Some(step) = self.steps.get_mut(idx) {
            step.status = status;
        }
    }

    /// Marks the active step completed and advances to the next enabled step.
    pub fn advance(&mut self) -> bool {
        let len = self.steps.len();
        if len == 0 {
            return false;
        }
        let mut next = self.active + 1;
        while next < len {
            if self.steps.get(next).is_some_and(|s| !s.disabled) {
                if let Some(cur) = self.steps.get_mut(self.active) {
                    cur.status = WizardStepStatus::Completed;
                }
                self.active = next;
                if let Some(dst) = self.steps.get_mut(next) {
                    dst.status = WizardStepStatus::Active;
                }
                return true;
            }
            next += 1;
        }
        false
    }

    /// Moves focus and active step back to the previous enabled step.
    pub fn retreat(&mut self) -> bool {
        let mut prev = self.active;
        while prev > 0 {
            prev -= 1;
            if self.steps.get(prev).is_some_and(|s| !s.disabled) {
                if let Some(cur) = self.steps.get_mut(self.active)
                    && cur.status == WizardStepStatus::Active
                {
                    cur.status = WizardStepStatus::Pending;
                }
                self.active = prev;
                if let Some(dst) = self.steps.get_mut(prev) {
                    dst.status = WizardStepStatus::Active;
                }
                return true;
            }
        }
        false
    }

    fn move_enabled(&mut self, forward: bool) -> bool {
        let len = self.steps.len();
        if len == 0 {
            return false;
        }
        let mut candidate = self.active;
        for _ in 0..len {
            candidate = if forward {
                (candidate + 1) % len
            } else if candidate == 0 {
                len - 1
            } else {
                candidate - 1
            };
            if self.steps.get(candidate).is_some_and(|s| !s.disabled) {
                if candidate == self.active {
                    return false;
                }
                self.active = candidate;
                return true;
            }
        }
        false
    }

    fn jump_edge(&mut self, first: bool) -> bool {
        let target = if first {
            self.steps.iter().position(|s| !s.disabled)
        } else {
            self.steps.iter().rposition(|s| !s.disabled)
        };
        let Some(idx) = target else {
            return false;
        };
        if idx == self.active {
            return false;
        }
        self.active = idx;
        true
    }

    fn root_aria_label(&self) -> String {
        let total = self.steps.len();
        let step_num = if total == 0 { 0 } else { self.active + 1 };
        let name = self.active_step().map_or("", |s| s.label.as_str());
        if self.label.is_empty() {
            format!("Step {step_num} of {total}: {name}")
        } else {
            format!("{} (Step {step_num} of {total}: {name})", self.label)
        }
    }

    /// Handles normalized keyboard, pointer, and focus events.
    pub fn handle_event(&mut self, event: &WidgetEvent, bounds: Rect) -> WidgetAction {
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
            WidgetEvent::PointerDown {
                x,
                y,
                button: PointerButton::Primary,
                ..
            } if !self.steps.is_empty() && bounds.contains(*x, *y) => {
                let count = self.steps.len() as u32;
                let idx = match self.orientation {
                    WizardOrientation::Horizontal => {
                        let pw = (bounds.width / count).max(1);
                        let rel = i64::from(*x).saturating_sub(i64::from(bounds.x)).max(0) as u32;
                        (rel / pw) as usize
                    }
                    WizardOrientation::Vertical => {
                        let rh = 20u32.min(bounds.height).max(1);
                        let rel = i64::from(*y).saturating_sub(i64::from(bounds.y)).max(0) as u32;
                        (rel / rh) as usize
                    }
                };
                if self.steps.get(idx).is_some_and(|s| !s.disabled) {
                    self.active = idx;
                    WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: idx,
                    }
                } else {
                    WidgetAction::None
                }
            }
            WidgetEvent::Key { key, modifiers, .. }
                if self.focused
                    && !self.steps.is_empty()
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.meta =>
            {
                match key {
                    WidgetKey::Right | WidgetKey::Down => {
                        if self.move_enabled(true) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Left | WidgetKey::Up => {
                        if self.move_enabled(false) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Home => {
                        if self.jump_edge(true) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::End => {
                        if self.jump_edge(false) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Enter | WidgetKey::Char(' ') => {
                        if self.steps.get(self.active).is_some_and(|s| !s.disabled) {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: self.active,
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

    fn status_color(
        tokens: &pn_sbc::ComponentTokens,
        swatches: &pn_sbc::ThemeSwatches,
        status: WizardStepStatus,
    ) -> u32 {
        match status {
            WizardStepStatus::Completed => tokens.status_pass,
            WizardStepStatus::Active => swatches.accent,
            WizardStepStatus::Error => tokens.status_fail,
            WizardStepStatus::Skipped => tokens.disabled_fg,
            WizardStepStatus::Pending => swatches.fg_primary,
        }
    }

    /// Emits wizard steps, optional active detail box, and `Region`/`Option` ARIA (`0` Band 2).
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

        let count = self.steps.len();
        match self.orientation {
            WizardOrientation::Horizontal => {
                let pill_h = cell_h.saturating_add(6).min(bounds.height);
                if count > 0 && pill_h > 0 {
                    let pw = (bounds.width / (count as u32)).max(1);
                    let right = bounds
                        .x
                        .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX));
                    for (idx, step) in self.steps.iter().enumerate() {
                        let sx = bounds.x.saturating_add(
                            i32::try_from((idx as u32).saturating_mul(pw)).unwrap_or(i32::MAX),
                        );
                        if sx >= right {
                            break;
                        }
                        let rem_w = right.saturating_sub(sx) as u32;
                        let w = if idx + 1 == count {
                            rem_w
                        } else {
                            pw.min(rem_w)
                        };
                        let is_active = idx == self.active;
                        let sbg = if is_active { swatches.bg_recessed } else { bg };
                        let sfg = if step.disabled {
                            tokens.disabled_fg
                        } else {
                            Self::status_color(&tokens, &swatches, step.status)
                        };
                        ctx.push_chrome_op(DisplayOp::FillRect {
                            rect: Rect::new(sx, bounds.y, w, pill_h),
                            color_argb: sbg,
                            radius_px: 0,
                            border_width_px: 0,
                            border_argb: 0,
                        })?;
                        if is_active {
                            let ah = 2u32.min(pill_h);
                            let ay = bounds.y.saturating_add(
                                i32::try_from(pill_h.saturating_sub(ah)).unwrap_or(0),
                            );
                            ctx.push_chrome_op(DisplayOp::FillRect {
                                rect: Rect::new(sx, ay, w, ah),
                                color_argb: swatches.accent,
                                radius_px: 0,
                                border_width_px: 0,
                                border_argb: 0,
                            })?;
                        }
                        let iw = w.saturating_sub(4);
                        if iw > 0 {
                            let cols = (iw / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                            let th = cell_h.min(pill_h);
                            let ty = bounds.y.saturating_add(
                                i32::try_from(pill_h.saturating_sub(th) / 2).unwrap_or(0),
                            );
                            let _ = ctx.push_glyph_slab_text(
                                Rect::new(sx.saturating_add(2), ty, iw, th),
                                cols,
                                1,
                                sfg,
                                sbg,
                                &step.format_row(),
                            )?;
                        }
                    }
                }
                let detail_y = bounds
                    .y
                    .saturating_add(i32::try_from(pill_h.saturating_add(2)).unwrap_or(i32::MAX));
                let bottom = bounds
                    .y
                    .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
                let avail_i32 = bottom.saturating_sub(detail_y);
                let iw = bounds.width.saturating_sub(8);
                if let Some(active) = self.active_step()
                    && !active.detail.is_empty()
                    && avail_i32 > 0
                    && iw > 0
                {
                    let dh = cell_h.min(avail_i32 as u32);
                    let cols = (iw / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(bounds.x.saturating_add(4), detail_y, iw, dh),
                        cols,
                        1,
                        swatches.fg_primary,
                        bg,
                        &active.detail,
                    )?;
                }
            }
            WizardOrientation::Vertical => {
                let row_h = cell_h.saturating_add(4).max(1);
                let bottom = bounds
                    .y
                    .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
                let iw = bounds.width.saturating_sub(8);
                for (idx, step) in self.steps.iter().enumerate() {
                    let ry = bounds.y.saturating_add(2).saturating_add(
                        i32::try_from((idx as u32).saturating_mul(row_h)).unwrap_or(i32::MAX),
                    );
                    let avail_i32 = bottom.saturating_sub(ry);
                    if avail_i32 <= 0 {
                        break;
                    }
                    let rh = row_h.min(avail_i32 as u32);
                    let is_active = idx == self.active;
                    let sbg = if is_active { swatches.bg_recessed } else { bg };
                    let sfg = if step.disabled {
                        tokens.disabled_fg
                    } else {
                        Self::status_color(&tokens, &swatches, step.status)
                    };
                    ctx.push_chrome_op(DisplayOp::FillRect {
                        rect: Rect::new(
                            bounds.x.saturating_add(1),
                            ry,
                            bounds.width.saturating_sub(2),
                            rh,
                        ),
                        color_argb: sbg,
                        radius_px: 0,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                    if iw > 0 {
                        let cols = (iw / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                        let th = cell_h.min(rh);
                        let _ = ctx.push_glyph_slab_text(
                            Rect::new(bounds.x.saturating_add(4), ry, iw, th),
                            cols,
                            1,
                            sfg,
                            sbg,
                            &step.format_row(),
                        )?;
                    }
                }
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut root_flags = A11yStateFlags::default();
            if self.focused {
                root_flags = root_flags.with(A11yStateFlags::FOCUSED);
            }
            let root_label = self.root_aria_label();
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Region,
                bounds,
                root_flags,
                A11yLivePoliteness::Off,
                &root_label,
                "",
                "",
            );
            for (idx, step) in self.steps.iter().enumerate() {
                let mut sflags = A11yStateFlags::default();
                if step.disabled {
                    sflags = sflags.with(A11yStateFlags::DISABLED);
                }
                if step.status == WizardStepStatus::Error {
                    sflags = sflags.with(A11yStateFlags::INVALID);
                }
                if idx == self.active {
                    sflags = sflags.with(A11yStateFlags::SELECTED);
                    if self.focused {
                        sflags = sflags.with(A11yStateFlags::FOCUSED);
                    }
                }
                let _ = aria.push_node(
                    synthetic_child_id(self.widget_id.0, 10 + idx as u64),
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    bounds,
                    sflags,
                    A11yLivePoliteness::Off,
                    &step.format_row(),
                    &step.detail,
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for StepperWizard {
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
