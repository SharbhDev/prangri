//! Kit form controls: field, input group, and native select.

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, Rect,
    WidgetEvent, WidgetId, WidgetKey,
};

use crate::kit_paint::{
    format_kit_surface, kit_fg, kit_flags, paint_kit_chrome, push_kit_aria, sanitize_kit_text,
};
use crate::primitives::{PaintContext, SurfaceProfile, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for kit form text.
pub const MAX_KIT_FORM_BYTES: usize = 512;

/// Hard upper bound on native select options.
pub const MAX_NATIVE_SELECT_OPTIONS: usize = 32;

/// Labeled [`FormField`] with optional error text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormField {
    widget_id: WidgetId,
    label: String,
    value: String,
    error: Option<String>,
    focused: bool,
    disabled: bool,
}

impl FormField {
    /// Creates a sanitized field.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            widget_id,
            label: sanitize_kit_text(&label.into(), MAX_KIT_FORM_BYTES),
            value: sanitize_kit_text(&value.into(), MAX_KIT_FORM_BYTES),
            error: None,
            focused: false,
            disabled: false,
        }
    }

    /// Attaches sanitized error text.
    #[must_use]
    pub fn with_error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(sanitize_kit_text(&error.into(), MAX_KIT_FORM_BYTES));
        self
    }

    /// Marks the field disabled.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Returns the sanitized value.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Handles focus and ASCII edits.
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
        if !self.focused || self.disabled {
            return WidgetAction::None;
        }
        match event {
            WidgetEvent::Key {
                key: WidgetKey::Char(ch),
                ..
            } if !ch.is_control() => {
                if self.value.len() < MAX_KIT_FORM_BYTES {
                    self.value.push(*ch);
                    self.value = sanitize_kit_text(&self.value, MAX_KIT_FORM_BYTES);
                }
                WidgetAction::TextChanged {
                    widget_id: self.widget_id,
                }
            }
            WidgetEvent::Key {
                key: WidgetKey::Backspace,
                ..
            } => {
                self.value.pop();
                WidgetAction::TextChanged {
                    widget_id: self.widget_id,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Keep the label, value, and validation feedback together on every surface.
    #[must_use]
    pub fn format_for_surface(&self, _profile: SurfaceProfile) -> String {
        match &self.error {
            Some(err) => format!("{}: {} [{}]", self.label, self.value, err),
            None => format!("{}: {}", self.label, self.value),
        }
    }

    /// Paints the field.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let text = self.format_for_surface(ctx.render().metrics.profile);
        let fg = if self.error.is_some() {
            ctx.render().tokens.status_fail
        } else {
            kit_fg(ctx)
        };
        paint_kit_chrome(
            ctx,
            self.widget_id,
            bounds,
            &text,
            self.focused,
            self.disabled,
            fg,
        )?;
        let extra = if self.error.is_some() {
            A11yStateFlags::INVALID
        } else {
            0
        };
        if let Some(aria) = ctx.aria_mut() {
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::TextInput,
                bounds,
                kit_flags(self.focused, self.disabled, extra),
                A11yLivePoliteness::Off,
                &self.label,
                &self.value,
                self.error.as_deref().unwrap_or_default(),
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for FormField {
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

/// Input with prefix and suffix addons [`InputGroup`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputGroup {
    widget_id: WidgetId,
    prefix: String,
    value: String,
    suffix: String,
    focused: bool,
}

impl InputGroup {
    /// Creates a sanitized input group.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        prefix: impl Into<String>,
        value: impl Into<String>,
        suffix: impl Into<String>,
    ) -> Self {
        Self {
            widget_id,
            prefix: sanitize_kit_text(&prefix.into(), MAX_KIT_FORM_BYTES),
            value: sanitize_kit_text(&value.into(), MAX_KIT_FORM_BYTES),
            suffix: sanitize_kit_text(&suffix.into(), MAX_KIT_FORM_BYTES),
            focused: false,
        }
    }

    /// Returns the sanitized value.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Handles focus and ASCII edits.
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
                key: WidgetKey::Char(ch),
                ..
            } if !ch.is_control() => {
                self.value.push(*ch);
                self.value = sanitize_kit_text(&self.value, MAX_KIT_FORM_BYTES);
                WidgetAction::TextChanged {
                    widget_id: self.widget_id,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Formats group text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let full = format!("{}{}{}", self.prefix, self.value, self.suffix);
        format_kit_surface(profile, &full, &self.value)
    }

    /// Paints the input group.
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
            A11yRole::TextInput,
            bounds,
            kit_flags(self.focused, false, 0),
            &self.prefix,
            &self.value,
        );
        Ok(())
    }
}

impl A11yNodeSpec for InputGroup {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }
    fn a11y_role(&self) -> A11yRole {
        A11yRole::TextInput
    }
    fn a11y_label(&self) -> &str {
        &self.prefix
    }
}

/// Compact [`NativeSelect`] with a closed option list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeSelect {
    widget_id: WidgetId,
    label: String,
    options: Vec<String>,
    selected: usize,
    focused: bool,
}

impl NativeSelect {
    /// Creates a sanitized select. Empty option lists keep one blank option.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, options: Vec<String>) -> Self {
        let mut clean: Vec<String> = options
            .into_iter()
            .take(MAX_NATIVE_SELECT_OPTIONS)
            .map(|opt| sanitize_kit_text(&opt, MAX_KIT_FORM_BYTES))
            .collect();
        if clean.is_empty() {
            clean.push(String::new());
        }
        Self {
            widget_id,
            label: sanitize_kit_text(&label.into(), MAX_KIT_FORM_BYTES),
            options: clean,
            selected: 0,
            focused: false,
        }
    }

    /// Returns the selected index.
    #[must_use]
    pub const fn selected(&self) -> usize {
        self.selected
    }

    /// Moves selection by `delta` with wrap.
    pub fn step(&mut self, delta: i32) -> WidgetAction {
        let len = self.options.len();
        if len == 0 || delta == 0 {
            return WidgetAction::None;
        }
        // The option cap fits in i32. Reduce first so extreme deltas cannot overflow.
        let offset = delta.rem_euclid(len as i32) as usize;
        self.selected = (self.selected + offset) % len;
        WidgetAction::Activated {
            widget_id: self.widget_id,
            item_index: self.selected,
        }
    }

    /// Handles focus and arrow keys.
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
                key: WidgetKey::Down | WidgetKey::Right,
                ..
            } => self.step(1),
            WidgetEvent::Key {
                key: WidgetKey::Up | WidgetKey::Left,
                ..
            } => self.step(-1),
            _ => WidgetAction::None,
        }
    }

    /// Formats select text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let value = self.options.get(self.selected).map_or("", String::as_str);
        let full = format!("{}: {value}", self.label);
        format_kit_surface(profile, &full, value)
    }

    /// Paints the select.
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
            A11yRole::ListBox,
            bounds,
            kit_flags(self.focused, false, A11yStateFlags::SELECTED),
            &self.label,
            self.options.get(self.selected).map_or("", String::as_str),
        );
        Ok(())
    }
}

impl A11yNodeSpec for NativeSelect {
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
