//! Kit chat, code, questionnaire, and trace composites.

use pn_core::{
    A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, Rect, WidgetEvent, WidgetId,
    WidgetKey,
};

use crate::kit_paint::{
    format_kit_surface, kit_fg, kit_flags, paint_kit_chrome, push_kit_aria, sanitize_kit_text,
};
use crate::primitives::{PaintContext, SurfaceProfile, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for kit chat text.
pub const MAX_KIT_CHAT_BYTES: usize = 512;

/// Hard upper bound on scroller or questionnaire entries.
pub const MAX_KIT_CHAT_ITEMS: usize = 16;

fn sanitize_items(items: Vec<String>) -> Vec<String> {
    items
        .into_iter()
        .take(MAX_KIT_CHAT_ITEMS)
        .map(|item| sanitize_kit_text(&item, MAX_KIT_CHAT_BYTES))
        .collect()
}

macro_rules! kit_text_widget {
    ($name:ident, $role:expr, $doc:expr, $prefix:expr) => {
        #[doc = $doc]
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $name {
            widget_id: WidgetId,
            text: String,
        }

        impl $name {
            /// Creates a sanitized text widget.
            #[must_use]
            pub fn new(widget_id: WidgetId, text: impl Into<String>) -> Self {
                Self {
                    widget_id,
                    text: sanitize_kit_text(&text.into(), MAX_KIT_CHAT_BYTES),
                }
            }

            /// Returns the sanitized text.
            #[must_use]
            pub fn text(&self) -> &str {
                &self.text
            }

            /// Formats text for `profile`.
            #[must_use]
            pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
                let full = format!("{}{}", $prefix, self.text);
                format_kit_surface(profile, &full, &self.text)
            }

            /// Paints the widget.
            pub fn paint(
                &self,
                ctx: &mut PaintContext<'_>,
                bounds: Rect,
            ) -> Result<(), DisplayListError> {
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
                    $role,
                    bounds,
                    A11yStateFlags::default().with(A11yStateFlags::READ_ONLY),
                    &self.text,
                    "",
                );
                Ok(())
            }
        }

        impl A11yNodeSpec for $name {
            fn a11y_id(&self) -> u64 {
                self.widget_id.0
            }
            fn a11y_role(&self) -> A11yRole {
                $role
            }
            fn a11y_label(&self) -> &str {
                &self.text
            }
        }
    };
}

kit_text_widget!(
    ChatMessage,
    A11yRole::Region,
    "Chat message [`ChatMessage`].",
    ""
);
kit_text_widget!(
    ChatBubble,
    A11yRole::Region,
    "Chat bubble [`ChatBubble`].",
    "> "
);
kit_text_widget!(
    AttachmentCard,
    A11yRole::Region,
    "File attachment [`AttachmentCard`].",
    "[FILE] "
);
kit_text_widget!(
    ChatMarker,
    A11yRole::Status,
    "Chat marker [`ChatMarker`].",
    "* "
);
kit_text_widget!(
    CodeBlockPane,
    A11yRole::Region,
    "Code block [`CodeBlockPane`].",
    ""
);
kit_text_widget!(
    TracePanel,
    A11yRole::Status,
    "Trace panel [`TracePanel`].",
    "[TRACE] "
);

/// Scrollable message list [`MessageScroller`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageScroller {
    widget_id: WidgetId,
    label: String,
    messages: Vec<String>,
    offset: usize,
    focused: bool,
}

impl MessageScroller {
    /// Creates a sanitized scroller.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, messages: Vec<String>) -> Self {
        Self {
            widget_id,
            label: sanitize_kit_text(&label.into(), MAX_KIT_CHAT_BYTES),
            messages: sanitize_items(messages),
            offset: 0,
            focused: false,
        }
    }

    /// Handles focus and scroll keys.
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
        if !self.focused || self.messages.is_empty() {
            return WidgetAction::None;
        }
        match event {
            WidgetEvent::Key {
                key: WidgetKey::Down | WidgetKey::PageDown,
                ..
            } => {
                self.offset = (self.offset + 1).min(self.messages.len() - 1);
                WidgetAction::Redraw
            }
            WidgetEvent::Key {
                key: WidgetKey::Up | WidgetKey::PageUp,
                ..
            } => {
                self.offset = self.offset.saturating_sub(1);
                WidgetAction::Redraw
            }
            _ => WidgetAction::None,
        }
    }

    /// Formats scroller text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let current = self.messages.get(self.offset).map_or("", String::as_str);
        let full = format!("{}: {current}", self.label);
        format_kit_surface(profile, &full, current)
    }

    /// Paints the scroller.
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
            self.messages.get(self.offset).map_or("", String::as_str),
        );
        Ok(())
    }
}

impl A11yNodeSpec for MessageScroller {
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

/// Multi-question [`QuestionnaireForm`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireForm {
    widget_id: WidgetId,
    title: String,
    questions: Vec<String>,
    index: usize,
    focused: bool,
}

impl QuestionnaireForm {
    /// Creates a sanitized questionnaire.
    #[must_use]
    pub fn new(widget_id: WidgetId, title: impl Into<String>, questions: Vec<String>) -> Self {
        Self {
            widget_id,
            title: sanitize_kit_text(&title.into(), MAX_KIT_CHAT_BYTES),
            questions: sanitize_items(questions),
            index: 0,
            focused: false,
        }
    }

    /// Handles focus and next question.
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
        if !self.focused || self.questions.is_empty() {
            return WidgetAction::None;
        }
        match event {
            WidgetEvent::Key {
                key: WidgetKey::Enter | WidgetKey::Down,
                ..
            } => {
                self.index = (self.index + 1).min(self.questions.len() - 1);
                WidgetAction::Redraw
            }
            _ => WidgetAction::None,
        }
    }

    /// Formats questionnaire text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let q = self.questions.get(self.index).map_or("", String::as_str);
        let full = format!("{}: {q}", self.title);
        format_kit_surface(profile, &full, q)
    }

    /// Paints the questionnaire.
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
            &self.title,
            self.questions.get(self.index).map_or("", String::as_str),
        );
        Ok(())
    }
}

impl A11yNodeSpec for QuestionnaireForm {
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
