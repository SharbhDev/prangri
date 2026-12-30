//! Ring-bounded virtualized [`LogStreamViewer`] composite (`ADR-0010`, `M3B` Batch 3).

use std::collections::VecDeque;

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, folded_contains, sanitize_bounded_ui_text,
};
use pn_sbc::ComponentTokens;

use crate::primitives::{PaintContext, VirtualViewport, WidgetAction};

/// Hard upper bound on entries retained in the log ring buffer.
pub const MAX_LOG_ENTRIES: usize = 10_000;

/// Hard upper bound on UTF-8 bytes retained for one log message or source label.
pub const MAX_LOG_MESSAGE_BYTES: usize = 512;

fn sanitize_log_text(raw: &str) -> String {
    sanitize_bounded_ui_text(raw, MAX_LOG_MESSAGE_BYTES)
}

/// Severity rank for structured log filtering and non-color tags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LogLevel {
    Trace,
    #[default]
    Info,
    Warn,
    Error,
}

impl LogLevel {
    /// Returns numeric ordering rank (`Trace=0 .. Error=3`).
    #[must_use]
    pub const fn rank(self) -> u8 {
        match self {
            Self::Trace => 0,
            Self::Info => 1,
            Self::Warn => 2,
            Self::Error => 3,
        }
    }

    /// Returns the non-color ASCII severity tag.
    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::Trace => "[TRC]",
            Self::Info => "[INF]",
            Self::Warn => "[WRN]",
            Self::Error => "[ERR]",
        }
    }

    const fn color_for(self, tokens: ComponentTokens) -> u32 {
        match self {
            Self::Trace => tokens.disabled_fg,
            Self::Info => tokens.status_info,
            Self::Warn => tokens.status_warn,
            Self::Error => tokens.status_fail,
        }
    }
}

/// One sanitized structured log line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogEntry {
    pub id: u64,
    pub timestamp_ms: u64,
    pub level: LogLevel,
    pub source: String,
    pub message: String,
}

impl LogEntry {
    /// Creates a sanitized [`LogEntry`].
    #[must_use]
    pub fn new(
        id: u64,
        timestamp_ms: u64,
        level: LogLevel,
        source: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            id,
            timestamp_ms,
            level,
            source: sanitize_log_text(&source.into()),
            message: sanitize_log_text(&message.into()),
        }
    }
}

/// Virtualized, ring-bounded structured log viewer with `follow_tail` (`0` Band 2 ops, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogStreamViewer {
    widget_id: WidgetId,
    label: String,
    entries: VecDeque<LogEntry>,
    min_level: LogLevel,
    filter_query: String,
    filtered_count: usize,
    follow_tail: bool,
    viewport: VirtualViewport,
    line_height_px: u32,
    focused: bool,
}

