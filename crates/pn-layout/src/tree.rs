//! Integer Flex/Split [`LayoutTree`] capped at `10,000` chrome nodes.

use core::fmt;

use pn_core::Rect;

/// Hard upper bound on nodes inside one [`LayoutTree`].
pub const MAX_LAYOUT_NODES: usize = 10_000;

/// Stable index identifying a node inside [`LayoutTree`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LayoutNodeId(pub usize);

/// Main layout axis for child distribution.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlexDirection {
    Row,
    Column,
}

/// Sizing constraint along an axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SizeSpec {
    Fixed(u32),
    Fill(u16),
    MinMax { min: u32, max: u32 },
}

/// Edge padding insets in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Insets {
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
    pub left: u32,
}

impl Insets {
    /// Zero padding on all four edges.
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            top: 0,
            right: 0,
            bottom: 0,
            left: 0,
        }
    }

    /// Equal padding on all four edges.
    #[must_use]
    pub const fn all(v: u32) -> Self {
        Self {
            top: v,
            right: v,
            bottom: v,
            left: v,
        }
    }
}

/// Style properties assigned to one layout node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutStyle {
    pub direction: FlexDirection,
    pub width: SizeSpec,
    pub height: SizeSpec,
    pub padding: Insets,
    pub gap: u32,
    pub hidden: bool,
}

impl Default for LayoutStyle {
    fn default() -> Self {
        Self {
            direction: FlexDirection::Row,
            width: SizeSpec::Fill(1),
            height: SizeSpec::Fill(1),
            padding: Insets::zero(),
            gap: 0,
            hidden: false,
        }
    }
}

/// Final computed rectangle for one node inside [`LayoutTree`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComputedBox {
    pub id: LayoutNodeId,
    pub rect: Rect,
    pub visible: bool,
}

/// Validation errors returned by [`LayoutTree`] operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutError {
    /// Tree reached [`MAX_LAYOUT_NODES`].
    CapacityExceeded { max: usize },
    /// Referenced parent node does not exist.
    InvalidParent(LayoutNodeId),
    /// Cannot compute layout for an empty tree.
    EmptyTree,
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CapacityExceeded { max } => {
                write!(f, "layout tree capacity exceeded ({max} nodes)")
            }
            Self::InvalidParent(id) => write!(f, "invalid layout parent node {}", id.0),
            Self::EmptyTree => f.write_str("cannot compute layout for an empty tree"),
        }
    }
}

impl core::error::Error for LayoutError {}

#[derive(Clone, Debug)]
struct LayoutNode {
    style: LayoutStyle,
    children: Vec<LayoutNodeId>,
}

/// Retained integer Flex/Split layout tree with deterministic remainder distribution.
#[derive(Clone, Debug, Default)]
pub struct LayoutTree {
    nodes: Vec<LayoutNode>,
    active_len: usize,
    root: Option<LayoutNodeId>,
    scratch_stack: Vec<(LayoutNodeId, Rect, bool)>,
    scratch_visible: Vec<LayoutNodeId>,
    scratch_sizes: Vec<u32>,
    scratch_jobs: Vec<(LayoutNodeId, Rect, bool)>,
}

