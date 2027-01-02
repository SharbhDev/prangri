//! Kit chrome composites: card, alert dialog, menus, hover card, and popover.

use pn_core::{
    A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, Rect, WidgetEvent, WidgetId,
    WidgetKey,
};

use crate::kit_paint::{
    format_kit_surface, kit_fg, kit_flags, paint_kit_chrome, push_kit_aria, sanitize_kit_text,
};
use crate::primitives::{PaintContext, SurfaceProfile, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for kit chrome text.
pub const MAX_KIT_CHROME_BYTES: usize = 512;

/// Hard upper bound on menu items.
pub const MAX_KIT_MENU_ITEMS: usize = 16;

fn sanitize_menu_items(items: Vec<String>) -> Vec<String> {
    items
        .into_iter()
        .take(MAX_KIT_MENU_ITEMS)
        .map(|item| sanitize_kit_text(&item, MAX_KIT_CHROME_BYTES))
        .collect()
}

/// Content [`ContentCard`] with title and body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentCard {
    widget_id: WidgetId,
    title: String,
    body: String,
}

impl ContentCard {
    /// Creates a sanitized card.
    #[must_use]
    pub fn new(widget_id: WidgetId, title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            widget_id,
            title: sanitize_kit_text(&title.into(), MAX_KIT_CHROME_BYTES),
            body: sanitize_kit_text(&body.into(), MAX_KIT_CHROME_BYTES),
        }
    }

    /// Formats card text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let full = format!("{} — {}", self.title, self.body);
        format_kit_surface(profile, &full, &self.title)
    }

    /// Paints the card.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let text = self.format_for_surface(ctx.render().metrics.profile);
        paint_kit_chrome(
            ctx,
            self.widget_id,
            bounds,
            &text,
            false,
            false,
            kit_fg(ctx),
        )?;
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Region,
            bounds,
            A11yStateFlags::default(),
            &self.title,
            &self.body,
        );
        Ok(())
    }
}

impl A11yNodeSpec for ContentCard {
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

/// Confirmation [`AlertDialog`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlertDialog {
    widget_id: WidgetId,
    title: String,
    body: String,
    open: bool,
    focused: bool,
}

impl AlertDialog {
    /// Creates a sanitized alert dialog.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        title: impl Into<String>,
        body: impl Into<String>,
        open: bool,
    ) -> Self {
        Self {
            widget_id,
            title: sanitize_kit_text(&title.into(), MAX_KIT_CHROME_BYTES),
            body: sanitize_kit_text(&body.into(), MAX_KIT_CHROME_BYTES),
            open,
            focused: false,
        }
    }

    /// Reports whether the dialog is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or closes the dialog.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    /// Handles focus, confirm, and dismiss.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if let WidgetEvent::FocusChanged { focused } = event {
            let now = *focused == Some(self.widget_id);
            let changed = self.focused != now;
            self.focused = now;
            return if changed {
                WidgetAction::Redraw
            } else {
                WidgetAction::None
            };
        }
        if !self.open || !self.focused {
            return WidgetAction::None;
        }
        match event {
            WidgetEvent::Key {
                key: WidgetKey::Enter,
                ..
            } => {
                self.open = false;
                WidgetAction::Submitted {
                    widget_id: self.widget_id,
                }
            }
            WidgetEvent::Key {
                key: WidgetKey::Escape,
                ..
            } => {
                self.open = false;
                WidgetAction::Redraw
            }
            _ => WidgetAction::None,
        }
    }

    /// Formats dialog text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        if !self.open {
            return format_kit_surface(profile, "[CLOSED]", "");
        }
        let full = format!("[!] {} {}", self.title, self.body);
        format_kit_surface(profile, &full, &self.title)
    }

    /// Paints the dialog when open.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if !self.open {
            return Ok(());
        }
        let text = self.format_for_surface(ctx.render().metrics.profile);
        paint_kit_chrome(
            ctx,
            self.widget_id,
            bounds,
            &text,
            self.focused,
            false,
            ctx.render().tokens.status_warn,
        )?;
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::ModalDialog,
            bounds,
            kit_flags(self.focused, false, A11yStateFlags::MODAL),
            &self.title,
            &self.body,
        );
        Ok(())
    }
}

