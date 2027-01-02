//! Kit navigation composites: sidebar, carousel, date picker, and list item.

use pn_core::{
    A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, Rect, WidgetEvent, WidgetId,
    WidgetKey,
};

use crate::controls::CalendarDate;
use crate::kit_paint::{
    format_kit_surface, kit_fg, kit_flags, paint_kit_chrome, push_kit_aria, sanitize_kit_text,
};
use crate::primitives::{PaintContext, SurfaceProfile, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for kit navigation text.
pub const MAX_KIT_NAV_BYTES: usize = 256;

/// Hard upper bound on sidebar or carousel entries.
pub const MAX_KIT_NAV_ITEMS: usize = 16;

fn sanitize_items(items: Vec<String>) -> Vec<String> {
    items
        .into_iter()
        .take(MAX_KIT_NAV_ITEMS)
        .map(|item| sanitize_kit_text(&item, MAX_KIT_NAV_BYTES))
        .collect()
}

/// Collapsible [`AppSidebar`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppSidebar {
    widget_id: WidgetId,
    label: String,
    items: Vec<String>,
    selected: usize,
    collapsed: bool,
    focused: bool,
}

impl AppSidebar {
    /// Creates a sanitized sidebar.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, items: Vec<String>) -> Self {
        Self {
            widget_id,
            label: sanitize_kit_text(&label.into(), MAX_KIT_NAV_BYTES),
            items: sanitize_items(items),
            selected: 0,
            collapsed: false,
            focused: false,
        }
    }

    /// Reports whether the sidebar is collapsed.
    #[must_use]
    pub const fn is_collapsed(&self) -> bool {
        self.collapsed
    }

    /// Handles focus, collapse, and roving selection.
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
                key: WidgetKey::Char('['),
                ..
            } => {
                self.collapsed = !self.collapsed;
                WidgetAction::Redraw
            }
            WidgetEvent::Key {
                key: WidgetKey::Down,
                ..
            } if !self.items.is_empty() => {
                self.selected = (self.selected + 1) % self.items.len();
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: self.selected,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Formats sidebar text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        if self.collapsed {
            return format_kit_surface(profile, "[SIDE]", "[S]");
        }
        let current = self.items.get(self.selected).map_or("", String::as_str);
        let full = format!("{}: {current}", self.label);
        format_kit_surface(profile, &full, current)
    }

    /// Paints the sidebar.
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
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Pane,
            bounds,
            kit_flags(self.focused, false, 0),
            &self.label,
            self.items.get(self.selected).map_or("", String::as_str),
        );
        Ok(())
    }
}

impl A11yNodeSpec for AppSidebar {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }
    fn a11y_role(&self) -> A11yRole {
        A11yRole::Pane
    }
    fn a11y_label(&self) -> &str {
        &self.label
    }
}

/// Discrete [`CarouselPager`] with `0 Hz` idle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarouselPager {
    widget_id: WidgetId,
    label: String,
    slides: Vec<String>,
    index: usize,
    focused: bool,
}

impl CarouselPager {
    /// Creates a sanitized carousel.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, slides: Vec<String>) -> Self {
        Self {
            widget_id,
            label: sanitize_kit_text(&label.into(), MAX_KIT_NAV_BYTES),
            slides: sanitize_items(slides),
            index: 0,
            focused: false,
        }
    }

    /// Returns the active slide index.
    #[must_use]
    pub const fn index(&self) -> usize {
        self.index
    }

    /// Advances one slide with wrap.
    pub fn advance(&mut self) -> WidgetAction {
        if self.slides.is_empty() {
            return WidgetAction::None;
        }
        self.index = (self.index + 1) % self.slides.len();
        WidgetAction::Activated {
            widget_id: self.widget_id,
            item_index: self.index,
        }
    }

    /// Handles focus and left/right keys.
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
                key: WidgetKey::Right | WidgetKey::Enter,
                ..
            } => self.advance(),
            WidgetEvent::Key {
                key: WidgetKey::Left,
                ..
            } if !self.slides.is_empty() => {
                self.index = (self.index + self.slides.len() - 1) % self.slides.len();
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: self.index,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Formats carousel text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let slide = self.slides.get(self.index).map_or("", String::as_str);
        let full = format!(
            "{} {}/{} {slide}",
            self.label,
            self.index + 1,
            self.slides.len()
        );
        format_kit_surface(profile, &full, slide)
    }

    /// Paints the carousel.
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
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Region,
            bounds,
            kit_flags(self.focused, false, 0),
            &self.label,
            self.slides.get(self.index).map_or("", String::as_str),
        );
        Ok(())
    }
}

