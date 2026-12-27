//! Virtualized [`TreeView`] composite backed by [`VirtualViewport`] (`ADR-0010`, `M3B`).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, folded_contains, scrub_k_inv_12,
    strip_unsafe_ui_chars,
};

use crate::primitives::{PaintContext, VirtualViewport, WidgetAction};

/// Hard upper bound on nodes retained inside one [`TreeView`].
pub const MAX_TREE_NODES: usize = 4_096;

/// Hard upper bound on nesting depth recorded inside a [`TreeNode`].
pub const MAX_TREE_DEPTH: u8 = 32;

/// Hard upper bound on UTF-8 bytes retained for tree labels.
pub const MAX_TREE_LABEL_BYTES: usize = 512;

/// Maximum visual indent levels rendered before clamping to preserve readability.
const MAX_VISUAL_INDENT: u8 = 6;

fn sanitize_tree_text(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_TREE_LABEL_BYTES {
        let mut end = MAX_TREE_LABEL_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// One node entry inside a flat pre-order [`TreeView`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub id: u64,
    pub parent_index: Option<usize>,
    pub depth: u8,
    pub label: String,
    pub is_branch: bool,
    pub expanded: bool,
    pub disabled: bool,
}

impl TreeNode {
    /// Creates a branch node with sanitized text and clamped depth.
    #[must_use]
    pub fn branch(
        id: u64,
        parent_index: Option<usize>,
        depth: u8,
        label: impl Into<String>,
        expanded: bool,
    ) -> Self {
        Self {
            id,
            parent_index,
            depth: depth.min(MAX_TREE_DEPTH),
            label: sanitize_tree_text(&label.into()),
            is_branch: true,
            expanded,
            disabled: false,
        }
    }

    /// Creates a leaf node with sanitized text and clamped depth.
    #[must_use]
    pub fn leaf(id: u64, parent_index: Option<usize>, depth: u8, label: impl Into<String>) -> Self {
        Self {
            id,
            parent_index,
            depth: depth.min(MAX_TREE_DEPTH),
            label: sanitize_tree_text(&label.into()),
            is_branch: false,
            expanded: false,
            disabled: false,
        }
    }

    /// Marks this node disabled so keyboard activation skips it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Flat virtualized tree widget with fail-closed ancestor cycle checks (`0` Band 2 ops).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeView {
    widget_id: WidgetId,
    label: String,
    nodes: Vec<TreeNode>,
    active_visible: usize,
    viewport: VirtualViewport,
    line_height_px: u32,
    focused: bool,
}

impl TreeView {
    /// Creates a [`TreeView`] capped at `MAX_TREE_NODES`.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut nodes: Vec<TreeNode>,
        line_height_px: u32,
        viewport_h_px: u32,
    ) -> Self {
        nodes.truncate(MAX_TREE_NODES);
        for node in &mut nodes {
            node.depth = node.depth.min(MAX_TREE_DEPTH);
        }
        let lh = line_height_px.max(1);
        let mut tree = Self {
            widget_id,
            label: sanitize_tree_text(&label.into()),
            nodes,
            active_visible: 0,
            viewport: VirtualViewport::uniform(0, lh, viewport_h_px),
            line_height_px: lh,
            focused: false,
        };
        tree.sync_viewport();
        tree
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows all retained nodes.
    #[must_use]
    pub fn nodes(&self) -> &[TreeNode] {
        &self.nodes
    }

    /// Returns the active index within [`Self::visible_indices`].
    #[must_use]
    pub const fn active_visible_index(&self) -> usize {
        self.active_visible
    }

    /// Reports whether this widget owns keyboard focus.
    #[must_use]
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Borrows the underlying [`VirtualViewport`].
    #[must_use]
    pub const fn viewport(&self) -> &VirtualViewport {
        &self.viewport
    }

    /// Updates focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Returns visible node indices using iterative ancestor checks (guards against cycles).
    #[must_use]
    pub fn visible_indices(&self) -> Vec<usize> {
        let mut visible = Vec::new();
        for idx in 0..self.nodes.len() {
            if self.is_node_visible(idx) {
                visible.push(idx);
            }
        }
        visible
    }

    fn is_node_visible(&self, idx: usize) -> bool {
        let mut cur = idx;
        let mut steps = 0usize;
        while let Some(parent_idx) = self.nodes.get(cur).and_then(|n| n.parent_index) {
            if parent_idx >= cur || steps >= usize::from(MAX_TREE_DEPTH) {
                return false;
            }
            let Some(parent) = self.nodes.get(parent_idx) else {
                return false;
            };
            if !parent.is_branch || !parent.expanded {
                return false;
            }
            cur = parent_idx;
            steps += 1;
        }
        true
    }

    /// Returns the raw node index currently focused, if any.
    #[must_use]
    pub fn active_node_index(&self) -> Option<usize> {
        let visible = self.visible_indices();
        visible.get(self.active_visible).copied()
    }

    /// Writes node indices whose labels match `query` under Unicode folding.
    pub fn matching_node_indices(&self, query: &str, out: &mut Vec<usize>) {
        out.clear();
        for (idx, node) in self.nodes.iter().enumerate() {
            if folded_contains(&node.label, query) {
                out.push(idx);
            }
        }
    }

    fn sync_viewport(&mut self) {
        let count = self.visible_indices().len();
        let scroll = self.viewport.scroll_y_px();
        let vp_h = self.viewport.viewport_h_px();
        self.viewport = VirtualViewport::uniform(count, self.line_height_px, vp_h);
        self.viewport.set_scroll_y(scroll);
        if count == 0 {
            self.active_visible = 0;
        } else if self.active_visible >= count {
            self.active_visible = count - 1;
        }
        self.viewport.ensure_line_visible(self.active_visible);
    }

    fn move_visible(&mut self, forward: bool) -> bool {
        let visible = self.visible_indices();
        if visible.is_empty() {
            return false;
        }
        let start = self.active_visible.min(visible.len() - 1);
        let len = visible.len();
        for step in 1..=len {
            let next = if forward {
                (start + step) % len
            } else {
                (start + len - step) % len
            };
            if self.nodes.get(visible[next]).is_some_and(|n| !n.disabled) {
                let changed = next != start;
                self.active_visible = next;
                self.viewport.ensure_line_visible(self.active_visible);
                return changed;
            }
        }
        false
    }

    fn jump_edge(&mut self, last: bool) -> bool {
        let visible = self.visible_indices();
        let target = if last {
            visible
                .iter()
                .rposition(|&ni| self.nodes.get(ni).is_some_and(|n| !n.disabled))
        } else {
            visible
                .iter()
                .position(|&ni| self.nodes.get(ni).is_some_and(|n| !n.disabled))
        };
        let Some(pos) = target else {
            return false;
        };
        let changed = pos != self.active_visible;
        self.active_visible = pos;
        self.viewport.ensure_line_visible(pos);
        changed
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
        if !self.focused || self.nodes.is_empty() {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        match key {
            WidgetKey::Down => {
                if self.move_visible(true) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Up => {
                if self.move_visible(false) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Home => {
                if self.jump_edge(false) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::End => {
                if self.jump_edge(true) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Right => self.handle_right(),
            WidgetKey::Left => self.handle_left(),
            WidgetKey::Enter | WidgetKey::Char(' ') => self.handle_activate(),
            _ => WidgetAction::None,
        }
    }

    fn handle_right(&mut self) -> WidgetAction {
        let Some(node_idx) = self.active_node_index() else {
            return WidgetAction::None;
        };
        let Some(node) = self.nodes.get_mut(node_idx) else {
            return WidgetAction::None;
        };
        if node.disabled {
            return WidgetAction::None;
        }
        if node.is_branch && !node.expanded {
            node.expanded = true;
            self.sync_viewport();
            return WidgetAction::Redraw;
        }
        let visible = self.visible_indices();
        if let Some(pos) = visible.iter().position(|&ni| ni == node_idx)
            && let Some(&next_idx) = visible.get(pos + 1)
            && self
                .nodes
                .get(next_idx)
                .is_some_and(|n| n.parent_index == Some(node_idx) && !n.disabled)
        {
            self.active_visible = pos + 1;
            self.viewport.ensure_line_visible(self.active_visible);
            return WidgetAction::Redraw;
        }
        WidgetAction::None
    }

    fn handle_left(&mut self) -> WidgetAction {
        let Some(node_idx) = self.active_node_index() else {
            return WidgetAction::None;
        };
        let Some(node) = self.nodes.get_mut(node_idx) else {
            return WidgetAction::None;
        };
        if node.disabled {
            return WidgetAction::None;
        }
        if node.is_branch && node.expanded {
            node.expanded = false;
            self.sync_viewport();
            return WidgetAction::Redraw;
        }
        let parent_opt = node.parent_index;
        if let Some(parent_idx) = parent_opt {
            let visible = self.visible_indices();
            if let Some(pos) = visible.iter().position(|&ni| ni == parent_idx) {
                self.active_visible = pos;
                self.viewport.ensure_line_visible(pos);
                return WidgetAction::Redraw;
            }
        }
        WidgetAction::None
    }

    fn handle_activate(&mut self) -> WidgetAction {
        let Some(node_idx) = self.active_node_index() else {
            return WidgetAction::None;
        };
        let Some(node) = self.nodes.get_mut(node_idx) else {
            return WidgetAction::None;
        };
        if node.disabled {
            return WidgetAction::None;
        }
        if node.is_branch {
            node.expanded = !node.expanded;
            self.sync_viewport();
        }
        WidgetAction::Activated {
            widget_id: self.widget_id,
            item_index: node_idx,
        }
    }

    /// Paints only visible rows (`O(visible)`), scrollbar, hit entry, and ARIA nodes.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));
        let row_h = self.line_height_px.max(cell_h);

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: bounds,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;

        let visible = self.visible_indices();
        let vis_count = visible.len();
        let max_rows = (bounds.height / row_h).max(1) as usize;
        let first_vis = (self.viewport.scroll_y_px() / row_h) as usize;
        let end_vis = first_vis.saturating_add(max_rows).min(vis_count);
        let range = first_vis.min(vis_count)..end_vis;

        let mut aria_rows = Vec::with_capacity(range.len());
        for (slot, vis_idx) in range.clone().enumerate() {
            let Some(&node_idx) = visible.get(vis_idx) else {
                continue;
            };
            let Some(node) = self.nodes.get(node_idx) else {
                continue;
            };
            let is_active = vis_idx == self.active_visible;
            let row_y = bounds.y.saturating_add(
                i32::try_from(u32::try_from(slot).unwrap_or(0).saturating_mul(row_h))
                    .unwrap_or(i32::MAX),
            );
            let row_rect = Rect::new(bounds.x, row_y, bounds.width.saturating_sub(8), row_h);
            let row_bg = if is_active && !node.disabled {
                tokens.selection_bg
            } else {
                bg
            };
            let row_fg = if node.disabled {
                tokens.disabled_fg
            } else if is_active {
                tokens.selection_fg
            } else {
                tokens.status_info
            };

            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: row_rect,
                color_argb: row_bg,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
                border_width_px: 0,
                border_argb: 0,
            })?;
            if self.focused && is_active && !node.disabled {
                let y1 = row_rect
                    .y
                    .saturating_add(i32::try_from(row_rect.height).unwrap_or(i32::MAX));
                let x1 = row_rect
                    .x
                    .saturating_add(i32::try_from(row_rect.width).unwrap_or(i32::MAX));
                ctx.push_chrome_op(DisplayOp::HairlineRule {
                    x0: row_rect.x,
                    y0: y1,
                    x1,
                    y1,
                    color_argb: tokens.focus_ring,
                })?;
            }

            let indent_levels = usize::from(node.depth.min(MAX_VISUAL_INDENT));
            let indent = "  ".repeat(indent_levels);
            let marker = if node.is_branch {
                if node.expanded { "[-]" } else { "[+]" }
            } else {
                " * "
            };
            let text = format!("{indent}{marker} {}", node.label);
            let inner_w = row_rect.width.saturating_sub(4);
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let text_rect = Rect::new(
                row_rect.x.saturating_add(2),
                row_rect.y,
                inner_w,
                cell_h.min(row_rect.height),
            );
            let _ = ctx.push_glyph_slab_text(text_rect, cols, 1, row_fg, row_bg, &text)?;
            aria_rows.push((node, row_rect, is_active));
        }

        if vis_count > max_rows {
            self.viewport
                .emit_scrollbar_with_context(bounds, bg, tokens.focus_ring, ctx)?;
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
                "",
                "",
            );
            for (node, row_rect, is_active) in aria_rows {
                if node.id == 0 {
                    continue;
                }
                let mut flags = A11yStateFlags::default();
                if node.is_branch && node.expanded {
                    flags = flags.with(A11yStateFlags::EXPANDED);
                }
                if is_active {
                    flags = flags.with(A11yStateFlags::SELECTED);
                }
                if node.disabled {
                    flags = flags.with(A11yStateFlags::DISABLED);
                }
                let _ = aria.push_node(
                    node.id,
                    Some(self.widget_id.0),
                    A11yRole::Option,
                    row_rect,
                    flags,
                    A11yLivePoliteness::Off,
                    &node.label,
                    "",
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for TreeView {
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
