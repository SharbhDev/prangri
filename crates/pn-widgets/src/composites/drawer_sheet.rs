//! Edge-docked Band-1 [`DrawerSheet`] composite (`ADR-0010`, `M3B` Batch 7).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp,
    PointerButton, Rect, RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12,
    strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, SurfaceMetrics, VirtualViewport, WidgetAction};

/// Hard upper bound on lines retained inside one [`DrawerSheet`].
pub const MAX_DRAWER_LINES: usize = 256;

/// Hard upper bound on UTF-8 bytes retained for drawer title, CTA, and lines.
pub const MAX_DRAWER_TEXT_BYTES: usize = 256;

fn sanitize_drawer_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_DRAWER_TEXT_BYTES {
        let mut end = MAX_DRAWER_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

const fn synthetic_child_id(base: u64, offset: u64) -> u64 {
    if base <= u64::MAX - 10_000_000 {
        base + offset
    } else {
        offset
    }
}

/// Edge where [`DrawerSheet`] docks inside its container bounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrawerEdge {
    Left,
    #[default]
    Right,
    Bottom,
}

/// Non-modal edge-docked drawer suppressed whenever Band 2 safety seal is active.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerSheet {
    widget_id: WidgetId,
    edge: DrawerEdge,
    title: String,
    lines: Vec<String>,
    action_label: Option<String>,
    extent_px: u32,
    open: bool,
    dismissible: bool,
    viewport: VirtualViewport,
    focused: bool,
}

