//! Ring-buffered [`NotificationCenter`] composite (`ADR-0010`, `M3B` Batch 8).

use std::collections::VecDeque;

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::composites::ToastSeverity;
use crate::primitives::{
    PaintContext, SurfaceMetrics, VirtualViewport, WidgetAction, synthetic_aria_child_id,
};

/// Hard upper bound on notifications retained inside one [`NotificationCenter`].
pub const MAX_NOTIFICATIONS: usize = 128;

/// Hard upper bound on UTF-8 bytes retained for notification text fields.
pub const MAX_NOTIFICATION_TEXT_BYTES: usize = 160;

fn sanitize_notif_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_NOTIFICATION_TEXT_BYTES {
        let mut end = MAX_NOTIFICATION_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

const fn severity_tag(severity: ToastSeverity) -> &'static str {
    match severity {
        ToastSeverity::Info => "[i]",
        ToastSeverity::Pass => "[v]",
        ToastSeverity::Warn => "[!]",
        ToastSeverity::Fail => "[X]",
    }
}

/// One retained notification item inside [`NotificationCenter`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationEntry {
    pub id: u64,
    pub severity: ToastSeverity,
    pub title: String,
    pub body: String,
    pub read: bool,
    pub timestamp_ms: u64,
}

impl NotificationEntry {
    /// Creates an unread sanitized [`NotificationEntry`].
    #[must_use]
    pub fn new(
        id: u64,
        severity: ToastSeverity,
        title: impl Into<String>,
        body: impl Into<String>,
        timestamp_ms: u64,
    ) -> Self {
        Self {
            id,
            severity,
            title: sanitize_notif_text(&title.into()),
            body: sanitize_notif_text(&body.into()),
            read: false,
            timestamp_ms,
        }
    }

    /// Sets initial read state.
    #[must_use]
    pub const fn with_read(mut self, read: bool) -> Self {
        self.read = read;
        self
    }

    fn format_row(&self) -> String {
        let marker = if self.read { "[ ]" } else { "[*]" };
        format!(
            "{marker} {} {} - {}",
            severity_tag(self.severity),
            self.title,
            self.body
        )
    }
}

/// Virtualized inbox with O(1) `unread_count` tracking (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationCenter {
    widget_id: WidgetId,
    label: String,
    entries: VecDeque<NotificationEntry>,
    unread_count: usize,
    unread_only: bool,
    active: usize,
    viewport: VirtualViewport,
    focused: bool,
    row_h_px: u32,
}

