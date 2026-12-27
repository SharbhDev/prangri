//! Pure-Rust `Canvas2D` fallback command recorder implementing [`RenderBackend`].

use pn_core::{
    DisplayListError, DisplayOp, Rect, RenderBackend, RenderBand, RenderError, SrxDisplayList,
};

/// Maximum supported logical canvas width (`4K` UHD).
pub const MAX_CANVAS_WIDTH: u32 = 3_840;

/// Maximum supported logical canvas height (`4K` UHD).
pub const MAX_CANVAS_HEIGHT: u32 = 2_160;

/// Maximum damage rectangles accepted per [`Canvas2dBackend::submit_frame`] call.
pub const MAX_DAMAGE_RECTS: usize = 1_024;

/// Maximum UTF-8 bytes retained inside [`Canvas2dBackend::set_glyph_buffer`] (`256 KiB`).
pub const MAX_CANVAS_GLYPH_BUF_BYTES: usize = 262_144;

/// Maximum distinct `ShapedRun` strings retained inside [`Canvas2dBackend`].
pub const MAX_SHAPED_RUNS: usize = 2_048;

/// Closed command stream matching browser `CanvasRenderingContext2D` primitives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Canvas2dOp {
    Save,
    Restore,
    ClipRect(Rect, u16),
    FillRect {
        rect: Rect,
        color_argb: u32,
        radius_px: u16,
        border_width_px: u16,
        border_argb: u32,
    },
    ShadowRect {
        rect: Rect,
        spread_px: u16,
        blur_px: u16,
        radius_px: u16,
        color_argb: u32,
    },
    HairlineRule {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        color_argb: u32,
    },
    DrawGlyphSlab {
        rect: Rect,
        cols: u16,
        rows: u16,
        cell_w: u16,
        cell_h: u16,
        fg_argb: u32,
        bg_argb: u32,
        glyph_offset: u32,
        glyph_len: u32,
    },
    DrawShapedRun {
        rect: Rect,
        fg_argb: u32,
        run_id: u64,
    },
    DrawImeUnderline {
        x: i32,
        y: i32,
        width: u32,
        color_argb: u32,
        dashed: bool,
    },
    DrawAtlasQuad {
        dst: Rect,
        src: Rect,
        atlas_id: u32,
        tint_argb: u32,
    },
    DrawVectorTile {
        rect: Rect,
        tile_hash: u64,
    },
}

/// Deterministic headless `Canvas2D` fallback sink emitting ordered 3-band draw commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Canvas2dBackend {
    width: u32,
    height: u32,
    ops: Vec<Canvas2dOp>,
    last_damage: Vec<Rect>,
    glyph_text: String,
    shaped_runs: Vec<(u64, String)>,
    frames_rendered: u64,
}

impl Canvas2dBackend {
    /// Creates a bounded `Canvas2D` command sink, rejecting zero or oversized dimensions.
    pub fn new(width: u32, height: u32) -> Result<Self, RenderError> {
        if width == 0 || height == 0 || width > MAX_CANVAS_WIDTH || height > MAX_CANVAS_HEIGHT {
            return Err(RenderError::BackendUnavailable);
        }
        Ok(Self {
            width,
            height,
            ops: Vec::new(),
            last_damage: Vec::new(),
            glyph_text: String::new(),
            shaped_runs: Vec::new(),
            frames_rendered: 0,
        })
    }

    /// Registers or updates a `ShapedRun` text payload by ID, capped at [`MAX_SHAPED_RUNS`].
    pub fn register_shaped_run(&mut self, run_id: u64, utf8: &str) {
        if let Some((_, text)) = self.shaped_runs.iter_mut().find(|(id, _)| *id == run_id) {
            text.clear();
            text.push_str(utf8);
            return;
        }
        if self.shaped_runs.len() >= MAX_SHAPED_RUNS {
            return;
        }
        self.shaped_runs.push((run_id, utf8.to_owned()));
    }

    /// Looks up a registered `ShapedRun` UTF-8 payload by ID.
    #[must_use]
    pub fn shaped_run(&self, run_id: u64) -> Option<&str> {
        self.shaped_runs
            .iter()
            .find(|(id, _)| *id == run_id)
            .map(|(_, text)| text.as_str())
    }

    /// Stores the frame's shared UTF-8 glyph buffer, clamped at a UTF-8 char boundary.
    pub fn set_glyph_buffer(&mut self, text: &str) {
        self.glyph_text.clear();
        if text.len() <= MAX_CANVAS_GLYPH_BUF_BYTES {
            self.glyph_text.push_str(text);
            return;
        }
        let mut end = MAX_CANVAS_GLYPH_BUF_BYTES;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        self.glyph_text.push_str(&text[..end]);
    }

    /// Borrows the retained UTF-8 glyph buffer backing `DrawGlyphSlab` ops.
    #[must_use]
    pub fn glyph_text(&self) -> &str {
        &self.glyph_text
    }

    /// Returns the logical width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Returns the logical height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Borrows the recorded `Canvas2D` commands from the last submitted frame.
    #[must_use]
    pub fn ops(&self) -> &[Canvas2dOp] {
        &self.ops
    }

