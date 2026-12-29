//! Generic single-line [`TextField`] control wrapping [`TextEditPrimitive`] (`ADR-0010`).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, TextEditOutcome, TextEditPrimitive, WidgetAction};

/// Hard upper bound on committed/preedit UTF-8 bytes accepted by a [`TextField`].
pub const MAX_TEXT_FIELD_BYTES: usize = 65_536;

/// Hard upper bound on UTF-8 bytes retained for `label`, `placeholder`, and validation messages.
pub const MAX_TEXT_FIELD_META_BYTES: usize = 512;

fn sanitize_bounded(raw: &str, max_bytes: usize) -> String {
    let mut cleaned = strip_unsafe_ui_chars(raw);
    if cleaned.len() > max_bytes {
        let mut end = max_bytes;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Validation state produced by a caller-supplied generic validator hook.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum TextFieldValidation {
    #[default]
    Valid,
    Invalid {
        message: String,
    },
}

impl TextFieldValidation {
    /// Reports whether the field currently satisfies its validator.
    #[must_use]
    pub const fn is_valid(&self) -> bool {
        matches!(self, Self::Valid)
    }
}

/// Generic single-line text input with IME preedit, sanitization, and optional validator hook.
///
/// This control imposes zero domain-specific masks (such as ISO-8601 date formatting).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextField {
    widget_id: WidgetId,
    label: String,
    placeholder: String,
    editor: TextEditPrimitive,
    focused: bool,
    disabled: bool,
    read_only: bool,
    validation: TextFieldValidation,
}

impl TextField {
    /// Creates an empty [`TextField`] capped at `max_bytes` UTF-8 bytes.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        placeholder: impl Into<String>,
        max_bytes: usize,
    ) -> Self {
        Self {
            widget_id,
            label: sanitize_bounded(&label.into(), MAX_TEXT_FIELD_META_BYTES),
            placeholder: sanitize_bounded(&placeholder.into(), MAX_TEXT_FIELD_META_BYTES),
            editor: TextEditPrimitive::new(max_bytes.min(MAX_TEXT_FIELD_BYTES)),
            focused: false,
            disabled: false,
            read_only: false,
            validation: TextFieldValidation::Valid,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows the committed UTF-8 text.
    #[must_use]
    pub fn text(&self) -> &str {
        self.editor.text()
    }

    /// Borrows the underlying [`TextEditPrimitive`].
    #[must_use]
    pub const fn editor(&self) -> &TextEditPrimitive {
        &self.editor
    }

    /// Returns the active [`TextFieldValidation`] state.
    #[must_use]
    pub const fn validation(&self) -> &TextFieldValidation {
        &self.validation
    }

    /// Reports whether this field currently owns keyboard focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Reports whether this field is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether this field is read-only.
    #[must_use]
    pub const fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// Updates focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Updates disabled state; disabling clears active focus and cancels IME preedit.
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
        if disabled {
            self.focused = false;
            let _ = self.editor.cancel_preedit();
        }
    }

    /// Updates read-only state; read-only cancels active IME preedit.
    pub fn set_read_only(&mut self, read_only: bool) {
        self.read_only = read_only;
        if read_only {
            let _ = self.editor.cancel_preedit();
        }
    }

    /// Replaces the current validation state with sanitized message text.
    pub fn set_validation(&mut self, validation: TextFieldValidation) {
        self.validation = match validation {
            TextFieldValidation::Valid => TextFieldValidation::Valid,
            TextFieldValidation::Invalid { message } => TextFieldValidation::Invalid {
                message: sanitize_bounded(&message, MAX_TEXT_FIELD_META_BYTES),
            },
        };
    }

    /// Runs a caller-supplied generic validator closure against the committed text.
    pub fn validate_with<F>(&mut self, validator: F) -> &TextFieldValidation
    where
        F: FnOnce(&str) -> Result<(), String>,
    {
        match validator(self.editor.text()) {
            Ok(()) => self.validation = TextFieldValidation::Valid,
            Err(message) => {
                self.validation = TextFieldValidation::Invalid {
                    message: sanitize_bounded(&message, MAX_TEXT_FIELD_META_BYTES),
                };
            }
        }
        &self.validation
    }

    /// Replaces committed text using the underlying sanitized [`TextEditPrimitive`].
    pub fn set_text(&mut self, raw: &str) -> TextEditOutcome {
        self.editor.clear();
        self.editor.commit_text(raw)
    }

    /// Handles one normalized [`WidgetEvent`] and returns a closed [`WidgetAction`].
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if let WidgetEvent::FocusChanged { focused } = event {
            let now_focused = !self.disabled && *focused == Some(self.widget_id);
            let changed = self.focused != now_focused;
            self.focused = now_focused;
            if !now_focused {
                let _ = self.editor.cancel_preedit();
            }
            return if changed {
                WidgetAction::Redraw
            } else {
                WidgetAction::None
            };
        }
        if self.disabled || !self.focused {
            return WidgetAction::None;
        }
        match event {
            WidgetEvent::ImePreedit {
                text,
                clauses,
                cursor_byte,
            } if !self.read_only => match self.editor.set_preedit(text, clauses, *cursor_byte) {
                TextEditOutcome::PreeditUpdated | TextEditOutcome::PreeditCancelled => {
                    WidgetAction::Redraw
                }
                _ => WidgetAction::None,
            },
            WidgetEvent::ImeCommit { text, .. } if !self.read_only => {
                let was_composing = self.editor.is_composing();
                let outcome = self.editor.commit_text(text);
                match self.map_edit_outcome(outcome) {
                    WidgetAction::None if was_composing => WidgetAction::Redraw,
                    action => action,
                }
            }
            WidgetEvent::ImeCancel if !self.read_only => {
                if self.editor.cancel_preedit() == TextEditOutcome::PreeditCancelled {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetEvent::Paste { text, .. } if !self.read_only => {
                let outcome = self.editor.paste(text);
                self.map_edit_outcome(outcome)
            }
            WidgetEvent::Key { key, modifiers, .. } => {
                if modifiers.ctrl || modifiers.alt || modifiers.meta {
                    return WidgetAction::None;
                }
                match key {
                    WidgetKey::Char(ch) if !self.read_only => {
                        let outcome = self.editor.insert_char(*ch);
                        self.map_edit_outcome(outcome)
                    }
                    WidgetKey::Backspace if !self.read_only => {
                        let outcome = self.editor.backspace();
                        self.map_edit_outcome(outcome)
                    }
                    WidgetKey::Enter if self.editor.allow_submit_or_shortcut() => {
                        WidgetAction::Submitted {
                            widget_id: self.widget_id,
                        }
                    }
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    fn map_edit_outcome(&self, outcome: TextEditOutcome) -> WidgetAction {
        match outcome {
            TextEditOutcome::Updated { .. } => WidgetAction::TextChanged {
                widget_id: self.widget_id,
            },
            TextEditOutcome::PreeditUpdated | TextEditOutcome::PreeditCancelled => {
                WidgetAction::Redraw
            }
            TextEditOutcome::Ignored
            | TextEditOutcome::Stripped { .. }
            | TextEditOutcome::SuppressedDuringComposition => WidgetAction::None,
        }
    }

    /// Emits chrome, glyph text, IME underline ops, hit entry, and optional ARIA node.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let border = if self.disabled {
            tokens.disabled_fg
        } else if !self.validation.is_valid() {
            tokens.status_fail
        } else if self.focused {
            tokens.focus_ring
        } else {
            tokens.status_info
        };

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.control_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;
        paint_border_hairlines(ctx, bounds, border)?;

        let prefix = if self.disabled {
            "[-] "
        } else if !self.validation.is_valid() {
            "[!] "
        } else if self.focused {
            "> "
        } else {
            "  "
        };

        let safe_text =
            pn_core::scrub_k_inv_12(&pn_core::strip_unsafe_ui_chars(self.editor.text()));
        let safe_pre = self
            .editor
            .preedit()
            .map(|pre| pn_core::scrub_k_inv_12(&pn_core::strip_unsafe_ui_chars(&pre.text)));

        let body = if let Some(ref pre_text) = safe_pre {
            format!("{prefix}{safe_text}{pre_text}")
        } else if safe_text.is_empty() {
            format!("{prefix}{}", self.placeholder)
        } else {
            format!("{prefix}{safe_text}")
        };

        let fg = if self.disabled || (safe_text.is_empty() && safe_pre.is_none()) {
            tokens.disabled_fg
        } else {
            tokens.selection_fg
        };
        let fg_safe = if render.forced_colors && !self.disabled {
            tokens.focus_ring
        } else {
            fg
        };

        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let inner_w = bounds.width.saturating_sub(8);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
        let pad_y = bounds.height.saturating_sub(cell_h) / 2;
        let text_rect = Rect::new(
            bounds.x.saturating_add(4),
            bounds
                .y
                .saturating_add(i32::try_from(pad_y).unwrap_or(i32::MAX)),
            inner_w,
            cell_h.min(bounds.height),
        );
        let _ = ctx.push_glyph_slab_text(text_rect, cols, 1, fg_safe, bg, &body)?;

        if let (Some(pre), Some(pre_text)) = (self.editor.preedit(), safe_pre.as_deref()) {
            let lead_chars = prefix.chars().count() + safe_text.chars().count();
            let base_x = text_rect.x.saturating_add(
                i32::try_from(lead_chars.saturating_mul(cell_w as usize)).unwrap_or(i32::MAX),
            );
            let base_y = text_rect
                .y
                .saturating_add(i32::try_from(text_rect.height).unwrap_or(i32::MAX));
            if pre.clauses.is_empty() || pre_text != pre.text {
                let w = u32::try_from(pre_text.chars().count().saturating_mul(cell_w as usize))
                    .unwrap_or(u32::MAX)
                    .min(inner_w);
                ctx.push_glyph_op(DisplayOp::ImeUnderline {
                    x: base_x,
                    y: base_y,
                    width: w.max(cell_w),
                    color_argb: tokens.focus_ring,
                    dashed: true,
                })?;
            } else {
                for clause in &pre.clauses {
                    let (Some(head), Some(span)) = (
                        pre_text.get(..clause.start),
                        pre_text.get(clause.start..clause.end),
                    ) else {
                        continue;
                    };
                    let start_cols = head.chars().count();
                    let span_cols = span.chars().count().max(1);
                    let cx = base_x.saturating_add(
                        i32::try_from(start_cols.saturating_mul(cell_w as usize))
                            .unwrap_or(i32::MAX),
                    );
                    let cw = u32::try_from(span_cols.saturating_mul(cell_w as usize))
                        .unwrap_or(u32::MAX)
                        .min(inner_w);
                    ctx.push_glyph_op(DisplayOp::ImeUnderline {
                        x: cx,
                        y: base_y,
                        width: cw,
                        color_argb: tokens.focus_ring,
                        dashed: !clause.selected,
                    })?;
                }
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            if self.disabled {
                flags = flags.with(A11yStateFlags::DISABLED);
            }
            if self.read_only {
                flags = flags.with(A11yStateFlags::READ_ONLY);
            }
            if !self.validation.is_valid() {
                flags = flags.with(A11yStateFlags::INVALID);
            }
            let desc = match &self.validation {
                TextFieldValidation::Valid => self.placeholder.as_str(),
                TextFieldValidation::Invalid { message } => message.as_str(),
            };
            let live = if self.validation.is_valid() {
                A11yLivePoliteness::Off
            } else {
                A11yLivePoliteness::Polite
            };
            let value = if let Some(ref pre_text) = safe_pre {
                format!("{safe_text}{pre_text}")
            } else {
                safe_text
            };
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::TextInput,
                bounds,
                flags,
                live,
                &self.label,
                &value,
                desc,
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for TextField {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::TextInput
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}

fn paint_border_hairlines(
    ctx: &mut PaintContext<'_>,
    r: Rect,
    color_argb: u32,
) -> Result<(), DisplayListError> {
    if r.width == 0 || r.height == 0 {
        return Ok(());
    }
    let x1 =
        r.x.saturating_add(i32::try_from(r.width).unwrap_or(i32::MAX));
    let y1 =
        r.y.saturating_add(i32::try_from(r.height).unwrap_or(i32::MAX));
    ctx.push_chrome_op(DisplayOp::HairlineRule {
        x0: r.x,
        y0: r.y,
        x1,
        y1: r.y,
        color_argb,
    })?;
    ctx.push_chrome_op(DisplayOp::HairlineRule {
        x0: r.x,
        y0: y1,
        x1,
        y1,
        color_argb,
    })?;
    ctx.push_chrome_op(DisplayOp::HairlineRule {
        x0: r.x,
        y0: r.y,
        x1: r.x,
        y1,
        color_argb,
    })?;
    ctx.push_chrome_op(DisplayOp::HairlineRule {
        x0: x1,
        y0: r.y,
        x1,
        y1,
        color_argb,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::{HitMap, RenderContext, SurfaceProfile};
    use pn_core::SrxDisplayList;
    use pn_sbc::SbcThemeId;

    #[test]
    fn text_field_bounds_meta_and_buffer_and_avoids_large_rect_collapse() {
        let huge = format!("a{}", "😀".repeat(MAX_TEXT_FIELD_META_BYTES));
        let mut field = TextField::new(WidgetId(10), &huge, &huge, usize::MAX);
        assert!(field.a11y_label().len() <= MAX_TEXT_FIELD_META_BYTES);
        assert_eq!(field.a11y_label().len() % 4, 1);

        let _ = field.set_text(&"z".repeat(MAX_TEXT_FIELD_BYTES + 128));
        assert_eq!(field.text().len(), MAX_TEXT_FIELD_BYTES);

        field.set_validation(TextFieldValidation::Invalid { message: huge });
        if let TextFieldValidation::Invalid { message } = field.validation() {
            assert!(message.len() <= MAX_TEXT_FIELD_META_BYTES);
            assert_eq!(message.len() % 4, 1);
        }

        let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::new();
        let mut shaped_runs = Vec::new();
        let mut hit_map = HitMap::new();
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            None,
            &render,
        );
        let huge_bounds = Rect::new(10, 20, u32::MAX, u32::MAX);
        assert!(field.paint(&mut ctx, huge_bounds).is_ok());
        assert!(list.ops().iter().any(|t| matches!(
            t.op,
            DisplayOp::HairlineRule { x1, y1, .. } if x1 == i32::MAX && y1 == i32::MAX
        )));
    }
}
