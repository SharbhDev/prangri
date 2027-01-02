//! Kit atom controls: badge, label, spinner, kbd, separator, aspect, type, and direction.

use pn_core::{
    A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, Rect, WidgetEvent, WidgetId,
    WidgetKey,
};

use crate::kit_paint::{
    format_kit_surface, kit_fg, kit_flags, kit_muted, paint_kit_chrome, push_kit_aria,
    sanitize_kit_text,
};
use crate::primitives::{PaintContext, SurfaceProfile, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for kit atom labels.
pub const MAX_KIT_ATOM_BYTES: usize = 256;

/// Semantic tone for [`StatusBadge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BadgeTone {
    #[default]
    Neutral,
    Info,
    Pass,
    Warn,
    Fail,
}

impl BadgeTone {
    /// Returns a non-color marker for this tone.
    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::Neutral => "[.]",
            Self::Info => "[i]",
            Self::Pass => "[v]",
            Self::Warn => "[!]",
            Self::Fail => "[X]",
        }
    }
}

/// Compact status [`StatusBadge`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusBadge {
    widget_id: WidgetId,
    label: String,
    tone: BadgeTone,
}

impl StatusBadge {
    /// Creates a sanitized [`StatusBadge`].
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, tone: BadgeTone) -> Self {
        Self {
            widget_id,
            label: sanitize_kit_text(&label.into(), MAX_KIT_ATOM_BYTES),
            tone,
        }
    }

    /// Returns the sanitized label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Formats badge text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let full = format!("{} {}", self.tone.marker(), self.label);
        format_kit_surface(profile, &full, self.tone.marker())
    }

    /// Paints the badge on every surface.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let text = self.format_for_surface(ctx.render().metrics.profile);
        let fg = ctx.render().tokens.status_info;
        paint_kit_chrome(ctx, self.widget_id, bounds, &text, false, false, fg)?;
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Status,
            bounds,
            A11yStateFlags::default(),
            &self.label,
            self.tone.marker(),
        );
        Ok(())
    }
}

impl A11yNodeSpec for StatusBadge {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }
    fn a11y_role(&self) -> A11yRole {
        A11yRole::Status
    }
    fn a11y_label(&self) -> &str {
        &self.label
    }
}

/// Form [`FieldLabel`] bound to a control identifier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldLabel {
    widget_id: WidgetId,
    text: String,
    required: bool,
}

impl FieldLabel {
    /// Creates a sanitized [`FieldLabel`].
    #[must_use]
    pub fn new(widget_id: WidgetId, text: impl Into<String>) -> Self {
        Self {
            widget_id,
            text: sanitize_kit_text(&text.into(), MAX_KIT_ATOM_BYTES),
            required: false,
        }
    }

    /// Marks the related control as required.
    #[must_use]
    pub const fn with_required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Formats label text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let full = if self.required {
            format!("{} *", self.text)
        } else {
            self.text.clone()
        };
        format_kit_surface(profile, &full, &self.text)
    }

    /// Paints the label.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let text = self.format_for_surface(ctx.render().metrics.profile);
        let fg = kit_fg(ctx);
        paint_kit_chrome(ctx, self.widget_id, bounds, &text, false, false, fg)?;
        let extra = if self.required {
            A11yStateFlags::REQUIRED
        } else {
            0
        };
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Region,
            bounds,
            kit_flags(false, false, extra),
            &self.text,
            "",
        );
        Ok(())
    }
}

impl A11yNodeSpec for FieldLabel {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }
    fn a11y_role(&self) -> A11yRole {
        A11yRole::Region
    }
    fn a11y_label(&self) -> &str {
        &self.text
    }
}

/// Host-driven [`SpinnerIndicator`] with `0 Hz` idle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpinnerIndicator {
    widget_id: WidgetId,
    label: String,
    phase: u8,
    active: bool,
}

