//! Airlocked [`IslandCtaCard`] launch composite (`ADR-0010`, `M3B` Batch 12).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::controls::{GaugeTone, validate_safe_href};
use crate::primitives::{PaintContext, WidgetAction, synthetic_aria_child_id};

/// Hard upper bound on badges retained inside one [`IslandCtaCard`].
pub const MAX_CTA_BADGES: usize = 6;

/// Hard upper bound on UTF-8 bytes retained for CTA text fields.
pub const MAX_CTA_TEXT_BYTES: usize = 200;

fn sanitize_bounded(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_CTA_TEXT_BYTES {
        let mut end = MAX_CTA_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Compact pill badge displayed inside [`IslandCtaCard`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CtaBadge {
    pub label: String,
    pub tone: GaugeTone,
}

impl CtaBadge {
    /// Creates a sanitized [`CtaBadge`].
    #[must_use]
    pub fn new(label: impl Into<String>, tone: GaugeTone) -> Self {
        Self {
            label: sanitize_bounded(&label.into()),
            tone,
        }
    }
}

/// Framed call-to-action card with scheme-validated launch targets (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IslandCtaCard {
    widget_id: WidgetId,
    eyebrow: String,
    title: String,
    body: String,
    primary_label: String,
    primary_href: Option<String>,
    secondary_label: Option<String>,
    secondary_href: Option<String>,
    badges: Vec<CtaBadge>,
    active_action: usize,
    focused: bool,
}

impl IslandCtaCard {
    /// Creates an [`IslandCtaCard`] validating `primary_href` via [`validate_safe_href`].
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        eyebrow: impl Into<String>,
        title: impl Into<String>,
        body: impl Into<String>,
        primary_label: impl Into<String>,
        primary_href: impl AsRef<str>,
    ) -> Self {
        Self {
            widget_id,
            eyebrow: sanitize_bounded(&eyebrow.into()),
            title: sanitize_bounded(&title.into()),
            body: sanitize_bounded(&body.into()),
            primary_label: sanitize_bounded(&primary_label.into()),
            primary_href: validate_safe_href(primary_href.as_ref()),
            secondary_label: None,
            secondary_href: None,
            badges: Vec::new(),
            active_action: 0,
            focused: false,
        }
    }

    /// Attaches an optional secondary action validated via [`validate_safe_href`].
    #[must_use]
    pub fn with_secondary(mut self, label: impl Into<String>, href: impl AsRef<str>) -> Self {
        self.secondary_label = Some(sanitize_bounded(&label.into()));
        self.secondary_href = validate_safe_href(href.as_ref());
        if self.primary_href.is_none() && self.secondary_href.is_some() {
            self.active_action = 1;
        }
        self
    }

    /// Attaches up to `MAX_CTA_BADGES` sanitized pill badges.
    #[must_use]
    pub fn with_badges(mut self, mut badges: Vec<CtaBadge>) -> Self {
        badges.truncate(MAX_CTA_BADGES);
        for b in &mut badges {
            b.label = sanitize_bounded(&b.label);
        }
        self.badges = badges;
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows the validated primary href, if safe.
    #[must_use]
    pub fn primary_href(&self) -> Option<&str> {
        self.primary_href.as_deref()
    }

    /// Borrows the validated secondary href, if safe.
    #[must_use]
    pub fn secondary_href(&self) -> Option<&str> {
        self.secondary_href.as_deref()
    }

    /// Borrows attached badges.
    #[must_use]
    pub fn badges(&self) -> &[CtaBadge] {
        &self.badges
    }

    /// Returns the active action slot (`0` = primary, `1` = secondary).
    #[must_use]
    pub const fn active_action(&self) -> usize {
        self.active_action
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
                let has_primary = self.primary_href.is_some();
                let has_secondary = self.secondary_label.is_some() && self.secondary_href.is_some();
                match key {
                    WidgetKey::Left | WidgetKey::Right | WidgetKey::Tab
                        if has_primary && has_secondary =>
                    {
                        self.active_action = usize::from(self.active_action == 0);
                        WidgetAction::Redraw
                    }
                    WidgetKey::Enter | WidgetKey::Char(' ') => {
                        let valid = if self.active_action == 0 {
                            has_primary
                        } else {
                            has_secondary
                        };
                        if valid {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: self.active_action,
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

    /// Emits framed CTA copy, action buttons, badges, and `Region`/`Button` ARIA (`0` Band 2).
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

        let inner_w = bounds.width.saturating_sub(8);
        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let mut ry = bounds.y.saturating_add(2);
        if inner_w > 0 {
            let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
            if ry < bottom {
                let th = cell_h.min(bottom.saturating_sub(ry) as u32);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(bounds.x.saturating_add(4), ry, inner_w, th),
                    cols,
                    1,
                    swatches.accent,
                    bg,
                    &self.eyebrow,
                )?;
                ry = ry.saturating_add(i32::try_from(th.saturating_add(1)).unwrap_or(0));
            }
            if ry < bottom {
                let th = cell_h.min(bottom.saturating_sub(ry) as u32);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(bounds.x.saturating_add(4), ry, inner_w, th),
                    cols,
                    1,
                    swatches.fg_primary,
                    bg,
                    &self.title,
                )?;
                ry = ry.saturating_add(i32::try_from(th.saturating_add(1)).unwrap_or(0));
            }
            if ry < bottom {
                let th = cell_h.min(bottom.saturating_sub(ry) as u32);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(bounds.x.saturating_add(4), ry, inner_w, th),
                    cols,
                    1,
                    swatches.fg_muted,
                    bg,
                    &self.body,
                )?;
                ry = ry.saturating_add(i32::try_from(th.saturating_add(2)).unwrap_or(0));
            }
            if !self.badges.is_empty() && ry < bottom {
                let mut badge_line = String::new();
                for b in &self.badges {
                    if !badge_line.is_empty() {
                        badge_line.push(' ');
                    }
                    badge_line.push_str(b.tone.tag());
                    badge_line.push(' ');
                    badge_line.push_str(&b.label);
                }
                let th = cell_h.min(bottom.saturating_sub(ry) as u32);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(bounds.x.saturating_add(4), ry, inner_w, th),
                    cols,
                    1,
                    tokens.status_info,
                    bg,
                    &badge_line,
                )?;
                ry = ry.saturating_add(i32::try_from(th.saturating_add(2)).unwrap_or(0));
            }
            if ry < bottom {
                let p_tag = if self.primary_href.is_some() {
                    format!("[{}]", self.primary_label)
                } else {
                    format!("[BLOCKED {}]", self.primary_label)
                };
                let line = match &self.secondary_label {
                    Some(sec) if self.secondary_href.is_some() => format!("{p_tag}  [{sec}]"),
                    Some(sec) => format!("{p_tag}  [BLOCKED {sec}]"),
                    None => p_tag,
                };
                let th = cell_h.min(bottom.saturating_sub(ry) as u32);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(bounds.x.saturating_add(4), ry, inner_w, th),
                    cols,
                    1,
                    swatches.accent,
                    bg,
                    &line,
                )?;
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
                &self.title,
                "",
                &self.eyebrow,
            );
            let mut pflags = A11yStateFlags::default();
            if self.primary_href.is_none() {
                pflags = pflags.with(A11yStateFlags::DISABLED);
            } else if self.focused && self.active_action == 0 {
                pflags = pflags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                synthetic_aria_child_id(self.widget_id.0, 1),
                Some(self.widget_id.0),
                A11yRole::Button,
                bounds,
                pflags,
                A11yLivePoliteness::Off,
                &self.primary_label,
                self.primary_href.as_deref().unwrap_or(""),
                "",
            );
            if let Some(sec_label) = &self.secondary_label {
                let mut sflags = A11yStateFlags::default();
                if self.secondary_href.is_none() {
                    sflags = sflags.with(A11yStateFlags::DISABLED);
                } else if self.focused && self.active_action == 1 {
                    sflags = sflags.with(A11yStateFlags::FOCUSED);
                }
                let _ = aria.push_node(
                    synthetic_aria_child_id(self.widget_id.0, 2),
                    Some(self.widget_id.0),
                    A11yRole::Button,
                    bounds,
                    sflags,
                    A11yLivePoliteness::Off,
                    sec_label,
                    self.secondary_href.as_deref().unwrap_or(""),
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for IslandCtaCard {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Region
    }

    fn a11y_label(&self) -> &str {
        &self.title
    }
}
