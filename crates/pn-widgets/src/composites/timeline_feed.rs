//! Ring-buffered [`TimelineFeed`] activity stream composite (`ADR-0010`, `M3B` Batch 10).

use std::collections::VecDeque;

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::composites::ToastSeverity;
use crate::primitives::{
    PaintContext, SurfaceMetrics, VirtualViewport, WidgetAction, synthetic_aria_child_id,
};

/// Hard upper bound on events retained inside one [`TimelineFeed`].
pub const MAX_TIMELINE_EVENTS: usize = 256;

/// Hard upper bound on UTF-8 bytes retained for timeline text fields.
pub const MAX_TIMELINE_TEXT_BYTES: usize = 160;

fn sanitize_tl_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_TIMELINE_TEXT_BYTES {
        let mut end = MAX_TIMELINE_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

const fn severity_marker(severity: ToastSeverity) -> &'static str {
    match severity {
        ToastSeverity::Info => "[*]",
        ToastSeverity::Pass => "[v]",
        ToastSeverity::Warn => "[!]",
        ToastSeverity::Fail => "[X]",
    }
}

/// One chronological activity record inside [`TimelineFeed`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineEvent {
    pub id: u64,
    pub severity: ToastSeverity,
    pub timestamp: String,
    pub actor: String,
    pub summary: String,
}

impl TimelineEvent {
    /// Creates a sanitized [`TimelineEvent`].
    #[must_use]
    pub fn new(
        id: u64,
        severity: ToastSeverity,
        timestamp: impl Into<String>,
        actor: impl Into<String>,
        summary: impl Into<String>,
    ) -> Self {
        Self {
            id,
            severity,
            timestamp: sanitize_tl_text(&timestamp.into()),
            actor: sanitize_tl_text(&actor.into()),
            summary: sanitize_tl_text(&summary.into()),
        }
    }

    fn format_row(&self) -> String {
        format!(
            "{} {} {}: {}",
            severity_marker(self.severity),
            self.timestamp,
            self.actor,
            self.summary
        )
    }
}

/// Virtualized chronological feed with O(1) ring eviction (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineFeed {
    widget_id: WidgetId,
    label: String,
    events: VecDeque<TimelineEvent>,
    active: usize,
    viewport: VirtualViewport,
    row_h_px: u32,
    focused: bool,
}

