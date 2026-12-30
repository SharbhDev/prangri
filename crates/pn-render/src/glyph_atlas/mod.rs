//! Bounded CPU shelf-packed multi-page `R8` glyph atlas (`<= 1 MiB` desktop cap, `0 B` SBC).
//!
//! `Page 0` permanently pins printable ASCII (`0x20..=0x7E`) including Band 2 Safety Capsule
//! sigils (`[LOW]`, `[MED]`, `[HIGH]`, `[BLKD]`). Pages `1..=3` use whole-page LRU eviction.

#![forbid(unsafe_code)]

mod atlas;
mod page;
mod provider;
mod types;

pub use atlas::GlyphAtlas;
pub use provider::CachedGlyphProvider;
pub use types::{GlyphAtlasEntry, GlyphAtlasError};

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

#[cfg(test)]
mod tests;
