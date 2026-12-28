//! Identity [`AvatarBadge`] control with non-color presence tags (`ADR-0010`, `M3B` Batch 9).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for avatar display names.
pub const MAX_AVATAR_NAME_BYTES: usize = 96;

/// Hard upper bound on UTF-8 bytes retained for avatar role/subtitle text.
pub const MAX_AVATAR_ROLE_BYTES: usize = 64;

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

fn derive_initials(name: &str) -> String {
    let mut out = String::with_capacity(2);
    for word in name.split_whitespace() {
        if let Some(ch) = word.chars().find(char::is_ascii_alphanumeric) {
            out.push(ch.to_ascii_uppercase());
            if out.len() == 2 {
                break;
            }
        }
    }
    if out.is_empty() { "??".to_owned() } else { out }
}

/// Non-color user/agent presence indicator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PresenceStatus {
    Online,
    Busy,
    Away,
    #[default]
    Offline,
}

impl PresenceStatus {
    /// Returns the non-color ASCII tag for this presence state.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Online => "[ON]",
            Self::Busy => "[BY]",
            Self::Away => "[AW]",
            Self::Offline => "[OF]",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Online => "Online",
            Self::Busy => "Busy",
            Self::Away => "Away",
            Self::Offline => "Offline",
        }
    }
}

/// Compact initials avatar paired with display name and presence status (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvatarBadge {
    widget_id: WidgetId,
    display_name: String,
    initials: String,
    subtitle: String,
    status: PresenceStatus,
    interactive: bool,
    disabled: bool,
    focused: bool,
}

impl AvatarBadge {
    /// Creates an [`AvatarBadge`] with auto-derived uppercase initials.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        display_name: impl Into<String>,
        status: PresenceStatus,
    ) -> Self {
        let name = sanitize_bounded(&display_name.into(), MAX_AVATAR_NAME_BYTES);
        let initials = derive_initials(&name);
        Self {
            widget_id,
            display_name: name,
            initials,
            subtitle: String::new(),
            status,
            interactive: false,
            disabled: false,
            focused: false,
        }
    }

    /// Overrides the auto-derived initials (sanitized and capped at 2 ASCII chars).
    #[must_use]
    pub fn with_initials(mut self, initials: impl Into<String>) -> Self {
        let cleaned = sanitize_bounded(&initials.into(), 8);
        let mut out = String::with_capacity(2);
        for ch in cleaned.chars().filter(char::is_ascii_alphanumeric) {
            out.push(ch.to_ascii_uppercase());
            if out.len() == 2 {
                break;
            }
        }
        self.initials = if out.is_empty() {
            derive_initials(&self.display_name)
        } else {
            out
        };
        self
    }

    /// Attaches a sanitized role or subtitle string.
    #[must_use]
    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = sanitize_bounded(&subtitle.into(), MAX_AVATAR_ROLE_BYTES);
        self
    }

    /// Makes the badge activatable as `A11yRole::Button` when `true`.
    #[must_use]
    pub const fn with_interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Disables activation when `true`.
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

    /// Borrows the sanitized display name.
    #[must_use]
    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    /// Borrows the rendered initials.
    #[must_use]
    pub fn initials(&self) -> &str {
        &self.initials
    }

    /// Returns the current [`PresenceStatus`].
    #[must_use]
    pub const fn status(&self) -> PresenceStatus {
        self.status
    }

    /// Updates the current [`PresenceStatus`].
    pub fn set_status(&mut self, status: PresenceStatus) {
        self.status = status;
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
                if self.interactive
                    && self.focused
                    && !self.disabled
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.meta
                    && matches!(key, WidgetKey::Enter | WidgetKey::Char(' ')) =>
            {
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: self.status as usize,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits framed initials box, presence tag, name/subtitle, and ARIA (`0` Band 2 ops).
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
        let status_color = if self.disabled {
            tokens.disabled_fg
        } else {
            match self.status {
                PresenceStatus::Online => tokens.status_pass,
                PresenceStatus::Busy => tokens.status_fail,
                PresenceStatus::Away => tokens.status_warn,
                PresenceStatus::Offline => tokens.disabled_fg,
            }
        };
        let border = if self.focused && self.interactive && !self.disabled {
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

        let box_dim = bounds.height.saturating_sub(6).clamp(1, 28);
        let show_box = bounds.width >= box_dim.saturating_add(12) && bounds.height >= 8;
        let text_x = if show_box {
            let bx = bounds.x.saturating_add(4);
            let by = bounds.y.saturating_add(
                i32::try_from(bounds.height.saturating_sub(box_dim) / 2).unwrap_or(0),
            );
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: Rect::new(bx, by, box_dim, box_dim),
                color_argb: swatches.bg_recessed,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                border_width_px: 1,
                border_argb: status_color,
            })?;
            if box_dim >= cell_w {
                let cols = (box_dim / cell_w).clamp(1, 2) as u16;
                let th = cell_h.min(box_dim);
                let ty =
                    by.saturating_add(i32::try_from(box_dim.saturating_sub(th) / 2).unwrap_or(0));
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(bx.saturating_add(1), ty, box_dim.saturating_sub(2), th),
                    cols,
                    1,
                    swatches.fg_primary,
                    swatches.bg_recessed,
                    &self.initials,
                )?;
            }
            bx.saturating_add(i32::try_from(box_dim.saturating_add(6)).unwrap_or(i32::MAX))
        } else {
            bounds.x.saturating_add(4)
        };

        let right = bounds
            .x
            .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX));
        let inner_w = right.saturating_sub(text_x).saturating_sub(4).max(0) as u32;
        if inner_w > 0 {
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let th = cell_h.min(bounds.height);
            let ty = bounds
                .y
                .saturating_add(i32::try_from(bounds.height.saturating_sub(th) / 2).unwrap_or(0));
            let text = if self.subtitle.is_empty() {
                format!("{} {}", self.status.tag(), self.display_name)
            } else {
                format!(
                    "{} {} ({})",
                    self.status.tag(),
                    self.display_name,
                    self.subtitle
                )
            };
            let _ = ctx.push_glyph_slab_text(
                Rect::new(text_x, ty, inner_w, th),
                cols,
                1,
                status_color,
                bg,
                &text,
            )?;
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused && self.interactive {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            if self.disabled {
                flags = flags.with(A11yStateFlags::DISABLED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                self.a11y_role(),
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.display_name,
                self.status.label(),
                &self.subtitle,
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for AvatarBadge {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        if self.interactive {
            A11yRole::Button
        } else {
            A11yRole::Status
        }
    }

    fn a11y_label(&self) -> &str {
        &self.display_name
    }
}