impl TimelineFeed {
    /// Creates a [`TimelineFeed`] keeping at most the newest `MAX_TIMELINE_EVENTS`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        events: Vec<TimelineEvent>,
        row_h_px: u32,
        viewport_h_px: u32,
    ) -> Self {
        let rh = row_h_px.max(1);
        let mut feed = Self {
            widget_id,
            label: sanitize_tl_text(&label.into()),
            events: VecDeque::new(),
            active: 0,
            viewport: VirtualViewport::uniform(0, rh, viewport_h_px),
            row_h_px: rh,
            focused: false,
        };
        for ev in events {
            feed.push_event(ev);
        }
        feed.viewport = VirtualViewport::uniform(feed.events.len(), rh, viewport_h_px);
        feed
    }

    /// Appends one sanitized event, evicting the oldest entry in O(1) when full.
    pub fn push_event(&mut self, mut event: TimelineEvent) {
        event.timestamp = sanitize_tl_text(&event.timestamp);
        event.actor = sanitize_tl_text(&event.actor);
        event.summary = sanitize_tl_text(&event.summary);
        if self.events.len() >= MAX_TIMELINE_EVENTS {
            let _ = self.events.pop_front();
            self.active = self.active.saturating_sub(1);
        }
        self.events.push_back(event);
        if !self.events.is_empty() {
            self.active = self.active.min(self.events.len() - 1);
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows retained events.
    #[must_use]
    pub const fn events(&self) -> &VecDeque<TimelineEvent> {
        &self.events
    }

    /// Returns the active keyboard row index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Borrows the internal [`VirtualViewport`].
    #[must_use]
    pub const fn viewport(&self) -> &VirtualViewport {
        &self.viewport
    }

    fn sync_viewport(&mut self, body_h: u32, cell_h: u32) {
        let prev = self.viewport.scroll_y_px();
        self.viewport =
            VirtualViewport::uniform(self.events.len(), cell_h.max(1).max(self.row_h_px), body_h);
        self.viewport.set_scroll_y(prev);
    }

    /// Handles normalized keyboard, wheel, and focus events.
    pub fn handle_event(
        &mut self,
        event: &WidgetEvent,
        bounds: Rect,
        metrics: SurfaceMetrics,
    ) -> WidgetAction {
        let cell_h = u32::from(metrics.cell_h.max(1));
        let hdr_h = cell_h.saturating_add(2).min(bounds.height);
        let body_h = bounds.height.saturating_sub(hdr_h);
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
            WidgetEvent::Wheel { delta_y, .. } if self.focused => {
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
                if self.focused && !modifiers.ctrl && !modifiers.alt && !modifiers.meta =>
            {
                let count = self.events.len();
                match key {
                    WidgetKey::Down if self.active + 1 < count => {
                        self.active += 1;
                        self.sync_viewport(body_h, cell_h);
                        self.viewport.ensure_line_visible(self.active);
                        WidgetAction::Redraw
                    }
                    WidgetKey::Up if self.active > 0 => {
                        self.active -= 1;
                        self.sync_viewport(body_h, cell_h);
                        self.viewport.ensure_line_visible(self.active);
                        WidgetAction::Redraw
                    }
                    WidgetKey::Home if count > 0 && self.active != 0 => {
                        self.active = 0;
                        self.sync_viewport(body_h, cell_h);
                        self.viewport.set_scroll_y(0);
                        WidgetAction::Redraw
                    }
                    WidgetKey::End if count > 0 && self.active + 1 != count => {
                        self.active = count - 1;
                        self.sync_viewport(body_h, cell_h);
                        self.viewport.ensure_line_visible(self.active);
                        WidgetAction::Redraw
                    }
                    WidgetKey::Enter | WidgetKey::Char(' ') => {
                        if let Some(ev) = self.events.get(self.active) {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: ev.id as usize,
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

    /// Emits header, virtualized event rows, scrollbar, and `ListBox`/`Option` ARIA.
    pub fn paint(
        &mut self,
        ctx: &mut PaintContext<'_>,
        bounds: Rect,
    ) -> Result<(), DisplayListError> {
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
            radius_px: 0,
            border_width_px: 1,
            border_argb: border,
        })?;

        let hdr_h = cell_h.saturating_add(2).min(bounds.height);
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: Rect::new(bounds.x, bounds.y, bounds.width, hdr_h),
            color_argb: swatches.bg_recessed,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;
        let inner_w = bounds.width.saturating_sub(6);
        if inner_w > 0 && hdr_h > 0 {
            let hdr_text = format!("{} ({})", self.label, self.events.len());
            let cols = (inner_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
            let _ = ctx.push_glyph_slab_text(
                Rect::new(
                    bounds.x.saturating_add(3),
                    bounds.y.saturating_add(1),
                    inner_w,
                    cell_h.min(hdr_h),
                ),
                cols,
                1,
                swatches.accent,
                swatches.bg_recessed,
                &hdr_text,
            )?;
        }

        let body_y = bounds
            .y
            .saturating_add(i32::try_from(hdr_h).unwrap_or(i32::MAX));
        let body_h = bounds.height.saturating_sub(hdr_h);
        let row_h = cell_h.max(self.row_h_px);
        let mut aria_rows: Vec<(usize, String, Rect, bool)> = Vec::new();
        if body_h > 0 {
            self.sync_viewport(body_h, row_h);
            let show_scrollbar = bounds.width >= 8;
            let text_w = if show_scrollbar {
                bounds.width.saturating_sub(10)
            } else {
                inner_w
            };
            let visible = self.viewport.visible_range();
            let max_rows = ((body_h / row_h).saturating_add(1)).clamp(1, 256) as usize;
            let end = visible.end.min(visible.start.saturating_add(max_rows));
            let bottom = bounds
                .y
                .saturating_add(i32::try_from(bounds.height).unwrap_or(i32::MAX));

            for (offset, idx) in (visible.start..end).enumerate() {
                let Some(ev) = self.events.get(idx) else {
                    break;
                };
                let ry = body_y.saturating_add(
                    i32::try_from((offset as u32).saturating_mul(row_h)).unwrap_or(i32::MAX),
                );
                let avail_i32 = bottom.saturating_sub(ry);
                if avail_i32 <= 0 {
                    break;
                }
                let rh = row_h.min(avail_i32 as u32);
                let is_active = idx == self.active;
                let rbg = if is_active && self.focused {
                    tokens.selection_bg
                } else {
                    bg
                };
                let rfg = if is_active && self.focused {
                    tokens.selection_fg
                } else {
                    match ev.severity {
                        ToastSeverity::Info => tokens.status_info,
                        ToastSeverity::Pass => tokens.status_pass,
                        ToastSeverity::Warn => tokens.status_warn,
                        ToastSeverity::Fail => tokens.status_fail,
                    }
                };
                let row_rect = Rect::new(
                    bounds.x.saturating_add(1),
                    ry,
                    bounds.width.saturating_sub(2),
                    rh,
                );
                if rbg != bg {
                    ctx.push_chrome_op(DisplayOp::FillRect {
                        rect: row_rect,
                        color_argb: rbg,
                        radius_px: 0,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                }
                let text = ev.format_row();
                if text_w > 0 {
                    let cols = (text_w / cell_w).clamp(1, u32::from(u16::MAX)) as u16;
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(bounds.x.saturating_add(3), ry, text_w, cell_h.min(rh)),
                        cols,
                        1,
                        rfg,
                        rbg,
                        &text,
                    )?;
                }
                aria_rows.push((idx, text, row_rect, is_active));
            }
            if show_scrollbar {
                self.viewport.emit_scrollbar_with_context(
                    Rect::new(bounds.x, body_y, bounds.width, body_h),
                    swatches.bg_recessed,
                    swatches.border,
                    ctx,
                )?;
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let val = format!("{} events", self.events.len());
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
            for (idx, text, rect, is_active) in aria_rows {
                let mut rflags = A11yStateFlags::default();
                if is_active {
                    rflags = rflags.with(A11yStateFlags::SELECTED);
                    if self.focused {
                        rflags = rflags.with(A11yStateFlags::FOCUSED);
                    }
                }
                let _ = aria.push_node(
                    synthetic_aria_child_id(self.widget_id.0, 1 + idx as u16),
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    rect,
                    rflags,
                    A11yLivePoliteness::Off,
                    &text,
                    "",
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for TimelineFeed {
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
