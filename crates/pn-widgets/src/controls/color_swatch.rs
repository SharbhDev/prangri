//! Two-dimensional [`ColorSwatchPicker`] control (`ADR-0010`, `M3B` Batch 7).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction};

/// Hard upper bound on swatches retained inside one [`ColorSwatchPicker`].
pub const MAX_COLOR_SWATCHES: usize = 32;

/// Hard upper bound on UTF-8 bytes retained for one swatch label.
pub const MAX_SWATCH_LABEL_BYTES: usize = 48;

/// Hard upper bound on grid columns in one [`ColorSwatchPicker`].
pub const MAX_SWATCH_COLUMNS: usize = 8;

fn sanitize_swatch_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_SWATCH_LABEL_BYTES {
        let mut end = MAX_SWATCH_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

const fn synthetic_child_id(base: u64, offset: u64) -> u64 {
    if base <= u64::MAX - 9_000_000 {
        base + offset
    } else {
        offset
    }
}

/// One selectable `0xAARRGGBB` swatch entry with non-color hex label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorSwatch {
    pub id: u64,
    pub label: String,
    pub argb: u32,
    pub disabled: bool,
}

impl ColorSwatch {
    /// Creates an enabled sanitized [`ColorSwatch`].
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>, argb: u32) -> Self {
        Self {
            id,
            label: sanitize_swatch_text(&label.into()),
            argb,
            disabled: false,
        }
    }

    /// Marks this swatch disabled so navigation skips it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Formats the RGB channels as uppercase `#RRGGBB`.
    #[must_use]
    pub fn hex_rgb(&self) -> String {
        format!("#{:06X}", self.argb & 0x00FF_FFFF)
    }

    fn format_marker(&self, selected: bool) -> String {
        let hex = self.hex_rgb();
        if self.disabled {
            format!("[-] {hex}")
        } else if selected {
            format!("[*{hex}*]")
        } else {
            hex
        }
    }
}

/// CVD-safe 2D color swatch selector (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorSwatchPicker {
    widget_id: WidgetId,
    label: String,
    swatches: Vec<ColorSwatch>,
    columns: usize,
    active: usize,
    selected: Option<usize>,
    focused: bool,
}

