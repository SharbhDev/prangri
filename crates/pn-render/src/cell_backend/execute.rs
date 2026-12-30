//! Banded display-list execution and the [`RenderBackend`] implementation.

use pn_core::{DisplayOp, Rect, RenderBackend, RenderBand, RenderError, SrxDisplayList};
use pn_sbc::{GLYPH_HEIGHT, GLYPH_WIDTH};

use crate::compositor::MAX_DAMAGE_RECTS;

use super::DisplayListCellBackend;
use super::grid::intersect_rect;

impl DisplayListCellBackend {
    fn execute_band(
        &mut self,
        list: &SrxDisplayList,
        band: RenderBand,
        damage: &[Rect],
        viewport: Rect,
    ) -> usize {
        let mut clip_stack = vec![viewport];
        let mut executed = 0usize;

        for tagged in list.ops() {
            if tagged.band != band {
                continue;
            }
            executed = executed.saturating_add(1);
            let clip = clip_stack.last().copied().unwrap_or(viewport);
            match tagged.op {
                DisplayOp::ClipPush { rect, .. } => clip_stack.push(intersect_rect(clip, rect)),
                DisplayOp::ClipPop => {
                    if clip_stack.len() > 1 {
                        let _ = clip_stack.pop();
                    }
                }
                DisplayOp::ShadowRect { .. } => {
                    self.stats.shadow_ops_skipped = self.stats.shadow_ops_skipped.saturating_add(1);
                }
                DisplayOp::FillRect {
                    rect, color_argb, ..
                } => self.fill_cells(rect, color_argb, clip, damage),
                DisplayOp::HairlineRule {
                    x0,
                    y0,
                    x1,
                    y1,
                    color_argb,
                } => self.draw_rule((x0, y0), (x1, y1), color_argb, clip, damage),
                DisplayOp::GlyphSlab {
                    rect,
                    cols,
                    rows,
                    fg_argb,
                    bg_argb,
                    glyph_offset,
                    glyph_len,
                    ..
                } => self.draw_glyph_slab(
                    rect,
                    cols,
                    rows,
                    fg_argb,
                    bg_argb,
                    glyph_offset,
                    glyph_len,
                    clip,
                    damage,
                ),
                DisplayOp::ShapedRun {
                    rect,
                    fg_argb,
                    run_id,
                } => self.draw_shaped_run(rect, fg_argb, run_id, clip, damage),
                DisplayOp::ImeUnderline {
                    x,
                    y,
                    width,
                    color_argb,
                    ..
                } => {
                    // Two pixel rows (`y` and `y + 1`) match the software compositor underline.
                    let rule_rect = Rect::new(x, y, width, 2);
                    self.fill_rule_glyph(rule_rect, '_', color_argb, clip, damage);
                }
                DisplayOp::AtlasQuad { .. } | DisplayOp::CachedVectorTile { .. } => {}
            }
        }
        executed
    }
}

impl RenderBackend for DisplayListCellBackend {
    fn submit_frame(&mut self, list: &SrxDisplayList, damage: &[Rect]) -> Result<(), RenderError> {
        if damage.len() > MAX_DAMAGE_RECTS {
            return Err(RenderError::InvalidDisplayList(
                pn_core::DisplayListError::CapacityExceeded {
                    max: MAX_DAMAGE_RECTS,
                },
            ));
        }
        list.finalize()?;
        let viewport = Rect::new(
            0,
            0,
            self.grid.cols().saturating_mul(GLYPH_WIDTH as u32),
            self.grid.rows().saturating_mul(GLYPH_HEIGHT as u32),
        );
        let mut total = 0usize;
        for band in [
            RenderBand::Chrome,
            RenderBand::GlyphGrid,
            RenderBand::Overlay,
        ] {
            total = total.saturating_add(self.execute_band(list, band, damage, viewport));
        }
        self.stats.ops_executed = self.stats.ops_executed.saturating_add(total);
        self.stats.frames_submitted = self.stats.frames_submitted.saturating_add(1);
        Ok(())
    }
}