impl DrawerSheet {
    /// Creates a [`DrawerSheet`] docked to `edge` with sanitized bounded lines.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        edge: DrawerEdge,
        title: impl Into<String>,
        lines: Vec<String>,
        extent_px: u32,
        open: bool,
    ) -> Self {
        let clean_lines: Vec<String> = lines
            .into_iter()
            .take(MAX_DRAWER_LINES)
            .map(|l| sanitize_drawer_text(&l))
            .collect();
        let line_count = clean_lines.len();
        Self {
            widget_id,
            edge,
            title: sanitize_drawer_text(&title.into()),
            lines: clean_lines,
            action_label: None,
            extent_px: extent_px.max(16),
            open,
            dismissible: true,
            viewport: VirtualViewport::uniform(line_count, 16, 128),
            focused: false,
        }
    }

    /// Attaches an optional primary CTA button label.
    #[must_use]
    pub fn with_action(mut self, label: impl Into<String>) -> Self {
        let cleaned = sanitize_drawer_text(&label.into());
        self.action_label = if cleaned.is_empty() {
            None
        } else {
            Some(cleaned)
        };
        self
    }

    /// Controls whether `Escape` or outside clicks close the drawer.
    #[must_use]
    pub const fn with_dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Reports whether the drawer is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or closes the drawer.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    /// Returns the docking edge.
    #[must_use]
    pub const fn edge(&self) -> DrawerEdge {
        self.edge
    }

    /// Borrows the sanitized title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Borrows retained body lines.
    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Borrows the body [`VirtualViewport`].
    #[must_use]
    pub const fn viewport(&self) -> &VirtualViewport {
        &self.viewport
    }

    /// Computes the docked sheet rectangle strictly inside `bounds` without integer overflow.
    #[must_use]
    pub fn sheet_rect(&self, bounds: Rect) -> Rect {
        if bounds.width == 0 || bounds.height == 0 {
            return Rect::new(bounds.x, bounds.y, 0, 0);
        }
        match self.edge {
            DrawerEdge::Left => {
                let w = self.extent_px.min(bounds.width);
                Rect::new(bounds.x, bounds.y, w, bounds.height)
            }
            DrawerEdge::Right => {
                let w = self.extent_px.min(bounds.width);
                let off = i32::try_from(bounds.width.saturating_sub(w)).unwrap_or(i32::MAX);
                Rect::new(bounds.x.saturating_add(off), bounds.y, w, bounds.height)
            }
            DrawerEdge::Bottom => {
                let h = self.extent_px.min(bounds.height);
                let off = i32::try_from(bounds.height.saturating_sub(h)).unwrap_or(i32::MAX);
                Rect::new(bounds.x, bounds.y.saturating_add(off), bounds.width, h)
            }
        }
    }

    fn sync_viewport(&mut self, body_h: u32, cell_h: u32) {
        let prev = self.viewport.scroll_y_px();
        self.viewport = VirtualViewport::uniform(self.lines.len(), cell_h.max(1), body_h);
        self.viewport.set_scroll_y(prev);
    }

    /// Handles normalized keyboard, wheel, pointer, and focus events.
    pub fn handle_event(
        &mut self,
        event: &WidgetEvent,
        bounds: Rect,
        metrics: SurfaceMetrics,
    ) -> WidgetAction {
        let cell_h = u32::from(metrics.cell_h.max(1));
        let srect = self.sheet_rect(bounds);
        let body_h = srect.height.saturating_sub(cell_h.saturating_add(8));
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
            } if self.open && self.dismissible => {
                if !srect.contains(*x, *y) {
                    self.open = false;
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetEvent::Wheel { delta_y, .. } if self.open && self.focused => {
                self.sync_viewport(body_h, cell_h);
                let prev = self.viewport.scroll_y_px();
                self.viewport.scroll_by(*delta_y);
                if self.viewport.scroll_y_px() != prev {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetEvent::Key { key, modifiers, .. }
                if self.open
                    && self.focused
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.meta =>
            {
                match key {
                    WidgetKey::Escape if self.dismissible => {
                        self.open = false;
                        WidgetAction::Redraw
                    }
                    WidgetKey::Enter if self.action_label.is_some() => WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: 0,
                    },
                    WidgetKey::Down => {
                        self.sync_viewport(body_h, cell_h);
                        let prev = self.viewport.scroll_y_px();
                        self.viewport.scroll_by(i32::try_from(cell_h).unwrap_or(16));
                        if self.viewport.scroll_y_px() != prev {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Up => {
                        self.sync_viewport(body_h, cell_h);
                        let prev = self.viewport.scroll_y_px();
                        self.viewport
                            .scroll_by(-(i32::try_from(cell_h).unwrap_or(16)));
                        if self.viewport.scroll_y_px() != prev {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::PageDown => {
                        self.sync_viewport(body_h, cell_h);
                        let prev = self.viewport.scroll_y_px();
                        self.viewport
                            .scroll_by(i32::try_from(body_h.max(cell_h)).unwrap_or(i32::MAX));
                        if self.viewport.scroll_y_px() != prev {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::PageUp => {
                        self.sync_viewport(body_h, cell_h);
                        let prev = self.viewport.scroll_y_px();
                        self.viewport
                            .scroll_by(-(i32::try_from(body_h.max(cell_h)).unwrap_or(i32::MAX)));
                        if self.viewport.scroll_y_px() != prev {
                            WidgetAction::Redraw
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

    /// Emits drawer sheet and `Region` ARIA (`0` Band 2 ops; suppressed when closed or sealed).
    pub fn paint(
        &mut self,
        ctx: &mut PaintContext<'_>,
        bounds: Rect,
    ) -> Result<(), DisplayListError> {
        if !self.open || ctx.is_safety_sealed() || bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let swatches = pn_sbc::theme_swatches(render.theme);
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let srect = self.sheet_rect(bounds);
        if srect.width == 0 || srect.height == 0 {
            return Ok(());
        }

        if !render.flatten_shadows() {
            ctx.push_chrome_op(DisplayOp::ShadowRect {
                rect: srect,
                spread_px: 1,
                blur_px: 6,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                color_argb: 0x6600_0000,
            })?;
        }
        let border = if self.focused {
            tokens.focus_ring
        } else {
            swatches.border
        };
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: srect,
            color_argb: bg,
            radius_px: 0,
            border_width_px: 1,
            border_argb: border,
        })?;

        let hdr_h = cell_h.saturating_add(4).min(srect.height);
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: Rect::new(srect.x, srect.y, srect.width, hdr_h),
            color_argb: swatches.bg_recessed,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;
        let inner_w = srect.width.saturating_sub(8);
        if inner_w > 0 && hdr_h > 0 {
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let th = cell_h.min(hdr_h);
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    srect.x.saturating_add(4),
                    srect.y.saturating_add(2),
                    inner_w,
                    th,
                ),
                cols,
                1,
                swatches.accent,
                swatches.bg_recessed,
                &self.title,
            )?;
        }

        let footer_h = if self.action_label.is_some()
            && srect.height > hdr_h.saturating_add(cell_h.saturating_mul(2))
        {
            cell_h.saturating_add(6)
        } else {
            0
        };
        let body_y = srect
            .y
            .saturating_add(i32::try_from(hdr_h.saturating_add(2)).unwrap_or(i32::MAX));
        let body_h = srect
            .height
            .saturating_sub(hdr_h.saturating_add(footer_h).saturating_add(2));
        let show_scrollbar = srect.width >= 8 && body_h > 0;
        let text_w = if show_scrollbar {
            srect.width.saturating_sub(12)
        } else {
            inner_w
        };
        let body_bottom = body_y.saturating_add(i32::try_from(body_h).unwrap_or(i32::MAX));

        if body_h > 0 {
            self.sync_viewport(body_h, cell_h);
            let visible = self.viewport.visible_range();
            let max_rows = ((body_h / cell_h).saturating_add(1)).clamp(1, 256) as usize;
            let end = visible.end.min(visible.start.saturating_add(max_rows));
            if text_w > 0 {
                let cols = (text_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                for (offset, idx) in (visible.start..end).enumerate() {
                    let Some(line) = self.lines.get(idx) else {
                        break;
                    };
                    let ry = body_y.saturating_add(
                        i32::try_from((offset as u32).saturating_mul(cell_h)).unwrap_or(i32::MAX),
                    );
                    let avail_i32 = body_bottom.saturating_sub(ry);
                    if avail_i32 <= 0 {
                        break;
                    }
                    let rh = cell_h.min(avail_i32 as u32);
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(srect.x.saturating_add(4), ry, text_w, rh),
                        cols,
                        1,
                        swatches.fg_primary,
                        bg,
                        line,
                    )?;
                }
            }
            if show_scrollbar {
                self.viewport.emit_scrollbar_with_context(
                    Rect::new(srect.x, body_y, srect.width, body_h),
                    swatches.bg_recessed,
                    swatches.border,
                    ctx,
                )?;
            }
        }

        if let Some(action) = self.action_label.as_deref()
            && footer_h > 0
            && inner_w > 0
        {
            let fy = srect
                .y
                .saturating_add(i32::try_from(srect.height.saturating_sub(footer_h)).unwrap_or(0));
            let frect = Rect::new(
                srect.x.saturating_add(4),
                fy,
                inner_w,
                footer_h.saturating_sub(2),
            );
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: frect,
                color_argb: swatches.accent,
                radius_px: 2,
                border_width_px: 0,
                border_argb: 0,
            })?;
            let cols = (frect.width / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let th = cell_h.min(frect.height);
            let _ = ctx.push_glyph_slab_text(
                Rect::new(frect.x, frect.y, frect.width, th),
                cols,
                1,
                bg,
                swatches.accent,
                action,
            )?;
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::Chrome, srect);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Region,
                srect,
                flags,
                A11yLivePoliteness::Off,
                &self.title,
                "",
                "",
            );
            if let Some(action) = self.action_label.as_deref() {
                let _ = aria.push_node(
                    synthetic_child_id(self.widget_id.0, 1),
                    Some(self.widget_id.0),
                    A11yRole::Button,
                    srect,
                    A11yStateFlags::default(),
                    A11yLivePoliteness::Off,
                    action,
                    "",
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for DrawerSheet {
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
