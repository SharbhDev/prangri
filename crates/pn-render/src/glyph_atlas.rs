//! Bounded CPU shelf-packed multi-page `R8` glyph atlas (`<= 1 MiB` desktop cap, `0 B` SBC).
//!
//! `Page 0` permanently pins printable ASCII (`0x20..=0x7E`) including Band 2 Safety Capsule
//! sigils (`[LOW]`, `[MED]`, `[HIGH]`, `[BLKD]`). Pages `1..=3` use whole-page LRU eviction.

#![forbid(unsafe_code)]

use core::fmt;
use std::collections::HashMap;

use pn_core::{
    GlyphError, GlyphKey, GlyphMetrics, GlyphProvider, UnicodeTextMode, is_unsafe_ui_char_for_mode,
};

/// Width and height of each `R8` glyph atlas page in pixels (`256 KiB` / page).
pub const GLYPH_ATLAS_PAGE_DIM: u16 = 512;

/// Maximum number of `512x512` `R8` atlas pages (`1` pinned + `3` LRU).
pub const MAX_GLYPH_ATLAS_PAGES: usize = 4;

/// Maximum total byte footprint across all `R8` atlas pages (`1 MiB`, `Target`).
pub const MAX_GLYPH_ATLAS_BYTES: usize =
    (GLYPH_ATLAS_PAGE_DIM as usize) * (GLYPH_ATLAS_PAGE_DIM as usize) * MAX_GLYPH_ATLAS_PAGES;

/// Maximum cached glyph entry count across all pages (bounds zero-area `0x0` inserts).
pub const MAX_GLYPH_ATLAS_ENTRIES: usize = 8_192;

const PAGE_PIXELS: usize = (GLYPH_ATLAS_PAGE_DIM as usize) * (GLYPH_ATLAS_PAGE_DIM as usize);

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

#[derive(Clone, Debug)]
struct AtlasPage {
    pixels: Vec<u8>,
    cursor_x: u16,
    row_y: u16,
    shelf_h: u16,
    last_used_epoch: u64,
    pinned: bool,
}

impl AtlasPage {
    fn new(pinned: bool, epoch: u64) -> Self {
        Self {
            pixels: vec![0u8; PAGE_PIXELS],
            cursor_x: 0,
            row_y: 0,
            shelf_h: 0,
            last_used_epoch: epoch,
            pinned,
        }
    }

    fn reset(&mut self, epoch: u64) {
        self.pixels.fill(0);
        self.cursor_x = 0;
        self.row_y = 0;
        self.shelf_h = 0;
        self.last_used_epoch = epoch;
    }

    fn alloc_rect(&mut self, width: u16, height: u16) -> Option<(u16, u16)> {
        if width == 0 || height == 0 {
            return Some((0, 0));
        }
        let dim = GLYPH_ATLAS_PAGE_DIM;
        if width > dim || height > dim {
            return None;
        }
        if self.cursor_x.saturating_add(width) > dim {
            let next_y = self.row_y.saturating_add(self.shelf_h);
            if next_y.saturating_add(height) > dim {
                return None;
            }
            self.row_y = next_y;
            self.cursor_x = 0;
            self.shelf_h = 0;
        } else if self.row_y.saturating_add(height) > dim {
            return None;
        }
        let x = self.cursor_x;
        let y = self.row_y;
        self.cursor_x = self.cursor_x.saturating_add(width);
        if height > self.shelf_h {
            self.shelf_h = height;
        }
        Some((x, y))
    }

    fn blit_r8(&mut self, x: u16, y: u16, width: u16, height: u16, src: &[u8]) {
        let dim = GLYPH_ATLAS_PAGE_DIM as usize;
        let w = width as usize;
        let h = height as usize;
        let ox = x as usize;
        let oy = y as usize;
        for row in 0..h {
            let dst_start = (oy + row) * dim + ox;
            let src_start = row * w;
            if let (Some(dst), Some(s)) = (
                self.pixels.get_mut(dst_start..dst_start + w),
                src.get(src_start..src_start + w),
            ) {
                dst.copy_from_slice(s);
            }
        }
    }
}

