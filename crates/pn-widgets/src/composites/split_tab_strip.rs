//! [`SplitTabStrip`] composite wrapping [`SplitRatioKernel`] and [`RovingFocus`] (`ADR-0010`).

use pn_core::{
    A11yLivePoliteness, A11yNodeSpec, A11yRole, A11yStateFlags, DisplayListError, DisplayOp, Rect,
    RenderBand, WidgetEvent, WidgetId, WidgetKey, strip_unsafe_ui_chars,
};
use pn_layout::FlexDirection;

use crate::primitives::{
    PaintContext, RovingFocus, SplitRatioKernel, SurfaceMetrics, SurfaceProfile, WidgetAction,
};

/// Hard upper bound on tabs retained inside one [`SplitTabStrip`].
pub const MAX_SPLIT_TABS: usize = 64;

/// Hard upper bound on UTF-8 bytes retained for strip and tab labels.
pub const MAX_TAB_LABEL_BYTES: usize = 256;

fn sanitize_bounded(raw: &str, max_bytes: usize) -> String {
    let mut cleaned = strip_unsafe_ui_chars(raw);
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
    if base <= u64::MAX - 3_000_000 {
        base + offset
    } else {
        offset
    }
}

/// One tab header entry inside a [`SplitTabStrip`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabItem {
    pub id: u64,
    pub label: String,
    pub disabled: bool,
}

impl TabItem {
    /// Creates a sanitized enabled tab item.
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>) -> Self {
        Self {
            id,
            label: sanitize_bounded(&label.into(), MAX_TAB_LABEL_BYTES),
            disabled: false,
        }
    }

    /// Marks this tab disabled so roving navigation and selection skip it.
    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Computed rectangles for one [`SplitTabStrip`] frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitTabLayout {
    pub strip: Rect,
    pub primary_pane: Rect,
    pub splitter: Rect,
    pub secondary_pane: Rect,
    pub collapsed: bool,
}

/// Composite tab strip + resizable split-pane frame collapsing to one column on `MobileTablet`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitTabStrip {
    widget_id: WidgetId,
    label: String,
    tabs: Vec<TabItem>,
    active_tab: usize,
    tab_focus: RovingFocus,
    split: SplitRatioKernel,
    focused: bool,
}

impl SplitTabStrip {
    /// Creates a [`SplitTabStrip`] with clamped initial split ratio in basis points.
    #[must_use]
    pub fn new(
        widget_id: WidgetId,
        label: impl Into<String>,
        mut tabs: Vec<TabItem>,
        direction: FlexDirection,
        ratio_bp: u16,
        gap_px: u32,
    ) -> Self {
        tabs.truncate(MAX_SPLIT_TABS);
        let mut strip = Self {
            widget_id,
            label: sanitize_bounded(&label.into(), MAX_TAB_LABEL_BYTES),
            active_tab: 0,
            tab_focus: RovingFocus::new(tabs.len()),
            tabs,
            split: SplitRatioKernel::new(direction, ratio_bp, gap_px),
            focused: false,
        };
        if let Some(first) = strip.tabs.iter().position(|t| !t.disabled) {
            strip.active_tab = first;
            for _ in 0..first {
                let _ = strip.tab_focus.move_next();
            }
        }
        strip
    }

    /// Returns the stable widget identifier.
    #[must_use]
    pub const fn widget_id(&self) -> WidgetId {
        self.widget_id
    }

    /// Borrows configured tabs.
    #[must_use]
    pub fn tabs(&self) -> &[TabItem] {
        &self.tabs
    }

    /// Returns the currently selected tab index.
    #[must_use]
    pub const fn active_tab(&self) -> usize {
        self.active_tab
    }

    /// Returns the currently focused tab index.
    #[must_use]
    pub const fn focused_tab(&self) -> usize {
        self.tab_focus.index()
    }

    /// Borrows the underlying [`SplitRatioKernel`].
    #[must_use]
    pub const fn split(&self) -> &SplitRatioKernel {
        &self.split
    }

