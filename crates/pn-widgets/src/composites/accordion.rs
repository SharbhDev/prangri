//! Collapsible [`AccordionGroup`] composite supporting single or multi-open modes (`M3B`).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, RovingFocus, WidgetAction};

/// Hard upper bound on sections retained inside one [`AccordionGroup`].
pub const MAX_ACCORDION_SECTIONS: usize = 32;

/// Hard upper bound on UTF-8 bytes retained for accordion titles and bodies.
pub const MAX_ACCORDION_TEXT_BYTES: usize = 512;

fn sanitize_accordion_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_ACCORDION_TEXT_BYTES {
        let mut end = MAX_ACCORDION_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// One collapsible section inside an [`AccordionGroup`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionSection {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub expanded: bool,
    pub disabled: bool,
}

impl AccordionSection {
    /// Creates a sanitized enabled [`AccordionSection`].
    #[must_use]
    pub fn new(id: u64, title: impl Into<String>, body: impl Into<String>, expanded: bool) -> Self {
        Self {
            id,
            title: sanitize_accordion_text(&title.into()),
            body: sanitize_accordion_text(&body.into()),
            expanded,
            disabled: false,
        }
    }

    /// Marks this section disabled so focus and toggle skip it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Keyboard-roving collapsible section group (`0` Band 2 ops).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionGroup {
    widget_id: WidgetId,
    label: String,
    sections: Vec<AccordionSection>,
    allow_multiple: bool,
    focus: RovingFocus,
    focused: bool,
}