/// Bounded shelf-packed multi-page CPU `R8` glyph atlas with lazy page allocation.
#[derive(Clone, Debug)]
pub struct GlyphAtlas {
    max_pages: usize,
    pages: Vec<Option<AtlasPage>>,
    entries: HashMap<GlyphKey, GlyphAtlasEntry>,
    epoch: u64,
    evictions: u64,
}

impl GlyphAtlas {
    /// Creates an atlas capped at `max_pages` (`0..=4`). Pages allocate lazily (`0 B` until used).
    #[must_use]
    pub fn new(max_pages: usize) -> Self {
        let capped = max_pages.min(MAX_GLYPH_ATLAS_PAGES);
        Self {
            max_pages: capped,
            pages: vec![None; capped],
            entries: HashMap::new(),
            epoch: 1,
            evictions: 0,
        }
    }

    /// Reports whether `codepoint` belongs to the permanently pinned ASCII / Band 2 safety set.
    #[must_use]
    pub const fn is_safety_pinned(codepoint: u32) -> bool {
        codepoint >= 0x20 && codepoint <= 0x7E
    }

    /// Advances the monotonic frame epoch used for whole-page LRU eviction.
    pub fn advance_epoch(&mut self) {
        self.epoch = self.epoch.saturating_add(1);
    }

    /// Returns the maximum configured page count.
    #[must_use]
    pub const fn max_pages(&self) -> usize {
        self.max_pages
    }

    /// Returns how many `512x512` `R8` pages are currently allocated.
    #[must_use]
    pub fn allocated_pages(&self) -> usize {
        self.pages.iter().filter(|p| p.is_some()).count()
    }

    /// Returns total allocated pixel-buffer bytes across all live pages (`<= 1 MiB`, `Target`).
    #[must_use]
    pub fn allocated_bytes(&self) -> usize {
        self.allocated_pages().saturating_mul(PAGE_PIXELS)
    }

    /// Returns total whole-page LRU evictions performed since creation.
    #[must_use]
    pub const fn evictions(&self) -> u64 {
        self.evictions
    }

    /// Returns the number of cached glyph entries.
    #[must_use]
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    /// Borrows the raw `R8` pixel buffer of `page`, if allocated.
    #[must_use]
    pub fn page_pixels(&self, page: usize) -> Option<&[u8]> {
        self.pages
            .get(page)
            .and_then(|slot| slot.as_ref())
            .map(|p| p.pixels.as_slice())
    }

    /// Looks up `key` and marks its owning page as recently used.
    pub fn get(&mut self, key: GlyphKey) -> Option<GlyphAtlasEntry> {
        let entry = *self.entries.get(&key)?;
        if let Some(Some(page)) = self.pages.get_mut(entry.page as usize) {
            page.last_used_epoch = self.epoch;
        }
        Some(entry)
    }

    fn peek(&self, key: GlyphKey) -> Option<GlyphAtlasEntry> {
        self.entries.get(&key).copied()
    }

    /// Copies the `R8` alpha coverage rectangle of `entry` into `dst`.
    ///
    /// Returns `false` if the page is unallocated, coordinates exceed the page bounds, or `dst`
    /// is smaller than `entry.width * entry.height`.
    #[must_use]
    pub fn read_r8(&self, entry: GlyphAtlasEntry, dst: &mut [u8]) -> bool {
        let w = usize::from(entry.width);
        let h = usize::from(entry.height);
        let needed = w.saturating_mul(h);
        if dst.len() < needed {
            return false;
        }
        if needed == 0 {
            return true;
        }
        let Some(pixels) = self.page_pixels(usize::from(entry.page)) else {
            return false;
        };
        let dim = usize::from(GLYPH_ATLAS_PAGE_DIM);
        let ox = usize::from(entry.x);
        let oy = usize::from(entry.y);
        if ox.saturating_add(w) > dim || oy.saturating_add(h) > dim {
            return false;
        }
        for row in 0..h {
            let src_start = (oy + row) * dim + ox;
            let dst_start = row * w;
            let (Some(src_row), Some(dst_row)) = (
                pixels.get(src_start..src_start + w),
                dst.get_mut(dst_start..dst_start + w),
            ) else {
                return false;
            };
            dst_row.copy_from_slice(src_row);
        }
        true
    }