    /// Updates focus ownership.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Selects `index` when enabled and emits `WidgetAction::Activated`.
    pub fn select_tab(&mut self, index: usize) -> WidgetAction {
        let Some(tab) = self.tabs.get(index) else {
            return WidgetAction::None;
        };
        if tab.disabled {
            return WidgetAction::None;
        }
        self.active_tab = index;
        self.tab_focus.move_home();
        for _ in 0..index {
            let _ = self.tab_focus.move_next();
        }
        WidgetAction::Activated {
            widget_id: self.widget_id,
            item_index: index,
        }
    }

    /// Previews a splitter drag ratio without committing until [`Self::commit_splitter_drag`].
    pub fn preview_splitter_ratio(&mut self, ratio_bp: u16) {
        self.split.set_preview_bp(ratio_bp);
    }

    /// Commits any pending splitter preview and returns `WidgetAction::SplitChanged`.
    pub fn commit_splitter_drag(&mut self) -> WidgetAction {
        let ratio_bp = self.split.commit_preview();
        WidgetAction::SplitChanged {
            widget_id: self.widget_id,
            ratio_bp,
        }
    }

    /// Reverts any uncommitted splitter drag preview (e.g. on `SafetyModal` mount).
    pub fn revert_splitter_drag(&mut self) {
        self.split.revert_preview();
    }

    /// Nudges the committed split ratio by `delta_bp`, clamped to `500..=9500`.
    ///
    /// The sum saturates at the `i32` bounds before the clamp, so an extreme delta pins
    /// the ratio to the nearest edge.
    pub fn nudge_split(&mut self, delta_bp: i32) -> WidgetAction {
        let next = i32::from(self.split.ratio_bp())
            .saturating_add(delta_bp)
            .clamp(
                i32::from(SplitRatioKernel::MIN_RATIO_BP),
                i32::from(SplitRatioKernel::MAX_RATIO_BP),
            ) as u16;
        self.split.set_preview_bp(next);
        let ratio_bp = self.split.commit_preview();
        WidgetAction::SplitChanged {
            widget_id: self.widget_id,
            ratio_bp,
        }
    }

    /// Computes strip, primary pane, splitter, and secondary pane rects.
    ///
    /// Collapses to a single column on `SurfaceProfile::MobileTablet` (`DEG-MOB-SHEET`).
    #[must_use]
    pub fn compute_layout(&self, bounds: Rect, metrics: &SurfaceMetrics) -> SplitTabLayout {
        let strip_h = u32::from(metrics.min_target_pt.max(metrics.cell_h.saturating_add(8)))
            .min(bounds.height);
        let strip = Rect::new(bounds.x, bounds.y, bounds.width, strip_h);
        let body = Rect::new(
            bounds.x,
            bounds
                .y
                .saturating_add(i32::try_from(strip_h).unwrap_or(i32::MAX)),
            bounds.width,
            bounds.height.saturating_sub(strip_h),
        );
        if metrics.profile == SurfaceProfile::MobileTablet {
            return SplitTabLayout {
                strip,
                primary_pane: body,
                splitter: Rect::new(0, 0, 0, 0),
                secondary_pane: Rect::new(0, 0, 0, 0),
                collapsed: true,
            };
        }
        let [primary_pane, secondary_pane] = self.split.layout(body);
        let splitter_x = primary_pane
            .x
            .saturating_add(i32::try_from(primary_pane.width).unwrap_or(i32::MAX));
        let gap_w = secondary_pane.x.saturating_sub(splitter_x).max(0) as u32;
        let splitter = if gap_w > 0 {
            Rect::new(splitter_x, body.y, gap_w, body.height)
        } else {
            let splitter_y = primary_pane
                .y
                .saturating_add(i32::try_from(primary_pane.height).unwrap_or(i32::MAX));
            Rect::new(
                primary_pane.x,
                splitter_y,
                body.width,
                secondary_pane.y.saturating_sub(splitter_y).max(0) as u32,
            )
        };
        SplitTabLayout {
            strip,
            primary_pane,
            splitter,
            secondary_pane,
            collapsed: false,
        }
    }

