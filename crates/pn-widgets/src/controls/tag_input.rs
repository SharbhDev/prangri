//! Multi-tag [`TagInput`] entry control (`ADR-0010`, `M3B` Batch 10).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{
    PaintContext, TextEditOutcome, TextEditPrimitive, WidgetAction, synthetic_aria_child_id,
};

/// Hard upper bound on tags retained inside one [`TagInput`].
pub const MAX_TAG_ITEMS: usize = 24;

/// Hard upper bound on UTF-8 bytes retained for one tag.
pub const MAX_TAG_BYTES: usize = 48;

/// Hard upper bound on UTF-8 bytes retained for the tag input label.
pub const MAX_TAG_LABEL_BYTES: usize = 128;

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

/// Interactive chip/tag token entry reusing [`TextEditPrimitive`] (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagInput {
    widget_id: WidgetId,
    label: String,
    tags: Vec<String>,
    draft: TextEditPrimitive,
    disabled: bool,
    focused: bool,
}

impl TagInput {
    /// Creates a [`TagInput`] with sanitized, deduplicated initial tags.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, initial_tags: Vec<String>) -> Self {
        let mut input = Self {
            widget_id,
            label: sanitize_bounded(&label.into(), MAX_TAG_LABEL_BYTES),
            tags: Vec::new(),
            draft: TextEditPrimitive::new(MAX_TAG_BYTES),
            disabled: false,
            focused: false,
        };
        for tag in initial_tags {
            let _ = input.try_push_tag(&tag);
        }
        input
    }

    /// Disables editing and tag removal when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows committed tags.
    #[must_use]
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    /// Borrows the uncommitted draft string.
    #[must_use]
    pub fn draft(&self) -> &str {
        self.draft.text()
    }

    /// Attempts to sanitize, deduplicate, and append `raw` as a tag.
    pub fn try_push_tag(&mut self, raw: &str) -> bool {
        if self.tags.len() >= MAX_TAG_ITEMS {
            return false;
        }
        let cleaned = sanitize_bounded(raw, MAX_TAG_BYTES);
        let trimmed = cleaned.trim();
        if trimmed.is_empty() {
            return false;
        }
        let lower = trimmed.to_ascii_lowercase();
        if self
            .tags
            .iter()
            .any(|existing| existing.to_ascii_lowercase() == lower)
        {
            return false;
        }
        self.tags.push(trimmed.to_owned());
        true
    }

    /// Removes the last committed tag, returning `true` if one existed.
    pub fn remove_last(&mut self) -> bool {
        self.tags.pop().is_some()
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
                    && !self.disabled
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.meta =>
            {
                match key {
                    WidgetKey::Enter | WidgetKey::Char(',') => {
                        let candidate = self.draft.text().to_owned();
                        let had_draft = !candidate.is_empty();
                        self.draft.clear();
                        if self.try_push_tag(&candidate) {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: self.tags.len(),
                            }
                        } else if had_draft {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Backspace => {
                        if !self.draft.text().is_empty() {
                            let _ = self.draft.backspace();
                            WidgetAction::Redraw
                        } else if self.remove_last() {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Escape if !self.draft.text().is_empty() => {
                        self.draft.clear();
                        WidgetAction::Redraw
                    }
                    WidgetKey::Char(ch) if !ch.is_control() => {
                        if matches!(self.draft.insert_char(*ch), TextEditOutcome::Updated { .. }) {
                            WidgetAction::Redraw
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

    /// Emits framed tag chips, draft cursor, and `TextInput`/`Option` ARIA (`0` Band 2).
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
        let border = if self.focused && !self.disabled {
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

        let safe_draft = sanitize_bounded(self.draft.text(), MAX_TAG_BYTES);
        let inner_w = bounds.width.saturating_sub(8);
        if inner_w > 0 {
            let mut text = String::new();
            if !self.label.is_empty() {
                text.push_str(&self.label);
                text.push_str(": ");
            }
            for tag in &self.tags {
                text.push('[');
                text.push_str(tag);
                text.push_str("] ");
            }
            text.push_str(&safe_draft);
            if self.focused && !self.disabled {
                text.push('_');
            }
            let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
            let th = cell_h.min(bounds.height);
            let ty = bounds
                .y
                .saturating_add(i32::try_from(bounds.height.saturating_sub(th) / 2).unwrap_or(0));
            let fg = if self.disabled {
                tokens.disabled_fg
            } else {
                swatches.fg_primary
            };
            let _ = ctx.push_glyph_slab_text(
                Rect::new(bounds.x.saturating_add(4), ty, inner_w, th),
                cols,
                1,
                fg,
                bg,
                &text,
            )?;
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
            let val = format!("{} tags", self.tags.len());
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::TextInput,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                &val,
                &safe_draft,
            );
            for (idx, tag) in self.tags.iter().enumerate() {
                let _ = aria.push_node(
                    synthetic_aria_child_id(self.widget_id.0, 1 + idx as u16),
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    bounds,
                    A11yStateFlags::default().with(A11yStateFlags::SELECTED),
                    A11yLivePoliteness::Off,
                    tag,
                    "",
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for TagInput {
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
