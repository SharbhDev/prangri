//! Compact foldable [`BreadcrumbTrail`] control (`ADR-0010`, `M3B`).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, RovingFocus, WidgetAction};

/// Hard upper bound on segments retained inside one [`BreadcrumbTrail`].
pub const MAX_BREADCRUMB_SEGMENTS: usize = 16;

/// Hard upper bound on UTF-8 bytes retained for one breadcrumb segment label.
pub const MAX_BREADCRUMB_LABEL_BYTES: usize = 128;

fn sanitize_crumb_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_BREADCRUMB_LABEL_BYTES {
        let mut end = MAX_BREADCRUMB_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// One navigable segment inside a [`BreadcrumbTrail`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreadcrumbSegment {
    pub id: u64,
    pub label: String,
    pub disabled: bool,
}

impl BreadcrumbSegment {
    /// Creates a sanitized enabled [`BreadcrumbSegment`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: sanitize_crumb_text(&label.into()),
            disabled: false,
        }
    }

    /// Marks this segment disabled so roving focus and activation skip it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Keyboard-navigable path trail with deterministic compact middle folding (`0` Band 2 ops).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreadcrumbTrail {
    widget_id: WidgetId,
    label: String,
    segments: Vec<BreadcrumbSegment>,
    focus: RovingFocus,
    focused: bool,
}

impl BreadcrumbTrail {
    /// Creates a [`BreadcrumbTrail`] capped at `MAX_BREADCRUMB_SEGMENTS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut segments: Vec<BreadcrumbSegment>,
    ) -> Self {
        segments.truncate(MAX_BREADCRUMB_SEGMENTS);
        for seg in &mut segments {
            seg.label = sanitize_crumb_text(&seg.label);
        }
        let mut trail = Self {
            widget_id,
            label: sanitize_crumb_text(&label.into()),
            focus: RovingFocus::new(segments.len()),
            segments,
            focused: false,
        };
        trail.focus_first_enabled();
        trail
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows configured segments.
    #[must_use]
    pub fn segments(&self) -> &[BreadcrumbSegment] {
        &self.segments
    }

    /// Returns the active enabled segment index, if any.
    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        let idx = self.focus.index();
        self.segments.get(idx).filter(|s| !s.disabled).map(|_| idx)
    }

    /// Reports whether this trail owns keyboard focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Formats full path when within `max_chars`, else folds middle to `first / ... / last`.
    #[must_use]
    pub fn format_folded(&self, max_chars: usize) -> String {
        self.format_display(max_chars, None)
    }

    fn format_display(&self, max_chars: usize, active_idx: Option<usize>) -> String {
        if self.segments.is_empty() {
            return String::new();
        }
        let full = self
            .segments
            .iter()
            .map(|s| s.label.as_str())
            .collect::<Vec<_>>()
            .join(" / ");
        let folded = full.chars().count() > max_chars && self.segments.len() > 2;
        if !folded {
            let mut out = String::new();
            for (idx, seg) in self.segments.iter().enumerate() {
                if idx > 0 {
                    out.push_str(" / ");
                }
                if active_idx == Some(idx) && !seg.label.is_empty() {
                    out.push('[');
                    out.push_str(&seg.label);
                    out.push(']');
                } else {
                    out.push_str(&seg.label);
                }
            }
            return out;
        }
        let last_idx = self.segments.len() - 1;
        let first = self.segments[0].label.as_str();
        let last = self.segments[last_idx].label.as_str();
        let mut out = String::new();
        if active_idx == Some(0) && !first.is_empty() {
            out.push('[');
            out.push_str(first);
            out.push(']');
        } else {
            out.push_str(first);
        }
        out.push_str(" / ... / ");
        if active_idx == Some(last_idx) && !last.is_empty() {
            out.push('[');
            out.push_str(last);
            out.push(']');
        } else {
            out.push_str(last);
        }
        out
    }

    /// Handles normalized keyboard and focus events, skipping disabled segments.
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
        if !self.focused || self.segments.is_empty() {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        match key {
            WidgetKey::Right => {
                if self.move_enabled(true) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Left => {
                if self.move_enabled(false) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Home => {
                if self.focus_first_enabled() {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::End => {
                if self.focus_last_enabled() {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Enter | WidgetKey::Char(' ') => {
                if let Some(idx) = self.active_index() {
                    WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: idx,
                    }
                } else {
                    WidgetAction::None
                }
            }
            _ => WidgetAction::None,
        }
    }

    fn focus_first_enabled(&mut self) -> bool {
        let Some(first) = self.segments.iter().position(|s| !s.disabled) else {
            return false;
        };
        self.focus.move_home();
        for _ in 0..first {
            let _ = self.focus.move_next();
        }
        true
    }

    fn focus_last_enabled(&mut self) -> bool {
        let Some(last) = self.segments.iter().rposition(|s| !s.disabled) else {
            return false;
        };
        self.focus.move_home();
        for _ in 0..last {
            let _ = self.focus.move_next();
        }
        true
    }

    fn move_enabled(&mut self, forward: bool) -> bool {
        let len = self.segments.len();
        if len == 0 {
            return false;
        }
        let start = self.focus.index();
        for _ in 0..len {
            let next = if forward {
                self.focus.move_next()
            } else {
                self.focus.move_prev()
            };
            if self.segments.get(next).is_some_and(|s| !s.disabled) {
                return next != start || !self.segments[start].disabled;
            }
        }
        false
    }

    /// Emits folded/full trail text, focus hairline, hit entry, and ARIA (`0` Band 2 ops).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;
        if self.focused {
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

        let inner_w = bounds.width.saturating_sub(4);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
        let active = self.active_index();
        let highlight = if self.focused { active } else { None };
        let display = self.format_display(usize::from(cols), highlight);
        let pad_y = bounds.height.saturating_sub(cell_h) / 2;
        let _ = ctx.push_glyph_slab_text(
            Rect::new(
                bounds.x.saturating_add(2),
                bounds
                    .y
                    .saturating_add(i32::try_from(pad_y).unwrap_or(i32::MAX)),
                inner_w,
                cell_h.min(bounds.height),
            ),
            cols,
            1,
            if self.focused {
                tokens.focus_ring
            } else {
                tokens.status_info
            },
            bg,
            &display,
        )?;

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut cflags = A11yStateFlags::default();
            if self.focused {
                cflags = cflags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Region,
                bounds,
                cflags,
                A11yLivePoliteness::Off,
                &self.label,
                &display,
                "",
            );
            for (idx, seg) in self.segments.iter().enumerate() {
                if seg.id == 0 {
                    continue;
                }
                let mut flags = A11yStateFlags::default();
                if seg.disabled {
                    flags = flags.with(A11yStateFlags::DISABLED);
                }
                if active == Some(idx) {
                    flags = flags.with(A11yStateFlags::SELECTED);
                    if self.focused {
                        flags = flags.with(A11yStateFlags::FOCUSED);
                    }
                }
                let _ = aria.push_node(
                    seg.id,
                    Some(self.widget_id.0),
                    A11yRole::Button,
                    bounds,
                    flags,
                    A11yLivePoliteness::Off,
                    &seg.label,
                    "",
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for BreadcrumbTrail {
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
