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

    /// Reports whether logical point `(px, py)` lies within `[x, x + width) x [y, y + height)`.
    #[must_use]
    pub const fn contains(&self, px: i32, py: i32) -> bool {
        let x0 = self.x as i64;
        let y0 = self.y as i64;
        let x1 = x0 + self.width as i64;
        let y1 = y0 + self.height as i64;
        let px = px as i64;
        let py = py as i64;
        px >= x0 && px < x1 && py >= y0 && py < y1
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
    /// Sealed safety region rejected a blurred shadow or translucent foreground.
    SealedSafetyViolation,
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
            Self::SealedSafetyViolation => {
                f.write_str("sealed safety region rejected blur or translucent foreground")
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
    safety_seal_start: Option<usize>,
}

const fn is_sealed_safety_op_allowed(op: DisplayOp) -> bool {
    match op {
        DisplayOp::ShadowRect {
            blur_px,
            color_argb,
            ..
        } => blur_px == 0 && (color_argb >> 24) == 0xFF,
        DisplayOp::FillRect {
            color_argb,
            border_width_px,
            border_argb,
            ..
        } => (color_argb >> 24) == 0xFF && (border_width_px == 0 || (border_argb >> 24) == 0xFF),
        DisplayOp::HairlineRule { color_argb, .. } | DisplayOp::ImeUnderline { color_argb, .. } => {
            (color_argb >> 24) == 0xFF
        }
        DisplayOp::AtlasQuad { tint_argb, .. } => (tint_argb >> 24) == 0xFF,
        DisplayOp::ShapedRun { fg_argb, .. } => (fg_argb >> 24) == 0xFF,
        DisplayOp::GlyphSlab { fg_argb, .. } => (fg_argb >> 24) == 0xFF,
        DisplayOp::ClipPush { .. } | DisplayOp::ClipPop => true,
        DisplayOp::CachedVectorTile { .. } => false,
    }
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
            safety_seal_start: None,
        }
    }

    /// Activates the one-way `SealedSafety` cursor starting at the current operation count.
    pub fn begin_sealed_safety(&mut self) {
        if self.safety_seal_start.is_none() {
            self.safety_seal_start = Some(self.ops.len());
        }
    }

    /// Returns the operation index where `SealedSafety` started, if sealed.
    #[must_use]
    pub const fn safety_seal_start(&self) -> Option<usize> {
        self.safety_seal_start
    }

    /// Reports whether the display list is currently sealed for safety overlays.
    #[must_use]
    pub const fn is_safety_sealed(&self) -> bool {
        self.safety_seal_start.is_some()
    }

    /// Appends one tagged draw primitive, rejecting overflows and per-band unbalanced pops.
    pub fn push(&mut self, band: RenderBand, op: DisplayOp) -> Result<(), DisplayListError> {
        if self.ops.len() >= MAX_DISPLAY_OPS {
            return Err(DisplayListError::CapacityExceeded {
                max: MAX_DISPLAY_OPS,
            });
        }
        if self.safety_seal_start.is_some()
            && (band != RenderBand::Overlay || !is_sealed_safety_op_allowed(op))
        {
            return Err(DisplayListError::SealedSafetyViolation);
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

    /// Auto-closes all lingering clip pushes in `Chrome` and `GlyphGrid` before Band 2 writes.
    pub fn close_non_overlay_clips(&mut self) -> Result<u16, DisplayListError> {
        let needed = usize::from(self.band_clip_depth[RenderBand::Chrome as usize]).saturating_add(
            usize::from(self.band_clip_depth[RenderBand::GlyphGrid as usize]),
        );
        if needed == 0 {
            return Ok(0);
        }
        if self.ops.len().saturating_add(needed) > MAX_DISPLAY_OPS {
            return Err(DisplayListError::CapacityExceeded {
                max: MAX_DISPLAY_OPS,
            });
        }
        if self.safety_seal_start.is_some() {
            return Err(DisplayListError::SealedSafetyViolation);
        }
        let mut closed = 0u16;
        for band in [RenderBand::Chrome, RenderBand::GlyphGrid] {
            while self.band_clip_depth[band as usize] > 0 {
                self.push(band, DisplayOp::ClipPop)?;
                closed = closed.saturating_add(1);
            }
        }
        Ok(closed)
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

    /// Clears recorded operations and resets clip depth, band counts, and safety seal.
    pub fn clear(&mut self) {
        self.ops.clear();
        self.clip_depth = 0;
        self.band_clip_depth = [0, 0, 0];
        self.band_counts = [0, 0, 0];
        self.safety_seal_start = None;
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

    #[test]
    fn sealed_safety_rejects_blur_and_translucent_foregrounds() -> Result<(), DisplayListError> {
        let mut list = SrxDisplayList::new();
        let rect = Rect::new(0, 0, 80, 40);
        // Pre-seal non-safety overlay shadow remains allowed.
        list.push(
            RenderBand::Overlay,
            DisplayOp::ShadowRect {
                rect,
                spread_px: 2,
                blur_px: 6,
                radius_px: 0,
                color_argb: 0x8800_0000,
            },
        )?;
        list.begin_sealed_safety();
        assert!(list.is_safety_sealed());
        assert_eq!(list.safety_seal_start(), Some(1));

        // Zero-blur opaque shadow and opaque fill remain allowed.
        list.push(
            RenderBand::Overlay,
            DisplayOp::ShadowRect {
                rect,
                spread_px: 1,
                blur_px: 0,
                radius_px: 0,
                color_argb: 0xFF00_0000,
            },
        )?;
        list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect,
                color_argb: 0xFF10_2030,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        // GlyphSlab with transparent bg_argb is allowed when fg_argb is opaque.
        list.push(
            RenderBand::Overlay,
            DisplayOp::GlyphSlab {
                rect,
                cols: 10,
                rows: 1,
                cell_w: 8,
                cell_h: 16,
                fg_argb: 0xFFFF_FFFF,
                bg_argb: 0x0000_0000,
                glyph_offset: 0,
                glyph_len: 4,
            },
        )?;
        // Reject blur > 0 and translucent foregrounds or borders.
        assert_eq!(
            list.push(
                RenderBand::Overlay,
                DisplayOp::ShadowRect {
                    rect,
                    spread_px: 1,
                    blur_px: 4,
                    radius_px: 0,
                    color_argb: 0xFF00_0000,
                },
            ),
            Err(DisplayListError::SealedSafetyViolation)
        );
        assert_eq!(
            list.push(
                RenderBand::Overlay,
                DisplayOp::FillRect {
                    rect,
                    color_argb: 0xCC10_2030,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            ),
            Err(DisplayListError::SealedSafetyViolation)
        );
        assert_eq!(
            list.push(
                RenderBand::Overlay,
                DisplayOp::FillRect {
                    rect,
                    color_argb: 0xFF10_2030,
                    radius_px: 0,
                    border_width_px: 2,
                    border_argb: 0x80FF_FFFF,
                },
            ),
            Err(DisplayListError::SealedSafetyViolation)
        );
        assert_eq!(
            list.push(
                RenderBand::Overlay,
                DisplayOp::GlyphSlab {
                    rect,
                    cols: 10,
                    rows: 1,
                    cell_w: 8,
                    cell_h: 16,
                    fg_argb: 0x80FF_FFFF,
                    bg_argb: 0xFF00_0000,
                    glyph_offset: 0,
                    glyph_len: 4,
                },
            ),
            Err(DisplayListError::SealedSafetyViolation)
        );
        assert_eq!(
            list.push(
                RenderBand::Overlay,
                DisplayOp::CachedVectorTile { rect, tile_hash: 1 },
            ),
            Err(DisplayListError::SealedSafetyViolation)
        );
        // Post-seal writes to Chrome/GlyphGrid are also rejected fail-closed.
        assert_eq!(
            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect,
                    color_argb: 0xFF10_2030,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            ),
            Err(DisplayListError::SealedSafetyViolation)
        );
        assert_eq!(
            list.push(
                RenderBand::GlyphGrid,
                DisplayOp::HairlineRule {
                    x0: 0,
                    y0: 0,
                    x1: 10,
                    y1: 0,
                    color_argb: 0xFFFF_FFFF,
                },
            ),
            Err(DisplayListError::SealedSafetyViolation)
        );
        list.clear();
        assert!(!list.is_safety_sealed());
        assert_eq!(list.safety_seal_start(), None);
        Ok(())
    }

    #[test]
    fn close_non_overlay_clips_is_atomic_on_capacity_overflow() -> Result<(), DisplayListError> {
        let mut list = SrxDisplayList::new();
        let rect = Rect::new(0, 0, 10, 10);
        list.push(
            RenderBand::Chrome,
            DisplayOp::ClipPush { rect, radius_px: 0 },
        )?;
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::ClipPush { rect, radius_px: 0 },
        )?;
        while list.len() < MAX_DISPLAY_OPS - 1 {
            list.push(
                RenderBand::Chrome,
                DisplayOp::HairlineRule {
                    x0: 0,
                    y0: 0,
                    x1: 1,
                    y1: 0,
                    color_argb: 0xFFFF_FFFF,
                },
            )?;
        }
        assert_eq!(list.clip_depth(), 2);
        assert_eq!(
            list.close_non_overlay_clips(),
            Err(DisplayListError::CapacityExceeded {
                max: MAX_DISPLAY_OPS
            })
        );
        assert_eq!(list.clip_depth(), 2);
        assert_eq!(list.len(), MAX_DISPLAY_OPS - 1);
        Ok(())
    }

    #[test]
    fn display_op_size_within_48_bytes() {
        assert!(
            core::mem::size_of::<DisplayOp>() <= 48,
            "DisplayOp exceeded 48 bytes: {}",
            core::mem::size_of::<DisplayOp>()
        );
    }
}
