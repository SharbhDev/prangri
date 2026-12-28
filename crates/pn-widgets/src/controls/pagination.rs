//! Compact responsive [`PaginationBar`] control (`ADR-0010`, `M3B` Batch 4).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, WidgetAction, synthetic_aria_child_id};

/// Hard upper bound on UTF-8 bytes retained for pagination labels.
pub const MAX_PAGINATION_LABEL_BYTES: usize = 128;

/// Hard upper bound on total page count.
pub const MAX_PAGINATION_PAGES: u32 = 1_000_000;

fn sanitize_pagination_label(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_PAGINATION_LABEL_BYTES {
        let mut end = MAX_PAGINATION_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Deterministic keyboard-navigable pagination bar (`0` Band 2 ops, `0 Hz` idle).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaginationBar {
    widget_id: WidgetId,
    label: String,
    current_page: u32,
    total_pages: u32,
    focused: bool,
}

impl PaginationBar {
    /// Creates a [`PaginationBar`] clamped to `1..=MAX_PAGINATION_PAGES`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        current_page: u32,
        total_pages: u32,
    ) -> Self {
        let total = total_pages.clamp(1, MAX_PAGINATION_PAGES);
        Self {
            widget_id,
            label: sanitize_pagination_label(&label.into()),
            current_page: current_page.clamp(1, total),
            total_pages: total,
            focused: false,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns the clamped current page (`1..=total_pages`).
    #[must_use]
    pub const fn current_page(&self) -> u32 {
        self.current_page
    }

    /// Returns the clamped total page count (`1..=MAX_PAGINATION_PAGES`).
    #[must_use]
    pub const fn total_pages(&self) -> u32 {
        self.total_pages
    }

    /// Updates `current_page` clamped to `1..=total_pages`.
    pub fn set_page(&mut self, page: u32) {
        self.current_page = page.clamp(1, self.total_pages);
    }

    /// Updates `total_pages` and reclamps `current_page`.
    pub fn set_total_pages(&mut self, total_pages: u32) {
        self.total_pages = total_pages.clamp(1, MAX_PAGINATION_PAGES);
        self.current_page = self.current_page.clamp(1, self.total_pages);
    }

    /// Formats a responsive pagination string fitting compact or wide widths.
    #[must_use]
    pub fn format_bar(&self, max_chars: usize) -> String {
        if max_chars < 28 {
            return format!("[<] {}/{} [>]", self.current_page, self.total_pages);
        }
        let mut parts = Vec::with_capacity(7);
        parts.push("[Prev]".to_owned());
        let start = self.current_page.saturating_sub(1).max(1);
        let end = self.current_page.saturating_add(1).min(self.total_pages);
        if start > 1 {
            parts.push("1".to_owned());
            if start > 2 {
                parts.push("...".to_owned());
            }
        }
        for page in start..=end {
            if page == self.current_page {
                parts.push(format!("[{page}]"));
            } else {
                parts.push(page.to_string());
            }
        }
        if end < self.total_pages {
            if end.saturating_add(1) < self.total_pages {
                parts.push("...".to_owned());
            }
            parts.push(self.total_pages.to_string());
        }
        parts.push("[Next]".to_owned());
        parts.join(" ")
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
        let prev = self.current_page;
        match key {
            WidgetKey::Left => self.set_page(self.current_page.saturating_sub(1)),
            WidgetKey::Right => self.set_page(self.current_page.saturating_add(1)),
            WidgetKey::PageDown => self.set_page(self.current_page.saturating_sub(5)),
            WidgetKey::PageUp => self.set_page(self.current_page.saturating_add(5)),
            WidgetKey::Home => self.set_page(1),
            WidgetKey::End => self.set_page(self.total_pages),
            WidgetKey::Enter | WidgetKey::Char(' ') => {
                return WidgetAction::Activated {
                    widget_id: self.widget_id,
                    item_index: self.current_page as usize,
                };
            }
            _ => return WidgetAction::None,
        }
        if self.current_page != prev {
            WidgetAction::Redraw
        } else {
            WidgetAction::None
        }
    }

    /// Emits responsive pagination bar, hit entry, and `Region` + `Button` ARIA (`0` Band 2).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let fg = if self.focused {
            tokens.focus_ring
        } else {
            tokens.status_info
        };

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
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
                color_argb: tokens.focus_ring,
            })?;
        }

        let inner_w = bounds.width.saturating_sub(4);
        if inner_w > 0 {
            let cols_u32 = (inner_w / cell_w).max(1).min(u32::from(u16::MAX));
            let text = self.format_bar(cols_u32 as usize);
            let pad_y = bounds.height.saturating_sub(cell_h) / 2;
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    bounds.x.saturating_add(2),
                    bounds
                        .y
                        .saturating_add(i32::try_from(pad_y).unwrap_or(i32::MAX)),
                    inner_w,
                    cell_h.min(bounds.height),
                ),
                cols_u32 as u16,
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
            let val_text = format!("{}/{}", self.current_page, self.total_pages);
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Region,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                &val_text,
                "",
            );
            let prev_id = synthetic_aria_child_id(self.widget_id.0, 1);
            let next_id = synthetic_aria_child_id(self.widget_id.0, 2);
            let half_w = bounds.width / 2;
            let prev_flags = if self.current_page <= 1 {
                A11yStateFlags::default().with(A11yStateFlags::DISABLED)
            } else {
                A11yStateFlags::default()
            };
            let next_flags = if self.current_page >= self.total_pages {
                A11yStateFlags::default().with(A11yStateFlags::DISABLED)
            } else {
                A11yStateFlags::default()
            };
            let _ = aria.push_node(
                prev_id,
                Some(self.widget_id.0),
                A11yRole::Button,
                Rect::new(bounds.x, bounds.y, half_w.max(1), bounds.height),
                prev_flags,
                A11yLivePoliteness::Off,
                "Prev",
                "",
                "",
            );
            let _ = aria.push_node(
                next_id,
                Some(self.widget_id.0),
                A11yRole::Button,
                Rect::new(
                    bounds
                        .x
                        .saturating_add(i32::try_from(half_w).unwrap_or(i32::MAX)),
                    bounds.y,
                    bounds.width.saturating_sub(half_w).max(1),
                    bounds.height,
                ),
                next_flags,
                A11yLivePoliteness::Off,
                "Next",
                "",
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for PaginationBar {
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
