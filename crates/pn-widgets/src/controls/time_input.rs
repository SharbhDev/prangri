//! Segment-editable [`TimeInput`] control (`ADR-0010`, `M3B` Batch 8).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for time input labels.
pub const MAX_TIME_LABEL_BYTES: usize = 128;

fn sanitize_time_label(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_TIME_LABEL_BYTES {
        let mut end = MAX_TIME_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Active segment cursor inside [`TimeInput`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimeFieldSegment {
    #[default]
    Hour,
    Minute,
    Second,
}

/// Clamped wall-clock time (`00:00:00..=23:59:59`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeValue {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl TimeValue {
    /// Creates a clamped [`TimeValue`].
    #[must_use]
    pub const fn new(hour: u8, minute: u8, second: u8) -> Self {
        Self {
            hour: if hour > 23 { 23 } else { hour },
            minute: if minute > 59 { 59 } else { minute },
            second: if second > 59 { 59 } else { second },
        }
    }

    /// Returns total seconds since midnight (`0..=86_399`).
    #[must_use]
    pub const fn total_seconds(self) -> u32 {
        (self.hour as u32) * 3_600 + (self.minute as u32) * 60 + (self.second as u32)
    }

    /// Formats this time in 24-hour `HH:MM` or `HH:MM:SS` notation.
    #[must_use]
    pub fn format_24h(self, show_seconds: bool) -> String {
        if show_seconds {
            format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
        } else {
            format!("{:02}:{:02}", self.hour, self.minute)
        }
    }

    /// Formats this time in 12-hour `HH:MM AM/PM` or `HH:MM:SS AM/PM` notation.
    #[must_use]
    pub fn format_12h(self, show_seconds: bool) -> String {
        let suffix = if self.hour >= 12 { "PM" } else { "AM" };
        let h12 = match self.hour % 12 {
            0 => 12,
            h => h,
        };
        if show_seconds {
            format!("{h12:02}:{:02}:{:02} {suffix}", self.minute, self.second)
        } else {
            format!("{h12:02}:{:02} {suffix}", self.minute)
        }
    }
}

/// Keyboard-accessible segmented time picker (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeInput {
    widget_id: WidgetId,
    label: String,
    value: TimeValue,
    segment: TimeFieldSegment,
    show_seconds: bool,
    use_12h: bool,
    disabled: bool,
    focused: bool,
}

impl TimeInput {
    /// Creates a 24-hour [`TimeInput`] initialized to `initial`.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, initial: TimeValue) -> Self {
        Self {
            widget_id,
            label: sanitize_time_label(&label.into()),
            value: TimeValue::new(initial.hour, initial.minute, initial.second),
            segment: TimeFieldSegment::Hour,
            show_seconds: true,
            use_12h: false,
            disabled: false,
            focused: false,
        }
    }

    /// Shows or hides the seconds segment.
    #[must_use]
    pub const fn with_seconds(mut self, show_seconds: bool) -> Self {
        self.show_seconds = show_seconds;
        if !show_seconds && matches!(self.segment, TimeFieldSegment::Second) {
            self.segment = TimeFieldSegment::Minute;
        }
        self
    }

    /// Switches between 24-hour and 12-hour display notation.
    #[must_use]
    pub const fn with_12h(mut self, use_12h: bool) -> Self {
        self.use_12h = use_12h;
        self
    }

    /// Disables keyboard modification when `true`.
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

    /// Returns the current [`TimeValue`].
    #[must_use]
    pub const fn value(&self) -> TimeValue {
        self.value
    }

    /// Returns the active edit segment.
    #[must_use]
    pub const fn active_segment(&self) -> TimeFieldSegment {
        self.segment
    }

    /// Sets the current [`TimeValue`].
    pub fn set_value(&mut self, value: TimeValue) {
        self.value = TimeValue::new(value.hour, value.minute, value.second);
    }

    /// Formats the current time according to `use_12h` and `show_seconds`.
    #[must_use]
    pub fn formatted_value(&self) -> String {
        if self.use_12h {
            self.value.format_12h(self.show_seconds)
        } else {
            self.value.format_24h(self.show_seconds)
        }
    }

    fn format_display_with_focus(&self) -> String {
        let (h, suffix) = if self.use_12h {
            let sfx = if self.value.hour >= 12 { " PM" } else { " AM" };
            let h12 = match self.value.hour % 12 {
                0 => 12,
                x => x,
            };
            (h12, sfx)
        } else {
            (self.value.hour, "")
        };
        let hs = if self.focused && self.segment == TimeFieldSegment::Hour {
            format!("[*{h:02}*]")
        } else {
            format!("{h:02}")
        };
        let ms = if self.focused && self.segment == TimeFieldSegment::Minute {
            format!("[*{:02}*]", self.value.minute)
        } else {
            format!("{:02}", self.value.minute)
        };
        if self.show_seconds {
            let ss = if self.focused && self.segment == TimeFieldSegment::Second {
                format!("[*{:02}*]", self.value.second)
            } else {
                format!("{:02}", self.value.second)
            };
            format!("{hs}:{ms}:{ss}{suffix}")
        } else {
            format!("{hs}:{ms}{suffix}")
        }
    }

    fn step_segment(&mut self, forward: bool) -> bool {
        let prev = self.segment;
        self.segment = match (self.segment, forward, self.show_seconds) {
            (TimeFieldSegment::Hour, true, _) => TimeFieldSegment::Minute,
            (TimeFieldSegment::Minute, true, true) => TimeFieldSegment::Second,
            (TimeFieldSegment::Minute, false, _) => TimeFieldSegment::Hour,
            (TimeFieldSegment::Second, false, _) => TimeFieldSegment::Minute,
            _ => self.segment,
        };
        self.segment != prev
    }

    fn adjust_active(&mut self, delta: i8) {
        let d = i16::from(delta);
        match self.segment {
            TimeFieldSegment::Hour => {
                self.value.hour = (i16::from(self.value.hour) + d).rem_euclid(24) as u8;
            }
            TimeFieldSegment::Minute => {
                self.value.minute = (i16::from(self.value.minute) + d).rem_euclid(60) as u8;
            }
            TimeFieldSegment::Second => {
                self.value.second = (i16::from(self.value.second) + d).rem_euclid(60) as u8;
            }
        }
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
                if self.focused
                    && !self.disabled
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.meta =>
            {
                match key {
                    WidgetKey::Right => {
                        if self.step_segment(true) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Left => {
                        if self.step_segment(false) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Up => {
                        self.adjust_active(1);
                        WidgetAction::Redraw
                    }
                    WidgetKey::Down => {
                        self.adjust_active(-1);
                        WidgetAction::Redraw
                    }
                    WidgetKey::Home => {
                        self.value = TimeValue::new(0, 0, 0);
                        WidgetAction::Redraw
                    }
                    WidgetKey::End => {
                        self.value = TimeValue::new(23, 59, 59);
                        WidgetAction::Redraw
                    }
                    WidgetKey::Enter | WidgetKey::Char(' ') => WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: self.value.total_seconds() as usize,
                    },
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits framed segmented time readout and `Slider` ARIA (`0` Band 2 ops).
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
        let border = if self.focused && !self.disabled {
            tokens.focus_ring
        } else {
            swatches.border
        };

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 1,
            border_argb: border,
        })?;

        let inner_w = bounds.width.saturating_sub(8);
        if inner_w > 0 {
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let th = cell_h.min(bounds.height);
            let ty = bounds
                .y
                .saturating_add(i32::try_from(bounds.height.saturating_sub(th) / 2).unwrap_or(0));
            let fg = if self.disabled {
                tokens.disabled_fg
            } else {
                swatches.fg_primary
            };
            let text = if self.label.is_empty() {
                self.format_display_with_focus()
            } else {
                format!("{}: {}", self.label, self.format_display_with_focus())
            };
            let _ = ctx.push_glyph_slab_text(
                Rect::new(bounds.x.saturating_add(4), ty, inner_w, th),
                cols,
                1,
                fg,
                bg,
                &text,
            )?;
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            if self.disabled {
                flags = flags.with(A11yStateFlags::DISABLED);
            }
            let val = self.formatted_value();
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Slider,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                &val,
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for TimeInput {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Slider
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
