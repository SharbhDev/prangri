//! Composable [`SearchFilterBar`] composite (`ADR-0010`, `M3B` Batch 6).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp,
    PointerButton, Rect, RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12,
    strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, TextEditOutcome, TextEditPrimitive, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for a search query.
pub const MAX_SEARCH_QUERY_BYTES: usize = 256;

/// Hard upper bound on UTF-8 bytes retained for search labels and placeholders.
pub const MAX_SEARCH_PLACEHOLDER_BYTES: usize = 128;

fn sanitize_bounded(raw: &str, max_bytes: usize) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > max_bytes {
        let mut end = max_bytes;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

const fn synthetic_child_id(base: u64, offset: u64) -> u64 {
    if base <= u64::MAX - 6_000_000 {
        base + offset
    } else {
        offset
    }
}

/// Search query bar with case/word toggles and match stepping (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchFilterBar {
    widget_id: WidgetId,
    label: String,
    placeholder: String,
    edit: TextEditPrimitive,
    case_sensitive: bool,
    whole_word: bool,
    match_index: u32,
    match_count: u32,
    disabled: bool,
    focused: bool,
    dismissed: bool,
}

impl SearchFilterBar {
    /// Creates an empty [`SearchFilterBar`].
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        placeholder: impl Into<String>,
    ) -> Self {
        Self {
            widget_id,
            label: sanitize_bounded(&label.into(), MAX_SEARCH_PLACEHOLDER_BYTES),
            placeholder: sanitize_bounded(&placeholder.into(), MAX_SEARCH_PLACEHOLDER_BYTES),
            edit: TextEditPrimitive::new(MAX_SEARCH_QUERY_BYTES),
            case_sensitive: false,
            whole_word: false,
            match_index: 0,
            match_count: 0,
            disabled: false,
            focused: false,
            dismissed: false,
        }
    }

    /// Pre-populates a sanitized initial query.
    #[must_use]
    pub fn with_query(mut self, query: impl Into<String>) -> Self {
        let raw = query.into();
        let cleaned = sanitize_bounded(&raw, MAX_SEARCH_QUERY_BYTES);
        self.edit.clear();
        let _ = self.edit.paste(&cleaned);
        self
    }

    /// Sets initial case-sensitivity toggle state.
    #[must_use]
    pub const fn with_case_sensitive(mut self, case_sensitive: bool) -> Self {
        self.case_sensitive = case_sensitive;
        self
    }

    /// Sets initial whole-word toggle state.
    #[must_use]
    pub const fn with_whole_word(mut self, whole_word: bool) -> Self {
        self.whole_word = whole_word;
        self
    }

    /// Sets initial match index (`1..=count` when `count > 0`) and count.
    #[must_use]
    pub const fn with_matches(mut self, index: u32, count: u32) -> Self {
        self.match_count = count;
        self.match_index = if count == 0 {
            0
        } else if index == 0 {
            1
        } else if index > count {
            count
        } else {
            index
        };
        self
    }

    /// Disables editing and toggles when `true`.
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

    /// Borrows the current search query.
    #[must_use]
    pub fn query(&self) -> &str {
        self.edit.text()
    }

    /// Reports whether case-sensitive matching is enabled.
    #[must_use]
    pub const fn case_sensitive(&self) -> bool {
        self.case_sensitive
    }

    /// Reports whether whole-word matching is enabled.
    #[must_use]
    pub const fn whole_word(&self) -> bool {
        self.whole_word
    }

    /// Returns the current 1-based match index (`0` when `match_count == 0`).
    #[must_use]
    pub const fn match_index(&self) -> u32 {
        self.match_index
    }

    /// Returns the total reported match count.
    #[must_use]
    pub const fn match_count(&self) -> u32 {
        self.match_count
    }

    /// Reports whether Escape dismissed the bar when empty.
    #[must_use]
    pub const fn is_dismissed(&self) -> bool {
        self.dismissed
    }

    /// Reports whether the bar is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Reports whether the bar holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Updates the reported match index and count.
    pub fn set_matches(&mut self, index: u32, count: u32) {
        self.match_count = count;
        self.match_index = if count == 0 { 0 } else { index.clamp(1, count) };
    }

    /// Advances to the next match wrapping around `1..=match_count`.
    pub fn next_match(&mut self) -> u32 {
        if self.match_count == 0 {
            self.match_index = 0;
            return 0;
        }
        self.match_index = if self.match_index >= self.match_count || self.match_index == 0 {
            1
        } else {
            self.match_index + 1
        };
        self.match_index
    }

    /// Moves to the previous match wrapping around `1..=match_count`.
    pub fn prev_match(&mut self) -> u32 {
        if self.match_count == 0 {
            self.match_index = 0;
            return 0;
        }
        self.match_index = if self.match_index <= 1 {
            self.match_count
        } else {
            self.match_index - 1
        };
        self.match_index
    }

    /// Flips case-sensitivity matching.
    pub fn toggle_case_sensitive(&mut self) {
        self.case_sensitive = !self.case_sensitive;
    }

    /// Flips whole-word matching.
    pub fn toggle_whole_word(&mut self) {
        self.whole_word = !self.whole_word;
    }

    /// Clears the query and resets match counts.
    pub fn clear(&mut self) {
        self.edit.clear();
        self.match_index = 0;
        self.match_count = 0;
        self.dismissed = false;
    }

    fn control_strip_rects(bounds: Rect) -> Option<[Rect; 4]> {
        // Right-aligned pills: [Aa] [W] [<] [>] (34 + 28 + 20 + 20 = 102 px + padding).
        if bounds.width < 150 || bounds.height == 0 {
            return None;
        }
        let right = bounds
            .x
            .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX))
            .saturating_sub(3);
        let next_r = Rect::new(right.saturating_sub(20), bounds.y, 20, bounds.height);
        let prev_r = Rect::new(next_r.x.saturating_sub(22), bounds.y, 20, bounds.height);
        let word_r = Rect::new(prev_r.x.saturating_sub(30), bounds.y, 28, bounds.height);
        let case_r = Rect::new(word_r.x.saturating_sub(36), bounds.y, 34, bounds.height);
        Some([case_r, word_r, prev_r, next_r])
    }

    /// Handles normalized keyboard, pointer, and focus events.
    pub fn handle_event(&mut self, event: &WidgetEvent, bounds: Rect) -> WidgetAction {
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
            WidgetEvent::PointerDown {
                x,
                y,
                button: PointerButton::Primary,
                ..
            } if !self.disabled && bounds.contains(*x, *y) => {
                if let Some([case_r, word_r, prev_r, next_r]) = Self::control_strip_rects(bounds) {
                    if case_r.contains(*x, *y) {
                        self.toggle_case_sensitive();
                        return WidgetAction::Redraw;
                    }
                    if word_r.contains(*x, *y) {
                        self.toggle_whole_word();
                        return WidgetAction::Redraw;
                    }
                    if prev_r.contains(*x, *y) {
                        let idx = self.prev_match();
                        return WidgetAction::Activated {
                            widget_id: self.widget_id,
                            item_index: idx as usize,
                        };
                    }
                    if next_r.contains(*x, *y) {
                        let idx = self.next_match();
                        return WidgetAction::Activated {
                            widget_id: self.widget_id,
                            item_index: idx as usize,
                        };
                    }
                }
                WidgetAction::None
            }
            WidgetEvent::Key { key, modifiers, .. } if self.focused && !self.disabled => {
                if modifiers.ctrl && !modifiers.alt && !modifiers.meta {
                    return match key {
                        WidgetKey::Ctrl(b'i') | WidgetKey::Ctrl(b'I') => {
                            self.toggle_case_sensitive();
                            WidgetAction::Redraw
                        }
                        WidgetKey::Ctrl(b'w') | WidgetKey::Ctrl(b'W') => {
                            self.toggle_whole_word();
                            WidgetAction::Redraw
                        }
                        _ => WidgetAction::None,
                    };
                }
                if modifiers.alt || modifiers.meta {
                    return WidgetAction::None;
                }
                match key {
                    WidgetKey::Char(ch) => {
                        let outcome = self.edit.insert_char(*ch);
                        if matches!(outcome, TextEditOutcome::Updated { .. }) {
                            self.dismissed = false;
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Backspace => match self.edit.backspace() {
                        TextEditOutcome::Updated { .. } => WidgetAction::Redraw,
                        _ => WidgetAction::None,
                    },
                    WidgetKey::Enter | WidgetKey::Down => {
                        let idx = self.next_match();
                        WidgetAction::Activated {
                            widget_id: self.widget_id,
                            item_index: idx as usize,
                        }
                    }
                    WidgetKey::Up => {
                        let idx = self.prev_match();
                        WidgetAction::Activated {
                            widget_id: self.widget_id,
                            item_index: idx as usize,
                        }
                    }
                    WidgetKey::Escape => {
                        if !self.edit.text().is_empty() {
                            self.clear();
                            WidgetAction::Redraw
                        } else {
                            self.dismissed = true;
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: 0,
                            }
                        }
                    }
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits framed search bar, toggles, match counter, and `Region`/`TextInput`/`Status` ARIA.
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

        let controls = Self::control_strip_rects(bounds);
        let query_right = controls.map_or(
            bounds
                .x
                .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX))
                .saturating_sub(4),
            |[case_r, ..]| case_r.x.saturating_sub(4),
        );
        let query_x = bounds.x.saturating_add(4);
        let query_w = query_right.saturating_sub(query_x).max(0) as u32;
        let th = cell_h.min(bounds.height);
        let ty = bounds
            .y
            .saturating_add(i32::try_from(bounds.height.saturating_sub(th) / 2).unwrap_or(0));

        let counter = format!("{}/{}", self.match_index, self.match_count);
        let counter_w = if query_w >= 80 {
            ((counter.len() as u32).saturating_mul(cell_w)).min(query_w / 3)
        } else {
            0
        };
        let input_w = query_w.saturating_sub(counter_w);
        if input_w > 0 && th > 0 {
            let cols = (input_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let (display_text, fg) = if self.edit.text().is_empty() {
                (self.placeholder.as_str(), tokens.disabled_fg)
            } else if self.disabled {
                (self.edit.text(), tokens.disabled_fg)
            } else {
                (self.edit.text(), swatches.fg_primary)
            };
            let _ = ctx.push_glyph_slab_text(
                Rect::new(query_x, ty, input_w, th),
                cols,
                1,
                fg,
                bg,
                display_text,
            )?;
        }
        if counter_w > 0 && th > 0 {
            let cols = (counter_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let cx = query_x.saturating_add(i32::try_from(input_w).unwrap_or(i32::MAX));
            let _ = ctx.push_glyph_slab_text(
                Rect::new(cx, ty, counter_w, th),
                cols,
                1,
                tokens.disabled_fg,
                bg,
                &counter,
            )?;
        }

        if let Some([case_r, word_r, prev_r, next_r]) = controls {
            let pills = [
                (
                    case_r,
                    if self.case_sensitive { "[Aa]" } else { "[aa]" },
                    self.case_sensitive,
                ),
                (
                    word_r,
                    if self.whole_word { "[W]" } else { "[w]" },
                    self.whole_word,
                ),
                (prev_r, "<", false),
                (next_r, ">", false),
            ];
            for (rect, text, active) in pills {
                let pbg = if active {
                    swatches.accent
                } else {
                    swatches.bg_recessed
                };
                let pfg = if self.disabled {
                    tokens.disabled_fg
                } else if active {
                    bg
                } else {
                    swatches.fg_primary
                };
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect,
                    color_argb: pbg,
                    radius_px: 2,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
                let iw = rect.width.saturating_sub(2);
                if iw > 0 && th > 0 {
                    let cols = (iw / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(rect.x.saturating_add(1), ty, iw, th),
                        cols,
                        1,
                        pfg,
                        pbg,
                        text,
                    )?;
                }
            }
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
            let _ = aria.push_node(
                synthetic_child_id(self.widget_id.0, 1),
                Some(self.widget_id.0),
                A11yRole::TextInput,
                Rect::new(query_x, bounds.y, input_w, bounds.height),
                flags,
                A11yLivePoliteness::Off,
                &self.placeholder,
                self.edit.text(),
                "",
            );
            let status_text = format!("{} of {} matches", self.match_index, self.match_count);
            let _ = aria.push_node(
                synthetic_child_id(self.widget_id.0, 2),
                Some(self.widget_id.0),
                A11yRole::Status,
                bounds,
                A11yStateFlags::default(),
                A11yLivePoliteness::Polite,
                &status_text,
                &counter,
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for SearchFilterBar {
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