impl SpinnerIndicator {
    /// Creates a sanitized spinner.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>) -> Self {
        Self {
            widget_id,
            label: sanitize_kit_text(&label.into(), MAX_KIT_ATOM_BYTES),
            phase: 0,
            active: true,
        }
    }

    /// Sets the host-driven phase in `0..=3`.
    pub fn set_phase(&mut self, phase: u8) {
        self.phase = phase % 4;
    }

    /// Shows or hides the spinner.
    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    /// Returns the current phase marker.
    #[must_use]
    pub const fn marker(phase: u8) -> &'static str {
        match phase % 4 {
            0 => "[|]",
            1 => "[/]",
            2 => "[-]",
            _ => "[\\]",
        }
    }

    /// Formats spinner text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        if !self.active {
            return format_kit_surface(profile, "[IDLE]", "[I]");
        }
        let full = format!("{} {}", Self::marker(self.phase), self.label);
        format_kit_surface(profile, &full, Self::marker(self.phase))
    }

    /// Paints the spinner.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if !self.active {
            return Ok(());
        }
        let text = self.format_for_surface(ctx.render().metrics.profile);
        let fg = ctx.render().tokens.status_info;
        paint_kit_chrome(ctx, self.widget_id, bounds, &text, false, false, fg)?;
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Status,
            bounds,
            A11yStateFlags::default(),
            &self.label,
            "Busy",
        );
        Ok(())
    }
}

impl A11yNodeSpec for SpinnerIndicator {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }
    fn a11y_role(&self) -> A11yRole {
        A11yRole::Status
    }
    fn a11y_label(&self) -> &str {
        &self.label
    }
}

/// Keyboard chord display [`KbdChord`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KbdChord {
    widget_id: WidgetId,
    chord: String,
}

impl KbdChord {
    /// Creates a sanitized chord.
    #[must_use]
    pub fn new(widget_id: WidgetId, chord: impl Into<String>) -> Self {
        Self {
            widget_id,
            chord: sanitize_kit_text(&chord.into(), MAX_KIT_ATOM_BYTES),
        }
    }

    /// Formats the chord for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let full = format!("[{}]", self.chord);
        format_kit_surface(profile, &full, &self.chord)
    }

    /// Paints the chord.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let text = self.format_for_surface(ctx.render().metrics.profile);
        let fg = kit_fg(ctx);
        paint_kit_chrome(ctx, self.widget_id, bounds, &text, false, false, fg)?;
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Region,
            bounds,
            A11yStateFlags::default().with(A11yStateFlags::READ_ONLY),
            &self.chord,
            "",
        );
        Ok(())
    }
}

impl A11yNodeSpec for KbdChord {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }
    fn a11y_role(&self) -> A11yRole {
        A11yRole::Region
    }
    fn a11y_label(&self) -> &str {
        &self.chord
    }
}

/// Visual [`SeparatorRule`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeparatorRule {
    widget_id: WidgetId,
    label: String,
    vertical: bool,
}

impl SeparatorRule {
    /// Creates a sanitized separator.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, vertical: bool) -> Self {
        Self {
            widget_id,
            label: sanitize_kit_text(&label.into(), MAX_KIT_ATOM_BYTES),
            vertical,
        }
    }

    /// Formats separator text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let mark = if self.vertical { "|" } else { "---" };
        format_kit_surface(profile, mark, mark)
    }

    /// Paints the separator.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let text = self.format_for_surface(ctx.render().metrics.profile);
        let fg = kit_muted(ctx);
        paint_kit_chrome(ctx, self.widget_id, bounds, &text, false, false, fg)?;
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Region,
            bounds,
            A11yStateFlags::default().with(A11yStateFlags::READ_ONLY),
            &self.label,
            "",
        );
        Ok(())
    }
}

impl A11yNodeSpec for SeparatorRule {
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

/// Ratio box [`AspectRatioBox`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AspectRatioBox {
    widget_id: WidgetId,
    label: String,
    width_ratio: u16,
    height_ratio: u16,
}

impl AspectRatioBox {
    /// Creates a sanitized aspect box. Zero ratios clamp to `1`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        width_ratio: u16,
        height_ratio: u16,
    ) -> Self {
        Self {
            widget_id,
            label: sanitize_kit_text(&label.into(), MAX_KIT_ATOM_BYTES),
            width_ratio: width_ratio.max(1),
            height_ratio: height_ratio.max(1),
        }
    }

    /// Computes a height that keeps the stored ratio inside `width`.
    #[must_use]
    pub fn height_for_width(&self, width: u32) -> u32 {
        width
            .saturating_mul(u32::from(self.height_ratio))
            .saturating_div(u32::from(self.width_ratio))
            .max(1)
    }

    /// Formats ratio text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let full = format!("{}:{} {}", self.width_ratio, self.height_ratio, self.label);
        format_kit_surface(profile, &full, &self.label)
    }

    /// Paints the aspect box.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let text = self.format_for_surface(ctx.render().metrics.profile);
        let fg = kit_fg(ctx);
        paint_kit_chrome(ctx, self.widget_id, bounds, &text, false, false, fg)?;
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Region,
            bounds,
            A11yStateFlags::default(),
            &self.label,
            "",
        );
        Ok(())
    }
}