    /// Handles normalized keyboard and focus events for tab switching.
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
        if !self.focused || self.tabs.is_empty() {
            return WidgetAction::None;
        }
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return WidgetAction::None;
        };
        if modifiers.ctrl || modifiers.alt || modifiers.meta {
            return WidgetAction::None;
        }
        match key {
            WidgetKey::Right => {
                if self.move_enabled(true) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Left => {
                if self.move_enabled(false) {
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Home => {
                if let Some(first) = self.tabs.iter().position(|t| !t.disabled) {
                    self.tab_focus.move_home();
                    for _ in 0..first {
                        let _ = self.tab_focus.move_next();
                    }
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::End => {
                if let Some(last) = self.tabs.iter().rposition(|t| !t.disabled) {
                    self.tab_focus.move_home();
                    for _ in 0..last {
                        let _ = self.tab_focus.move_next();
                    }
                    WidgetAction::Redraw
                } else {
                    WidgetAction::None
                }
            }
            WidgetKey::Enter | WidgetKey::Char(' ') => self.select_tab(self.tab_focus.index()),
            _ => WidgetAction::None,
        }
    }

    fn move_enabled(&mut self, forward: bool) -> bool {
        let len = self.tabs.len();
        if len == 0 {
            return false;
        }
        let start = self.tab_focus.index();
        for _ in 0..len {
            let next = if forward {
                self.tab_focus.move_next()
            } else {
                self.tab_focus.move_prev()
            };
            if self.tabs.get(next).is_some_and(|t| !t.disabled) {
                return next != start || !self.tabs[start].disabled;
            }
        }
        false
    }

    /// Emits tab strip chrome, glyphs, splitter hairline, hit entry, and ARIA nodes.
    pub fn paint(&self, ctx: &mut PaintContext<'_>, bounds: Rect) -> Result<(), DisplayListError> {
        let render = *ctx.render();
        let tokens = render.tokens;
        let bg = render.bg_canvas();
        let layout = self.compute_layout(bounds, &render.metrics);
        let cell_w = u32::from(render.metrics.cell_w.max(1));
        let cell_h = u32::from(render.metrics.cell_h.max(1));

        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: layout.strip,
            color_argb: bg,
            radius_px: crate::CANONICAL_WIDGET_DEFAULTS.control_radius_px,
            border_width_px: 0,
            border_argb: 0,
        })?;
        let strip_y1 = layout
            .strip
            .y
            .saturating_add(i32::try_from(layout.strip.height).unwrap_or(i32::MAX));
        let strip_x1 = layout
            .strip
            .x
            .saturating_add(i32::try_from(layout.strip.width).unwrap_or(i32::MAX));
        ctx.push_chrome_op(DisplayOp::HairlineRule {
            x0: layout.strip.x,
            y0: strip_y1,
            x1: strip_x1,
            y1: strip_y1,
            color_argb: tokens.status_info,
        })?;

        let count = self.tabs.len().max(1);
        let tab_w = (layout.strip.width / u32::try_from(count).unwrap_or(1).max(1)).max(1);
        let mut tx = layout.strip.x;
        let mut tab_rects = Vec::with_capacity(self.tabs.len());
        for (idx, tab) in self.tabs.iter().enumerate() {
            let tr = Rect::new(tx, layout.strip.y, tab_w, layout.strip.height);
            tab_rects.push(tr);
            let is_selected = idx == self.active_tab && !tab.disabled;
            let is_focused = self.focused && idx == self.tab_focus.index() && !tab.disabled;
            let tab_bg = if is_selected { tokens.selection_bg } else { bg };
            let tab_fg = if tab.disabled {
                tokens.disabled_fg
            } else if is_selected {
                tokens.selection_fg
            } else if is_focused {
                tokens.focus_ring
            } else {
                tokens.status_info
            };
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: tr,
                color_argb: tab_bg,
                radius_px: crate::CANONICAL_WIDGET_DEFAULTS.inner_radius_px,
                border_width_px: 0,
                border_argb: 0,
            })?;
            if is_selected || is_focused {
                let underline_color = if is_focused {
                    tokens.focus_ring
                } else {
                    tokens.status_info
                };
                ctx.push_chrome_op(DisplayOp::HairlineRule {
                    x0: tr.x,
                    y0: strip_y1,
                    x1: tr
                        .x
                        .saturating_add(i32::try_from(tr.width).unwrap_or(i32::MAX)),
                    y1: strip_y1,
                    color_argb: underline_color,
                })?;
            }
            let marker = if tab.disabled {
                "[-]"
            } else if is_selected {
                "[x]"
            } else if is_focused {
                " > "
            } else {
                "   "
            };
            let label = format!("{marker} {}", tab.label);
            let inner_w = tr.width.saturating_sub(4);
            let cols = (inner_w / cell_w).max(1).min(u32::from(u16::MAX)) as u16;
            let pad_y = tr.height.saturating_sub(cell_h) / 2;
            let text_rect = Rect::new(
                tr.x.saturating_add(2),
                tr.y.saturating_add(i32::try_from(pad_y).unwrap_or(i32::MAX)),
                inner_w,
                cell_h.min(tr.height),
            );
            let _ = ctx.push_glyph_slab_text(text_rect, cols, 1, tab_fg, tab_bg, &label)?;
            tx = tx.saturating_add(i32::try_from(tab_w).unwrap_or(i32::MAX));
        }

        if !layout.collapsed && layout.splitter.width > 0 && layout.splitter.height > 0 {
            if layout.splitter.width > layout.splitter.height {
                let sy = layout
                    .splitter
                    .y
                    .saturating_add(i32::try_from(layout.splitter.height / 2).unwrap_or(i32::MAX));
                ctx.push_chrome_op(DisplayOp::HairlineRule {
                    x0: layout.splitter.x,
                    y0: sy,
                    x1: layout
                        .splitter
                        .x
                        .saturating_add(i32::try_from(layout.splitter.width).unwrap_or(i32::MAX)),
                    y1: sy,
                    color_argb: tokens.focus_ring,
                })?;
            } else {
                let sx = layout
                    .splitter
                    .x
                    .saturating_add(i32::try_from(layout.splitter.width / 2).unwrap_or(i32::MAX));
                ctx.push_chrome_op(DisplayOp::HairlineRule {
                    x0: sx,
                    y0: layout.splitter.y,
                    x1: sx,
                    y1: layout
                        .splitter
                        .y
                        .saturating_add(i32::try_from(layout.splitter.height).unwrap_or(i32::MAX)),
                    color_argb: tokens.focus_ring,
                })?;
            }
        }

        let _ = ctx.register_hit(self.widget_id, RenderBand::GlyphGrid, bounds);
        if let Some(aria) = ctx.aria_mut() {
            let mut flags = A11yStateFlags::default();
            if self.focused {
                flags = flags.with(A11yStateFlags::FOCUSED);
            }
            let _ = aria.push_node(
                self.widget_id.0,
                None,
                A11yRole::TabList,
                layout.strip,
                flags,
                A11yLivePoliteness::Off,
                &self.label,
                "",
                "",
            );
            for (idx, (tab, tr)) in self.tabs.iter().zip(tab_rects.iter().copied()).enumerate() {
                if tab.id == 0 {
                    continue;
                }
                let mut tflags = A11yStateFlags::default();
                if tab.disabled {
                    tflags = tflags.with(A11yStateFlags::DISABLED);
                }
                if idx == self.active_tab && !tab.disabled {
                    tflags = tflags.with(A11yStateFlags::SELECTED);
                }
                if self.focused && idx == self.tab_focus.index() && !tab.disabled {
                    tflags = tflags.with(A11yStateFlags::FOCUSED);
                }
                let _ = aria.push_node(
                    tab.id,
                    Some(self.widget_id.0),
                    A11yRole::Tab,
                    tr,
                    tflags,
                    A11yLivePoliteness::Off,
                    &tab.label,
                    "",
                    "",
                );
            }
            let primary_panel_id = synthetic_child_id(self.widget_id.0, 1_000_000);
            let _ = aria.push_node(
                primary_panel_id,
                Some(self.widget_id.0),
                A11yRole::TabPanel,
                layout.primary_pane,
                A11yStateFlags::default(),
                A11yLivePoliteness::Off,
                "Primary Panel",
                "",
                "",
            );
            if !layout.collapsed {
                let splitter_id = synthetic_child_id(self.widget_id.0, 2_000_000);
                let ratio_desc = format!("{}%", self.split.effective_ratio_bp() / 100);
                let _ = aria.push_node(
                    splitter_id,
                    Some(self.widget_id.0),
                    A11yRole::Splitter,
                    layout.splitter,
                    A11yStateFlags::default(),
                    A11yLivePoliteness::Off,
                    "Pane Splitter",
                    &ratio_desc,
                    "",
                );
                let secondary_panel_id = synthetic_child_id(self.widget_id.0, 3_000_000);
                let _ = aria.push_node(
                    secondary_panel_id,
                    Some(self.widget_id.0),
                    A11yRole::TabPanel,
                    layout.secondary_pane,
                    A11yStateFlags::default(),
                    A11yLivePoliteness::Off,
                    "Secondary Panel",
                    "",
                    "",
                );
            }
        }
        Ok(())
    }
}

