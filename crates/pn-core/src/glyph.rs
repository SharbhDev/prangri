//! Zero-allocation glyph rasterization trait shared by `pn-render` and `pn-platform`.

use core::fmt;

/// Lookup key identifying a rasterized glyph bitmap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GlyphKey {
    pub codepoint: u32,
    pub font_role: u8,
    pub px_size_q4: u16,
    pub scale_q8: u16,
}

/// Dimensions and advance metrics for a rasterized `R8` glyph coverage mask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlyphMetrics {
    pub width: u16,
    pub height: u16,
    pub bearing_x: i16,
    pub bearing_y: i16,
    pub advance_q8: u16,
}

/// Failure modes returned by [`GlyphProvider::rasterize_into`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlyphError {
    BufferTooSmall { needed: usize },
    UnsupportedCodepoint,
    InvalidScale,
}

impl fmt::Display for GlyphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BufferTooSmall { needed } => {
                write!(f, "glyph scratch buffer too small (needed {needed} bytes)")
            }
            Self::UnsupportedCodepoint => f.write_str("unsupported glyph codepoint"),
            Self::InvalidScale => f.write_str("invalid glyph scale factor"),
        }
    }
}

impl core::error::Error for GlyphError {}

/// Zero-allocation glyph rasterizer writing `R8` alpha coverage into caller-owned memory.
pub trait GlyphProvider: fmt::Debug {
    /// Rasterizes `key` into `dst_r8` and returns glyph dimensions and advance metrics.
    fn rasterize_into(
        &mut self,
        key: GlyphKey,
        dst_r8: &mut [u8],
    ) -> Result<GlyphMetrics, GlyphError>;

    /// Returns a cloned boxed instance so compositors remain `Clone`.
    fn clone_box(&self) -> Box<dyn GlyphProvider>;
}