impl A11yNodeSpec for AspectRatioBox {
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

/// Typography role for [`TypeBlock`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TypeRole {
    #[default]
    Body,
    Heading,
    Muted,
    Code,
}

/// Typography [`TypeBlock`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeBlock {
    widget_id: WidgetId,
    text: String,
    role: TypeRole,
}

impl TypeBlock {
    /// Creates a sanitized type block.
    #[must_use]
    pub fn new(widget_id: WidgetId, text: impl Into<String>, role: TypeRole) -> Self {
        Self {
            widget_id,
            text: sanitize_kit_text(&text.into(), MAX_KIT_ATOM_BYTES),
            role,
        }
    }

    /// Formats type text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let prefix = match self.role {
            TypeRole::Heading => "# ",
            TypeRole::Muted => "~ ",
            TypeRole::Code => "`",
            TypeRole::Body => "",
        };
        let full = format!("{prefix}{}", self.text);
        format_kit_surface(profile, &full, &self.text)
    }

    /// Paints the type block.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let text = self.format_for_surface(ctx.render().metrics.profile);
        let fg = match self.role {
            TypeRole::Muted => kit_muted(ctx),
            _ => kit_fg(ctx),
        };
        paint_kit_chrome(ctx, self.widget_id, bounds, &text, false, false, fg)?;
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Region,
            bounds,
            A11yStateFlags::default().with(A11yStateFlags::READ_ONLY),
            &self.text,
            "",
        );
        Ok(())
    }
}

impl A11yNodeSpec for TypeBlock {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }
    fn a11y_role(&self) -> A11yRole {
        A11yRole::Region
    }
    fn a11y_label(&self) -> &str {
        &self.text
    }
}

/// Text direction for [`DirectionScope`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextDirection {
    #[default]
    Ltr,
    Rtl,
}

/// Direction provider [`DirectionScope`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectionScope {
    widget_id: WidgetId,
    label: String,
    direction: TextDirection,
    focused: bool,
}

impl DirectionScope {
    /// Creates a sanitized direction scope.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, direction: TextDirection) -> Self {
        Self {
            widget_id,
            label: sanitize_kit_text(&label.into(), MAX_KIT_ATOM_BYTES),
            direction,
            focused: false,
        }
    }

    /// Returns the active direction.
    #[must_use]
    pub const fn direction(&self) -> TextDirection {
        self.direction
    }

    /// Toggles LTR and RTL.
    pub fn toggle(&mut self) -> WidgetAction {
        self.direction = match self.direction {
            TextDirection::Ltr => TextDirection::Rtl,
            TextDirection::Rtl => TextDirection::Ltr,
        };
        WidgetAction::Activated {
            widget_id: self.widget_id,
            item_index: usize::from(matches!(self.direction, TextDirection::Rtl)),
        }
    }

    /// Handles focus and keyboard toggle.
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
            } => self.toggle(),
            _ => WidgetAction::None,
        }
    }

    /// Formats direction text for `profile`.
    #[must_use]
    pub fn format_for_surface(&self, profile: SurfaceProfile) -> String {
        let tag = match self.direction {
            TextDirection::Ltr => "LTR",
            TextDirection::Rtl => "RTL",
        };
        let full = format!("{tag} {}", self.label);
        format_kit_surface(profile, &full, tag)
    }

    /// Paints the direction scope.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let text = self.format_for_surface(ctx.render().metrics.profile);
        let fg = kit_fg(ctx);
        paint_kit_chrome(ctx, self.widget_id, bounds, &text, self.focused, false, fg)?;
        push_kit_aria(
            ctx,
            self.widget_id,
            A11yRole::Button,
            bounds,
            kit_flags(self.focused, false, 0),
            &self.label,
            match self.direction {
                TextDirection::Ltr => "LTR",
                TextDirection::Rtl => "RTL",
            },
        );
        Ok(())
    }
}

impl A11yNodeSpec for DirectionScope {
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
