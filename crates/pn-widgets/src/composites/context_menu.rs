//! Flat non-cascading Band-1 [`ContextMenu`] composite (`ADR-0010`, `M3B` Batch 3).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, RovingFocus, SurfaceMetrics, WidgetAction};

/// Hard upper bound on items retained inside one [`ContextMenu`].
pub const MAX_MENU_ITEMS: usize = 64;

/// Hard upper bound on UTF-8 bytes retained for menu item labels and shortcuts.
pub const MAX_MENU_TEXT_BYTES: usize = 128;

fn sanitize_menu_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_MENU_TEXT_BYTES {
        let mut end = MAX_MENU_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Discriminator for flat [`ContextMenu`] entries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuItemKind {
    #[default]
    Action,
    Separator,
}

/// One flat action or separator inside a [`ContextMenu`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    pub id: u64,
    pub kind: MenuItemKind,
    pub label: String,
    pub shortcut: Option<String>,
    pub disabled: bool,
}

impl MenuItem {
    /// Creates an enabled action entry.
    #[must_use]
    pub fn action(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            kind: MenuItemKind::Action,
            label: sanitize_menu_text(&label.into()),
            shortcut: None,
            disabled: false,
        }
    }

    /// Creates a non-interactive horizontal separator rule.
    #[must_use]
    pub const fn separator(id: u64) -> Self {
        Self {
            id,
            kind: MenuItemKind::Separator,
            label: String::new(),
            shortcut: None,
            disabled: true,
        }
    }

    /// Attaches a sanitized shortcut hint such as `"Ctrl+P"`.
    #[must_use]
    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        let cleaned = sanitize_menu_text(&shortcut.into());
        self.shortcut = if cleaned.is_empty() {
            None
        } else {
            Some(cleaned)
        };
        self
    }

    /// Marks this action disabled.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    const fn is_interactive(&self) -> bool {
        matches!(self.kind, MenuItemKind::Action) && !self.disabled
    }
}

/// Flat Band-1 popup menu clamped strictly inside `bounds` (`0` Band 2 ops; suppressed when sealed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextMenu {
    widget_id: WidgetId,
    label: String,
    items: Vec<MenuItem>,
    anchor_x: i32,
    anchor_y: i32,
    focus: RovingFocus,
    open: bool,
    focused: bool,
}

