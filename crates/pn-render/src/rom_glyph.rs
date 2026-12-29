//! Zero-allocation [`GlyphProvider`] backed by the shared `pn_sbc::font::rasterize_8x16_into` ROM.

use pn_core::{
    GlyphError, GlyphKey, GlyphMetrics, GlyphProvider, UnicodeTextMode, is_unsafe_ui_char_for_mode,
};
use pn_sbc::{GLYPH_HEIGHT, GLYPH_WIDTH, rasterize_8x16_into};

/// Clean-room `8x16` monochrome ROM glyph provider (`0 B` atlas footprint).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rom8x16Provider;

impl GlyphProvider for Rom8x16Provider {
    fn rasterize_into(
        &mut self,
        key: GlyphKey,
        dst_r8: &mut [u8],
    ) -> Result<GlyphMetrics, GlyphError> {
        if key.scale_q8 == 0 {
            return Err(GlyphError::InvalidScale);
        }
        let scale = ((u32::from(key.scale_q8).saturating_add(128)) / 256).clamp(1, 4) as u8;
        let ch = char::from_u32(key.codepoint).ok_or(GlyphError::UnsupportedCodepoint)?;
        if is_unsafe_ui_char_for_mode(ch, UnicodeTextMode::ContentBuffer) {
            return Err(GlyphError::UnsupportedCodepoint);
        }
        let needed = (GLYPH_WIDTH * usize::from(scale)) * (GLYPH_HEIGHT * usize::from(scale));
        if dst_r8.len() < needed {
            return Err(GlyphError::BufferTooSmall { needed });
        }
        let (width, height) =
            rasterize_8x16_into(ch, scale, dst_r8).ok_or(GlyphError::InvalidScale)?;
        Ok(GlyphMetrics {
            width,
            height,
            bearing_x: 0,
            bearing_y: i16::try_from(height).unwrap_or(i16::MAX),
            advance_q8: width.saturating_mul(256),
        })
    }

    fn clone_box(&self) -> Box<dyn GlyphProvider> {
        Box::new(*self)
    }
}