    /// Borrows the damage rectangles recorded on the last submitted frame.
    #[must_use]
    pub fn last_damage(&self) -> &[Rect] {
        &self.last_damage
    }

    /// Returns total frames accepted by this backend.
    #[must_use]
    pub const fn frames_rendered(&self) -> u64 {
        self.frames_rendered
    }

    pub(crate) fn clear_frame_ops(&mut self, damage: &[Rect]) {
        self.ops.clear();
        self.last_damage.clear();
        self.last_damage.extend_from_slice(damage);
    }
}

impl RenderBackend for Canvas2dBackend {
    fn submit_frame(&mut self, list: &SrxDisplayList, damage: &[Rect]) -> Result<(), RenderError> {
        if damage.len() > MAX_DAMAGE_RECTS {
            return Err(RenderError::InvalidDisplayList(
                DisplayListError::CapacityExceeded {
                    max: MAX_DAMAGE_RECTS,
                },
            ));
        }
        list.finalize()?;
        self.ops.clear();
        self.last_damage.clear();
        self.last_damage.extend_from_slice(damage);

        for band in [
            RenderBand::Chrome,
            RenderBand::GlyphGrid,
            RenderBand::Overlay,
        ] {
            for tagged in list.ops() {
                if tagged.band != band {
                    continue;
                }
                match tagged.op {
                    DisplayOp::ClipPush { rect, radius_px } => {
                        self.ops.push(Canvas2dOp::Save);
                        self.ops.push(Canvas2dOp::ClipRect(rect, radius_px));
                    }
                    DisplayOp::ClipPop => {
                        self.ops.push(Canvas2dOp::Restore);
                    }
                    DisplayOp::FillRect {
                        rect,
                        color_argb,
                        radius_px,
                        border_width_px,
                        border_argb,
                    } => self.ops.push(Canvas2dOp::FillRect {
                        rect,
                        color_argb,
                        radius_px,
                        border_width_px,
                        border_argb,
                    }),
                    DisplayOp::ShadowRect {
                        rect,
                        spread_px,
                        blur_px,
                        radius_px,
                        color_argb,
                    } => self.ops.push(Canvas2dOp::ShadowRect {
                        rect,
                        spread_px,
                        blur_px,
                        radius_px,
                        color_argb,
                    }),
                    DisplayOp::HairlineRule {
                        x0,
                        y0,
                        x1,
                        y1,
                        color_argb,
                    } => self.ops.push(Canvas2dOp::HairlineRule {
                        x0,
                        y0,
                        x1,
                        y1,
                        color_argb,
                    }),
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
                    } => self.ops.push(Canvas2dOp::DrawGlyphSlab {
                        rect,
                        cols,
                        rows,
                        cell_w,
                        cell_h,
                        fg_argb,
                        bg_argb,
                        glyph_offset,
                        glyph_len,
                    }),
                    DisplayOp::ShapedRun {
                        rect,
                        fg_argb,
                        run_id,
                    } => self.ops.push(Canvas2dOp::DrawShapedRun {
                        rect,
                        fg_argb,
                        run_id,
                    }),
                    DisplayOp::ImeUnderline {
                        x,
                        y,
                        width,
                        color_argb,
                        dashed,
                    } => self.ops.push(Canvas2dOp::DrawImeUnderline {
                        x,
                        y,
                        width,
                        color_argb,
                        dashed,
                    }),
                    DisplayOp::AtlasQuad {
                        dst,
                        src,
                        atlas_id,
                        tint_argb,
                    } => self.ops.push(Canvas2dOp::DrawAtlasQuad {
                        dst,
                        src,
                        atlas_id,
                        tint_argb,
                    }),
                    DisplayOp::CachedVectorTile { rect, tile_hash } => {
                        self.ops
                            .push(Canvas2dOp::DrawVectorTile { rect, tile_hash });
                    }
                }
            }
        }

        self.frames_rendered = self.frames_rendered.saturating_add(1);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn submit_frame_rejects_oversized_damage_without_clobbering_prior_frame() {
        let Ok(mut backend) = Canvas2dBackend::new(320, 180) else {
            panic!("valid canvas dimensions must succeed");
        };
        let mut list = SrxDisplayList::new();
        assert!(
            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: Rect::new(0, 0, 10, 10),
                    color_argb: 0xFFFF_FFFF,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )
            .is_ok()
        );
        assert!(
            backend
                .submit_frame(&list, &[Rect::new(0, 0, 10, 10)])
                .is_ok()
        );
        assert_eq!(backend.frames_rendered(), 1);
        assert_eq!(backend.ops().len(), 1);
        assert_eq!(backend.last_damage().len(), 1);

        let too_many = vec![Rect::new(0, 0, 1, 1); MAX_DAMAGE_RECTS + 1];
        assert_eq!(
            backend.submit_frame(&list, &too_many),
            Err(RenderError::InvalidDisplayList(
                DisplayListError::CapacityExceeded {
                    max: MAX_DAMAGE_RECTS,
                }
            ))
        );
        assert_eq!(backend.frames_rendered(), 1);
        assert_eq!(backend.ops().len(), 1);
        assert_eq!(backend.last_damage().len(), 1);
    }
}