impl LogStreamViewer {
    /// Creates an empty [`LogStreamViewer`].
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        line_height_px: u32,
        viewport_h_px: u32,
    ) -> Self {
        let lh = line_height_px.max(1);
        Self {
            widget_id,
            label: sanitize_log_text(&label.into()),
            entries: VecDeque::new(),
            min_level: LogLevel::Trace,
            filter_query: String::new(),
            filtered_count: 0,
            follow_tail: true,
            viewport: VirtualViewport::uniform(0, lh, viewport_h_px),
            line_height_px: lh,
            focused: false,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns retained log entries.
    #[must_use]
    pub fn entries(&self) -> &VecDeque<LogEntry> {
        &self.entries
    }

    /// Returns active minimum severity filter.
    #[must_use]
    pub const fn min_level(&self) -> LogLevel {
        self.min_level
    }

    /// Reports whether tail auto-scroll is active.
    #[must_use]
    pub const fn follow_tail(&self) -> bool {
        self.follow_tail
    }

    /// Borrows the underlying [`VirtualViewport`].
    #[must_use]
    pub const fn viewport(&self) -> &VirtualViewport {
        &self.viewport
    }

    fn matches_entry(&self, entry: &LogEntry) -> bool {
        if entry.level.rank() < self.min_level.rank() {
            return false;
        }
        if !self.filter_query.is_empty()
            && !folded_contains(&entry.source, &self.filter_query)
            && !folded_contains(&entry.message, &self.filter_query)
        {
            return false;
        }
        true
    }

    /// Appends one sanitized entry, evicting the oldest when at `MAX_LOG_ENTRIES`.
    pub fn push_entry(&mut self, mut entry: LogEntry) {
        entry.source = sanitize_log_text(&entry.source);
        entry.message = sanitize_log_text(&entry.message);
        if self.entries.len() >= MAX_LOG_ENTRIES
            && let Some(evicted) = self.entries.pop_front()
            && self.matches_entry(&evicted)
        {
            self.filtered_count = self.filtered_count.saturating_sub(1);
        }
        if self.matches_entry(&entry) {
            self.filtered_count = self.filtered_count.saturating_add(1);
        }
        self.entries.push_back(entry);
        self.sync_viewport();
    }

    /// Updates minimum severity filter and resyncs viewport.
    pub fn set_min_level(&mut self, min_level: LogLevel) {
        self.min_level = min_level;
        self.filtered_count = self
            .entries
            .iter()
            .filter(|e| self.matches_entry(e))
            .count();
        self.sync_viewport();
    }

    /// Updates Unicode-folded filter substring and resyncs viewport.
    pub fn set_filter_query(&mut self, query: impl Into<String>) {
        self.filter_query = sanitize_log_text(&query.into());
        self.filtered_count = self
            .entries
            .iter()
            .filter(|e| self.matches_entry(e))
            .count();
        self.sync_viewport();
    }

    /// Enables or pauses tail auto-scroll.
    pub fn set_follow_tail(&mut self, follow: bool) {
        self.follow_tail = follow;
        if follow {
            self.viewport.set_scroll_y(self.viewport.max_scroll_y_px());
        }
    }

    /// Returns indices of entries matching `min_level` and `filter_query`.
    #[must_use]
    pub fn filtered_indices(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for (idx, entry) in self.entries.iter().enumerate() {
            if !self.matches_entry(entry) {
                continue;
            }
            out.push(idx);
        }
        out
    }

    fn sync_viewport(&mut self) {
        let count = self.filtered_count;
        let prev_scroll = self.viewport.scroll_y_px();
        let vp_h = self.viewport.viewport_h_px();
        self.viewport = VirtualViewport::uniform(count, self.line_height_px, vp_h);
        if self.follow_tail {
            self.viewport.set_scroll_y(self.viewport.max_scroll_y_px());
        } else {
            self.viewport.set_scroll_y(prev_scroll);
        }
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
        let lh = i32::try_from(self.line_height_px).unwrap_or(16);
        let page =
            i32::try_from(self.viewport.viewport_h_px().max(self.line_height_px)).unwrap_or(lh);
        match key {
            WidgetKey::Down => {
                self.viewport.scroll_by(lh);
                WidgetAction::Redraw
            }
            WidgetKey::PageDown => {
                self.viewport.scroll_by(page);
                WidgetAction::Redraw
            }
            WidgetKey::Up => {
                self.follow_tail = false;
                self.viewport.scroll_by(lh.saturating_neg());
                WidgetAction::Redraw
            }
            WidgetKey::PageUp => {
                self.follow_tail = false;
                self.viewport.scroll_by(page.saturating_neg());
                WidgetAction::Redraw
            }
            WidgetKey::Home => {
                self.follow_tail = false;
                self.viewport.set_scroll_y(0);
                WidgetAction::Redraw
            }
            WidgetKey::End => {
                self.follow_tail = true;
                self.viewport.set_scroll_y(self.viewport.max_scroll_y_px());
                WidgetAction::Redraw
            }
            WidgetKey::Char('f') | WidgetKey::Char('F') => {
                self.set_follow_tail(!self.follow_tail);
                WidgetAction::Redraw
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits `O(visible)` filtered log rows, scrollbar, hit entry, and `Terminal` ARIA (`0` Band 2).
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        if bounds.width == 0 || bounds.height == 0 {
            return Ok(());
        }
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let row_h = self.line_height_px.max(cell_h);
        let body_w = bounds.width.saturating_sub(8);
        let inner_w = body_w.saturating_sub(4);
        let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;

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
                color_argb: tokens.focus_ring,
            })?;
        }

        let filtered = self.filtered_indices();
        let max_rows = (bounds.height / row_h).clamp(1, 256) as usize;
        let first_vis = (self.viewport.scroll_y_px() / row_h) as usize;
        let end_vis = first_vis.saturating_add(max_rows).min(filtered.len());
        let range = first_vis.min(filtered.len())..end_vis;

        for (slot, f_idx) in range.enumerate() {
            let Some(&entry_idx) = filtered.get(f_idx) else {
                continue;
            };
            let Some(entry) = self.entries.get(entry_idx) else {
                continue;
            };
            let ry = bounds.y.saturating_add(
                i32::try_from(u32::try_from(slot).unwrap_or(0).saturating_mul(row_h))
                    .unwrap_or(i32::MAX),
            );
            let line = format!(
                "{} [{}] {}",
                entry.level.marker(),
                entry.source,
                entry.message
            );
            if inner_w > 0 && bounds.height > 0 {
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(
                        bounds.x.saturating_add(2),
                        ry,
                        inner_w,
                        cell_h.min(bounds.height),
                    ),
                    cols,
                    1,
                    entry.level.color_for(tokens),
                    bg,
                    &line,
                )?;
            }
        }

        if filtered.len() > max_rows && bounds.width >= 8 && bounds.height >= 8 {
            self.viewport
                .emit_scrollbar_with_context(bounds, bg, tokens.focus_ring, ctx)?;
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default().with(A11yStateFlags::READ_ONLY);
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let summary = format!(
                "{}/{} follow={}",
                filtered.len(),
                self.entries.len(),
                if self.follow_tail { "on" } else { "off" }
            );
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::Terminal,
                bounds,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                &summary,
                "",
            );
        }
        Ok(())
    }
}

impl A11yNodeSpec for LogStreamViewer {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::Terminal
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_stream_bounds_raw_scan_and_redacts_split_secrets() {
        let mut hostile = "sk-\u{200B}logleak12345 \u{202E}\u{E0041}".to_owned();
        hostile.push_str(&"l".repeat(128 * 1024));
        let entry = LogEntry::new(1, 1, LogLevel::Warn, &hostile, &hostile);
        assert!(entry.source.len() <= MAX_LOG_MESSAGE_BYTES);
        assert!(entry.message.len() <= MAX_LOG_MESSAGE_BYTES);
        for field in [&entry.source, &entry.message] {
            assert!(!field.contains("logleak12345"));
            assert!(!field.chars().any(pn_core::is_unsafe_ui_char));
        }
    }
}