    /// Inserts a rasterized `R8` glyph into the atlas.
    ///
    /// Printable ASCII (`0x20..=0x7E`) and explicitly pinned glyphs occupy `Page 0` and never
    /// evict. Unpinned glyphs use `Pages 1..max_pages` with whole-page LRU eviction.
    pub fn insert(
        &mut self,
        key: GlyphKey,
        metrics: GlyphMetrics,
        bitmap_r8: &[u8],
        pin: bool,
    ) -> Result<GlyphAtlasEntry, GlyphAtlasError> {
        if self.max_pages == 0 {
            return Err(GlyphAtlasError::Disabled);
        }
        let width = metrics.width;
        let height = metrics.height;
        if width > GLYPH_ATLAS_PAGE_DIM || height > GLYPH_ATLAS_PAGE_DIM {
            return Err(GlyphAtlasError::OversizedGlyph { width, height });
        }
        let expected = (width as usize).saturating_mul(height as usize);
        if bitmap_r8.len() != expected {
            return Err(GlyphAtlasError::BitmapLenMismatch {
                expected,
                actual: bitmap_r8.len(),
            });
        }
        let is_pinned = pin || Self::is_safety_pinned(key.codepoint);
        if let Some(existing) = self.entries.get(&key).copied() {
            if !is_pinned || existing.pinned {
                if let Some(Some(page)) = self.pages.get_mut(existing.page as usize) {
                    page.last_used_epoch = self.epoch;
                }
                return Ok(existing);
            }
            return self.insert_into_page0(key, metrics, bitmap_r8, true);
        }

        if is_pinned {
            return self.insert_into_page0(key, metrics, bitmap_r8, false);
        }
        if self.max_pages == 1 {
            return Err(GlyphAtlasError::AtlasFull);
        }

        if self.entries.len() < MAX_GLYPH_ATLAS_ENTRIES {
            for page_idx in 1..self.max_pages {
                if let Some(Some(page)) = self.pages.get_mut(page_idx)
                    && let Some((x, y)) = page.alloc_rect(width, height)
                {
                    page.blit_r8(x, y, width, height, bitmap_r8);
                    page.last_used_epoch = self.epoch;
                    let entry = GlyphAtlasEntry {
                        key,
                        page: page_idx as u8,
                        x,
                        y,
                        width,
                        height,
                        metrics,
                        pinned: false,
                    };
                    self.entries.insert(key, entry);
                    return Ok(entry);
                }
            }

            for page_idx in 1..self.max_pages {
                if let Some(slot @ None) = self.pages.get_mut(page_idx) {
                    let mut page = AtlasPage::new(false, self.epoch);
                    let (x, y) = page
                        .alloc_rect(width, height)
                        .ok_or(GlyphAtlasError::OversizedGlyph { width, height })?;
                    page.blit_r8(x, y, width, height, bitmap_r8);
                    *slot = Some(page);
                    let entry = GlyphAtlasEntry {
                        key,
                        page: page_idx as u8,
                        x,
                        y,
                        width,
                        height,
                        metrics,
                        pinned: false,
                    };
                    self.entries.insert(key, entry);
                    return Ok(entry);
                }
            }
        }

        let need_entry_slot = self.entries.len() >= MAX_GLYPH_ATLAS_ENTRIES;
        let mut victim_opt: Option<(usize, u64)> = None;
        for page_idx in 1..self.max_pages {
            if let Some(Some(page)) = self.pages.get(page_idx)
                && !page.pinned
                && (!need_entry_slot
                    || self
                        .entries
                        .values()
                        .any(|e| e.page as usize == page_idx && !e.pinned))
                && victim_opt.is_none_or(|(_, old)| page.last_used_epoch < old)
            {
                victim_opt = Some((page_idx, page.last_used_epoch));
            }
        }
        let Some((victim, _)) = victim_opt else {
            return Err(GlyphAtlasError::AtlasFull);
        };
        self.entries
            .retain(|_, e| e.page as usize != victim || e.pinned);
        if self.entries.len() >= MAX_GLYPH_ATLAS_ENTRIES {
            return Err(GlyphAtlasError::AtlasFull);
        }
        let page = self.pages[victim]
            .as_mut()
            .ok_or(GlyphAtlasError::AtlasFull)?;
        page.reset(self.epoch);
        self.evictions = self.evictions.saturating_add(1);
        let (x, y) = page
            .alloc_rect(width, height)
            .ok_or(GlyphAtlasError::OversizedGlyph { width, height })?;
        page.blit_r8(x, y, width, height, bitmap_r8);
        let entry = GlyphAtlasEntry {
            key,
            page: victim as u8,
            x,
            y,
            width,
            height,
            metrics,
            pinned: false,
        };
        self.entries.insert(key, entry);
        Ok(entry)
    }