impl A11yNodeSpec for SplitTabStrip {
    fn a11y_id(&self) -> u64 {
        self.widget_id.0
    }

    fn a11y_role(&self) -> A11yRole {
        A11yRole::TabList
    }

    fn a11y_label(&self) -> &str {
        &self.label
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::{HitMap, RenderContext};
    use pn_core::{AriaMirrorBuilder, SrxDisplayList};
    use pn_sbc::SbcThemeId;

    #[test]
    fn split_tab_strip_caps_tabs_orients_column_splitter_and_avoids_id_collision() {
        let huge = format!("t{}", "😀".repeat(MAX_TAB_LABEL_BYTES));
        let tabs: Vec<TabItem> = (0..MAX_SPLIT_TABS + 16)
            .map(|i| TabItem::new(i as u64 + 1, &huge))
            .collect();
        let strip = SplitTabStrip::new(
            WidgetId(u64::MAX),
            &huge,
            tabs,
            FlexDirection::Column,
            5_000,
            6,
        );
        assert_eq!(strip.tabs().len(), MAX_SPLIT_TABS);
        assert!(strip.a11y_label().len() <= MAX_TAB_LABEL_BYTES);
        assert_eq!(strip.a11y_label().len() % 4, 1);

        let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::new();
        let mut shaped_runs = Vec::new();
        let mut hit_map = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut hit_map,
            Some(&mut aria),
            &render,
        );
        assert!(strip.paint(&mut ctx, Rect::new(0, 0, 400, 300)).is_ok());

        // Column-mode splitter emits a horizontal HairlineRule (y0 == y1 && x1 > x0).
        let has_horizontal_splitter = list.ops().iter().any(|t| match t.op {
            DisplayOp::HairlineRule { x0, y0, x1, y1, .. } => {
                y0 == y1 && y0 > 32 && x1.saturating_sub(x0) == 400
            }
            _ => false,
        });
        assert!(has_horizontal_splitter);

        let snap = aria.finish();
        let synth_ids: Vec<u64> = snap
            .nodes
            .iter()
            .filter(|n| matches!(n.role, A11yRole::TabPanel | A11yRole::Splitter))
            .map(|n| n.id)
            .collect();
        assert_eq!(synth_ids, vec![1_000_000, 2_000_000, 3_000_000]);
    }
}
