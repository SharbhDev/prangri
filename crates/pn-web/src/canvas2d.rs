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

/// Maximum UTF-8 bytes retained for one `ShapedRun` payload (`8 KiB`).
pub const MAX_SHAPED_RUN_BYTES: usize = 8_192;

/// Maximum aggregate UTF-8 bytes retained across all `ShapedRun` payloads (`256 KiB`).
pub const MAX_SHAPED_RUNS_TOTAL_BYTES: usize = MAX_CANVAS_GLYPH_BUF_BYTES;

fn clamp_utf8_bytes(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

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
    shaped_runs_bytes: usize,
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
            shaped_runs_bytes: 0,
            frames_rendered: 0,
        })
    }

    /// Registers or updates a `ShapedRun` text payload by ID, bounded by [`MAX_SHAPED_RUNS`],
    /// [`MAX_SHAPED_RUN_BYTES`], and [`MAX_SHAPED_RUNS_TOTAL_BYTES`].
    pub fn register_shaped_run(&mut self, run_id: u64, utf8: &str) {
        let bounded = clamp_utf8_bytes(utf8, MAX_SHAPED_RUN_BYTES);
        if let Some((_, text)) = self.shaped_runs.iter_mut().find(|(id, _)| *id == run_id) {
            let other_bytes = self.shaped_runs_bytes.saturating_sub(text.len());
            let remaining = MAX_SHAPED_RUNS_TOTAL_BYTES.saturating_sub(other_bytes);
            let clamped = clamp_utf8_bytes(bounded, remaining);
            text.clear();
            text.push_str(clamped);
            self.shaped_runs_bytes = other_bytes.saturating_add(text.len());
            return;
        }
        if self.shaped_runs.len() >= MAX_SHAPED_RUNS {
            return;
        }
        let remaining = MAX_SHAPED_RUNS_TOTAL_BYTES.saturating_sub(self.shaped_runs_bytes);
        let clamped = clamp_utf8_bytes(bounded, remaining);
        if !bounded.is_empty() && clamped.is_empty() {
            return;
        }
        self.shaped_runs_bytes = self.shaped_runs_bytes.saturating_add(clamped.len());
        self.shaped_runs.push((run_id, clamped.to_owned()));
    }

    /// Clears all retained `ShapedRun` payloads and resets the aggregate byte counter.
    pub fn clear_shaped_runs(&mut self) {
        self.shaped_runs.clear();
        self.shaped_runs_bytes = 0;
    }

    /// Returns total UTF-8 bytes currently retained across all `ShapedRun` payloads.
    #[must_use]
    pub const fn shaped_runs_total_bytes(&self) -> usize {
        self.shaped_runs_bytes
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
        self.glyph_text
            .push_str(clamp_utf8_bytes(text, MAX_CANVAS_GLYPH_BUF_BYTES));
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

    #[test]
    fn shaped_runs_clamp_utf8_per_run_and_enforce_total_byte_budget() {
        let Ok(mut backend) = Canvas2dBackend::new(320, 180) else {
            panic!("valid canvas dimensions must succeed");
        };

        // Multi-byte UTF-8 payload exceeding MAX_SHAPED_RUN_BYTES clamps at a char boundary.
        let mut wide = String::from("a");
        wide.push_str(&"é".repeat(MAX_SHAPED_RUN_BYTES));
        backend.register_shaped_run(1, &wide);
        let stored = backend.shaped_run(1).unwrap_or("");
        assert!(stored.len() <= MAX_SHAPED_RUN_BYTES);
        assert_eq!(stored.len(), MAX_SHAPED_RUN_BYTES - 1);
        assert_eq!(backend.shaped_runs_total_bytes(), stored.len());

        // In-place update reclaims previous bytes accurately.
        backend.register_shaped_run(1, "hello");
        assert_eq!(backend.shaped_run(1), Some("hello"));
        assert_eq!(backend.shaped_runs_total_bytes(), 5);

        backend.clear_shaped_runs();
        assert_eq!(backend.shaped_run(1), None);
        assert_eq!(backend.shaped_runs_total_bytes(), 0);

        // Fill aggregate byte budget across distinct runs; extra non-empty run is rejected.
        let chunk = "x".repeat(MAX_SHAPED_RUN_BYTES);
        let full_slots = MAX_SHAPED_RUNS_TOTAL_BYTES / MAX_SHAPED_RUN_BYTES;
        for id in 0..full_slots {
            backend.register_shaped_run(id as u64, &chunk);
        }
        assert_eq!(
            backend.shaped_runs_total_bytes(),
            MAX_SHAPED_RUNS_TOTAL_BYTES
        );
        backend.register_shaped_run(9_999, "overflow");
        assert_eq!(backend.shaped_run(9_999), None);
        assert_eq!(
            backend.shaped_runs_total_bytes(),
            MAX_SHAPED_RUNS_TOTAL_BYTES
        );

        // Updating an existing run at capacity still replaces cleanly within budget.
        backend.register_shaped_run(0, "updated");
        assert_eq!(backend.shaped_run(0), Some("updated"));
        assert_eq!(
            backend.shaped_runs_total_bytes(),
            MAX_SHAPED_RUNS_TOTAL_BYTES - MAX_SHAPED_RUN_BYTES + "updated".len()
        );
    }
}