impl LayoutTree {
    /// Creates an empty layout tree.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            nodes: Vec::new(),
            active_len: 0,
            root: None,
            scratch_stack: Vec::new(),
            scratch_visible: Vec::new(),
            scratch_sizes: Vec::new(),
            scratch_jobs: Vec::new(),
        }
    }

    fn alloc_node(&mut self, style: LayoutStyle) -> Result<LayoutNodeId, LayoutError> {
        if self.active_len >= MAX_LAYOUT_NODES {
            return Err(LayoutError::CapacityExceeded {
                max: MAX_LAYOUT_NODES,
            });
        }
        let id = LayoutNodeId(self.active_len);
        if let Some(slot) = self.nodes.get_mut(self.active_len) {
            slot.style = style;
            slot.children.clear();
        } else {
            self.nodes.push(LayoutNode {
                style,
                children: Vec::new(),
            });
        }
        self.active_len += 1;
        Ok(id)
    }

    /// Inserts the root node (or replaces the active root handle if already populated).
    pub fn add_root(&mut self, style: LayoutStyle) -> Result<LayoutNodeId, LayoutError> {
        let id = self.alloc_node(style)?;
        self.root = Some(id);
        Ok(id)
    }

    /// Appends a child node under `parent`.
    pub fn add_child(
        &mut self,
        parent: LayoutNodeId,
        style: LayoutStyle,
    ) -> Result<LayoutNodeId, LayoutError> {
        if self.active_len >= MAX_LAYOUT_NODES {
            return Err(LayoutError::CapacityExceeded {
                max: MAX_LAYOUT_NODES,
            });
        }
        if parent.0 >= self.active_len {
            return Err(LayoutError::InvalidParent(parent));
        }
        let id = self.alloc_node(style)?;
        self.nodes[parent.0].children.push(id);
        Ok(id)
    }

    /// Updates style properties on an existing node.
    pub fn set_style(&mut self, id: LayoutNodeId, style: LayoutStyle) -> bool {
        if id.0 >= self.active_len {
            return false;
        }
        if let Some(node) = self.nodes.get_mut(id.0) {
            node.style = style;
            true
        } else {
            false
        }
    }

    /// Clears all active nodes while retaining backing allocations for zero-alloc rebuilds.
    pub fn clear(&mut self) {
        for node in self.nodes.iter_mut().take(self.active_len) {
            node.children.clear();
        }
        self.active_len = 0;
        self.root = None;
        self.scratch_stack.clear();
        self.scratch_visible.clear();
        self.scratch_sizes.clear();
        self.scratch_jobs.clear();
    }

    /// Returns total node count in the tree.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.active_len
    }

    /// Reports whether zero nodes exist.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.active_len == 0
    }

    /// Computes non-overlapping integer boxes into caller-owned `out`, reusing scratch buffers.
    ///
    /// Clamps the `viewport` extent so `x + width` and `y + height` are at most `i32::MAX + 1`.
    pub fn compute_into(
        &mut self,
        viewport: Rect,
        out: &mut Vec<ComputedBox>,
    ) -> Result<(), LayoutError> {
        let root = self.root.ok_or(LayoutError::EmptyTree)?;
        let active_len = self.active_len;
        let nodes = &self.nodes[..active_len];
        compute_with_scratch(
            nodes,
            root,
            viewport,
            out,
            &mut self.scratch_stack,
            &mut self.scratch_visible,
            &mut self.scratch_sizes,
            &mut self.scratch_jobs,
        );
        Ok(())
    }

    /// Computes non-overlapping integer boxes for every node within `viewport`.
    ///
    /// Clamps the `viewport` extent so `x + width` and `y + height` are at most `i32::MAX + 1`.
    pub fn compute(&self, viewport: Rect) -> Result<Vec<ComputedBox>, LayoutError> {
        let root = self.root.ok_or(LayoutError::EmptyTree)?;
        let mut out = Vec::new();
        let mut stack = Vec::new();
        let mut visible = Vec::new();
        let mut sizes = Vec::new();
        let mut jobs = Vec::new();
        compute_with_scratch(
            &self.nodes[..self.active_len],
            root,
            viewport,
            &mut out,
            &mut stack,
            &mut visible,
            &mut sizes,
            &mut jobs,
        );
        Ok(out)
    }
}

