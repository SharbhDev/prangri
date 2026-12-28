//! Keyboard shortcut [`HotkeyRecorder`] control (`ADR-0010`, `M3B` Batch 8).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, is_unsafe_ui_char, scrub_k_inv_12,
    strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for hotkey labels and key names.
pub const MAX_HOTKEY_LABEL_BYTES: usize = 64;

fn sanitize_hotkey_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_HOTKEY_LABEL_BYTES {
        let mut end = MAX_HOTKEY_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Recorded modifier + key chord.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyBinding {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
    pub key_label: String,
}

impl KeyBinding {
    /// Creates a sanitized [`KeyBinding`].
    #[must_use]
    pub fn new(
        ctrl: bool,
        alt: bool,
        shift: bool,
        meta: bool,
        key_label: impl Into<String>,
    ) -> Self {
        Self {
            ctrl,
            alt,
            shift,
            meta,
            key_label: sanitize_hotkey_text(&key_label.into()),
        }
    }

    /// Formats the binding chord such as `"Ctrl+Shift+P"`.
    #[must_use]
    pub fn format_chord(&self) -> String {
        let mut parts = Vec::with_capacity(5);
        if self.ctrl {
            parts.push("Ctrl".to_owned());
        }
        if self.alt {
            parts.push("Alt".to_owned());
        }
        if self.shift {
            parts.push("Shift".to_owned());
        }
        if self.meta {
            parts.push("Meta".to_owned());
        }
        parts.push(self.key_label.clone());
        parts.join("+")
    }
}

fn widget_key_label(key: WidgetKey) -> Option<String> {
    match key {
        WidgetKey::Char(' ') => Some("Space".to_owned()),
        WidgetKey::Char(ch) if !ch.is_control() && !is_unsafe_ui_char(ch) => {
            Some(ch.to_ascii_uppercase().to_string())
        }
        WidgetKey::Char(_) => None,
        WidgetKey::Ctrl(b) if b.is_ascii_graphic() => {
            Some((b as char).to_ascii_uppercase().to_string())
        }
        WidgetKey::Ctrl(_) => None,
        WidgetKey::Enter => Some("Enter".to_owned()),
        WidgetKey::Backspace => Some("Backspace".to_owned()),
        WidgetKey::Up => Some("Up".to_owned()),
        WidgetKey::Down => Some("Down".to_owned()),
        WidgetKey::Left => Some("Left".to_owned()),
        WidgetKey::Right => Some("Right".to_owned()),
        WidgetKey::Home => Some("Home".to_owned()),
        WidgetKey::End => Some("End".to_owned()),
        WidgetKey::PageUp => Some("PageUp".to_owned()),
        WidgetKey::PageDown => Some("PageDown".to_owned()),
        WidgetKey::F6 => Some("F6".to_owned()),
        WidgetKey::Escape | WidgetKey::Tab | WidgetKey::BackTab => None,
    }
}

/// Interactive keybinding capture widget (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HotkeyRecorder {
    widget_id: WidgetId,
    label: String,
    binding: Option<KeyBinding>,
    recording: bool,
    allow_clear: bool,
    disabled: bool,
    focused: bool,
}

impl HotkeyRecorder {
    /// Creates a [`HotkeyRecorder`] with an optional initial binding.
    #[must_use]
    pub fn new(widget_id: WidgetId, label: impl Into<String>, binding: Option<KeyBinding>) -> Self {
        Self {
            widget_id,
            label: sanitize_hotkey_text(&label.into()),
            binding: binding.map(|mut b| {
                b.key_label = sanitize_hotkey_text(&b.key_label);
                b
            }),
            recording: false,
            allow_clear: true,
            disabled: false,
            focused: false,
        }
    }

    /// Controls whether `Backspace` clears the recorded binding while idle.
    #[must_use]
    pub const fn with_allow_clear(mut self, allow_clear: bool) -> Self {
        self.allow_clear = allow_clear;
        self
    }

    /// Disables recording and clearing when `true`.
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

    /// Borrows the current recorded binding, if any.
    #[must_use]
    pub const fn binding(&self) -> Option<&KeyBinding> {
        self.binding.as_ref()
    }

    /// Reports whether the recorder is capturing the next chord.
    #[must_use]
    pub const fn is_recording(&self) -> bool {
        self.recording
    }

    /// Enters chord capture mode when enabled.
    pub fn start_recording(&mut self) {
        if !self.disabled {
            self.recording = true;
        }
    }

    /// Exits chord capture mode without modifying `binding`.
    pub fn cancel_recording(&mut self) {
        self.recording = false;
    }

    /// Clears the stored binding and exits recording mode.
    pub fn clear(&mut self) {
        self.binding = None;
        self.recording = false;
    }

    /// Formats the visible chord text or status marker.
    #[must_use]
    pub fn formatted_display(&self) -> String {
        if self.recording {
            "[Press key...]".to_owned()
        } else if let Some(b) = &self.binding {
            b.format_chord()
        } else {
            "[Unbound]".to_owned()
        }
    }

    /// Handles normalized keyboard and focus events.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        match event {
            WidgetEvent::FocusChanged { focused } => {
                let now_focused = *focused == Some(self.widget_id);
                let had_rec = self.recording;
                if !now_focused {
                    self.recording = false;
                }
                let changed = self.focused != now_focused || had_rec;
                self.focused = now_focused;
                if changed {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetEvent::Key { key, modifiers, .. } if self.focused && !self.disabled => {
                if self.recording {
                    if matches!(key, WidgetKey::Escape) {
                        self.recording = false;
                        return WidgetAction::Redraw;
                    }
                    let Some(key_name) = widget_key_label(*key) else {
                        return WidgetAction::None;
                    };
                    let ctrl = modifiers.ctrl || matches!(key, WidgetKey::Ctrl(_));
                    self.binding = Some(KeyBinding::new(
                        ctrl,
                        modifiers.alt,
                        modifiers.shift,
                        modifiers.meta,
                        key_name,
                    ));
                    self.recording = false;
                    return WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: 1,
                    };
                }
                if !modifiers.ctrl && !modifiers.alt && !modifiers.meta {
                    match key {
                        WidgetKey::Enter | WidgetKey::Char(' ') => {
                            self.recording = true;
                            WidgetAction::Redraw
                        }
                        WidgetKey::Backspace if self.allow_clear && self.binding.is_some() => {
                            self.binding = None;
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: 0,
                            }
                        }
                        _ => WidgetAction::None,
                    }
                } else {
                    WidgetAction::None
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits framed hotkey display and `TextInput` ARIA (`0` Band 2 ops).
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
        let border = if self.recording {
            swatches.accent
        } else if self.focused && !self.disabled {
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
            } else if self.recording {
                swatches.accent
            } else {
                swatches.fg_primary
            };
            let display = self.formatted_display();
            let text = if self.label.is_empty() {
                display
            } else {
                format!("{}: {display}", self.label)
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
            let val = self.formatted_display();
            let desc = if self.recording {
                "Recording shortcut"
            } else {
                ""
            };
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::TextInput,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                &val,
                desc,
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for HotkeyRecorder {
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
