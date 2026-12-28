//! Accessible [`TabPanelContainer`] composite (`ADR-0010`, `M3B` Batch 6).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp,
    PointerButton, Rect, RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12,
    strip_unsafe_ui_chars,
};

use crate::composites::TabItem;
use crate::primitives::{PaintContext, SurfaceMetrics, VirtualViewport, WidgetAction};

/// Hard upper bound on tab pages retained inside one [`TabPanelContainer`].
pub const MAX_TAB_PANELS: usize = 16;

/// Hard upper bound on lines retained inside one tab panel page.
pub const MAX_PANEL_LINES: usize = 512;

/// Hard upper bound on UTF-8 bytes retained for one panel line.
pub const MAX_PANEL_LINE_BYTES: usize = 256;

const TAB_STRIP_H_PX: u32 = 22;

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
    if base <= u64::MAX - 4_000_000 {
        base + offset
    } else {
        offset
    }
}

/// One tab header paired with sanitized virtualized body lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabPanelPage {
    pub tab: TabItem,
    pub lines: Vec<String>,
}

impl TabPanelPage {
    /// Creates an enabled [`TabPanelPage`] with bounded, sanitized lines.
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>, lines: Vec<String>) -> Self {
        let clean_label = sanitize_bounded(&label.into(), MAX_PANEL_LINE_BYTES);
        let clean_lines = lines
            .into_iter()
            .take(MAX_PANEL_LINES)
            .map(|l| sanitize_bounded(&l, MAX_PANEL_LINE_BYTES))
            .collect();
        Self {
            tab: TabItem::new(id, clean_label),
            lines: clean_lines,
        }
    }

    /// Marks the underlying tab disabled so keyboard and pointer navigation skip it.
    #[must_use]
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.tab = self.tab.with_disabled(disabled);
        self
    }

    fn format_marker(&self, selected: bool) -> String {
        if self.tab.disabled {
            if self.tab.label.is_empty() {
                "[-]".to_owned()
            } else {
                format!("[-] {}", self.tab.label)
            }
        } else if selected {
            if self.tab.label.is_empty() {
                "[*]".to_owned()
            } else {
                format!("[*{}*]", self.tab.label)
            }
        } else {
            self.tab.label.clone()
        }
    }
}

/// Accessible tab strip bound to a virtualized panel body (`A11yRole::TabPanel`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabPanelContainer {
    widget_id: WidgetId,
    label: String,
    pages: Vec<TabPanelPage>,
    active: usize,
    viewport: VirtualViewport,
    focused: bool,
}