#[allow(clippy::too_many_arguments)]
fn compute_with_scratch(
    nodes: &[LayoutNode],
    root: LayoutNodeId,
    viewport: Rect,
    out: &mut Vec<ComputedBox>,
    stack: &mut Vec<(LayoutNodeId, Rect, bool)>,
    visible_children: &mut Vec<LayoutNodeId>,
    sizes: &mut Vec<u32>,
    child_jobs: &mut Vec<(LayoutNodeId, Rect, bool)>,
) {
    let viewport = fit_rect(viewport);
    out.clear();
    out.resize(
        nodes.len(),
        ComputedBox {
            id: LayoutNodeId(0),
            rect: Rect::new(0, 0, 0, 0),
            visible: false,
        },
    );
    for (idx, item) in out.iter_mut().enumerate() {
        item.id = LayoutNodeId(idx);
    }

    stack.clear();
    stack.push((root, viewport, true));
    while let Some((id, rect, ancestor_vis)) = stack.pop() {
        let Some(node) = nodes.get(id.0) else {
            continue;
        };
        let visible = ancestor_vis && !node.style.hidden;
        if !visible {
            out[id.0] = ComputedBox {
                id,
                rect: Rect::new(0, 0, 0, 0),
                visible: false,
            };
            for &child in node.children.iter().rev() {
                stack.push((child, Rect::new(0, 0, 0, 0), false));
            }
            continue;
        }

        out[id.0] = ComputedBox {
            id,
            rect,
            visible: true,
        };
        visible_children.clear();
        for &child in &node.children {
            if nodes.get(child.0).is_some_and(|n| !n.style.hidden) {
                visible_children.push(child);
            }
        }
        for &child in node.children.iter().rev() {
            if nodes.get(child.0).is_some_and(|n| n.style.hidden) {
                stack.push((child, Rect::new(0, 0, 0, 0), false));
            }
        }
        if visible_children.is_empty() {
            continue;
        }

        let pad = node.style.padding;
        let inner_x = saturating_add_u32(rect.x, pad.left.min(rect.width));
        let inner_y = saturating_add_u32(rect.y, pad.top.min(rect.height));
        let inner_w = rect
            .width
            .saturating_sub(pad.left.saturating_add(pad.right));
        let inner_h = rect
            .height
            .saturating_sub(pad.top.saturating_add(pad.bottom));
        let n = visible_children.len();
        let gap_count = u32::try_from(n.saturating_sub(1)).unwrap_or(u32::MAX);
        let total_gap = node.style.gap.saturating_mul(gap_count);
        let is_row = node.style.direction == FlexDirection::Row;
        let main_avail = if is_row { inner_w } else { inner_h }.saturating_sub(total_gap);

        sizes.clear();
        sizes.resize(n, 0u32);
        let mut used_fixed = 0u32;
        let mut total_weight = 0u64;
        let mut last_fill_idx: Option<usize> = None;

        for (i, &cid) in visible_children.iter().enumerate() {
            let spec = if is_row {
                nodes[cid.0].style.width
            } else {
                nodes[cid.0].style.height
            };
            match spec {
                SizeSpec::Fixed(v) => {
                    let take = v.min(main_avail.saturating_sub(used_fixed));
                    sizes[i] = take;
                    used_fixed = used_fixed.saturating_add(take);
                }
                SizeSpec::MinMax { min, max } => {
                    let clamped_min = min.min(max);
                    let take = clamped_min.min(main_avail.saturating_sub(used_fixed));
                    sizes[i] = take;
                    used_fixed = used_fixed.saturating_add(take);
                }
                SizeSpec::Fill(weight) => {
                    total_weight = total_weight.saturating_add(u64::from(weight.max(1)));
                    last_fill_idx = Some(i);
                }
            }
        }

        let remaining = main_avail.saturating_sub(used_fixed);
        if total_weight > 0 && remaining > 0 {
            let mut distributed = 0u32;
            for (i, &cid) in visible_children.iter().enumerate() {
                let spec = if is_row {
                    nodes[cid.0].style.width
                } else {
                    nodes[cid.0].style.height
                };
                if let SizeSpec::Fill(weight) = spec {
                    let share = if last_fill_idx == Some(i) {
                        remaining.saturating_sub(distributed)
                    } else {
                        ((u64::from(remaining) * u64::from(weight.max(1))) / total_weight) as u32
                    };
                    sizes[i] = share;
                    distributed = distributed.saturating_add(share);
                }
            }
        }

        let mut cursor = if is_row { inner_x } else { inner_y };
        child_jobs.clear();
        for (i, &cid) in visible_children.iter().enumerate() {
            let child_rect = if is_row {
                let h = match nodes[cid.0].style.height {
                    SizeSpec::Fixed(v) => v.min(inner_h),
                    SizeSpec::MinMax { min, max } => {
                        let lo = min.min(max);
                        inner_h.clamp(lo, max).min(inner_h)
                    }
                    SizeSpec::Fill(_) => inner_h,
                };
                Rect::new(cursor, inner_y, sizes[i], h)
            } else {
                let w = match nodes[cid.0].style.width {
                    SizeSpec::Fixed(v) => v.min(inner_w),
                    SizeSpec::MinMax { min, max } => {
                        let lo = min.min(max);
                        inner_w.clamp(lo, max).min(inner_w)
                    }
                    SizeSpec::Fill(_) => inner_w,
                };
                Rect::new(inner_x, cursor, w, sizes[i])
            };
            child_jobs.push((cid, child_rect, true));
            cursor = saturating_add_u32(cursor, sizes[i].saturating_add(node.style.gap));
        }
        for job in child_jobs.drain(..).rev() {
            stack.push(job);
        }
    }
}

