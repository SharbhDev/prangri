//! Closed 10-primitive `SrxDisplayList` IR and `RenderBackend` trait.

use core::fmt;

/// Maximum number of operations retained in one [`SrxDisplayList`].
pub const MAX_DISPLAY_OPS: usize = 65_536;

/// Maximum nested clip-stack depth allowed inside one [`SrxDisplayList`].
pub const MAX_CLIP_DEPTH: u16 = 32;

/// Axis-aligned rectangle in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    /// Creates a new logical pixel rectangle.
    #[must_use]
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// Three compositor render bands from `design/renderer.md`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RenderBand {
    Chrome = 0,
    GlyphGrid = 1,
    Overlay = 2,
}

/// Closed set of ten flat ADE draw primitives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayOp {
    FillRect {
        rect: Rect,
        color_argb: u32,
        radius_px: u16,
    },
    ShadowRect {
        rect: Rect,
        spread_px: u16,
        blur_px: u16,
        color_argb: u32,
    },
    HairlineRule {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        color_argb: u32,
    },
    ClipPush {
        rect: Rect,
        radius_px: u16,
    },
    ClipPop,
    /// Monospace glyph cell slab; `glyph_offset` and `glyph_len` are UTF-8 byte offsets/lengths
    /// validated with `is_char_boundary` by renderers.
    GlyphSlab {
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
    ShapedRun {
        rect: Rect,
        fg_argb: u32,
        run_id: u64,
    },
    ImeUnderline {
        x: i32,
        y: i32,
        width: u32,
        color_argb: u32,
        dashed: bool,
    },
    AtlasQuad {
        dst: Rect,
        src: Rect,
        atlas_id: u32,
        tint_argb: u32,
    },
    CachedVectorTile {
        rect: Rect,
        tile_hash: u64,
    },
}

/// Fail-closed validation errors for [`SrxDisplayList`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayListError {
    /// Display list reached [`MAX_DISPLAY_OPS`].
    CapacityExceeded { max: usize },
    /// Nested `ClipPush` calls exceeded [`MAX_CLIP_DEPTH`].
    ClipStackOverflow { max: u16 },
    /// `ClipPop` occurred with an empty clip stack.
    UnbalancedClipPop,
    /// `finalize` found unclosed clip pushes.
    UnclosedClips { depth: u16 },
}

impl fmt::Display for DisplayListError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CapacityExceeded { max } => {
                write!(f, "display list capacity exceeded ({max} ops)")
            }
            Self::ClipStackOverflow { max } => {
                write!(f, "display list clip stack overflow (max depth {max})")
            }
            Self::UnbalancedClipPop => f.write_str("unbalanced ClipPop with empty clip stack"),
            Self::UnclosedClips { depth } => {
                write!(f, "display list finalized with {depth} unclosed clips")
            }
        }
    }
}

impl core::error::Error for DisplayListError {}

/// Errors emitted by [`RenderBackend::submit_frame`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderError {
    /// Display list failed structural validation.
    InvalidDisplayList(DisplayListError),
    /// Active graphics device was lost.
    DeviceLost,
    /// Requested backend is unavailable on this host.
    BackendUnavailable,
}

impl From<DisplayListError> for RenderError {
    fn from(err: DisplayListError) -> Self {
        Self::InvalidDisplayList(err)
    }
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDisplayList(err) => err.fmt(f),
            Self::DeviceLost => f.write_str("graphics device lost"),
            Self::BackendUnavailable => f.write_str("render backend unavailable"),
        }
    }
}

impl core::error::Error for RenderError {}

/// One draw primitive tagged with its compositor band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaggedOp {
    pub band: RenderBand,
    pub op: DisplayOp,
}

/// Bounded flat display list validating clip stack balance fail-closed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SrxDisplayList {
    ops: Vec<TaggedOp>,
    clip_depth: u16,
    band_clip_depth: [u16; 3],
    band_counts: [usize; 3],
}