    fn insert_into_page0(
        &mut self,
        key: GlyphKey,
        metrics: GlyphMetrics,
        bitmap_r8: &[u8],
        replacing_existing: bool,
    ) -> Result<GlyphAtlasEntry, GlyphAtlasError> {
        if !replacing_existing && self.entries.len() >= MAX_GLYPH_ATLAS_ENTRIES {
            return Err(GlyphAtlasError::PinnedPageFull);
        }
        if self.pages[0].is_none() {
            self.pages[0] = Some(AtlasPage::new(true, self.epoch));
        }
        let page = self.pages[0]
            .as_mut()
            .ok_or(GlyphAtlasError::PinnedPageFull)?;
        let (x, y) = page
            .alloc_rect(metrics.width, metrics.height)
            .ok_or(GlyphAtlasError::PinnedPageFull)?;
        page.blit_r8(x, y, metrics.width, metrics.height, bitmap_r8);
        page.last_used_epoch = self.epoch;
        let entry = GlyphAtlasEntry {
            key,
            page: 0,
            x,
            y,
            width: metrics.width,
            height: metrics.height,
            metrics,
            pinned: true,
        };
        self.entries.insert(key, entry);
        Ok(entry)
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    fn key(codepoint: u32) -> GlyphKey {
        GlyphKey {
            codepoint,
            font_role: 0,
            px_size_q4: 14 * 16,
            scale_q8: 256,
        }
    }

    fn metrics(width: u16, height: u16) -> GlyphMetrics {
        GlyphMetrics {
            width,
            height,
            bearing_x: 0,
            bearing_y: 0,
            advance_q8: width.saturating_mul(256),
        }
    }

    #[test]
    fn page0_safety_sigils_never_evict() -> Result<(), GlyphAtlasError> {
        let mut atlas = GlyphAtlas::new(MAX_GLYPH_ATLAS_PAGES);
        let small = vec![0xFFu8; 8 * 16];
        for ch in "[LOWMEDHIGHBLKD]".chars() {
            let e = atlas.insert(key(ch as u32), metrics(8, 16), &small, false)?;
            assert_eq!(e.page, 0);
            assert!(e.pinned);
        }
        let big = vec![0xAAu8; 512 * 512];
        for cp in 0x4E00u32..0x4E06u32 {
            atlas.advance_epoch();
            let e = atlas.insert(key(cp), metrics(512, 512), &big, false)?;
            assert!(e.page >= 1);
        }
        assert!(atlas.evictions() >= 3);
        for ch in "[LOWMEDHIGHBLKD]".chars() {
            let got = atlas.get(key(ch as u32));
            assert!(got.is_some(), "pinned sigil '{ch}' was evicted");
        }
        Ok(())
    }

    #[test]
    fn lru_evicts_oldest_unpinned_page() -> Result<(), GlyphAtlasError> {
        let mut atlas = GlyphAtlas::new(MAX_GLYPH_ATLAS_PAGES);
        let full = vec![0x55u8; 512 * 512];
        let k1 = key(0x4E01);
        let k2 = key(0x4E02);
        let k3 = key(0x4E03);
        let e1 = atlas.insert(k1, metrics(512, 512), &full, false)?;
        atlas.advance_epoch();
        let e2 = atlas.insert(k2, metrics(512, 512), &full, false)?;
        atlas.advance_epoch();
        let e3 = atlas.insert(k3, metrics(512, 512), &full, false)?;
        assert_eq!((e1.page, e2.page, e3.page), (1, 2, 3));

        atlas.advance_epoch();
        assert!(atlas.get(k1).is_some());

        atlas.advance_epoch();
        let k4 = key(0x4E04);
        let e4 = atlas.insert(k4, metrics(512, 512), &full, false)?;
        assert_eq!(e4.page, 2);
        assert!(atlas.get(k1).is_some());
        assert!(atlas.get(k2).is_none());
        assert!(atlas.get(k3).is_some());
        assert_eq!(atlas.evictions(), 1);
        Ok(())
    }

    #[test]
    fn atlas_stays_within_1_mib_cap() -> Result<(), GlyphAtlasError> {
        let sbc = GlyphAtlas::new(0);
        assert_eq!(sbc.allocated_bytes(), 0);

        let mut atlas = GlyphAtlas::new(99);
        assert_eq!(atlas.max_pages(), MAX_GLYPH_ATLAS_PAGES);
        assert_eq!(atlas.allocated_bytes(), 0);

        let full = vec![0x33u8; 512 * 512];
        let _ = atlas.insert(key(b'A' as u32), metrics(512, 512), &full, true)?;
        for cp in 0x4E10u32..0x4E18u32 {
            atlas.advance_epoch();
            let _ = atlas.insert(key(cp), metrics(512, 512), &full, false)?;
            assert!(atlas.allocated_bytes() <= MAX_GLYPH_ATLAS_BYTES);
        }
        assert_eq!(atlas.allocated_bytes(), MAX_GLYPH_ATLAS_BYTES);
        Ok(())
    }

    #[test]
    fn zero_area_glyphs_respect_max_entry_cap_and_evict_without_oom() -> Result<(), GlyphAtlasError>
    {
        let mut atlas = GlyphAtlas::new(MAX_GLYPH_ATLAS_PAGES);
        for i in 0..(MAX_GLYPH_ATLAS_ENTRIES as u32 + 64) {
            let _ = atlas.insert(key(0x5000 + i), metrics(0, 0), &[], false)?;
            assert!(atlas.entry_count() <= MAX_GLYPH_ATLAS_ENTRIES);
        }
        assert!(atlas.evictions() >= 1);
        Ok(())
    }

    #[test]
    fn pinned_page0_enforces_entry_cap_fail_closed() -> Result<(), GlyphAtlasError> {
        let mut atlas = GlyphAtlas::new(MAX_GLYPH_ATLAS_PAGES);
        for i in 0..MAX_GLYPH_ATLAS_ENTRIES as u32 {
            let _ = atlas.insert(key(0x10_000 + i), metrics(0, 0), &[], true)?;
        }
        assert_eq!(atlas.entry_count(), MAX_GLYPH_ATLAS_ENTRIES);
        assert_eq!(
            atlas.insert(key(0x20_000), metrics(0, 0), &[], true),
            Err(GlyphAtlasError::PinnedPageFull)
        );
        assert_eq!(
            atlas.insert(key(0x20_001), metrics(0, 0), &[], false),
            Err(GlyphAtlasError::AtlasFull)
        );
        Ok(())
    }

    #[derive(Clone, Debug)]
    struct CountingRomProvider {
        calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    }

    impl GlyphProvider for CountingRomProvider {
        fn rasterize_into(
            &mut self,
            key: GlyphKey,
            dst_r8: &mut [u8],
        ) -> Result<GlyphMetrics, GlyphError> {
            self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            crate::Rom8x16Provider.rasterize_into(key, dst_r8)
        }

        fn clone_box(&self) -> Box<dyn GlyphProvider> {
            Box::new(self.clone())
        }
    }

    #[test]
    fn cached_glyph_provider_hits_atlas_and_skips_inner_rasterizer() -> Result<(), GlyphError> {
        let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let inner = CountingRomProvider {
            calls: std::sync::Arc::clone(&calls),
        };
        let mut cached = CachedGlyphProvider::with_default_budget(Box::new(inner));
        let k = key(u32::from(b'A'));
        let mut buf1 = [0u8; 128];
        let mut buf2 = [0u8; 128];
        let m1 = cached.rasterize_into(k, &mut buf1)?;
        let m2 = cached.rasterize_into(k, &mut buf2)?;
        assert_eq!(m1, m2);
        assert_eq!(buf1, buf2);
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert_eq!(cached.misses(), 1);
        assert_eq!(cached.hits(), 1);
        assert_eq!(cached.atlas().allocated_pages(), 1);

        let mut tiny = [0u8; 4];
        assert_eq!(
            cached.rasterize_into(k, &mut tiny),
            Err(GlyphError::BufferTooSmall { needed: 128 })
        );
        Ok(())
    }

    #[test]
    fn cached_glyph_provider_zero_pages_keeps_0b_sbc_passthrough() -> Result<(), GlyphError> {
        let mut cached = CachedGlyphProvider::new(Box::new(crate::Rom8x16Provider), 0);
        let k = key(u32::from(b'A'));
        let mut buf = [0u8; 128];
        let _ = cached.rasterize_into(k, &mut buf)?;
        let _ = cached.rasterize_into(k, &mut buf)?;
        assert_eq!(cached.atlas().allocated_bytes(), 0);
        assert_eq!(cached.hits(), 0);
        assert_eq!(cached.misses(), 2);
        Ok(())
    }

    #[derive(Clone, Debug)]
    struct FullPageMockProvider {
        calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    }

    impl GlyphProvider for FullPageMockProvider {
        fn rasterize_into(
            &mut self,
            key: GlyphKey,
            dst_r8: &mut [u8],
        ) -> Result<GlyphMetrics, GlyphError> {
            self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let m = metrics(GLYPH_ATLAS_PAGE_DIM, GLYPH_ATLAS_PAGE_DIM);
            let needed = usize::from(m.width).saturating_mul(usize::from(m.height));
            if dst_r8.len() < needed {
                return Err(GlyphError::BufferTooSmall { needed });
            }
            dst_r8[..needed].fill((key.codepoint & 0xFF) as u8);
            Ok(m)
        }

        fn clone_box(&self) -> Box<dyn GlyphProvider> {
            Box::new(self.clone())
        }
    }

    #[test]
    fn cached_glyph_provider_advances_lru_epoch_automatically() -> Result<(), GlyphError> {
        let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let inner = FullPageMockProvider {
            calls: std::sync::Arc::clone(&calls),
        };
        let mut cached = CachedGlyphProvider::with_default_budget(Box::new(inner));
        let mut buf = vec![0u8; PAGE_PIXELS];
        let k1 = key(0x4E01);
        let k2 = key(0x4E02);
        let k3 = key(0x4E03);
        let k4 = key(0x4E04);

        let _ = cached.rasterize_into(k1, &mut buf)?;
        let _ = cached.rasterize_into(k2, &mut buf)?;
        let _ = cached.rasterize_into(k3, &mut buf)?;
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 3);

        // Touch k1 so Page 2 (k2) becomes the least recently used page without manual advance_epoch().
        let _ = cached.rasterize_into(k1, &mut buf)?;
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 3);
        assert_eq!(buf[0], (k1.codepoint & 0xFF) as u8);