impl ColorSwatchPicker {
    /// Creates a [`ColorSwatchPicker`] capped at `MAX_COLOR_SWATCHES` and `1..=MAX_SWATCH_COLUMNS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut swatches: Vec<ColorSwatch>,
        columns: usize,
    ) -> Self {
        swatches.truncate(MAX_COLOR_SWATCHES);
        for sw in &mut swatches {
            sw.label = sanitize_swatch_text(&sw.label);
        }
        let active = swatches.iter().position(|s| !s.disabled).unwrap_or(0);
        Self {
            widget_id,
            label: sanitize_swatch_text(&label.into()),
            swatches,
            columns: columns.clamp(1, MAX_SWATCH_COLUMNS),
            active,
            selected: None,
            focused: false,
        }
    }

    /// Sets the initially selected swatch index if enabled.
    #[must_use]
    pub fn with_selected(mut self, index: usize) -> Self {
        if self.swatches.get(index).is_some_and(|s| !s.disabled) {
            self.selected = Some(index);
            self.active = index;
        }
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows retained swatches.
    #[must_use]
    pub fn swatches(&self) -> &[ColorSwatch] {
        &self.swatches
    }

    /// Returns the configured column count.
    #[must_use]
    pub const fn columns(&self) -> usize {
        self.columns
    }

    /// Returns the selected swatch index, if any.
    #[must_use]
    pub const fn selected_index(&self) -> Option<usize> {
        self.selected
    }

    /// Returns the active keyboard swatch index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Borrows the selected swatch, if any.
    #[must_use]
    pub fn selected_swatch(&self) -> Option<&ColorSwatch> {
        self.selected.and_then(|i| self.swatches.get(i))
    }

    fn step_enabled(&mut self, start: usize, delta: isize) -> bool {
        let len = self.swatches.len();
        if len == 0 {
            return false;
        }
        let mut idx = start as isize;
        let len_i = len as isize;
        for _ in 0..len {
            idx = (idx + delta).rem_euclid(len_i);
            let candidate = idx as usize;
            if self.swatches.get(candidate).is_some_and(|s| !s.disabled) {
                if candidate == self.active {
                    return false;
                }
                self.active = candidate;
                return true;
            }
        }
        false
    }

    fn jump_edge(&mut self, first: bool) -> bool {
        let target = if first {
            self.swatches.iter().position(|s| !s.disabled)
        } else {
            self.swatches.iter().rposition(|s| !s.disabled)
        };
        let Some(idx) = target else {
            return false;
        };
        if idx == self.active {
            return false;
        }
        self.active = idx;
        true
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
                    && !self.swatches.is_empty()
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.meta =>
            {
                let col_step = self.columns as isize;
                match key {
                    WidgetKey::Right => {
                        if self.step_enabled(self.active, 1) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Left => {
                        if self.step_enabled(self.active, -1) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Down => {
                        if self.step_enabled(self.active, col_step) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Up => {
                        if self.step_enabled(self.active, -col_step) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Home => {
                        if self.jump_edge(true) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::End => {
                        if self.jump_edge(false) {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Enter | WidgetKey::Char(' ') => {
                        if self.swatches.get(self.active).is_some_and(|s| !s.disabled) {
                            self.selected = Some(self.active);
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: self.active,
                            }
                        } else {
                            WidgetAction::None
                        }
                    }
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits 2D swatch cells with color chip + non-color hex tags (`0` Band 2 ops).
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
        let border = if self.focused {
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

        let cols_count = self.columns.max(1) as u32;
        let tile_w = (bounds.width.saturating_sub(4) / cols_count).max(1);
        let tile_h = cell_h.saturating_add(4).max(1);
        let bottom = bounds
            .y
            .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));
        let right = bounds
            .x
            .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX));

        for (idx, sw) in self.swatches.iter().enumerate() {
            let row = (idx / self.columns) as u32;
            let col = (idx % self.columns) as u32;
            let tx = bounds
                .x
                .saturating_add(2)
                .saturating_add(i32::try_from(col.saturating_mul(tile_w)).unwrap_or(i32::MAX));
            let ty = bounds
                .y
                .saturating_add(2)
                .saturating_add(i32::try_from(row.saturating_mul(tile_h)).unwrap_or(i32::MAX));
            let avail_y = bottom.saturating_sub(ty);
            if avail_y <= 0 {
                break;
            }
            let avail_x = right.saturating_sub(tx);
            if avail_x <= 0 {
                continue;
            }
            let w = tile_w.min(avail_x as u32);
            let h = tile_h.min(avail_y as u32);
            let is_sel = self.selected == Some(idx);
            let is_act = self.active == idx && self.focused;
            let cell_border = if is_act {
                tokens.focus_ring
            } else if is_sel {
                swatches.accent
            } else {
                swatches.border
            };
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: Rect::new(tx, ty, w, h),
                color_argb: bg,
                radius_px: 2,
                border_width_px: 1,
                border_argb: cell_border,
            })?;
            let chip_w = 8u32.min(w.saturating_sub(4));
            let chip_h = h.saturating_sub(4);
            if chip_w > 0 && chip_h > 0 {
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(tx.saturating_add(2), ty.saturating_add(2), chip_w, chip_h),
                    color_argb: sw.argb,
                    radius_px: 1,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
            }
            let text_x = tx.saturating_add(i32::try_from(chip_w.saturating_add(4)).unwrap_or(12));
            let text_w = right.saturating_sub(text_x).max(0).min(w as i32) as u32;
            let inner_w = text_w.saturating_sub(2);
            if inner_w > 0 && h > 0 {
                let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                let th = cell_h.min(h);
                let fg = if sw.disabled {
                    tokens.disabled_fg
                } else {
                    swatches.fg_primary
                };
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(text_x, ty.saturating_add(2), inner_w, th),
                    cols,
                    1,
                    fg,
                    bg,
                    &sw.format_marker(is_sel),
                )?;
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let val = self
                .selected_swatch()
                .map_or_else(String::new, ColorSwatch::hex_rgb);
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::ListBox,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                &val,
                "",
            );
            for (idx, sw) in self.swatches.iter().enumerate() {
                let mut sflags = A11yStateFlags::default();
                if sw.disabled {
                    sflags = sflags.with(A11yStateFlags::DISABLED);
                }
                if self.selected == Some(idx) {
                    sflags = sflags.with(A11yStateFlags::SELECTED);
                }
                if self.active == idx && self.focused {
                    sflags = sflags.with(A11yStateFlags::FOCUSED);
                }
                let _ = aria.push_node(
                    synthetic_child_id(self.widget_id.0, 1 + idx as u64),
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    bounds,
                    sflags,
                    A11yLivePoliteness::Off,
                    &sw.label,
                    &sw.hex_rgb(),
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for ColorSwatchPicker {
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