fn saturating_add_u32(coord: i32, delta: u32) -> i32 {
    let sum = i64::from(coord).saturating_add(i64::from(delta));
    i32::try_from(sum).unwrap_or(if sum < 0 { i32::MIN } else { i32::MAX })
}

/// Returns the largest extent from `origin` so `origin + extent` is at most `i32::MAX + 1`.
fn fit(origin: i32) -> u32 {
    u32::try_from(i64::from(i32::MAX) - i64::from(origin) + 1).unwrap_or(u32::MAX)
}

/// Clamps `rect` so `x + width` and `y + height` are at most `i32::MAX + 1`.
fn fit_rect(rect: Rect) -> Rect {
    Rect::new(
        rect.x,
        rect.y,
        rect.width.min(fit(rect.x)),
        rect.height.min(fit(rect.y)),
    )
}

/// Partitions `container` into two non-overlapping rects with zero heap allocation.
///
/// Clamps the `container` extent so `x + width` and `y + height` are at most `i32::MAX + 1`.
///
/// Uses the exact same clamping (`0.05..=0.95`, non-finite -> `0.5`) and floor rounding
/// as [`split_pane_rects`] for a two-element ratio slice.
#[must_use]
pub fn split_pane_rects_pair(
    container: Rect,
    direction: FlexDirection,
    first_ratio: f32,
    second_ratio: f32,
    gap_px: u32,
) -> [Rect; 2] {
    let container = fit_rect(container);
    let is_row = direction == FlexDirection::Row;
    let main_avail = if is_row {
        container.width
    } else {
        container.height
    }
    .saturating_sub(gap_px);
    let w0 = if first_ratio.is_finite() {
        f64::from(first_ratio.clamp(0.05, 0.95))
    } else {
        0.5
    };
    let w1 = if second_ratio.is_finite() {
        f64::from(second_ratio.clamp(0.05, 0.95))
    } else {
        0.5
    };
    let sum = w0 + w1;
    let span0 = (((f64::from(main_avail) * w0) / sum).floor().max(0.0) as u32).min(main_avail);
    let span1 = main_avail.saturating_sub(span0);
    let cursor0 = if is_row { container.x } else { container.y };
    let cursor1 = saturating_add_u32(cursor0, span0.saturating_add(gap_px));
    if is_row {
        [
            Rect::new(cursor0, container.y, span0, container.height),
            Rect::new(cursor1, container.y, span1, container.height),
        ]
    } else {
        [
            Rect::new(container.x, cursor0, container.width, span0),
            Rect::new(container.x, cursor1, container.width, span1),
        ]
    }
}

