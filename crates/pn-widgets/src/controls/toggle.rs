//! Boolean [`ToggleControl`] supporting `Checkbox` and `Switch` modes (`ADR-0010`, `M3B`).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, SurfaceMetrics, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for toggle labels and details.
pub const MAX_TOGGLE_LABEL_BYTES: usize = 512;

fn sanitize_toggle_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_TOGGLE_LABEL_BYTES {
        let mut end = MAX_TOGGLE_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Visual presentation mode for [`ToggleControl`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToggleKind {
    #[default]
    Checkbox,
    Switch,
}

impl ToggleKind {
    /// Returns the non-color state marker for this kind.
    #[must_use]
    pub const fn marker(self, checked: bool, disabled: bool) -> &'static str {
        if disabled {
            return "[-]";
        }
        match (self, checked) {
            (Self::Checkbox, true) => "[x]",
            (Self::Checkbox, false) => "[ ]",
            (Self::Switch, true) => "[ON ]",
            (Self::Switch, false) => "[OFF]",
        }
    }
}

/// Accessible boolean toggle control reusing `A11yRole::Button` and `A11yStateFlags::PRESSED`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToggleControl {
    widget_id: WidgetId,
    kind: ToggleKind,
    label: String,
    detail: Option<String>,
    checked: bool,
    disabled: bool,
    invalid: bool,
    focused: bool,
}

impl ToggleControl {
    /// Creates a checkbox control.
    #[must_use]
    pub fn checkbox(widget_id: WidgetId, label: impl Into<String>, checked: bool) -> Self {
        Self::new(widget_id, ToggleKind::Checkbox, label, checked)
    }

    /// Creates a switch control.
    #[must_use]
    pub fn switch(widget_id: WidgetId, label: impl Into<String>, checked: bool) -> Self {
        Self::new(widget_id, ToggleKind::Switch, label, checked)
    }

    /// Creates a toggle control of the specified [`ToggleKind`].
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        kind: ToggleKind,
        label: impl Into<String>,
        checked: bool,
    ) -> Self {
        Self {
            widget_id,
            kind,
            label: sanitize_toggle_text(&label.into()),
            detail: None,
            checked,
            disabled: false,
            invalid: false,
            focused: false,
        }
    }

    /// Marks this toggle disabled so input and activation are suppressed.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks this toggle invalid for error-state styling and `A11yStateFlags::INVALID`.
    #[must_use]
    pub const fn with_invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Attaches sanitized secondary description text.
    #[must_use]
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(sanitize_toggle_text(&detail.into()));
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns the visual kind.
    #[must_use]
    pub const fn kind(&self) -> ToggleKind {
        self.kind
    }

    /// Returns the sanitized label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns the current checked state.
    #[must_use]
    pub const fn is_checked(&self) -> bool {
        self.checked
    }

    /// Reports whether this control is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether this control is marked invalid.
    #[must_use]
    pub const fn is_invalid(&self) -> bool {
        self.invalid
    }

    /// Reports whether this control owns keyboard focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Sets the checked state directly.
    pub fn set_checked(&mut self, checked: bool) {
        self.checked = checked;
    }

    /// Flips `checked` when enabled and emits `WidgetAction::Activated`.
    pub fn toggle(&mut self) -> WidgetAction {
        if self.disabled {
            return WidgetAction::None;
        }
        self.checked = !self.checked;
        WidgetAction::Activated {
            widget_id: self.widget_id,
            item_index: usize::from(self.checked),
        }
    }

    /// Computes the interactive target rect respecting `metrics.min_target_pt`.
    #[must_use]
    pub fn target_rect(&self, bounds: Rect, metrics: &SurfaceMetrics) -> Rect {
        let min_h = u32::from(metrics.min_target_pt.max(metrics.cell_h));
        let h = bounds.height.max(min_h).min(bounds.height.max(1));
        Rect::new(bounds.x, bounds.y, bounds.width, h)
    }

    /// Handles pointer-up activation inside `bounds`.
    pub fn handle_pointer_up(
        &mut self,
        x: i32,
        y: i32,
        bounds: Rect,
        metrics: &SurfaceMetrics,
    ) -> WidgetAction {
        if self.disabled || !self.target_rect(bounds, metrics).contains(x, y) {
            return WidgetAction::None;
        }
        self.toggle()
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
            WidgetKey::Enter | WidgetKey::Char(' ') => self.toggle(),
            _ => WidgetAction::None,
        }
    }

    /// Emits `Chrome` and `GlyphGrid` ops, hit registration, and ARIA node (`0` Band 2 ops).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let fg = if self.disabled {
            tokens.disabled_fg
        } else if self.invalid {
            tokens.status_fail
        } else if self.checked {
            tokens.status_pass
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

        let marker = self.kind.marker(self.checked, self.disabled);
        let text = format!("{marker} {}", self.label);
        let inner_w = bounds.width.saturating_sub(4);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
        let pad_y = bounds.height.saturating_sub(cell_h) / 2;
        let text_rect = Rect::new(
            bounds.x.saturating_add(2),
            bounds
                .y
                .saturating_add(i32::try_from(pad_y).unwrap_or(i32::MAX)),
            inner_w,
            cell_h.min(bounds.height),
        );
        let _ = ctx.push_glyph_slab_text(text_rect, cols, 1, fg, bg, &text)?;

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.checked {
                flags = flags.with(A11yStateFlags::PRESSED);
            }
            if self.disabled {
                flags = flags.with(A11yStateFlags::DISABLED);
            }
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            if self.invalid {
                flags = flags.with(A11yStateFlags::INVALID);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Button,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                self.kind.marker(self.checked, self.disabled),
                self.detail.as_deref().unwrap_or(""),
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for ToggleControl {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Button
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