impl SrxDisplayList {
    /// Creates an empty display list.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            ops: Vec::new(),
            clip_depth: 0,
            band_clip_depth: [0, 0, 0],
            band_counts: [0, 0, 0],
        }
    }

    /// Appends one tagged draw primitive, rejecting overflows and per-band unbalanced pops.
    pub fn push(&mut self, band: RenderBand, op: DisplayOp) -> Result<(), DisplayListError> {
        if self.ops.len() >= MAX_DISPLAY_OPS {
            return Err(DisplayListError::CapacityExceeded {
                max: MAX_DISPLAY_OPS,
            });
        }
        let band_idx = band as usize;
        match op {
            DisplayOp::ClipPush { .. } => {
                if self.clip_depth >= MAX_CLIP_DEPTH {
                    return Err(DisplayListError::ClipStackOverflow {
                        max: MAX_CLIP_DEPTH,
                    });
                }
                self.band_clip_depth[band_idx] += 1;
                self.clip_depth += 1;
            }
            DisplayOp::ClipPop => {
                if self.band_clip_depth[band_idx] == 0 {
                    return Err(DisplayListError::UnbalancedClipPop);
                }
                self.band_clip_depth[band_idx] -= 1;
                self.clip_depth -= 1;
            }
            _ => {}
        }
        self.band_counts[band_idx] = self.band_counts[band_idx].saturating_add(1);
        self.ops.push(TaggedOp { band, op });
        Ok(())
    }

    /// Verifies that all pushed clip regions are closed in every band before submission.
    pub fn finalize(&self) -> Result<(), DisplayListError> {
        if self.clip_depth != 0 || self.band_clip_depth.iter().any(|&d| d != 0) {
            return Err(DisplayListError::UnclosedClips {
                depth: self.clip_depth,
            });
        }
        Ok(())
    }

    /// Returns the total number of recorded operations.
    #[must_use]
    pub fn len(&self) -> usize {
        self.ops.len()
    }

    /// Reports whether zero operations are recorded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }

    /// Returns the current open clip nesting depth.
    #[must_use]
    pub const fn clip_depth(&self) -> u16 {
        self.clip_depth
    }

    /// Borrows all recorded tagged operations.
    #[must_use]
    pub fn ops(&self) -> &[TaggedOp] {
        &self.ops
    }

    /// Returns per-band operation counts indexed by [`RenderBand`].
    #[must_use]
    pub const fn band_counts(&self) -> [usize; 3] {
        self.band_counts
    }

    /// Clears recorded operations and resets clip depth and band counts.
    pub fn clear(&mut self) {
        self.ops.clear();
        self.clip_depth = 0;
        self.band_clip_depth = [0, 0, 0];
        self.band_counts = [0, 0, 0];
    }
}

/// Abstract frame-submission sink consuming a finalized [`SrxDisplayList`].
pub trait RenderBackend {
    /// Submits `list` with logical pixel `damage` regions for presentation.
    fn submit_frame(&mut self, list: &SrxDisplayList, damage: &[Rect]) -> Result<(), RenderError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_cross_band_clip_pop_and_tracks_per_band_balance() -> Result<(), DisplayListError> {
        let mut list = SrxDisplayList::new();
        let rect = Rect::new(0, 0, 100, 100);
        list.push(
            RenderBand::Chrome,
            DisplayOp::ClipPush { rect, radius_px: 0 },
        )?;

        assert_eq!(
            list.push(RenderBand::Overlay, DisplayOp::ClipPop),
            Err(DisplayListError::UnbalancedClipPop)
        );
        assert_eq!(list.clip_depth(), 1);
        assert_eq!(
            list.finalize(),
            Err(DisplayListError::UnclosedClips { depth: 1 })
        );

        list.push(RenderBand::Chrome, DisplayOp::ClipPop)?;
        list.finalize()?;
        Ok(())
    }
}
