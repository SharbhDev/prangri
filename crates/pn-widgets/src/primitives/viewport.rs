//! Virtualized scroll viewport backed by `O(log N)` [`HeightIndex`].

use core::ops::Range;

use crate::clamp_u32_to_i32;
use pn_core::{DisplayListError, DisplayOp, Rect, RenderBand, SrxDisplayList};
use pn_layout::HeightIndex;

use crate::primitives::context::PaintContext;

/// Default vertical scrollbar track width in logical pixels.
pub const SCROLLBAR_WIDTH_PX: u32 = 6;

/// Minimum scrollbar thumb height in logical pixels.
pub const MIN_THUMB_HEIGHT_PX: u32 = 16;

/// Hard upper bound on indexed lines inside one [`VirtualViewport`].
pub const MAX_VIEWPORT_LINES: usize = 1_000_000;

/// Scroll state wrapping an `O(log N)` prefix-sum [`HeightIndex`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VirtualViewport {
    heights: HeightIndex,
    scroll_y_px: u32,
    viewport_h_px: u32,
}

impl VirtualViewport {
    /// Builds a virtual viewport from explicit per-line pixel heights.
    #[must_use]
    pub fn from_line_heights(heights: &[u32], viewport_h_px: u32) -> Self {
        let capped = &heights[..heights.len().min(MAX_VIEWPORT_LINES)];
        Self {
            heights: HeightIndex::from_line_heights(capped),
            scroll_y_px: 0,
            viewport_h_px,
        }
    }

    /// Builds a virtual viewport where every line shares one fixed pixel height.
    #[must_use]
    pub fn uniform(line_count: usize, line_height_px: u32, viewport_h_px: u32) -> Self {
        let capped = line_count.min(MAX_VIEWPORT_LINES);
        let heights = vec![line_height_px; capped];
        Self::from_line_heights(&heights, viewport_h_px)
    }

    /// Returns total indexed line count.
    #[must_use]
    pub fn line_count(&self) -> usize {
        self.heights.line_count()
    }

    /// Returns total virtual document height in pixels.
    #[must_use]
    pub fn total_height_px(&self) -> u32 {
        self.heights.total_height_px()
    }

    /// Returns the clamped vertical scroll offset in pixels.
    #[must_use]
    pub const fn scroll_y_px(&self) -> u32 {
        self.scroll_y_px
    }

    /// Returns the viewport height in pixels.
    #[must_use]
    pub const fn viewport_h_px(&self) -> u32 {
        self.viewport_h_px
    }

    /// Returns the maximum valid vertical scroll offset in pixels.
    #[must_use]
    pub fn max_scroll_y_px(&self) -> u32 {
        self.heights
            .total_height_px()
            .saturating_sub(self.viewport_h_px)
    }

    /// Sets vertical scroll offset, clamped to `0..=max_scroll_y_px()`.
    pub fn set_scroll_y(&mut self, y_px: u32) {
        self.scroll_y_px = y_px.min(self.max_scroll_y_px());
    }

    /// Adjusts vertical scroll offset by a signed delta, clamped to valid bounds.
    pub fn scroll_by(&mut self, delta_px: i32) {
        let next = i64::from(self.scroll_y_px).saturating_add(i64::from(delta_px));
        let clamped = next.clamp(0, i64::from(self.max_scroll_y_px()));
        self.scroll_y_px = clamped as u32;
    }

    /// Scrolls minimally so `line_idx` lies inside `[scroll_y_px, scroll_y_px + viewport_h_px)`.
    pub fn ensure_line_visible(&mut self, line_idx: usize) {
        let Some(top) = self.heights.y_of_line(line_idx) else {
            return;
        };
        let next_top = self
            .heights
            .y_of_line(line_idx.saturating_add(1))
            .unwrap_or_else(|| self.heights.total_height_px());
        let line_h = next_top.saturating_sub(top);
        let view_end = u64::from(self.scroll_y_px) + u64::from(self.viewport_h_px);
        if top < self.scroll_y_px {
            self.set_scroll_y(top);
        } else if u64::from(next_top) > view_end {
            let target = (u64::from(top) + u64::from(line_h))
                .saturating_sub(u64::from(self.viewport_h_px))
                .min(u64::from(u32::MAX)) as u32;
            self.set_scroll_y(target);
        }
    }

    /// Returns the half-open line range overlapping the active viewport.
    #[must_use]
    pub fn visible_range(&self) -> Range<usize> {
        self.heights
            .visible_range(self.scroll_y_px, self.viewport_h_px)
    }

    /// Returns the starting pixel `y` offset of `line_idx`.
    #[must_use]
    pub fn y_of_line(&self, line_idx: usize) -> Option<u32> {
        self.heights.y_of_line(line_idx)
    }