impl NotificationCenter {
    /// Creates an empty [`NotificationCenter`].
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        row_h_px: u32,
        viewport_h_px: u32,
    ) -> Self {
        let rh = row_h_px.max(1);
        Self {
            widget_id,
            label: sanitize_notif_text(&label.into()),
            entries: VecDeque::new(),
            unread_count: 0,
            unread_only: false,
            active: 0,
            viewport: VirtualViewport::uniform(0, rh, viewport_h_px),
            focused: false,
            row_h_px: rh,
        }
    }

    /// Appends a sanitized notification, evicting oldest and maintaining `unread_count` in O(1).
    pub fn push(&mut self, mut entry: NotificationEntry) {
        entry.title = sanitize_notif_text(&entry.title);
        entry.body = sanitize_notif_text(&entry.body);
        if self.entries.len() >= MAX_NOTIFICATIONS
            && let Some(evicted) = self.entries.pop_front()
        {
            if !evicted.read {
                self.unread_count = self.unread_count.saturating_sub(1);
            }
            if !self.unread_only || !evicted.read {
                self.active = self.active.saturating_sub(1);
            }
        }
        if !entry.read {
            self.unread_count = self.unread_count.saturating_add(1);
        }
        self.entries.push_back(entry);
        self.clamp_active();
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows all retained entries.
    #[must_use]
    pub fn entries(&self) -> &VecDeque<NotificationEntry> {
        &self.entries
    }

    /// Returns the O(1)-tracked unread count.
    #[must_use]
    pub const fn unread_count(&self) -> usize {
        self.unread_count
    }

    /// Reports whether read entries are filtered out.
    #[must_use]
    pub const fn unread_only(&self) -> bool {
        self.unread_only
    }

    /// Sets unread-only filter mode.
    pub fn set_unread_only(&mut self, unread_only: bool) {
        self.unread_only = unread_only;
        self.clamp_active();
    }

    /// Returns the count of currently visible entries under `unread_only`.
    #[must_use]
    pub fn visible_count(&self) -> usize {
        if self.unread_only {
            self.unread_count
        } else {
            self.entries.len()
        }
    }

    /// Marks the entry with matching `id` as read.
    pub fn mark_read(&mut self, id: u64) -> bool {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == id && !e.read) {
            entry.read = true;
            self.unread_count = self.unread_count.saturating_sub(1);
            self.clamp_active();
            true
        } else {
            false
        }
    }

    /// Marks every retained entry read.
    pub fn mark_all_read(&mut self) {
        for entry in &mut self.entries {
            entry.read = true;
        }
        self.unread_count = 0;
        self.clamp_active();
    }

    fn visible_raw_index(&self, visible_idx: usize) -> Option<usize> {
        if !self.unread_only {
            return (visible_idx < self.entries.len()).then_some(visible_idx);
        }
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.read)
            .nth(visible_idx)
            .map(|(i, _)| i)
    }

    /// Removes the active visible entry.
    pub fn dismiss_active(&mut self) -> bool {
        let Some(raw_idx) = self.visible_raw_index(self.active) else {
            return false;
        };
        if let Some(removed) = self.entries.remove(raw_idx)
            && !removed.read
        {
            self.unread_count = self.unread_count.saturating_sub(1);
        }
        self.clamp_active();
        true
    }

    fn clamp_active(&mut self) {
        let count = self.visible_count();
        self.active = if count == 0 {
            0
        } else {
            self.active.min(count - 1)
        };
    }

    fn sync_viewport(&mut self, body_h: u32, cell_h: u32) {
        let prev = self.viewport.scroll_y_px();
        self.viewport = VirtualViewport::uniform(
            self.visible_count(),
            cell_h.max(1).max(self.row_h_px),
            body_h,
        );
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
            WidgetEvent::Key { key, modifiers, .. } if self.focused => {
                if modifiers.ctrl && !modifiers.alt && !modifiers.meta {
                    return match key {
                        WidgetKey::Ctrl(b'u') | WidgetKey::Ctrl(b'U') => {
                            self.set_unread_only(!self.unread_only);
                            WidgetAction::Redraw
                        }
                        _ => WidgetAction::None,
                    };
                }
                if modifiers.alt || modifiers.meta {
                    return WidgetAction::None;
                }
                let count = self.visible_count();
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
                        if let Some(raw_idx) = self.visible_raw_index(self.active)
                            && let Some(id) = self.entries.get(raw_idx).map(|e| e.id)
                        {
                            let _ = self.mark_read(id);
                            return WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: id as usize,
                            };
                        }
                        WidgetAction::None
                    }
                    WidgetKey::Backspace => {
                        if self.dismiss_active() {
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

    /// Emits header badge, virtualized notification rows, and `ListBox`/`Option` ARIA.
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
            let filter_tag = if self.unread_only { " [UNREAD]" } else { "" };
            let hdr_text = format!("{} ({} unread){filter_tag}", self.label, self.unread_count);
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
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
        let mut aria_rows: Vec<(usize, u64, String, Rect, bool)> = Vec::new();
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

            for (offset, vidx) in (visible.start..end).enumerate() {
                let Some(raw_idx) = self.visible_raw_index(vidx) else {
                    break;
                };
                let Some(entry) = self.entries.get(raw_idx) else {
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
                let is_active = vidx == self.active;
                let rbg = if is_active && self.focused {
                    tokens.selection_bg
                } else {
                    bg
                };
                let rfg = if is_active && self.focused {
                    tokens.selection_fg
                } else if entry.read {
                    swatches.fg_muted
                } else {
                    match entry.severity {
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
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: row_rect,
                    color_argb: rbg,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
                let text = entry.format_row();
                if text_w > 0 {
                    let cols = (text_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(bounds.x.saturating_add(3), ry, text_w, cell_h.min(rh)),
                        cols,
                        1,
                        rfg,
                        rbg,
                        &text,
                    )?;
                }
                aria_rows.push((vidx, entry.id, text, row_rect, is_active));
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
            let val = format!("{} unread", self.unread_count);
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::ListBox,
                bounds,
                flags,
                A11yLivePoliteness::Polite,
                &self.label,
                &val,
                "",
            );
            for (vidx, _eid, text, rect, is_active) in aria_rows {
                let mut rflags = A11yStateFlags::default();
                if is_active {
                    rflags = rflags.with(A11yStateFlags::SELECTED);
                    if self.focused {
                        rflags = rflags.with(A11yStateFlags::FOCUSED);
                    }
                }
                let _ = aria.push_node(
                    synthetic_aria_child_id(self.widget_id.0, 1 + vidx as u16),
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

impl A11yNodeSpec for NotificationCenter {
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
