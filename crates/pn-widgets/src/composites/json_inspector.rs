//! Virtualized read-only [`JsonTreeInspector`] composite (`ADR-0010`, `M3B` Batch 11).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};

use crate::primitives::{
    PaintContext, SurfaceMetrics, VirtualViewport, WidgetAction, synthetic_aria_child_id,
};

/// Hard upper bound on JSON tree nodes retained inside one [`JsonTreeInspector`].
pub const MAX_JSON_NODES: usize = 512;

/// Hard upper bound on nesting depth rendered inside [`JsonTreeInspector`].
pub const MAX_JSON_DEPTH: u8 = 16;

/// Hard upper bound on UTF-8 bytes retained for keys and values.
pub const MAX_JSON_TEXT_BYTES: usize = 160;

fn sanitize_bounded(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_JSON_TEXT_BYTES {
        let mut end = MAX_JSON_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Non-color JSON value kind badge for [`JsonTreeNode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum JsonValueKind {
    #[default]
    Null,
    Bool,
    Number,
    String,
    Array,
    Object,
}

impl JsonValueKind {
    /// Returns the non-color ASCII tag for this JSON value kind.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Null => "[NUL]",
            Self::Bool => "[BOL]",
            Self::Number => "[NUM]",
            Self::String => "[STR]",
            Self::Array => "[ARR]",
            Self::Object => "[OBJ]",
        }
    }

    /// Reports whether this kind represents a collapsible container.
    #[must_use]
    pub const fn is_container(self) -> bool {
        matches!(self, Self::Array | Self::Object)
    }
}

/// Single node inside [`JsonTreeInspector`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonTreeNode {
    pub id: u64,
    pub parent: Option<usize>,
    pub depth: u8,
    pub key: String,
    pub kind: JsonValueKind,
    pub value: String,
    pub expanded: bool,
}

impl JsonTreeNode {
    /// Creates a sanitized leaf JSON node.
    #[must_use]
    pub fn leaf(
        id: u64,
        parent: Option<usize>,
        depth: u8,
        key: impl Into<String>,
        kind: JsonValueKind,
        value: impl Into<String>,
    ) -> Self {
        Self {
            id,
            parent,
            depth: depth.min(MAX_JSON_DEPTH),
            key: sanitize_bounded(&key.into()),
            kind,
            value: sanitize_bounded(&value.into()),
            expanded: false,
        }
    }

    /// Creates a sanitized container (`Array`/`Object`) JSON node.
    #[must_use]
    pub fn container(
        id: u64,
        parent: Option<usize>,
        depth: u8,
        key: impl Into<String>,
        kind: JsonValueKind,
        expanded: bool,
    ) -> Self {
        Self {
            id,
            parent,
            depth: depth.min(MAX_JSON_DEPTH),
            key: sanitize_bounded(&key.into()),
            kind,
            value: String::new(),
            expanded,
        }
    }

    fn format_row(&self) -> String {
        let indent = "  ".repeat(usize::from(self.depth.min(MAX_JSON_DEPTH)));
        if self.kind.is_container() {
            let marker = if self.expanded { "[v]" } else { "[>]" };
            format!("{indent}{marker} {} {}", self.kind.tag(), self.key)
        } else {
            format!("{indent}{} {}: {}", self.kind.tag(), self.key, self.value)
        }
    }
}

/// Cycle-safe virtualized JSON/TOML tree viewer (`0` Band 2, `0 Hz`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonTreeInspector {
    widget_id: WidgetId,
    label: String,
    nodes: Vec<JsonTreeNode>,
    active: usize,
    viewport: VirtualViewport,
    row_h_px: u32,
    focused: bool,
}

impl JsonTreeInspector {
    /// Creates a [`JsonTreeInspector`] capped at `MAX_JSON_NODES` with clamped depth and scrubbed text.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut nodes: Vec<JsonTreeNode>,
        row_h_px: u32,
        viewport_h_px: u32,
    ) -> Self {
        nodes.truncate(MAX_JSON_NODES);
        for node in &mut nodes {
            node.depth = node.depth.min(MAX_JSON_DEPTH);
            node.key = sanitize_bounded(&node.key);
            node.value = sanitize_bounded(&node.value);
        }
        let rh = row_h_px.max(1);
        let mut inspector = Self {
            widget_id,
            label: sanitize_bounded(&label.into()),
            nodes,
            active: 0,
            viewport: VirtualViewport::uniform(0, rh, viewport_h_px),
            row_h_px: rh,
            focused: false,
        };
        let vis_len = inspector.visible_indices().len();
        inspector.viewport = VirtualViewport::uniform(vis_len, rh, viewport_h_px);
        inspector
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows retained nodes.
    #[must_use]
    pub fn nodes(&self) -> &[JsonTreeNode] {
        &self.nodes
    }

    /// Returns the active visible row index.
    #[must_use]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Borrows the internal [`VirtualViewport`].
    #[must_use]
    pub const fn viewport(&self) -> &VirtualViewport {
        &self.viewport
    }

    /// Computes visible node indices while guarding against parent-index cycles.
    #[must_use]
    pub fn visible_indices(&self) -> Vec<usize> {
        let max_hops = usize::from(MAX_JSON_DEPTH) + 1;
        let mut out = Vec::new();
        for idx in 0..self.nodes.len() {
            let mut cursor = self.nodes[idx].parent;
            let mut hops = 0usize;
            let mut visible = true;
            while let Some(parent_idx) = cursor {
                if parent_idx == idx || parent_idx >= self.nodes.len() || hops >= max_hops {
                    visible = false;
                    break;
                }
                let parent = &self.nodes[parent_idx];
                if !parent.kind.is_container() || !parent.expanded {
                    visible = false;
                    break;
                }
                cursor = parent.parent;
                hops += 1;
            }
            if visible {
                out.push(idx);
            }
        }
        out
    }

    fn sync_viewport(&mut self, vis_len: usize, body_h: u32, cell_h: u32) {
        let prev = self.viewport.scroll_y_px();
        self.viewport = VirtualViewport::uniform(vis_len, cell_h.max(1).max(self.row_h_px), body_h);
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
                let vis_len = self.visible_indices().len();
                self.sync_viewport(vis_len, body_h, cell_h);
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
                let vis = self.visible_indices();
                let count = vis.len();
                if count == 0 {
                    return WidgetAction::None;
                }
                self.active = self.active.min(count - 1);
                let node_idx = vis[self.active];
                match key {
                    WidgetKey::Down if self.active + 1 < count => {
                        self.active += 1;
                        self.sync_viewport(count, body_h, cell_h);
                        self.viewport.ensure_line_visible(self.active);
                        WidgetAction::Redraw
                    }
                    WidgetKey::Up if self.active > 0 => {
                        self.active -= 1;
                        self.sync_viewport(count, body_h, cell_h);
                        self.viewport.ensure_line_visible(self.active);
                        WidgetAction::Redraw
                    }
                    WidgetKey::Home if self.active != 0 => {
                        self.active = 0;
                        self.sync_viewport(count, body_h, cell_h);
                        self.viewport.set_scroll_y(0);
                        WidgetAction::Redraw
                    }
                    WidgetKey::End if self.active + 1 != count => {
                        self.active = count - 1;
                        self.sync_viewport(count, body_h, cell_h);
                        self.viewport.ensure_line_visible(self.active);
                        WidgetAction::Redraw
                    }
                    WidgetKey::Right => {
                        if let Some(node) = self.nodes.get_mut(node_idx)
                            && node.kind.is_container()
                            && !node.expanded
                        {
                            node.expanded = true;
                            return WidgetAction::Redraw;
                        }
                        WidgetAction::None
                    }
                    WidgetKey::Left => {
                        if let Some(node) = self.nodes.get_mut(node_idx)
                            && node.kind.is_container()
                            && node.expanded
                        {
                            node.expanded = false;
                            return WidgetAction::Redraw;
                        }
                        if let Some(parent_idx) = self.nodes[node_idx].parent
                            && let Some(pos) = vis.iter().position(|&v| v == parent_idx)
                        {
                            self.active = pos;
                            self.sync_viewport(count, body_h, cell_h);
                            self.viewport.ensure_line_visible(self.active);
                            return WidgetAction::Redraw;
                        }
                        WidgetAction::None
                    }
                    WidgetKey::Enter | WidgetKey::Char(' ') => {
                        let node_id = self.nodes[node_idx].id;
                        if self.nodes[node_idx].kind.is_container() {
                            self.nodes[node_idx].expanded = !self.nodes[node_idx].expanded;
                            return WidgetAction::Redraw;
                        }
                        WidgetAction::Activated {
                            widget_id: self.widget_id,
                            item_index: node_id as usize,
                        }
                    }
                    _ => WidgetAction::None,
                }
            }
            _ => WidgetAction::None,
        }
    }

    /// Emits header, virtualized JSON rows, scrollbar, and `ListBox`/`Option` ARIA (`0` Band 2).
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

        let vis = self.visible_indices();
        if !vis.is_empty() {
            self.active = self.active.min(vis.len() - 1);
        } else {
            self.active = 0;
        }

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
            let hdr_text = format!("{} ({} nodes)", self.label, vis.len());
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
        let mut aria_rows: Vec<(usize, String, Rect, bool, bool)> = Vec::new();
        if body_h > 0 {
            self.sync_viewport(vis.len(), body_h, row_h);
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

            for (offset, vis_pos) in (visible.start..end).enumerate() {
                let Some(&node_idx) = vis.get(vis_pos) else {
                    break;
                };
                let Some(node) = self.nodes.get(node_idx) else {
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
                let is_active = vis_pos == self.active;
                let rbg = if is_active && self.focused {
                    tokens.selection_bg
                } else {
                    bg
                };
                let rfg = if is_active && self.focused {
                    tokens.selection_fg
                } else if node.kind.is_container() {
                    swatches.accent
                } else {
                    swatches.fg_primary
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
                let text = node.format_row();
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
                aria_rows.push((
                    node_idx,
                    text,
                    row_rect,
                    is_active,
                    node.kind.is_container() && node.expanded,
                ));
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
            let mut flags = A11yStateFlags::default().with(A11yStateFlags::READ_ONLY);
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let val = format!("{} visible", vis.len());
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
            for (node_idx, text, rect, is_active, is_expanded) in aria_rows {
                let mut rflags = A11yStateFlags::default();
                if is_active {
                    rflags = rflags.with(A11yStateFlags::SELECTED);
                    if self.focused {
                        rflags = rflags.with(A11yStateFlags::FOCUSED);
                    }
                }
                if is_expanded {
                    rflags = rflags.with(A11yStateFlags::EXPANDED);
                }
                let _ = aria.push_node(
                    synthetic_aria_child_id(self.widget_id.0, 1 + node_idx as u16),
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

impl A11yNodeSpec for JsonTreeInspector {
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