        let _ = cached.rasterize_into(k4, &mut buf)?;
        assert_eq!(cached.atlas().evictions(), 1);
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 4);

        // k1 and k3 must remain cached; k2 must be the evicted victim.
        let _ = cached.rasterize_into(k1, &mut buf)?;
        let _ = cached.rasterize_into(k3, &mut buf)?;
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 4);

        let _ = cached.rasterize_into(k2, &mut buf)?;
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 5);
        Ok(())
    }

    #[test]
    fn glyph_providers_reject_pn_assure_03_spoof_codepoints() {
        let mut rom = crate::Rom8x16Provider;
        let mut cached = CachedGlyphProvider::with_default_budget(Box::new(crate::Rom8x16Provider));
        let mut buf = vec![0u8; 64 * 64];

        for bad in [0xD800u32, 0x202E, 0xE0041, 0x200B, 0xFE00, 0xFFF9, 0xE0100] {
            let k = key(bad);
            assert_eq!(
                rom.rasterize_into(k, &mut buf),
                Err(GlyphError::UnsupportedCodepoint),
                "Rom8x16Provider allowed U+{bad:04X}"
            );
            assert_eq!(
                cached.rasterize_into(k, &mut buf),
                Err(GlyphError::UnsupportedCodepoint),
                "CachedGlyphProvider allowed U+{bad:04X}"
            );
        }
        assert_eq!(cached.misses(), 0);
        assert_eq!(cached.atlas().entry_count(), 0);
    }

    #[test]
    fn pin_upgrade_promotes_unpinned_entry_and_all_pinned_atlas_avoids_phantom_eviction()
    -> Result<(), GlyphAtlasError> {
        let mut atlas = GlyphAtlas::new(MAX_GLYPH_ATLAS_PAGES);
        let small = vec![0xCCu8; 8 * 16];
        let target = key(0x4E50);
        let initial = atlas.insert(target, metrics(8, 16), &small, false)?;
        assert_eq!(initial.page, 1);
        assert!(!initial.pinned);

        // Explicit pin=true promotes the existing entry to pinned Page 0.
        let promoted = atlas.insert(target, metrics(8, 16), &small, true)?;
        assert_eq!(promoted.page, 0);
        assert!(promoted.pinned);

        // Page 1 is now allocated with zero unpinned entries; fill Page 0 to MAX_GLYPH_ATLAS_ENTRIES.
        for i in 0..(MAX_GLYPH_ATLAS_ENTRIES as u32 - 1) {
            let _ = atlas.insert(key(0x30_000 + i), metrics(0, 0), &[], true)?;
        }
        assert_eq!(atlas.entry_count(), MAX_GLYPH_ATLAS_ENTRIES);
        assert_eq!(atlas.evictions(), 0);
        assert_eq!(
            atlas.insert(key(0x40_000), metrics(0, 0), &[], false),
            Err(GlyphAtlasError::AtlasFull)
        );
        // Failed AtlasFull insert must not increment evictions on an empty unpinned page.
        assert_eq!(atlas.evictions(), 0);
        assert_eq!(
            atlas.get(target).map(|e| (e.page, e.pinned)),
            Some((0, true))
        );
        Ok(())
    }

    #[test]
    fn cached_provider_buffer_too_small_preserves_lru_order() -> Result<(), GlyphError> {
        let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let inner = FullPageMockProvider {
            calls: std::sync::Arc::clone(&calls),
        };
        let mut cached = CachedGlyphProvider::with_default_budget(Box::new(inner));
        let mut buf = vec![0u8; PAGE_PIXELS];
        let k1 = key(0x4E11);
        let k2 = key(0x4E12);
        let k3 = key(0x4E13);
        let k4 = key(0x4E14);

        let _ = cached.rasterize_into(k1, &mut buf)?;
        let _ = cached.rasterize_into(k2, &mut buf)?;
        let _ = cached.rasterize_into(k3, &mut buf)?;
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 3);

        // A failed BufferTooSmall lookup on k1 must NOT refresh k1's LRU timestamp.
        let mut tiny = [0u8; 4];
        assert_eq!(
            cached.rasterize_into(k1, &mut tiny),
            Err(GlyphError::BufferTooSmall {
                needed: PAGE_PIXELS,
            })
        );

        // Inserting k4 must still evict k1 (oldest), keeping k2 and k3 cached.
        let _ = cached.rasterize_into(k4, &mut buf)?;
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 4);
        let _ = cached.rasterize_into(k2, &mut buf)?;
        let _ = cached.rasterize_into(k3, &mut buf)?;
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 4);
        let _ = cached.rasterize_into(k1, &mut buf)?;
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 5);
        Ok(())
    }
}