    /// Emits a right-edge scrollbar track and proportional thumb when content overflows.
    pub fn emit_scrollbar(
        &self,
        bounds: Rect,
        track_argb: u32,
        thumb_argb: u32,
        list: &mut SrxDisplayList,
    ) -> Result<(), DisplayListError> {
        let total = self.heights.total_height_px();
        if total <= self.viewport_h_px || bounds.width < SCROLLBAR_WIDTH_PX || bounds.height == 0 {
            return Ok(());
        }
        let avail_w = bounds.width.saturating_sub(SCROLLBAR_WIDTH_PX);
        let bar_off = clamp_u32_to_i32(avail_w);
        let bar_x = bounds.x.saturating_add(bar_off);
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(bar_x, bounds.y, SCROLLBAR_WIDTH_PX, bounds.height),
                color_argb: track_argb,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;

        let track_h = u64::from(bounds.height);
        let proportional =
            ((u64::from(self.viewport_h_px).saturating_mul(track_h)) / u64::from(total)) as u32;
        let thumb_h = proportional.max(MIN_THUMB_HEIGHT_PX).min(bounds.height);
        let travel = bounds.height.saturating_sub(thumb_h);
        let max_scroll = self.max_scroll_y_px();
        let thumb_offset = if max_scroll == 0 {
            0
        } else {
            ((u64::from(self.scroll_y_px).saturating_mul(u64::from(travel)))
                / u64::from(max_scroll)) as u32
        };

        let thumb_off = clamp_u32_to_i32(thumb_offset);
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(
                    bar_x,
                    bounds.y.saturating_add(thumb_off),
                    SCROLLBAR_WIDTH_PX,
                    thumb_h,
                ),
                color_argb: thumb_argb,
                radius_px: 2,
                border_width_px: 0,
                border_argb: 0,
            },
        )
    }

    /// Emits a right-edge scrollbar track and proportional thumb through [`PaintContext`].
    pub fn emit_scrollbar_with_context(
        &self,
        bounds: Rect,
        track_argb: u32,
        thumb_argb: u32,
        ctx: &mut PaintContext<'_>,
    ) -> Result<(), DisplayListError> {
        let total = self.heights.total_height_px();
        if total <= self.viewport_h_px || bounds.width < SCROLLBAR_WIDTH_PX || bounds.height == 0 {
            return Ok(());
        }
        let avail_w = bounds.width.saturating_sub(SCROLLBAR_WIDTH_PX);
        let bar_off = i32::try_from(avail_w).unwrap_or(i32::MAX);
        let bar_x = bounds.x.saturating_add(bar_off);
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: Rect::new(bar_x, bounds.y, SCROLLBAR_WIDTH_PX, bounds.height),
            color_argb: track_argb,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })?;

        let track_h = u64::from(bounds.height);
        let proportional =
            ((u64::from(self.viewport_h_px).saturating_mul(track_h)) / u64::from(total)) as u32;
        let thumb_h = proportional.max(MIN_THUMB_HEIGHT_PX).min(bounds.height);
        let travel = bounds.height.saturating_sub(thumb_h);
        let max_scroll = self.max_scroll_y_px();
        let thumb_offset = if max_scroll == 0 {
            0
        } else {
            ((u64::from(self.scroll_y_px).saturating_mul(u64::from(travel)))
                / u64::from(max_scroll)) as u32
        };

        let thumb_off = i32::try_from(thumb_offset).unwrap_or(i32::MAX);
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: Rect::new(
                bar_x,
                bounds.y.saturating_add(thumb_off),
                SCROLLBAR_WIDTH_PX,
                thumb_h,
            ),
            color_argb: thumb_argb,
            radius_px: 2,
            border_width_px: 0,
            border_argb: 0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emit_scrollbar_clamps_large_bounds_without_negative_wrap() {
        let mut vp = VirtualViewport::from_line_heights(&[1_000, 1_000, 1_000], 500);
        vp.set_scroll_y(vp.max_scroll_y_px());
        let bounds = Rect::new(10, 20, u32::MAX, u32::MAX);
        let mut list = SrxDisplayList::new();
        let res = vp.emit_scrollbar(bounds, 0xFF11_1111, 0xFF99_9999, &mut list);
        assert!(res.is_ok());
        assert_eq!(list.ops().len(), 2);
        for tagged in list.ops() {
            if let DisplayOp::FillRect { rect, .. } = tagged.op {
                assert!(rect.x >= bounds.x);
                assert!(rect.y >= bounds.y);
            }
        }
    }

    #[test]
    fn uniform_caps_extreme_line_count_without_oom() {
        let vp = VirtualViewport::uniform(usize::MAX, 16, 400);
        assert_eq!(vp.line_count(), MAX_VIEWPORT_LINES);
    }
}
