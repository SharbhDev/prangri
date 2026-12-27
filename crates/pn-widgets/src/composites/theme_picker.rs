//! Audited [`ThemeCvdPicker`] selecting strictly from `pn_sbc::ALL_THEMES` (`M3B`).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};
use pn_sbc::{ALL_THEMES, SbcThemeId, component_tokens, theme_swatches};

use crate::ThemePolarityMode;
use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on UTF-8 bytes retained for the picker label.
const MAX_PICKER_LABEL_BYTES: usize = 256;

fn sanitize_picker_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_PICKER_LABEL_BYTES {
        let mut end = MAX_PICKER_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

fn index_of_theme(theme: SbcThemeId) -> usize {
    ALL_THEMES.iter().position(|&t| t == theme).unwrap_or(0)
}

/// Presets-only theme and CVD-safe selector backed by the `24` `G13`-audited themes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeCvdPicker {
    widget_id: WidgetId,
    label: String,
    selected_index: usize,
    polarity: ThemePolarityMode,
    cvd_safe: bool,
    focused: bool,
}

impl ThemeCvdPicker {
    /// Creates a [`ThemeCvdPicker`] initialized to `(initial_theme, cvd_safe)` with `System` polarity.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        initial_theme: SbcThemeId,
        cvd_safe: bool,
    ) -> Self {
        Self {
            widget_id,
            label: sanitize_picker_text(&label.into()),
            selected_index: index_of_theme(initial_theme),
            polarity: crate::CANONICAL_WIDGET_DEFAULTS.theme_mode,
            cvd_safe,
            focused: false,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns the sanitized label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns the currently selected index inside `ALL_THEMES`.
    #[must_use]
    pub const fn selected_index(&self) -> usize {
        self.selected_index
    }

    /// Returns the currently selected [`SbcThemeId`].
    #[must_use]
    pub const fn selected_theme(&self) -> SbcThemeId {
        ALL_THEMES[self.selected_index]
    }

    /// Returns the active [`ThemePolarityMode`] (`System` by default).
    #[must_use]
    pub const fn polarity(&self) -> ThemePolarityMode {
        self.polarity
    }

    /// Sets the active [`ThemePolarityMode`].
    pub fn set_polarity(&mut self, polarity: ThemePolarityMode) {
        self.polarity = polarity;
    }

    /// Cycles [`ThemePolarityMode`] (`System -> Light -> Dark -> System`).
    pub fn cycle_polarity(&mut self) -> WidgetAction {
        self.polarity = self.polarity.cycle();
        WidgetAction::Redraw
    }

    /// Resolves the active theme family to light or dark polarity (`System` follows the OS).
    #[must_use]
    pub const fn resolve_theme_for_os_light(&self, os_prefers_light: bool) -> SbcThemeId {
        let pair_base = self.selected_index & !1;
        if self.polarity.resolve_prefers_light(os_prefers_light) {
            ALL_THEMES[pair_base + 1]
        } else {
            ALL_THEMES[pair_base]
        }
    }

    /// Reports whether CVD-safe token selection is enabled.
    #[must_use]
    pub const fn cvd_safe(&self) -> bool {
        self.cvd_safe
    }

    /// Reports whether this picker owns keyboard focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Selects a theme preset from `ALL_THEMES`.
    pub fn set_theme(&mut self, theme: SbcThemeId) {
        self.selected_index = index_of_theme(theme);
    }

    /// Sets CVD-safe mode.
    pub fn set_cvd_safe(&mut self, cvd_safe: bool) {
        self.cvd_safe = cvd_safe;
    }

    /// Toggles CVD-safe mode and emits `WidgetAction::Redraw`.
    pub fn toggle_cvd_safe(&mut self) -> WidgetAction {
        self.cvd_safe = !self.cvd_safe;
        WidgetAction::Redraw
    }

    /// Updates focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Handles normalized keyboard and focus events.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> WidgetAction {
        if let WidgetEvent::FocusChanged { focused } = event {
            let now_focused = *focused == Some(self.widget_id);
            let changed = self.focused != now_focused;
            self.focused = now_focused;
            return if changed {
                WidgetAction::Redraw
            } else {
                WidgetAction::None
            };
        }
        if !self.focused {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        let len = ALL_THEMES.len();
        match key {
            WidgetKey::Down | WidgetKey::Right => {
                self.selected_index = (self.selected_index + 1) % len;
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: self.selected_index,
                }
            }
            WidgetKey::Up | WidgetKey::Left => {
                self.selected_index = (self.selected_index + len - 1) % len;
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: self.selected_index,
                }
            }
            WidgetKey::Home => {
                self.selected_index = 0;
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: 0,
                }
            }
            WidgetKey::End => {
                self.selected_index = len - 1;
                WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: self.selected_index,
                }
            }
            WidgetKey::Char('c')
            | WidgetKey::Char('C')
            | WidgetKey::Char(' ')
            | WidgetKey::Enter => self.toggle_cvd_safe(),
            _ => WidgetAction::None,
        }
    }

    /// Emits theme header, 4-swatch preview strip, hit entry, and ARIA nodes (`0` Band 2 ops).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let render = *ctx.render();
        let active_tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let theme = self.selected_theme();
        let swatches = theme_swatches(theme);
        let preview_tokens = component_tokens(theme, self.cvd_safe);

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;
        if self.focused {
            let y1 = bounds
                .y
                .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
            let x1 = bounds
                .x
                .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX));
            ctx.push_chrome_op(DisplayOp::HairlineRule {
                x0: bounds.x,
                y0: y1,
                x1,
                y1,
                color_argb: active_tokens.focus_ring,
            })?;
        }

        let mode_tag = if theme.is_high_contrast() {
            "HC"
        } else if theme.slug().ends_with("light") {
            "LIGHT"
        } else {
            "DARK"
        };
        let cvd_tag = if self.cvd_safe { "CVD:ON" } else { "CVD:OFF" };
        let header = format!("Theme: {} [{mode_tag}] [{cvd_tag}]", theme.slug());
        let inner_w = bounds.width.saturating_sub(4);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
        let header_h = cell_h.min(bounds.height);
        let _ = ctx.push_glyph_slab_text(
            Rect::new(bounds.x.saturating_add(2), bounds.y, inner_w, header_h),
            cols,
            1,
            active_tokens.focus_ring,
            bg,
            &header,
        )?;

        let swatch_y = bounds
            .y
            .saturating_add(i32::try_from(header_h.saturating_add(2)).unwrap_or(i32::MAX));
        let swatch_h = bounds
            .height
            .saturating_sub(header_h.saturating_add(2))
            .min(cell_h);
        if swatch_h > 0 {
            let colors = [
                swatches.bg_canvas,
                swatches.fg_primary,
                preview_tokens.focus_ring,
                preview_tokens.status_pass,
            ];
            let tile_w = (inner_w / 4).max(4);
            for (idx, color_argb) in colors.into_iter().enumerate() {
                let x = bounds.x.saturating_add(2).saturating_add(
                    i32::try_from(u32::try_from(idx).unwrap_or(0).saturating_mul(tile_w))
                        .unwrap_or(i32::MAX),
                );
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(x, swatch_y, tile_w.saturating_sub(2), swatch_h),
                    color_argb,
                    radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut cflags = A11yStateFlags::default();
            if self.focused {
                cflags = cflags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::ListBox,
                bounds,
                cflags,
                A11yLivePoliteness::Off,
                &self.label,
                theme.slug(),
                "",
            );
            let opt_id = self.widget_id.0.saturating_add(0x20_0000);
            let _ = aria.push_node(
                opt_id,
                Some(self.widget_id.0),
                A11yRole::Option,
                Rect::new(bounds.x, bounds.y, bounds.width, header_h),
                A11yStateFlags::default().with(A11yStateFlags::SELECTED),
                A11yLivePoliteness::Off,
                theme.slug(),
                mode_tag,
                "",
            );
            let btn_id = self.widget_id.0.saturating_add(0x20_0001);
            let mut bflags = A11yStateFlags::default();
            if self.cvd_safe {
                bflags = bflags.with(A11yStateFlags::PRESSED);
            }
            let _ = aria.push_node(
                btn_id,
                Some(self.widget_id.0),
                A11yRole::Button,
                Rect::new(bounds.x, swatch_y, bounds.width, swatch_h.max(1)),
                bflags,
                A11yLivePoliteness::Off,
                "CVD-safe palette",
                cvd_tag,
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for ThemeCvdPicker {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_picker_defaults_to_system_polarity_and_resolves_pair() {
        let mut picker = ThemeCvdPicker::new(WidgetId(7), "Theme", SbcThemeId::PrangriDark, false);
        assert_eq!(picker.polarity(), ThemePolarityMode::System);
        assert_eq!(
            picker.resolve_theme_for_os_light(true),
            SbcThemeId::PrangriLight
        );
        assert_eq!(
            picker.resolve_theme_for_os_light(false),
            SbcThemeId::PrangriDark
        );
        assert_eq!(picker.cycle_polarity(), WidgetAction::Redraw);
        assert_eq!(picker.polarity(), ThemePolarityMode::Light);
        assert_eq!(
            picker.resolve_theme_for_os_light(false),
            SbcThemeId::PrangriLight
        );
        assert_eq!(picker.cycle_polarity(), WidgetAction::Redraw);
        assert_eq!(picker.polarity(), ThemePolarityMode::Dark);
        assert_eq!(
            picker.resolve_theme_for_os_light(true),
            SbcThemeId::PrangriDark
        );
        assert_eq!(picker.cycle_polarity(), WidgetAction::Redraw);
        assert_eq!(picker.polarity(), ThemePolarityMode::System);
    }
}
