//! Horizontal [`CommandBar`] toolbar composite (`ADR-0010`, `M3B` Batch 10).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction, synthetic_aria_child_id};

/// Hard upper bound on items retained inside one [`CommandBar`].
pub const MAX_COMMAND_BAR_ITEMS: usize = 24;

/// Hard upper bound on UTF-8 bytes retained for item labels and shortcuts.
pub const MAX_COMMAND_LABEL_BYTES: usize = 48;

fn sanitize_cmd_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_COMMAND_LABEL_BYTES {
        let mut end = MAX_COMMAND_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Classification of one [`CommandBarItem`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CommandBarItemKind {
    #[default]
    Button,
    Toggle,
    Separator,
}

/// Single command button, toggle, or separator inside [`CommandBar`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandBarItem {
    pub id: u64,
    pub kind: CommandBarItemKind,
    pub label: String,
    pub shortcut: String,
    pub pressed: bool,
    pub disabled: bool,
}

impl CommandBarItem {
    /// Creates a button item.
    #[must_use]
    pub fn button(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            kind: CommandBarItemKind::Button,
            label: sanitize_cmd_text(&label.into()),
            shortcut: String::new(),
            pressed: false,
            disabled: false,
        }
    }

    /// Creates a stateful toggle item.
    #[must_use]
    pub fn toggle(id: u64, label: impl Into<String>, pressed: bool) -> Self {
        Self {
            id,
            kind: CommandBarItemKind::Toggle,
            label: sanitize_cmd_text(&label.into()),
            shortcut: String::new(),
            pressed,
            disabled: false,
        }
    }

    /// Creates a non-interactive separator item.
    #[must_use]
    pub const fn separator(id: u64) -> Self {
        Self {
            id,
            kind: CommandBarItemKind::Separator,
            label: String::new(),
            shortcut: String::new(),
            pressed: false,
            disabled: true,
        }
    }

    /// Attaches a sanitized shortcut hint.
    #[must_use]
    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = sanitize_cmd_text(&shortcut.into());
        self
    }

    /// Marks the item disabled when `true`.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn is_focusable(&self) -> bool {
        !self.disabled && !matches!(self.kind, CommandBarItemKind::Separator)
    }

    fn format_chip(&self) -> String {
        let base = match self.kind {
            CommandBarItemKind::Separator => return "|".to_owned(),
            CommandBarItemKind::Toggle if self.pressed => format!("[x] {}", self.label),
            CommandBarItemKind::Toggle => format!("[ ] {}", self.label),
            CommandBarItemKind::Button => format!("[{}]", self.label),
        };
        if self.shortcut.is_empty() {
            base
        } else {
            format!("{base} ({})", self.shortcut)
        }
    }
}

/// Keyboard-navigable horizontal toolbar with `(+N)` overflow indicator (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandBar {
    widget_id: WidgetId,
    label: String,
    items: Vec<CommandBarItem>,
    active: usize,
    focused: bool,
}

impl CommandBar {
    /// Creates a [`CommandBar`] capped at `MAX_COMMAND_BAR_ITEMS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut items: Vec<CommandBarItem>,
    ) -> Self {
        items.truncate(MAX_COMMAND_BAR_ITEMS);
        for item in &mut items {
            item.label = sanitize_cmd_text(&item.label);
            item.shortcut = sanitize_cmd_text(&item.shortcut);
        }
        let active = items
            .iter()
            .position(CommandBarItem::is_focusable)
            .unwrap_or(0);
        Self {
            widget_id,
            label: sanitize_cmd_text(&label.into()),
            items,
            active,
            focused: false,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows retained items.
    #[must_use]
    pub fn items(&self) -> &[CommandBarItem] {
        &self.items
    }

    /// Returns the active item index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    fn move_focus(&mut self, forward: bool) -> bool {
        if self.items.is_empty() {
            return false;
        }
        let len = self.items.len();
        let mut idx = self.active.min(len - 1);
        for _ in 0..len {
            if forward {
                if idx + 1 >= len {
                    return false;
                }
                idx += 1;
            } else {
                if idx == 0 {
                    return false;
                }
                idx -= 1;
            }
            if self.items[idx].is_focusable() {
                self.active = idx;
                return true;
            }
        }
        false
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
                match key {
                    WidgetKey::Right => {
                        if self.move_focus(true) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Left => {
                        if self.move_focus(false) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Home => {
                        if let Some(first) =
                            self.items.iter().position(CommandBarItem::is_focusable)
                            && first != self.active
                        {
                            self.active = first;
                            return WidgetAction::Redraw;
                        }
                        WidgetAction::None
                    }
                    WidgetKey::End => {
                        if let Some(last) =
                            self.items.iter().rposition(CommandBarItem::is_focusable)
                            && last != self.active
                        {
                            self.active = last;
                            return WidgetAction::Redraw;
                        }
                        WidgetAction::None
                    }
                    WidgetKey::Enter | WidgetKey::Char(' ') => {
                        if let Some(item) = self.items.get_mut(self.active)
                            && item.is_focusable()
                        {
                            if matches!(item.kind, CommandBarItemKind::Toggle) {
                                item.pressed = !item.pressed;
                            }
                            return WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: self.active,
                            };
                        }
                        WidgetAction::None
                    }
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits horizontal command strip with `(+N)` overflow indicator and ARIA (`0` Band 2).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let swatches = pn_sbc::theme_swatches(render.theme);
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let border = if self.focused {
            tokens.focus_ring
        } else {
            swatches.border
        };

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: swatches.bg_recessed,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 1,
            border_argb: border,
        })?;

        let inner_w = bounds.width.saturating_sub(8);
        if inner_w > 0 {
            let max_chars = (inner_w / cell_w).max(1) as usize;
            let mut rendered = String::new();
            let mut overflow = 0usize;
            for (idx, item) in self.items.iter().enumerate() {
                let chip = item.format_chip();
                let sep = if rendered.is_empty() { "" } else { " " };
                let needed = rendered.chars().count() + sep.len() + chip.chars().count();
                if needed > max_chars && !rendered.is_empty() {
                    overflow = self.items.len() - idx;
                    break;
                }
                rendered.push_str(sep);
                rendered.push_str(&chip);
            }
            if overflow > 0 {
                rendered.push_str(&format!(" (+{overflow})"));
            }
            let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
            let th = cell_h.min(bounds.height);
            let ty = bounds
                .y
                .saturating_add(i32::try_from(bounds.height.saturating_sub(th) / 2).unwrap_or(0));
            let _ = ctx.push_glyph_slab_text(
                Rect::new(bounds.x.saturating_add(4), ty, inner_w, th),
                cols,
                1,
                swatches.fg_primary,
                swatches.bg_recessed,
                &rendered,
            )?;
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
                &self.label,
                "",
                "",
            );
            for (idx, item) in self.items.iter().enumerate() {
                if matches!(item.kind, CommandBarItemKind::Separator) {
                    continue;
                }
                let mut iflags = A11yStateFlags::default();
                if item.disabled {
                    iflags = iflags.with(A11yStateFlags::DISABLED);
                }
                if item.pressed {
                    iflags = iflags.with(A11yStateFlags::PRESSED);
                }
                if self.focused && idx == self.active && item.is_focusable() {
                    iflags = iflags.with(A11yStateFlags::FOCUSED);
                }
                let _ = aria.push_node(
                    synthetic_aria_child_id(self.widget_id.0, 1 + idx as u16),
                    Some(self.widget_id.0),
                    A11yRole::Button,
                    bounds,
                    iflags,
                    A11yLivePoliteness::Off,
                    &item.label,
                    &item.shortcut,
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for CommandBar {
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