/// Partitions `container` into non-overlapping rects matching clamped ratios (`0.05..=0.95`).
///
/// Clamps the `container` extent so `x + width` and `y + height` are at most `i32::MAX + 1`.
#[must_use]
pub fn split_pane_rects(
    container: Rect,
    direction: FlexDirection,
    ratios: &[f32],
    gap_px: u32,
) -> Vec<Rect> {
    if ratios.is_empty() {
        return Vec::new();
    }
    let container = fit_rect(container);
    let n = ratios.len();
    let gap_count = u32::try_from(n.saturating_sub(1)).unwrap_or(u32::MAX);
    let total_gap = gap_px.saturating_mul(gap_count);
    let is_row = direction == FlexDirection::Row;
    let main_avail = if is_row {
        container.width
    } else {
        container.height
    }
    .saturating_sub(total_gap);

    let norm: Vec<f64> = ratios
        .iter()
        .map(|&r| {
            if r.is_finite() {
                f64::from(r.clamp(0.05, 0.95))
            } else {
                0.5
            }
        })
        .collect();
    let sum: f64 = norm.iter().sum();

    let mut out = Vec::with_capacity(n);
    let mut cursor = if is_row { container.x } else { container.y };
    let mut used = 0u32;

    for (i, weight) in norm.iter().enumerate() {
        let span = if i + 1 == n {
            main_avail.saturating_sub(used)
        } else {
            ((f64::from(main_avail) * weight) / sum).floor().max(0.0) as u32
        }
        .min(main_avail.saturating_sub(used));
        used = used.saturating_add(span);

        let rect = if is_row {
            Rect::new(cursor, container.y, span, container.height)
        } else {
            Rect::new(container.x, cursor, container.width, span)
        };
        out.push(rect);
        cursor = saturating_add_u32(cursor, span.saturating_add(gap_px));
    }
    out
}

#[cfg(test)]
mod tree_hardening_tests {
    use super::*;

    #[test]
    fn large_padding_and_spans_saturate_without_negative_wraparound() -> Result<(), LayoutError> {
        let mut tree = LayoutTree::new();
        let root = tree.add_root(LayoutStyle {
            direction: FlexDirection::Row,
            padding: Insets {
                top: u32::MAX,
                right: 0,
                bottom: 0,
                left: (i32::MAX as u32) + 50,
            },
            gap: (i32::MAX as u32) + 10,
            ..LayoutStyle::default()
        })?;
        let a = tree.add_child(
            root,
            LayoutStyle {
                width: SizeSpec::Fixed(100),
                ..LayoutStyle::default()
            },
        )?;
        let b = tree.add_child(
            root,
            LayoutStyle {
                width: SizeSpec::Fixed(100),
                ..LayoutStyle::default()
            },
        )?;
        let boxes = tree.compute(Rect::new(0, 0, u32::MAX, u32::MAX))?;
        assert_eq!(boxes[a.0].rect.x, i32::MAX);
        assert_eq!(boxes[a.0].rect.y, i32::MAX);
        assert_eq!(boxes[b.0].rect.x, i32::MAX);

        let splits = split_pane_rects(
            Rect::new(0, 0, u32::MAX, 100),
            FlexDirection::Row,
            &[0.5, 0.5],
            (i32::MAX as u32) + 100,
        );
        assert_eq!(splits.len(), 2);
        assert!(splits[1].x >= splits[0].x);
        Ok(())
    }