impl A11yNodeSpec for CarouselPager {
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

/// Combined input and calendar [`DatePickerField`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatePickerField {
    widget_id: WidgetId,
    label: String,
    date: CalendarDate,
    preview: Option<CalendarDate>,
    focused: bool,
}

impl DatePickerField {
    /// Creates a sanitized date picker.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, date: CalendarDate) -> Self {
        Self {
            widget_id,
            label: sanitize_kit_text(&label.into(), MAX_KIT_NAV_BYTES),
            date: CalendarDate::new(date.year, date.month, date.day),
            preview: None,
            focused: false,
        }
    }

    /// Returns the selected date.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }

    /// Enter or Space opens the picker and confirms the next selection.
    /// Escape or focus loss discards the preview.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if let WidgetEvent::FocusChanged { focused } = event {
            let now = *focused == Some(self.widget_id);
            if self.focused == now {
                return WidgetAction::None;
            }
            self.focused = now;
            self.preview = None;
            return WidgetAction::Redraw;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if !self.focused || modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        match (*key, self.preview) {
            (WidgetKey::Enter | WidgetKey::Char(' '), None) => self.preview = Some(self.date),
            (WidgetKey::Enter | WidgetKey::Char(' '), Some(date)) => {
                self.preview = None;
                self.date = date;
                return WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: usize::from(date.day),
                };
            }
            (WidgetKey::Escape, Some(_)) => self.preview = None,
            (key, Some(date)) => {
                let Some(next) = date.navigate(key) else {
                    return WidgetAction::None;
                };
                self.preview = Some(next);
            }
            _ => return WidgetAction::None,
        }
        WidgetAction::Redraw
    }

    /// Formats the preview or the selected date for the current surface.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let date = self.preview.unwrap_or(self.date).format_iso();
        let full = format!("{} {date}", self.label);
        format_kit_surface(profile, &full, &date)
    }

    /// Paints the date picker.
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
        let extra = if self.preview.is_some() {
            A11yStateFlags::EXPANDED
        } else {
            0
        };
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Button,
            bounds,
            kit_flags(self.focused, false, extra),
            &self.label,
            &text,
        );
        Ok(())
    }
}

impl A11yNodeSpec for DatePickerField {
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

/// Generic list [`ListItemRow`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItemRow {
    widget_id: WidgetId,
    title: String,
    detail: String,
    focused: bool,
}

impl ListItemRow {
    /// Creates a sanitized list item.
    #[must_use]
    pub fn new(widget_id: WidgetId, title: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            widget_id,
            title: sanitize_kit_text(&title.into(), MAX_KIT_NAV_BYTES),
            detail: sanitize_kit_text(&detail.into(), MAX_KIT_NAV_BYTES),
            focused: false,
        }
    }

    /// Handles focus and activate.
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
            } => WidgetAction::Activated {
                widget_id: self.widget_id,
                item_index: 0,
            },
            _ => WidgetAction::None,
        }
    }

    /// Formats item text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let full = format!("{} — {}", self.title, self.detail);
        format_kit_surface(profile, &full, &self.title)
    }

    /// Paints the list item.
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
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Option,
            bounds,
            kit_flags(self.focused, false, 0),
            &self.title,
            &self.detail,
        );
        Ok(())
    }
}

impl A11yNodeSpec for ListItemRow {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }
    fn a11y_role(&self) -> A11yRole {
        A11yRole::Option
    }
    fn a11y_label(&self) -> &str {
        &self.title
    }
}
