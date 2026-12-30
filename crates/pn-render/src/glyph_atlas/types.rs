//! Glyph atlas error and located entry types.

use core::fmt;

use pn_core::{GlyphKey, GlyphMetrics};

use super::GLYPH_ATLAS_PAGE_DIM;
#[cfg(doc)]
use super::GlyphAtlas;

/// Error returned when inserting a glyph into [`GlyphAtlas`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlyphAtlasError {
    Disabled,
    OversizedGlyph { width: u16, height: u16 },
    BitmapLenMismatch { expected: usize, actual: usize },
    PinnedPageFull,
    AtlasFull,
}

impl fmt::Display for GlyphAtlasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Disabled => f.write_str("glyph atlas disabled (0-page SBC baseline)"),
            Self::OversizedGlyph { width, height } => {
                write!(
                    f,
                    "glyph {width}x{height} exceeds {GLYPH_ATLAS_PAGE_DIM}px page"
                )
            }
            Self::BitmapLenMismatch { expected, actual } => {
                write!(
                    f,
                    "glyph bitmap len {actual} does not match expected {expected}"
                )
            }
            Self::PinnedPageFull => f.write_str("pinned atlas page 0 is full"),
            Self::AtlasFull => f.write_str("unpinned glyph atlas pages are full"),
        }
    }
}

impl core::error::Error for GlyphAtlasError {}

/// Located `R8` glyph entry inside [`GlyphAtlas`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlyphAtlasEntry {
    pub key: GlyphKey,
    pub page: u8,
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
    pub metrics: GlyphMetrics,
    pub pinned: bool,
}