    #[test]
    fn extents_past_i32_max_clamp_so_siblings_stay_disjoint() -> Result<(), LayoutError> {
        let mut violations = Vec::new();

        let mut row = LayoutTree::new();
        let row_root = row.add_root(LayoutStyle::default())?;
        let mut row_children = Vec::new();
        for _ in 0..3 {
            row_children.push(row.add_child(row_root, LayoutStyle::default())?);
        }
        let row_boxes = row.compute(Rect::new(0, 0, u32::MAX, 100))?;
        let row_rects: Vec<Rect> = row_children.iter().map(|c| row_boxes[c.0].rect).collect();
        if let Some(v) = disjoint_violation(&row_rects) {
            violations.push(format!("row fill x3 at width u32::MAX: {v}"));
        }

        let mut col = LayoutTree::new();
        let col_root = col.add_root(LayoutStyle {
            direction: FlexDirection::Column,
            ..LayoutStyle::default()
        })?;
        let fixed = LayoutStyle {
            height: SizeSpec::Fixed(40),
            ..LayoutStyle::default()
        };
        let col_a = col.add_child(col_root, fixed)?;
        let col_b = col.add_child(col_root, fixed)?;
        let col_boxes = col.compute(Rect::new(0, i32::MAX - 20, 100, 100))?;
        let col_rects = [col_boxes[col_a.0].rect, col_boxes[col_b.0].rect];
        if let Some(v) = disjoint_violation(&col_rects) {
            violations.push(format!("column fixed x2 at y = i32::MAX - 20: {v}"));
        }

        let splits = split_pane_rects(
            Rect::new(0, 0, u32::MAX, 100),
            FlexDirection::Row,
            &[0.33, 0.33, 0.34],
            0,
        );
        if let Some(v) = disjoint_violation(&splits) {
            violations.push(format!("split_pane_rects at width u32::MAX: {v}"));
        }

        let pair = split_pane_rects_pair(
            Rect::new(i32::MAX - 10, 0, 100, 100),
            FlexDirection::Row,
            0.5,
            0.5,
            0,
        );
        if let Some(v) = disjoint_violation(&pair) {
            violations.push(format!("split_pane_rects_pair at x = i32::MAX - 10: {v}"));
        }

        assert!(violations.is_empty(), "{}", violations.join("\n"));
        let row_total: u64 = row_rects.iter().map(|r| u64::from(r.width)).sum();
        assert_eq!(row_total, 1u64 << 31);
        assert_eq!(pair[0], Rect::new(i32::MAX - 10, 0, 5, 100));
        assert_eq!(pair[1], Rect::new(i32::MAX - 5, 0, 6, 100));
        Ok(())
    }

    /// Returns the first overlap of two non-empty rects, or the first far edge past `i32::MAX + 1`.
    fn disjoint_violation(rects: &[Rect]) -> Option<String> {
        let x0 = |r: &Rect| i64::from(r.x);
        let y0 = |r: &Rect| i64::from(r.y);
        let x1 = |r: &Rect| i64::from(r.x) + i64::from(r.width);
        let y1 = |r: &Rect| i64::from(r.y) + i64::from(r.height);
        for (i, a) in rects.iter().enumerate() {
            if a.width == 0 || a.height == 0 {
                continue;
            }
            for b in rects.iter().skip(i + 1) {
                if b.width == 0 || b.height == 0 {
                    continue;
                }
                let overlap_x = x1(a).min(x1(b)) - x0(a).max(x0(b));
                let overlap_y = y1(a).min(y1(b)) - y0(a).max(y0(b));
                if overlap_x > 0 && overlap_y > 0 {
                    return Some(format!(
                        "{a:?} overlaps {b:?} by {overlap_x} x {overlap_y} px"
                    ));
                }
            }
        }
        let limit = i64::from(i32::MAX) + 1;
        rects
            .iter()
            .find(|r| x1(r) > limit || y1(r) > limit)
            .map(|r| format!("far edge of {r:?} exceeds i32::MAX + 1"))
    }

    #[test]
    fn inverted_minmax_clamps_to_lower_bound_and_deep_chain_completes() -> Result<(), LayoutError> {
        let mut tree = LayoutTree::new();
        let root = tree.add_root(LayoutStyle::default())?;
        let child = tree.add_child(
            root,
            LayoutStyle {
                width: SizeSpec::MinMax { min: 250, max: 60 },
                ..LayoutStyle::default()
            },
        )?;
        let boxes = tree.compute(Rect::new(0, 0, 500, 100))?;
        assert_eq!(boxes[child.0].rect.width, 60);

        let mut deep = LayoutTree::new();
        let mut parent = deep.add_root(LayoutStyle::default())?;
        for _ in 0..5_000 {
            parent = deep.add_child(parent, LayoutStyle::default())?;
        }
        let deep_boxes = deep.compute(Rect::new(0, 0, 400, 300))?;
        assert_eq!(deep_boxes.len(), 5_001);
        assert!(deep_boxes[5_000].visible);
        Ok(())
    }