impl TabPanelContainer {
    /// Creates a [`TabPanelContainer`] selecting the first enabled page.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut pages: Vec<TabPanelPage>,
    ) -> Self {
        pages.truncate(MAX_TAB_PANELS);
        for page in &mut pages {
            page.tab.label = sanitize_bounded(&page.tab.label, MAX_PANEL_LINE_BYTES);
            page.lines.truncate(MAX_PANEL_LINES);
            for line in &mut page.lines {
                *line = sanitize_bounded(line, MAX_PANEL_LINE_BYTES);
            }
        }
        let active = pages.iter().position(|p| !p.tab.disabled).unwrap_or(0);
        let line_count = pages.get(active).map_or(0, |p| p.lines.len());
        Self {
            widget_id,
            label: sanitize_bounded(&label.into(), MAX_PANEL_LINE_BYTES),
            pages,
            active,
            viewport: VirtualViewport::uniform(line_count, 16, 128),
            focused: false,
        }
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Returns the active tab page index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Borrows the active tab page, if any.
    #[must_use]
    pub fn active_page(&self) -> Option<&TabPanelPage> {
        self.pages.get(self.active)
    }

    /// Borrows all retained tab pages.
    #[must_use]
    pub fn pages(&self) -> &[TabPanelPage] {
        &self.pages
    }

    /// Borrows the active panel body [`VirtualViewport`].
    #[must_use]
    pub const fn viewport(&self) -> &VirtualViewport {
        &self.viewport
    }

    /// Reports whether this container holds focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Switches active page if `idx` refers to an enabled page; resets scroll.
    pub fn set_active(&mut self, idx: usize) -> bool {
        if self.pages.get(idx).is_none_or(|p| p.tab.disabled) {
            return false;
        }
        self.active = idx;
        self.sync_viewport(self.viewport.viewport_h_px(), 16);
        self.viewport.set_scroll_y(0);
        true
    }

    /// Replaces the sanitized lines for page `idx`.
    pub fn set_page_lines(&mut self, idx: usize, lines: Vec<String>) {
        let Some(page) = self.pages.get_mut(idx) else {
            return;
        };
        page.lines = lines
            .into_iter()
            .take(MAX_PANEL_LINES)
            .map(|l| sanitize_bounded(&l, MAX_PANEL_LINE_BYTES))
            .collect();
        if idx == self.active {
            self.sync_viewport(self.viewport.viewport_h_px(), 16);
        }
    }

    fn sync_viewport(&mut self, viewport_h_px: u32, line_h_px: u32) {
        let count = self.pages.get(self.active).map_or(0, |p| p.lines.len());
        let prev_scroll = self.viewport.scroll_y_px();
        let line_h = line_h_px.max(1);
        self.viewport = VirtualViewport::uniform(count, line_h, viewport_h_px);
        self.viewport.set_scroll_y(prev_scroll);
    }

    fn step_enabled(&mut self, forward: bool) -> bool {
        let len = self.pages.len();
        if len == 0 {
            return false;
        }
        let mut candidate = self.active;
        for _ in 0..len {
            candidate = if forward {
                (candidate + 1) % len
            } else if candidate == 0 {
                len - 1
            } else {
                candidate - 1
            };
            if self.pages.get(candidate).is_some_and(|p| !p.tab.disabled) {
                if candidate == self.active {
                    return false;
                }
                return self.set_active(candidate);
            }
        }
        false
    }

    fn jump_edge(&mut self, first: bool) -> bool {
        let target = if first {
            self.pages.iter().position(|p| !p.tab.disabled)
        } else {
            self.pages.iter().rposition(|p| !p.tab.disabled)
        };
        let Some(idx) = target else {
            return false;
        };
        if idx == self.active {
            return false;
        }
        self.set_active(idx)
    }

    fn tab_width(bounds: Rect, count: usize) -> u32 {
        if count == 0 {
            return 0;
        }
        (bounds.width / (count as u32)).max(1)
    }

    /// Handles normalized keyboard, wheel, pointer, and focus events.
    pub fn handle_event(
        &mut self,
        event: &WidgetEvent,
        bounds: Rect,
        metrics: SurfaceMetrics,
    ) -> WidgetAction {
        let cell_h = u32::from(metrics.cell_h.max(1));
        let strip_h = TAB_STRIP_H_PX.min(bounds.height);
        let body_h = bounds.height.saturating_sub(strip_h);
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
            } if !self.pages.is_empty() && strip_h > 0 => {
                let strip_rect = Rect::new(bounds.x, bounds.y, bounds.width, strip_h);
                if !strip_rect.contains(*x, *y) {
                    return WidgetAction::None;
                }
                let tw = Self::tab_width(bounds, self.pages.len());
                let rel_x = i64::from(*x).saturating_sub(i64::from(bounds.x)).max(0) as u32;
                let idx = (rel_x / tw) as usize;
                if idx < self.pages.len() && self.set_active(idx) {
                    WidgetAction::Activated {
                        widget_id: self.widget_id,
                        item_index: idx,
                    }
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
                match key {
                    WidgetKey::Right => {
                        if self.step_enabled(true) {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: self.active,
                            }
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Left => {
                        if self.step_enabled(false) {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: self.active,
                            }
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::Home => {
                        if self.jump_edge(true) {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: self.active,
                            }
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::End => {
                        if self.jump_edge(false) {
                            WidgetAction::Activated {
                                widget_id: self.widget_id,
                                item_index: self.active,
                            }
                        } else {
                            WidgetAction::None
                        }
                    }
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
                        let step = i32::try_from(body_h.max(cell_h)).unwrap_or(i32::MAX);
                        self.viewport.scroll_by(step);
                        if self.viewport.scroll_y_px() != prev {
                            WidgetAction::Redraw
                        } else {
                            WidgetAction::None
                        }
                    }
                    WidgetKey::PageUp => {
                        self.sync_viewport(body_h, cell_h);
                        let prev = self.viewport.scroll_y_px();
                        let step = i32::try_from(body_h.max(cell_h)).unwrap_or(i32::MAX);
                        self.viewport.scroll_by(-step);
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

    /// Emits tab strip, clipped virtualized panel body, and `TabPanel`/`TabList`/`Tab` ARIA.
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
        let strip_h = TAB_STRIP_H_PX.min(bounds.height);
        let body_h = bounds.height.saturating_sub(strip_h);
        let strip_rect = Rect::new(bounds.x, bounds.y, bounds.width, strip_h);
        let body_y = bounds
            .y
            .saturating_add(i32::try_from(strip_h).unwrap_or(i32::MAX));
        let body_rect = Rect::new(bounds.x, body_y, bounds.width, body_h);

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: strip_rect,
            color_argb: swatches.bg_recessed,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;

        let count = self.pages.len();
        let tw = Self::tab_width(bounds, count);
        let strip_right = bounds
            .x
            .saturating_add(i32::try_from(bounds.width).unwrap_or(i32::MAX));
        for (idx, page) in self.pages.iter().enumerate() {
            let tx = bounds
                .x
                .saturating_add(i32::try_from((idx as u32).saturating_mul(tw)).unwrap_or(i32::MAX));
            if tx >= strip_right {
                break;
            }
            let remain_w = strip_right.saturating_sub(tx) as u32;
            let cell_tab_w = if idx + 1 == count {
                remain_w
            } else {
                tw.min(remain_w)
            };
            let selected = idx == self.active && !page.tab.disabled;
            let tab_bg = if selected { bg } else { swatches.bg_recessed };
            let tab_fg = if page.tab.disabled {
                tokens.disabled_fg
            } else if selected {
                swatches.accent
            } else {
                swatches.fg_primary
            };
            let tab_rect = Rect::new(tx, bounds.y, cell_tab_w, strip_h);
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: tab_rect,
                color_argb: tab_bg,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            })?;
            if selected {
                let accent_h = 2u32.min(strip_h);
                let ay = bounds
                    .y
                    .saturating_add(i32::try_from(strip_h.saturating_sub(accent_h)).unwrap_or(0));
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: Rect::new(tx, ay, cell_tab_w, accent_h),
                    color_argb: swatches.accent,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
            }
            let inner_w = cell_tab_w.saturating_sub(4);
            if inner_w > 0 && strip_h > 0 {
                let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                let ty = bounds.y.saturating_add(
                    i32::try_from(strip_h.saturating_sub(cell_h.min(strip_h)) / 2).unwrap_or(0),
                );
                let th = cell_h.min(strip_h);
                let _ = ctx.push_glyph_slab_text(
                    Rect::new(tx.saturating_add(2), ty, inner_w, th),
                    cols,
                    1,
                    tab_fg,
                    tab_bg,
                    &page.format_marker(selected),
                )?;
            }
        }

        if body_h > 0 {
            let border = if self.focused {
                tokens.focus_ring
            } else {
                swatches.border
            };
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: body_rect,
                color_argb: bg,
                radius_px: 0,
                border_width_px: 1,
                border_argb: border,
            })?;
            let inner_body_h = body_h.saturating_sub(4);
            self.sync_viewport(inner_body_h, cell_h);
            let show_scrollbar = body_rect.width >= 8 && inner_body_h > 0;
            let text_w = if show_scrollbar {
                body_rect.width.saturating_sub(10)
            } else {
                body_rect.width.saturating_sub(6)
            };
            let visible = self.viewport.visible_range();
            let max_rows = ((inner_body_h / cell_h).saturating_add(1)).clamp(1, 256) as usize;
            let end = visible.end.min(visible.start.saturating_add(max_rows));
            let body_bottom = body_rect
                .y
                .saturating_add(i32::try_from(body_rect.height).unwrap_or(i32::MAX));
            if let Some(page) = self.pages.get(self.active)
                && text_w > 0
            {
                let cols = (text_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
                for (offset, idx) in (visible.start..end).enumerate() {
                    let Some(line) = page.lines.get(idx) else {
                        break;
                    };
                    let ry = body_rect.y.saturating_add(2).saturating_add(
                        i32::try_from((offset as u32).saturating_mul(cell_h)).unwrap_or(i32::MAX),
                    );
                    let avail_i32 = body_bottom.saturating_sub(ry);
                    if avail_i32 <= 0 {
                        break;
                    }
                    let rh = cell_h.min(avail_i32 as u32);
                    let _ = ctx.push_glyph_slab_text(
                        Rect::new(body_rect.x.saturating_add(3), ry, text_w, rh),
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
                    body_rect,
                    swatches.bg_recessed,
                    swatches.border,
                    ctx,
                )?;
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut root_flags = A11yStateFlags::default();
            if self.focused {
                root_flags = root_flags.with(A11yStateFlags::FOCUSED);
            }
            let active_name = self.active_page().map_or("", |p| p.tab.label.as_str());
            let root_label = if self.label.is_empty() {
                active_name.to_owned()
            } else {
                format!("{}: {active_name}", self.label)
            };
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::TabPanel,
                bounds,
                root_flags,
                A11yLivePoliteness::Off,
                &root_label,
                "",
                "",
            );
            let tablist_id = synthetic_child_id(self.widget_id.0, 1);
            let _ = aria.push_node(
                tablist_id,
                Some(self.widget_id.0),
                A11yRole::TabList,
                strip_rect,
                A11yStateFlags::default(),
                A11yLivePoliteness::Off,
                &self.label,
                "",
                "",
            );
            for (idx, page) in self.pages.iter().enumerate() {
                let mut tflags = A11yStateFlags::default();
                if page.tab.disabled {
                    tflags = tflags.with(A11yStateFlags::DISABLED);
                } else if idx == self.active {
                    tflags = tflags.with(A11yStateFlags::SELECTED);
                    if self.focused {
                        tflags = tflags.with(A11yStateFlags::FOCUSED);
                    }
                }
                let tx = bounds.x.saturating_add(
                    i32::try_from((idx as u32).saturating_mul(tw)).unwrap_or(i32::MAX),
                );
                let _ = aria.push_node(
                    synthetic_child_id(self.widget_id.0, 10 + idx as u64),
                    Some(tablist_id),
                    A11yRole::Tab,
                    Rect::new(tx, bounds.y, tw, strip_h),
                    tflags,
                    A11yLivePoliteness::Off,
                    &page.tab.label,
                    "",
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for TabPanelContainer {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::TabPanel
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}
