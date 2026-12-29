//! Scheme-validated [`LinkButton`] control (`ADR-0010`, `M3B` Batch 11).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, is_unsafe_ui_char, scrub_k_inv_12,
    strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for link labels.
pub const MAX_LINK_LABEL_BYTES: usize = 96;

/// Hard upper bound on UTF-8 bytes retained for link targets.
pub const MAX_LINK_HREF_BYTES: usize = 256;

fn sanitize_label(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_LINK_LABEL_BYTES {
        let mut end = MAX_LINK_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Validates that `raw` uses only safe allow-listed navigation targets.
#[must_use]
pub fn validate_safe_href(raw: &str) -> Option<String> {
    if raw.is_empty() || raw.len() > MAX_LINK_HREF_BYTES {
        return None;
    }
    if raw
        .chars()
        .any(|c| c.is_control() || c.is_whitespace() || is_unsafe_ui_char(c))
    {
        return None;
    }
    if raw.starts_with("//") || raw.starts_with("/\\") {
        return None;
    }
    let lower = raw.to_ascii_lowercase();
    let has_safe_http_host = if lower.starts_with("https://") {
        let rest = &raw[8..];
        !rest.is_empty()
            && !rest.starts_with('/')
            && !rest.starts_with('\\')
            && !rest.starts_with('?')
            && !rest.starts_with('#')
    } else if lower.starts_with("http://") {
        let rest = &raw[7..];
        !rest.is_empty()
            && !rest.starts_with('/')
            && !rest.starts_with('\\')
            && !rest.starts_with('?')
            && !rest.starts_with('#')
    } else {
        false
    };
    let allowed = has_safe_http_host || raw.starts_with('/') || raw.starts_with('#');
    if allowed { Some(raw.to_owned()) } else { None }
}

/// Non-color link target classification for [`LinkButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LinkTargetKind {
    #[default]
    Internal,
    External,
    Docs,
}

impl LinkTargetKind {
    /// Returns the non-color ASCII tag for this link target kind.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Internal => "[#]",
            Self::External => "[->]",
            Self::Docs => "[DOC]",
        }
    }
}

/// Underlined link button that rejects unsafe URL schemes fail-closed (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkButton {
    widget_id: WidgetId,
    label: String,
    href: Option<String>,
    kind: LinkTargetKind,
    visited: bool,
    disabled: bool,
    focused: bool,
}

impl LinkButton {
    /// Creates a [`LinkButton`]; invalid `href` values are discarded and force disabled state.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        href: impl AsRef<str>,
        kind: LinkTargetKind,
    ) -> Self {
        Self {
            widget_id,
            label: sanitize_label(&label.into()),
            href: validate_safe_href(href.as_ref()),
            kind,
            visited: false,
            disabled: false,
            focused: false,
        }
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

    /// Borrows the sanitized label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Borrows the validated `href`, or `None` when rejected.
    #[must_use]
    pub fn href(&self) -> Option<&str> {
        self.href.as_deref()
    }

    /// Returns the target kind.
    #[must_use]
    pub const fn kind(&self) -> LinkTargetKind {
        self.kind
    }

    /// Reports whether the target passed [`validate_safe_href`].
    #[must_use]
    pub const fn is_valid(&self) -> bool {
        self.href.is_some()
    }

    /// Reports whether this link has been activated.
    #[must_use]
    pub const fn is_visited(&self) -> bool {
        self.visited
    }

    /// Reports whether activation is blocked (explicitly disabled or invalid href).
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled || self.href.is_none()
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
            WidgetEvent::Key {
                key: WidgetKey::Enter | WidgetKey::Char(' '),
                modifiers,
                ..
            } if self.focused
                && !self.is_disabled()
                && !modifiers.ctrl
                && !modifiers.alt
                && !modifiers.meta =>
            {
                self.visited = true;
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: self.kind as usize,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits underlined link text, hit registration, and `Button` ARIA (`0` Band 2 ops).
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
        let disabled = self.is_disabled();
        let fg = if disabled {
            tokens.disabled_fg
        } else {
            swatches.accent
        };

        if self.focused && !disabled {
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: bounds,
                color_argb: bg,
                radius_px: 2,
                border_width_px: 1,
                border_argb: tokens.focus_ring,
            })?;
        }

        let inner_w = bounds.width.saturating_sub(4);
        if inner_w > 0 {
            let tag = if self.href.is_some() {
                self.kind.tag()
            } else {
                "[BLOCKED]"
            };
            let text = format!("{tag} {}", self.label);
            let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
            let th = cell_h.min(bounds.height);
            let ty = bounds
                .y
                .saturating_add(i32::try_from(bounds.height.saturating_sub(th) / 2).unwrap_or(0));
            let _ = ctx.push_glyph_slab_text(
                Rect::new(bounds.x.saturating_add(2), ty, inner_w, th),
                cols,
                1,
                fg,
                bg,
                &text,
            )?;
            if !disabled && bounds.height >= 4 {
                let uy =
                    ty.saturating_add(i32::try_from(th).unwrap_or(0))
                        .min(bounds.y.saturating_add(
                            i32::try_from(bounds.height.saturating_sub(1)).unwrap_or(0),
                        ));
                ctx.push_chrome_op(DisplayOp::HairlineRule {
                    x0: bounds.x.saturating_add(2),
                    y0: uy,
                    x1: bounds.x.saturating_add(
                        i32::try_from(inner_w.saturating_add(2)).unwrap_or(i32::MAX),
                    ),
                    y1: uy,
                    color_argb: fg,
                })?;
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused && !disabled {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            if disabled {
                flags = flags.with(A11yStateFlags::DISABLED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Button,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                self.href.as_deref().unwrap_or(""),
                self.kind.tag(),
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for LinkButton {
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
