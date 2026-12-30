//! [`GlyphProvider`] decorator that caches rasterized glyphs in a [`GlyphAtlas`].

use pn_core::{
    GlyphError, GlyphKey, GlyphMetrics, GlyphProvider, UnicodeTextMode, is_unsafe_ui_char_for_mode,
};

use super::{GlyphAtlas, MAX_GLYPH_ATLAS_PAGES};

/// [`GlyphProvider`] decorator backed by a bounded lazy [`GlyphAtlas`] (`<= 1 MiB` desktop, `0 B` SBC).
#[derive(Debug)]
pub struct CachedGlyphProvider {
    inner: Box<dyn GlyphProvider>,
    atlas: GlyphAtlas,
    hits: u64,
    misses: u64,
}

impl CachedGlyphProvider {
    /// Wraps `inner` with a lazy [`GlyphAtlas`] capped at `max_pages` (`0` keeps `0 B` SBC pass-through).
    #[must_use]
    pub fn new(inner: Box<dyn GlyphProvider>, max_pages: usize) -> Self {
        Self {
            inner,
            atlas: GlyphAtlas::new(max_pages),
            hits: 0,
            misses: 0,
        }
    }

    /// Wraps `inner` with the default bounded desktop budget (`MAX_GLYPH_ATLAS_PAGES = 4`).
    #[must_use]
    pub fn with_default_budget(inner: Box<dyn GlyphProvider>) -> Self {
        Self::new(inner, MAX_GLYPH_ATLAS_PAGES)
    }

    /// Borrows the backing [`GlyphAtlas`].
    #[must_use]
    pub const fn atlas(&self) -> &GlyphAtlas {
        &self.atlas
    }

    /// Mutably borrows the backing [`GlyphAtlas`].
    pub fn atlas_mut(&mut self) -> &mut GlyphAtlas {
        &mut self.atlas
    }

    /// Advances the backing atlas frame epoch for whole-page LRU eviction.
    pub fn advance_epoch(&mut self) {
        self.atlas.advance_epoch();
    }

    /// Returns total cache hits served directly from [`GlyphAtlas`].
    #[must_use]
    pub const fn hits(&self) -> u64 {
        self.hits
    }

    /// Returns total cache misses forwarded to the inner [`GlyphProvider`].
    #[must_use]
    pub const fn misses(&self) -> u64 {
        self.misses
    }
}

impl GlyphProvider for CachedGlyphProvider {
    fn rasterize_into(
        &mut self,
        key: GlyphKey,
        dst_r8: &mut [u8],
    ) -> Result<GlyphMetrics, GlyphError> {
        if key.scale_q8 == 0 {
            return Err(GlyphError::InvalidScale);
        }
        let ch = char::from_u32(key.codepoint).ok_or(GlyphError::UnsupportedCodepoint)?;
        if is_unsafe_ui_char_for_mode(ch, UnicodeTextMode::ContentBuffer) {
            return Err(GlyphError::UnsupportedCodepoint);
        }
        if self.atlas.max_pages() == 0 {
            let metrics = self.inner.rasterize_into(key, dst_r8)?;
            self.misses = self.misses.saturating_add(1);
            return Ok(metrics);
        }
        if let Some(entry) = self.atlas.peek(key) {
            let needed = usize::from(entry.width).saturating_mul(usize::from(entry.height));
            if dst_r8.len() < needed {
                return Err(GlyphError::BufferTooSmall { needed });
            }
            if self.atlas.read_r8(entry, dst_r8) {
                self.atlas.advance_epoch();
                let _ = self.atlas.get(key);
                self.hits = self.hits.saturating_add(1);
                return Ok(entry.metrics);
            }
        }
        let metrics = self.inner.rasterize_into(key, dst_r8)?;
        self.misses = self.misses.saturating_add(1);
        self.atlas.advance_epoch();
        let len = usize::from(metrics.width).saturating_mul(usize::from(metrics.height));
        if let Some(bitmap) = dst_r8.get(..len) {
            let _ = self.atlas.insert(
                key,
                metrics,
                bitmap,
                GlyphAtlas::is_safety_pinned(key.codepoint),
            );
        }
        Ok(metrics)
    }

    fn clone_box(&self) -> Box<dyn GlyphProvider> {
        Box::new(Self {
            inner: self.inner.clone_box(),
            atlas: self.atlas.clone(),
            hits: self.hits,
            misses: self.misses,
        })
    }
}