impl A11yNodeSpec for AlertDialog {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }
    fn a11y_role(&self) -> A11yRole {
        A11yRole::ModalDialog
    }
    fn a11y_label(&self) -> &str {
        &self.title
    }
}

/// Shared menu state for dropdown, menubar, and navigation.
#[derive(Clone, Debug, PartialEq, Eq)]
struct KitMenu {
    widget_id: WidgetId,
    label: String,
    items: Vec<String>,
    selected: usize,
    open: bool,
    focused: bool,
}

impl KitMenu {
    fn new(widget_id: WidgetId, label: impl Into<String>, items: Vec<String>, open: bool) -> Self {
        Self {
            widget_id,
            label: sanitize_kit_text(&label.into(), MAX_KIT_CHROME_BYTES),
            items: sanitize_menu_items(items),
            selected: 0,
            open,
            focused: false,
        }
    }

    fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if let WidgetEvent::FocusChanged { focused } = event {
            let now = *focused == Some(self.widget_id);
            let changed = self.focused != now;
            self.focused = now;
            return if changed {
                WidgetAction::Redraw
            } else {
                WidgetAction::None
            };
        }
        if !self.focused {
            return WidgetAction::None;
        }
        match event {
            WidgetEvent::Key {
                key: WidgetKey::Enter | WidgetKey::Char(' '),
                ..
            } => {
                let confirm = self.open && !self.items.is_empty();
                self.open = !self.open;
                if confirm {
                    WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: self.selected,
                    }
                } else {
                    WidgetAction::Redraw
                }
            }
            WidgetEvent::Key {
                key: WidgetKey::Down,
                ..
            } if self.open && !self.items.is_empty() => {
                self.selected = (self.selected + 1) % self.items.len();
                WidgetAction::Redraw
            }
            WidgetEvent::Key {
                key: WidgetKey::Up, ..
            } if self.open && !self.items.is_empty() => {
                self.selected = (self.selected + self.items.len() - 1) % self.items.len();
                WidgetAction::Redraw
            }
            WidgetEvent::Key {
                key: WidgetKey::Escape,
                ..
            } => {
                self.open = false;
                WidgetAction::Redraw
            }
            _ => WidgetAction::None,
        }
    }

    fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        if self.open
            && let Some(current) = self.items.get(self.selected)
        {
            format_kit_surface(profile, &format!("{} > {current}", self.label), current)
        } else {
            self.label.clone()
        }
    }

    fn paint(
        &self,
        ctx: &mut PaintContext<'_>,
        bounds: Rect,
        role: A11yRole,
    ) -> Result<(), DisplayListError> {
        let text = self.format_for_surface(ctx.render().metrics.profile);
        paint_kit_chrome(
            ctx,
            self.widget_id,
            bounds,
            &text,
            self.focused,
            false,
            kit_fg(ctx),
        )?;
        let extra = if self.open {
            A11yStateFlags::EXPANDED
        } else {
            0
        };
        push_kit_aria(
            ctx,
            self.widget_id,
            role,
            bounds,
            kit_flags(self.focused, false, extra),
            &self.label,
            self.items.get(self.selected).map_or("", String::as_str),
        );
        Ok(())
    }
}

macro_rules! kit_menu_widget {
    ($name:ident, $role:expr, $doc:expr) => {
        #[doc = $doc]
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $name {
            menu: KitMenu,
        }

        impl $name {
            /// Creates a sanitized menu widget.
            #[must_use]
            pub fn new(
                widget_id: WidgetId,
                label: impl Into<String>,
                items: Vec<String>,
                open: bool,
            ) -> Self {
                Self {
                    menu: KitMenu::new(widget_id, label, items, open),
                }
            }

            /// Handles menu input.
            pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
                self.menu.handle_event(event)
            }

            /// Formats menu text for `profile`.
            #[must_use]
            pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
                self.menu.format_for_surface(profile)
            }

            /// Paints the menu.
            pub fn paint(
                &self,
                ctx: &mut PaintContext<'_>,
                bounds: Rect,
            ) -> Result<(), DisplayListError> {
                self.menu.paint(ctx, bounds, $role)
            }
        }

        impl A11yNodeSpec for $name {
            fn a11y_id(&self) -> u64 {
                self.menu.widget_id.0
            }
            fn a11y_role(&self) -> A11yRole {
                $role
            }
            fn a11y_label(&self) -> &str {
                &self.menu.label
            }
        }
    };
}