    #[test]
    fn cross_axis_inverted_minmax_respects_max_and_excess_padding_stays_in_parent()
    -> Result<(), LayoutError> {
        let mut row_tree = LayoutTree::new();
        let row_root = row_tree.add_root(LayoutStyle {
            direction: FlexDirection::Row,
            ..LayoutStyle::default()
        })?;
        let row_child = row_tree.add_child(
            row_root,
            LayoutStyle {
                height: SizeSpec::MinMax { min: 250, max: 60 },
                ..LayoutStyle::default()
            },
        )?;
        let row_boxes = row_tree.compute(Rect::new(0, 0, 500, 100))?;
        assert_eq!(row_boxes[row_child.0].rect.height, 60);

        let mut col_tree = LayoutTree::new();
        let col_root = col_tree.add_root(LayoutStyle {
            direction: FlexDirection::Column,
            padding: Insets {
                top: 90,
                right: 0,
                bottom: 0,
                left: 200,
            },
            ..LayoutStyle::default()
        })?;
        let col_child = col_tree.add_child(
            col_root,
            LayoutStyle {
                width: SizeSpec::MinMax { min: 250, max: 60 },
                ..LayoutStyle::default()
            },
        )?;
        let col_boxes = col_tree.compute(Rect::new(10, 20, 100, 50))?;
        assert_eq!(col_boxes[col_child.0].rect.x, 110);
        assert_eq!(col_boxes[col_child.0].rect.y, 70);
        assert_eq!(col_boxes[col_child.0].rect.width, 0);

        let mut col_fit = LayoutTree::new();
        let fit_root = col_fit.add_root(LayoutStyle {
            direction: FlexDirection::Column,
            ..LayoutStyle::default()
        })?;
        let fit_child = col_fit.add_child(
            fit_root,
            LayoutStyle {
                width: SizeSpec::MinMax { min: 250, max: 60 },
                ..LayoutStyle::default()
            },
        )?;
        let fit_boxes = col_fit.compute(Rect::new(0, 0, 100, 200))?;
        assert_eq!(fit_boxes[fit_child.0].rect.width, 60);

        let nan_splits = split_pane_rects(
            Rect::new(0, 0, 1_000, 100),
            FlexDirection::Row,
            &[f32::NAN, 0.95],
            0,
        );
        assert!(nan_splits[0].width < nan_splits[1].width);
        let inf_splits = split_pane_rects(
            Rect::new(0, 0, 1_000, 100),
            FlexDirection::Row,
            &[f32::INFINITY, f32::NEG_INFINITY],
            0,
        );
        assert_eq!(inf_splits[0].width, 500);
        assert_eq!(inf_splits[1].width, 500);
        Ok(())
    }

    #[test]
    fn split_pane_rects_pair_matches_slice_variant() {
        let cases = [
            (FlexDirection::Row, 0.2f32, 0.8f32, 0u32),
            (FlexDirection::Column, 0.67, 0.33, 0),
            (FlexDirection::Row, 0.5, 0.5, 4),
            (FlexDirection::Row, 0.0, 2.0, 8),
            (FlexDirection::Column, f32::NAN, 0.95, 2),
            (FlexDirection::Row, f32::INFINITY, f32::NEG_INFINITY, 0),
        ];
        let container = Rect::new(10, 20, 640, 344);
        for (dir, r0, r1, gap) in cases {
            let expected = split_pane_rects(container, dir, &[r0, r1], gap);
            let actual = split_pane_rects_pair(container, dir, r0, r1, gap);
            assert_eq!(actual.as_slice(), expected.as_slice());
        }
    }
}