impl AccordionGroup {
    /// Creates an [`AccordionGroup`] capped at `MAX_ACCORDION_SECTIONS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut sections: Vec<AccordionSection>,
        allow_multiple: bool,
    ) -> Self {
        sections.truncate(MAX_ACCORDION_SECTIONS);
        for sec in &mut sections {
            sec.title = sanitize_accordion_text(&sec.title);
            sec.body = sanitize_accordion_text(&sec.body);
        }
        let mut group = Self {
            widget_id,
            label: sanitize_accordion_text(&label.into()),
            focus: RovingFocus::new(sections.len()),
            sections,
            allow_multiple,
            focused: false,
        };
        group.focus_first_enabled();
        group
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows configured sections.
    #[must_use]
    pub fn sections(&self) -> &[AccordionSection] {
        &self.sections
    }

    /// Reports whether multiple sections may stay open simultaneously.
    #[must_use]
    pub const fn allows_multiple(&self) -> bool {
        self.allow_multiple
    }

    /// Returns the currently focused enabled section index, if any.
    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        let idx = self.focus.index();
        self.sections.get(idx).filter(|s| !s.disabled).map(|_| idx)
    }

    /// Reports whether this group owns keyboard focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Toggles expansion for `index`, enforcing single-open mode when `!allow_multiple`.
    pub fn toggle_section(&mut self, index: usize) -> WidgetAction {
        let Some(target) = self.sections.get(index) else {
            return WidgetAction::None;
        };
        if target.disabled {
            return WidgetAction::None;
        }
        let will_expand = !target.expanded;
        if will_expand && !self.allow_multiple {
            for (i, sec) in self.sections.iter_mut().enumerate() {
                if i != index {
                    sec.expanded = false;
                }
            }
        }
        if let Some(sec) = self.sections.get_mut(index) {
            sec.expanded = will_expand;
        }
        WidgetAction::Activated {
            widget_id: self.widget_id,
            item_index: index,
        }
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
        if !self.focused || self.sections.is_empty() {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        match key {
            WidgetKey::Down => {
                if self.move_enabled(true) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Up => {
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
                    self.toggle_section(idx)
                } else {
                    WidgetAction::None
                }
            }
            _ => WidgetAction::None,
        }
    }

    fn focus_first_enabled(&mut self) -> bool {
        let Some(first) = self.sections.iter().position(|s| !s.disabled) else {
            return false;
        };
        self.focus.move_home();
        for _ in 0..first {
            let _ = self.focus.move_next();
        }
        true
    }

    fn focus_last_enabled(&mut self) -> bool {
        let Some(last) = self.sections.iter().rposition(|s| !s.disabled) else {
            return false;
        };
        self.focus.move_home();
        for _ in 0..last {
            let _ = self.focus.move_next();
        }
        true
    }

    fn move_enabled(&mut self, forward: bool) -> bool {
        let len = self.sections.len();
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
            if self.sections.get(next).is_some_and(|s| !s.disabled) {
                return next != start || !self.sections[start].disabled;
            }
        }
        false
    }

    /// Emits section headers, expanded bodies inside `bounds`, hit entry, and ARIA (`0` Band 2 ops).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let inner_w = bounds.width.saturating_sub(4);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
        let active = self.active_index();

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;

        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let mut cursor_y = bounds.y;
        let mut aria_sections = Vec::with_capacity(self.sections.len());

        for (idx, sec) in self.sections.iter().enumerate() {
            if cursor_y.saturating_add(i32::try_from(cell_h).unwrap_or(16)) > bottom {
                break;
            }
            let is_active = active == Some(idx);
            let hrect = Rect::new(bounds.x, cursor_y, bounds.width, cell_h);
            let hbg = if is_active && !sec.disabled {
                tokens.selection_bg
            } else {
                bg
            };
            let hfg = if sec.disabled {
                tokens.disabled_fg
            } else if is_active {
                tokens.selection_fg
            } else {
                tokens.focus_ring
            };
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: hrect,
                color_argb: hbg,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
                border_width_px: 0,
                border_argb: 0,
            })?;
            if self.focused && is_active && !sec.disabled {
                let y1 = hrect
                    .y
                    .saturating_add(i32::try_from(hrect.height).unwrap_or(i32::MAX));
                let x1 = hrect
                    .x
                    .saturating_add(i32::try_from(hrect.width).unwrap_or(i32::MAX));
                ctx.push_chrome_op(DisplayOp::HairlineRule {
                    x0: hrect.x,
                    y0: y1,
                    x1,
                    y1,
                    color_argb: tokens.focus_ring,
                })?;
            }

            let marker = if sec.disabled || sec.expanded {
                "[-]"
            } else {
                "[+]"
            };
            let header = format!("{marker} {}", sec.title);
            let _ = ctx.push_glyph_slab_text(
                Rect::new(hrect.x.saturating_add(2), hrect.y, inner_w, cell_h),
                cols,
                1,
                hfg,
                hbg,
                &header,
            )?;
            cursor_y = cursor_y.saturating_add(i32::try_from(cell_h).unwrap_or(16));

            if sec.expanded
                && cursor_y.saturating_add(i32::try_from(cell_h).unwrap_or(16)) <= bottom
            {
                let brect = Rect::new(
                    bounds.x.saturating_add(6),
                    cursor_y,
                    inner_w.saturating_sub(4),
                    cell_h,
                );
                let _ = ctx.push_glyph_slab_text(
                    brect,
                    cols.saturating_sub(1).max(1),
                    1,
                    tokens.status_info,
                    bg,
                    &sec.body,
                )?;
                cursor_y = cursor_y.saturating_add(i32::try_from(cell_h).unwrap_or(16));
            }
            aria_sections.push((sec, hrect, is_active));
        }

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
                "",
                "",
            );
            for (sec, hrect, is_active) in aria_sections {
                if sec.id == 0 {
                    continue;
                }
                let mut flags = A11yStateFlags::default();
                if sec.expanded {
                    flags = flags.with(A11yStateFlags::EXPANDED);
                }
                if sec.disabled {
                    flags = flags.with(A11yStateFlags::DISABLED);
                }
                if self.focused && is_active && !sec.disabled {
                    flags = flags.with(A11yStateFlags::FOCUSED);
                }
                let _ = aria.push_node(
                    sec.id,
                    Some(self.widget_id.0),
                    A11yRole::Button,
                    hrect,
                    flags,
                    A11yLivePoliteness::Off,
                    &sec.title,
                    "",
                    if sec.expanded { &sec.body } else { "" },
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for AccordionGroup {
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