kit_menu_widget!(
    DropdownMenu,
    A11yRole::ListBox,
    "Dropdown menu [`DropdownMenu`]."
);
kit_menu_widget!(
    MenuBar,
    A11yRole::ListBox,
    "Horizontal menubar [`MenuBar`]."
);
kit_menu_widget!(
    NavigationMenu,
    A11yRole::ListBox,
    "Navigation menu [`NavigationMenu`]."
);

/// Hover preview [`HoverCard`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoverCard {
    widget_id: WidgetId,
    title: String,
    body: String,
    open: bool,
}

impl HoverCard {
    /// Creates a sanitized hover card.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        title: impl Into<String>,
        body: impl Into<String>,
        open: bool,
    ) -> Self {
        Self {
            widget_id,
            title: sanitize_kit_text(&title.into(), MAX_KIT_CHROME_BYTES),
            body: sanitize_kit_text(&body.into(), MAX_KIT_CHROME_BYTES),
            open,
        }
    }

    /// Opens or closes the card.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    /// Formats hover text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        if !self.open {
            return format_kit_surface(profile, &self.title, &self.title);
        }
        let full = format!("{}: {}", self.title, self.body);
        format_kit_surface(profile, &full, &self.title)
    }

    /// Paints the hover card.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let text = self.format_for_surface(ctx.render().metrics.profile);
        paint_kit_chrome(
            ctx,
            self.widget_id,
            bounds,
            &text,
            false,
            false,
            kit_fg(ctx),
        )?;
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Region,
            bounds,
            A11yStateFlags::default(),
            &self.title,
            &self.body,
        );
        Ok(())
    }
}

impl A11yNodeSpec for HoverCard {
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

/// Anchored [`OverlayPopover`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayPopover {
    widget_id: WidgetId,
    title: String,
    body: String,
    open: bool,
    focused: bool,
}

impl OverlayPopover {
    /// Creates a sanitized popover.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        title: impl Into<String>,
        body: impl Into<String>,
        open: bool,
    ) -> Self {
        Self {
            widget_id,
            title: sanitize_kit_text(&title.into(), MAX_KIT_CHROME_BYTES),
            body: sanitize_kit_text(&body.into(), MAX_KIT_CHROME_BYTES),
            open,
            focused: false,
        }
    }

    /// Reports whether the popover is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Handles focus and toggle.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if let WidgetEvent::FocusChanged { focused } = event {
            let now = *focused == Some(self.widget_id);
            let changed = self.focused != now;
            self.focused = now;
            return if changed {
                WidgetAction::Redraw
            } else {
                WidgetAction::None
            };
        }
        if !self.focused {
            return WidgetAction::None;
        }
        match event {
            WidgetEvent::Key {
                key: WidgetKey::Enter | WidgetKey::Char(' '),
                ..
            } => {
                self.open = !self.open;
                WidgetAction::Redraw
            }
            WidgetEvent::Key {
                key: WidgetKey::Escape,
                ..
            } => {
                self.open = false;
                WidgetAction::Redraw
            }
            _ => WidgetAction::None,
        }
    }

    /// Formats popover text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        if !self.open {
            return format_kit_surface(profile, &self.title, &self.title);
        }
        let full = format!("{}: {}", self.title, self.body);
        format_kit_surface(profile, &full, &self.title)
    }

    /// Paints the popover.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let text = self.format_for_surface(ctx.render().metrics.profile);
        paint_kit_chrome(
            ctx,
            self.widget_id,
            bounds,
            &text,
            self.focused,
            false,
            kit_fg(ctx),
        )?;
        let extra = if self.open {
            A11yStateFlags::EXPANDED
        } else {
            0
        };
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Region,
            bounds,
            kit_flags(self.focused, false, extra),
            &self.title,
            &self.body,
        );
        Ok(())
    }
}

impl A11yNodeSpec for OverlayPopover {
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
