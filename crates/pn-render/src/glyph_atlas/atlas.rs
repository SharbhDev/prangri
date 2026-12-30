//! Bounded multi-page atlas with a pinned safety page and whole-page LRU eviction.

use std::collections::HashMap;

use pn_core::{GlyphKey, GlyphMetrics};

use super::page::AtlasPage;
use super::{
    GLYPH_ATLAS_PAGE_DIM, GlyphAtlasEntry, GlyphAtlasError, MAX_GLYPH_ATLAS_ENTRIES,
    MAX_GLYPH_ATLAS_PAGES, PAGE_PIXELS,
};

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

    pub(super) fn peek(&self, key: GlyphKey) -> Option<GlyphAtlasEntry> {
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