impl ContextMenu {
    /// Creates a [`ContextMenu`] capped at `MAX_MENU_ITEMS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut items: Vec<MenuItem>,
        anchor_x: i32,
        anchor_y: i32,
        open: bool,
    ) -> Self {
        items.truncate(MAX_MENU_ITEMS);
        for item in &mut items {
            item.label = sanitize_menu_text(&item.label);
            item.shortcut = item.shortcut.take().and_then(|s| {
                let cleaned = sanitize_menu_text(&s);
                if cleaned.is_empty() {
                    None
                } else {
                    Some(cleaned)
                }
            });
        }
        let mut menu = Self {
            widget_id,
            label: sanitize_menu_text(&label.into()),
            focus: RovingFocus::new(items.len()),
            items,
            anchor_x,
            anchor_y,
            open,
            focused: false,
        };
        menu.focus_first_enabled();
        menu
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows menu entries.
    #[must_use]
    pub fn items(&self) -> &[MenuItem] {
        &self.items
    }

    /// Returns the currently focused interactive item index, if any.
    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        let idx = self.focus.index();
        self.items
            .get(idx)
            .filter(|i| i.is_interactive())
            .map(|_| idx)
    }

    /// Reports whether the menu is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or closes the menu.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    /// Updates menu anchor position.
    pub fn set_anchor(&mut self, x: i32, y: i32) {
        self.anchor_x = x;
        self.anchor_y = y;
    }

    /// Computes a clamped popup rect guaranteed to lie strictly inside `bounds`.
    #[must_use]
    pub fn menu_rect(&self, bounds: Rect, metrics: &SurfaceMetrics) -> Rect {
        if bounds.width == 0 || bounds.height == 0 {
            return Rect::new(bounds.x, bounds.y, 0, 0);
        }
        let cell_w = u32::from(metrics.cell_w.max(1));
        let cell_h = u32::from(metrics.cell_h.max(1));
        let max_chars = self
            .items
            .iter()
            .filter(|i| matches!(i.kind, MenuItemKind::Action))
            .map(|i| {
                let sc = i.shortcut.as_deref().map_or(0, |s| s.chars().count() + 2);
                i.label.chars().count() + sc + 5
            })
            .max()
            .unwrap_or(10) as u32;
        let want_w = max_chars.saturating_mul(cell_w).saturating_add(8);
        let want_h = self
            .items
            .iter()
            .map(|i| match i.kind {
                MenuItemKind::Action => cell_h,
                MenuItemKind::Separator => 5,
            })
            .fold(4u32, u32::saturating_add);
        let w = want_w.min(bounds.width);
        let h = want_h.min(bounds.height);
        let max_x = bounds
            .x
            .saturating_add(i32::try_from(bounds.width.saturating_sub(w)).unwrap_or(i32::MAX));
        let max_y = bounds
            .y
            .saturating_add(i32::try_from(bounds.height.saturating_sub(h)).unwrap_or(i32::MAX));
        let x = self.anchor_x.clamp(bounds.x, max_x.max(bounds.x));
        let y = self.anchor_y.clamp(bounds.y, max_y.max(bounds.y));
        Rect::new(x, y, w, h)
    }

    /// Handles normalized keyboard and focus events (skips separators and disabled items).
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if let WidgetEvent::FocusChanged { focused } = event {
            let now_focused = *focused == Some(self.widget_id);
            let changed = self.focused != now_focused || (!now_focused && self.open);
            self.focused = now_focused;
            if !now_focused {
                self.open = false;
            }
            return if changed {
                WidgetAction::Redraw
            } else {
                WidgetAction::None
            };
        }
        if !self.open || !self.focused || self.items.is_empty() {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        match key {
            WidgetKey::Escape => {
                self.open = false;
                WidgetAction::Redraw
            }
            WidgetKey::Down => {
                if self.move_interactive(true) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Up => {
                if self.move_interactive(false) {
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
                    self.open = false;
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
        let Some(first) = self.items.iter().position(MenuItem::is_interactive) else {
            return false;
        };
        self.focus.move_home();
        for _ in 0..first {
            let _ = self.focus.move_next();
        }
        true
    }

    fn focus_last_enabled(&mut self) -> bool {
        let Some(last) = self.items.iter().rposition(MenuItem::is_interactive) else {
            return false;
        };
        self.focus.move_home();
        for _ in 0..last {
            let _ = self.focus.move_next();
        }
        true
    }

    fn move_interactive(&mut self, forward: bool) -> bool {
        let len = self.items.len();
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
            if self.items.get(next).is_some_and(MenuItem::is_interactive) {
                return next != start || !self.items[start].is_interactive();
            }
        }
        false
    }

    /// Emits clamped popup menu (`0` Band 2 ops; returns immediately when sealed).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if !self.open || ctx.is_safety_sealed() || bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let mrect = self.menu_rect(bounds, &render.metrics);
        if mrect.width == 0 || mrect.height == 0 {
            return Ok(());
        }

        if !render.flatten_shadows() {
            ctx.push_chrome_op(DisplayOp::ShadowRect {
                rect: mrect,
                spread_px: 1,
                blur_px: 4,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                color_argb: 0x6600_0000,
            })?;
        }
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: mrect,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;

        let bottom = mrect
            .y
            .saturating_add(i32::try_from(mrect.height).unwrap_or(i32::MAX));
        let mut cy = mrect.y.saturating_add(2);
        let active = self.active_index();
        let inner_w = mrect.width.saturating_sub(4);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
        let mut aria_items = Vec::new();

        for (idx, item) in self.items.iter().enumerate() {
            match item.kind {
                MenuItemKind::Separator => {
                    let y = cy.saturating_add(2);
                    if y >= bottom {
                        break;
                    }
                    if mrect.width > 4 {
                        ctx.push_chrome_op(DisplayOp::HairlineRule {
                            x0: mrect.x.saturating_add(2),
                            y0: y,
                            x1: mrect.x.saturating_add(
                                i32::try_from(mrect.width.saturating_sub(2)).unwrap_or(i32::MAX),
                            ),
                            y1: y,
                            color_argb: tokens.disabled_fg,
                        })?;
                    }
                    cy = cy.saturating_add(5);
                }
                MenuItemKind::Action => {
                    if cy.saturating_add(i32::try_from(cell_h).unwrap_or(16)) > bottom {
                        break;
                    }
                    let r = Rect::new(mrect.x, cy, mrect.width, cell_h);
                    let is_active = active == Some(idx);
                    let rbg = if is_active && !item.disabled {
                        tokens.selection_bg
                    } else {
                        bg
                    };
                    let rfg = if item.disabled {
                        tokens.disabled_fg
                    } else if is_active {
                        tokens.selection_fg
                    } else {
                        tokens.status_info
                    };
                    let mark = if item.disabled {
                        "[-]"
                    } else if is_active {
                        " > "
                    } else {
                        "   "
                    };
                    let line = match &item.shortcut {
                        Some(sc) => format!("{mark} {} ({sc})", item.label),
                        None => format!("{mark} {}", item.label),
                    };
                    ctx.push_chrome_op(DisplayOp::FillRect {
                        rect: r,
                        color_argb: rbg,
                        radius_px: 0,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                    if inner_w > 0 {
                        let _ = ctx.push_glyph_slab_text(
                            Rect::new(r.x.saturating_add(2), r.y, inner_w, cell_h),
                            cols,
                            1,
                            rfg,
                            rbg,
                            &line,
                        )?;
                    }
                    aria_items.push((item, r, is_active));
                    cy = cy.saturating_add(i32::try_from(cell_h).unwrap_or(16));
                }
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, mrect);
        if let Some(aria) = ctx.aria_mut() {
            let mut cflags = A11yStateFlags::default();
            if self.focused {
                cflags = cflags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::ListBox,
                mrect,
                cflags,
                A11yLivePoliteness::Off,
                &self.label,
                "",
                "",
            );
            for (item, r, is_active) in aria_items {
                if item.id == 0 {
                    continue;
                }
                let mut flags = A11yStateFlags::default();
                if is_active {
                    flags = flags.with(A11yStateFlags::SELECTED);
                }
                if item.disabled {
                    flags = flags.with(A11yStateFlags::DISABLED);
                }
                let _ = aria.push_node(
                    item.id,
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    r,
                    flags,
                    A11yLivePoliteness::Off,
                    &item.label,
                    item.shortcut.as_deref().unwrap_or(""),
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for ContextMenu {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::ListBox
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
