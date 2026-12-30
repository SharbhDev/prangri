//! Three-band display-list walk and the [`RenderBackend`] frame entry point.

use pn_core::{DisplayOp, Rect, RenderBackend, RenderBand, RenderError, SrxDisplayList};

use super::geometry::{intersect_rect, rect_covers};
use super::{MAX_ACTIVE_ROUNDED_CLIPS, MAX_DAMAGE_RECTS, SoftwareCompositor};

impl SoftwareCompositor {
    pub(super) fn execute_band(
        &mut self,
        list: &SrxDisplayList,
        band: RenderBand,
        damage: &[Rect],
        viewport: Rect,
    ) -> usize {
        let mut clip_stack = [viewport; pn_core::MAX_CLIP_DEPTH as usize + 1];
        let mut clip_depth = 1usize;
        let mut rounded_clips = [(viewport, 0u16); MAX_ACTIVE_ROUNDED_CLIPS];
        let mut rounded_depths = [0usize; MAX_ACTIVE_ROUNDED_CLIPS];
        let mut rounded_len = 0usize;
        let mut executed = 0usize;

        for tagged in list.ops() {
            if tagged.band != band {
                continue;
            }
            executed = executed.saturating_add(1);
            let active_clip = clip_stack[clip_depth - 1];
            let active_rounded = &rounded_clips[..rounded_len];

            match tagged.op {
                DisplayOp::ClipPush { rect, radius_px } => {
                    if clip_depth < clip_stack.len() {
                        clip_stack[clip_depth] = intersect_rect(active_clip, rect);
                        if radius_px > 0 && rounded_len < MAX_ACTIVE_ROUNDED_CLIPS {
                            rounded_clips[rounded_len] = (rect, radius_px);
                            rounded_depths[rounded_len] = clip_depth;
                            rounded_len += 1;
                        }
                        clip_depth += 1;
                    }
                }
                DisplayOp::ClipPop => {
                    if clip_depth > 1 {
                        clip_depth -= 1;
                        if rounded_len > 0 && rounded_depths[rounded_len - 1] == clip_depth {
                            rounded_len -= 1;
                        }
                    }
                }
                DisplayOp::FillRect {
                    rect,
                    color_argb,
                    radius_px,
                    border_width_px,
                    border_argb,
                } => {
                    self.draw_fill_rect(
                        band,
                        clip_depth,
                        viewport,
                        rect,
                        color_argb,
                        radius_px,
                        border_width_px,
                        border_argb,
                        active_clip,
                        active_rounded,
                        damage,
                    );
                }
                DisplayOp::ShadowRect {
                    rect,
                    spread_px,
                    blur_px,
                    radius_px,
                    color_argb,
                } => {
                    self.draw_shadow_rect(
                        rect,
                        spread_px,
                        blur_px,
                        radius_px,
                        color_argb,
                        active_clip,
                        active_rounded,
                        damage,
                    );
                }
                DisplayOp::HairlineRule {
                    x0,
                    y0,
                    x1,
                    y1,
                    color_argb,
                } => {
                    self.draw_line(
                        x0,
                        y0,
                        x1,
                        y1,
                        color_argb,
                        active_clip,
                        active_rounded,
                        damage,
                    );
                }
                DisplayOp::GlyphSlab {
                    rect,
                    cols,
                    rows,
                    cell_w,
                    cell_h,
                    fg_argb,
                    bg_argb,
                    glyph_offset,
                    glyph_len,
                } => {
                    self.draw_glyph_slab(
                        rect,
                        cols,
                        rows,
                        cell_w,
                        cell_h,
                        fg_argb,
                        bg_argb,
                        glyph_offset,
                        glyph_len,
                        active_clip,
                        active_rounded,
                        damage,
                    );
                }
                DisplayOp::ShapedRun {
                    rect,
                    fg_argb,
                    run_id,
                } => {
                    self.draw_shaped_run(
                        rect,
                        fg_argb,
                        run_id,
                        active_clip,
                        active_rounded,
                        damage,
                    );
                }
                DisplayOp::ImeUnderline {
                    x,
                    y,
                    width,
                    color_argb,
                    dashed,
                } => {
                    self.draw_ime_underline(
                        x,
                        y,
                        width,
                        color_argb,
                        dashed,
                        active_clip,
                        active_rounded,
                        damage,
                    );
                }
                DisplayOp::AtlasQuad {
                    dst,
                    src,
                    atlas_id,
                    tint_argb,
                } => {
                    self.draw_atlas_quad(
                        dst,
                        src,
                        atlas_id,
                        tint_argb,
                        active_clip,
                        active_rounded,
                        damage,
                    );
                }
                DisplayOp::CachedVectorTile { rect, tile_hash } => {
                    self.draw_cached_tile(rect, tile_hash, active_clip, active_rounded, damage);
                }
            }
        }
        executed
    }
}

impl RenderBackend for SoftwareCompositor {
    fn submit_frame(&mut self, list: &SrxDisplayList, damage: &[Rect]) -> Result<(), RenderError> {
        if damage.len() > MAX_DAMAGE_RECTS {
            return Err(RenderError::InvalidDisplayList(
                pn_core::DisplayListError::CapacityExceeded {
                    max: MAX_DAMAGE_RECTS,
                },
            ));
        }
        list.finalize()?;
        let viewport = Rect::new(0, 0, self.surface.width(), self.surface.height());
        let effective_damage: &[Rect] = if damage.iter().any(|&d| rect_covers(d, viewport)) {
            &[]
        } else {
            damage
        };
        let mut frame_ops = 0usize;

        for band in [
            RenderBand::Chrome,
            RenderBand::GlyphGrid,
            RenderBand::Overlay,
        ] {
            let count = self.execute_band(list, band, effective_damage, viewport);
            self.stats.band_ops[band as usize] =
                self.stats.band_ops[band as usize].saturating_add(count);
            frame_ops = frame_ops.saturating_add(count);
        }

        self.stats.tile_evictions = self.tile_cache.evictions();
        self.stats.ops_executed = self.stats.ops_executed.saturating_add(frame_ops);
        self.stats.frames_submitted = self.stats.frames_submitted.saturating_add(1);
        Ok(())
    }
}
