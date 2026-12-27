//! Bounded RGBA8 pixel surface, texture atlas, and LRU [`VectorTileCache`].

use std::collections::VecDeque;

use pn_core::RenderError;

/// Maximum supported RGBA surface width (`4K` UHD).
pub const MAX_SURFACE_WIDTH: u32 = 3840;

/// Maximum supported RGBA surface height (`4K` UHD).
pub const MAX_SURFACE_HEIGHT: u32 = 2160;

const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Bounded `RGBA8` software framebuffer supporting integer Porter-Duff blending.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RgbaSurface {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl RgbaSurface {
    /// Allocates a zero-initialized `RGBA8` surface bounded by `3840 x 2160`.
    pub fn new(width: u32, height: u32) -> Result<Self, RenderError> {
        if width == 0 || height == 0 || width > MAX_SURFACE_WIDTH || height > MAX_SURFACE_HEIGHT {
            return Err(RenderError::BackendUnavailable);
        }
        let len = (width as usize)
            .checked_mul(height as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or(RenderError::BackendUnavailable)?;
        Ok(Self {
            width,
            height,
            pixels: vec![0u8; len],
        })
    }

    /// Returns surface width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Returns surface height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Borrows raw row-major `RGBA8` bytes.
    #[must_use]
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Mutably borrows raw row-major `RGBA8` bytes.
    pub fn pixels_mut(&mut self) -> &mut [u8] {
        &mut self.pixels
    }

    /// Writes an opaque `RGB` pixel with alpha locked to `255` at `(x, y)` if in bounds.
    pub fn set_pixel_opaque(&mut self, x: u32, y: u32, r: u8, g: u8, b: u8) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        self.pixels[idx] = r;
        self.pixels[idx + 1] = g;
        self.pixels[idx + 2] = b;
        self.pixels[idx + 3] = 255;
        true
    }

    /// Fills every pixel with an opaque or translucent `0xAARRGGBB` color.
    pub fn clear(&mut self, argb: u32) {
        let a = ((argb >> 24) & 0xFF) as u8;
        let r = ((argb >> 16) & 0xFF) as u8;
        let g = ((argb >> 8) & 0xFF) as u8;
        let b = (argb & 0xFF) as u8;
        for px in self.pixels.as_chunks_mut::<4>().0 {
            px[0] = r;
            px[1] = g;
            px[2] = b;
            px[3] = a;
        }
    }

    /// Fills the surface-clipped rectangle with an opaque `RGB` color (`alpha = 255`).
    ///
    /// Returns the exact number of pixels written.
    pub fn fill_rect_opaque(&mut self, rect: pn_core::Rect, argb: u32) -> u64 {
        let Some((x0, y0, x1, y1)) = self.clip_rect_bounds(rect) else {
            return 0;
        };
        let r = ((argb >> 16) & 0xFF) as u8;
        let g = ((argb >> 8) & 0xFF) as u8;
        let b = (argb & 0xFF) as u8;
        let stride = self.width as usize;
        let span_px = x1 - x0;
        let mut written = 0u64;
        for y in y0..y1 {
            let row_start = (y * stride + x0) * 4;
            let row_end = row_start + span_px * 4;
            for px in self.pixels[row_start..row_end].as_chunks_mut::<4>().0 {
                px[0] = r;
                px[1] = g;
                px[2] = b;
                px[3] = 255;
            }
            written = written.saturating_add(span_px as u64);
        }
        written
    }

    /// Composites a flat `0xAARRGGBB` rectangle over contiguous scanlines matching [`Self::blend_pixel`].
    ///
    /// Returns the exact number of pixels updated (`0` when `alpha == 0` or clipped empty).
    pub fn blend_rect_translucent(&mut self, rect: pn_core::Rect, argb: u32) -> u64 {
        let sa = (argb >> 24) & 0xFF;
        if sa == 0 {
            return 0;
        }
        if sa == 255 {
            return self.fill_rect_opaque(rect, argb);
        }
        let Some((x0, y0, x1, y1)) = self.clip_rect_bounds(rect) else {
            return 0;
        };
        let inv = 255 - sa;
        let sr_sa = ((argb >> 16) & 0xFF) * sa;
        let sg_sa = ((argb >> 8) & 0xFF) * sa;
        let sb_sa = (argb & 0xFF) * sa;
        let sa_255 = sa * 255;
        let stride = self.width as usize;
        let span_px = x1 - x0;
        let mut written = 0u64;
        for y in y0..y1 {
            let row_start = (y * stride + x0) * 4;
            let row_end = row_start + span_px * 4;
            for px in self.pixels[row_start..row_end].as_chunks_mut::<4>().0 {
                let dr = u32::from(px[0]);
                let dg = u32::from(px[1]);
                let db = u32::from(px[2]);
                let da = u32::from(px[3]);
                px[0] = ((sr_sa + dr * inv + 127) / 255) as u8;
                px[1] = ((sg_sa + dg * inv + 127) / 255) as u8;
                px[2] = ((sb_sa + db * inv + 127) / 255) as u8;
                px[3] = ((sa_255 + da * inv + 127) / 255).min(255) as u8;
            }
            written = written.saturating_add(span_px as u64);
        }
        written
    }

    fn clip_rect_bounds(&self, rect: pn_core::Rect) -> Option<(usize, usize, usize, usize)> {
        if rect.width == 0 || rect.height == 0 {
            return None;
        }
        let x0 = i64::from(rect.x).max(0);
        let y0 = i64::from(rect.y).max(0);
        let x1 = (i64::from(rect.x) + i64::from(rect.width)).min(i64::from(self.width));
        let y1 = (i64::from(rect.y) + i64::from(rect.height)).min(i64::from(self.height));
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        Some((x0 as usize, y0 as usize, x1 as usize, y1 as usize))
    }

    /// Reads the `RGBA8` pixel at `(x, y)` if in bounds.
    #[must_use]
    pub fn get_pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        Some([
            self.pixels[idx],
            self.pixels[idx + 1],
            self.pixels[idx + 2],
            self.pixels[idx + 3],
        ])
    }

    /// Composites `0xAARRGGBB` onto `(x, y)` using integer source-over alpha blending.
    ///
    /// Returns `true` when the pixel lies inside the surface and was updated.
    pub fn blend_pixel(&mut self, x: i32, y: i32, argb: u32) -> bool {
        if x < 0 || y < 0 {
            return false;
        }
        let ux = x as u32;
        let uy = y as u32;
        if ux >= self.width || uy >= self.height {
            return false;
        }
        let sa = (argb >> 24) & 0xFF;
        if sa == 0 {
            return false;
        }
        let sr = (argb >> 16) & 0xFF;
        let sg = (argb >> 8) & 0xFF;
        let sb = argb & 0xFF;

        let idx = ((uy as usize) * (self.width as usize) + (ux as usize)) * 4;
        if sa == 255 {
            self.pixels[idx] = sr as u8;
            self.pixels[idx + 1] = sg as u8;
            self.pixels[idx + 2] = sb as u8;
            self.pixels[idx + 3] = 255;
        } else {
            let inv = 255 - sa;
            let dr = u32::from(self.pixels[idx]);
            let dg = u32::from(self.pixels[idx + 1]);
            let db = u32::from(self.pixels[idx + 2]);
            let da = u32::from(self.pixels[idx + 3]);
            self.pixels[idx] = ((sr * sa + dr * inv + 127) / 255) as u8;
            self.pixels[idx + 1] = ((sg * sa + dg * inv + 127) / 255) as u8;
            self.pixels[idx + 2] = ((sb * sa + db * inv + 127) / 255) as u8;
            self.pixels[idx + 3] = ((sa * 255 + da * inv + 127) / 255).min(255) as u8;
        }
        true
    }

    /// Encodes the surface as a deterministic binary `P6` PPM image.
    #[must_use]
    pub fn encode_ppm(&self) -> Vec<u8> {
        let header = format!("P6\n{} {}\n255\n", self.width, self.height);
        let rgb_len = (self.width as usize)
            .saturating_mul(self.height as usize)
            .saturating_mul(3);
        let mut out = Vec::with_capacity(header.len().saturating_add(rgb_len));
        out.extend_from_slice(header.as_bytes());
        for px in self.pixels.as_chunks::<4>().0 {
            out.push(px[0]);
            out.push(px[1]);
            out.push(px[2]);
        }
        out
    }

    /// Computes a deterministic 64-bit FNV-1a digest over [`Self::encode_ppm`] without allocating a full copy.
    #[must_use]
    pub fn fnv1a64(&self) -> u64 {
        let header = format!("P6\n{} {}\n255\n", self.width, self.height);
        let mut hash = FNV1A_OFFSET_BASIS;
        for &byte in header.as_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(FNV1A_PRIME);
        }
        for px in self.pixels.as_chunks::<4>().0 {
            for &byte in &px[..3] {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(FNV1A_PRIME);
            }
        }
        hash
    }
}

/// Immutable `RGBA8` texture atlas sampled by `AtlasQuad` primitives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RgbaAtlas {
    id: u32,
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl RgbaAtlas {
    /// Creates an atlas if `pixels` matches `width * height * 4` bytes exactly.
    #[must_use]
    pub fn new(id: u32, width: u32, height: u32, pixels: Vec<u8>) -> Option<Self> {
        let expected = (width as usize)
            .checked_mul(height as usize)
            .and_then(|px| px.checked_mul(4))?;
        if width == 0
            || height == 0
            || width > MAX_SURFACE_WIDTH
            || height > MAX_SURFACE_HEIGHT
            || pixels.len() != expected
        {
            return None;
        }
        Some(Self {
            id,
            width,
            height,
            pixels,
        })
    }

    /// Returns atlas identifier.
    #[must_use]
    pub const fn id(&self) -> u32 {
        self.id
    }

    /// Returns atlas width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Returns atlas height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Reads the `RGBA8` texel at `(x, y)` if in bounds.
    #[must_use]
    pub fn sample(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        Some([
            self.pixels[idx],
            self.pixels[idx + 1],
            self.pixels[idx + 2],
            self.pixels[idx + 3],
        ])
    }
}

/// Pre-rasterized `RGBA8` vector tile stored inside [`VectorTileCache`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedTile {
    pub tile_hash: u64,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Bounded LRU cache for rasterized `CachedVectorTile` payloads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VectorTileCache {
    max_tiles: usize,
    max_bytes: usize,
    entries: VecDeque<CachedTile>,
    used_bytes: usize,
    hits: u64,
    misses: u64,
    evictions: u64,
}

impl VectorTileCache {
    /// Creates an LRU tile cache enforcing both entry-count and byte-size caps.
    #[must_use]
    pub fn new(max_tiles: usize, max_bytes: usize) -> Self {
        Self {
            max_tiles,
            max_bytes,
            entries: VecDeque::new(),
            used_bytes: 0,
            hits: 0,
            misses: 0,
            evictions: 0,
        }
    }

    /// Returns the configured byte capacity cap for cached vector tiles.
    #[must_use]
    pub const fn max_bytes(&self) -> usize {
        self.max_bytes
    }

    /// Inserts or refreshes a tile, evicting least-recently-used entries as needed.
    ///
    /// Returns `false` if the tile is invalid or larger than the cache bounds.
    pub fn insert(&mut self, tile: CachedTile) -> bool {
        let Some(expected) = (tile.width as usize)
            .checked_mul(tile.height as usize)
            .and_then(|px| px.checked_mul(4))
        else {
            return false;
        };
        if self.max_tiles == 0
            || tile.width == 0
            || tile.height == 0
            || tile.width > MAX_SURFACE_WIDTH
            || tile.height > MAX_SURFACE_HEIGHT
            || tile.pixels.len() != expected
            || expected > self.max_bytes
        {
            return false;
        }

        if let Some(pos) = self
            .entries
            .iter()
            .position(|e| e.tile_hash == tile.tile_hash)
            && let Some(old) = self.entries.remove(pos)
        {
            self.used_bytes = self.used_bytes.saturating_sub(old.pixels.len());
        }

        while self.entries.len() >= self.max_tiles
            || self.used_bytes.saturating_add(expected) > self.max_bytes
        {
            if let Some(evicted) = self.entries.pop_front() {
                self.used_bytes = self.used_bytes.saturating_sub(evicted.pixels.len());
                self.evictions = self.evictions.saturating_add(1);
            } else {
                break;
            }
        }

        self.used_bytes = self.used_bytes.saturating_add(expected);
        self.entries.push_back(tile);
        true
    }

    /// Looks up `tile_hash`, promotes it to most-recently-used on hit, and updates counters.
    pub fn get(&mut self, tile_hash: u64) -> Option<&CachedTile> {
        if let Some(pos) = self.entries.iter().position(|e| e.tile_hash == tile_hash) {
            if let Some(tile) = self.entries.remove(pos) {
                self.entries.push_back(tile);
            }
            self.hits = self.hits.saturating_add(1);
            self.entries.back()
        } else {
            self.misses = self.misses.saturating_add(1);
            None
        }
    }

    /// Returns cached tile count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Reports whether zero tiles are cached.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns total pixel bytes currently retained.
    #[must_use]
    pub const fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    /// Returns cumulative lookup hits.
    #[must_use]
    pub const fn hits(&self) -> u64 {
        self.hits
    }

    /// Returns cumulative lookup misses.
    #[must_use]
    pub const fn misses(&self) -> u64 {
        self.misses
    }

    /// Returns cumulative LRU evictions.
    #[must_use]
    pub const fn evictions(&self) -> u64 {
        self.evictions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_and_tile_cache_reject_dimensions_above_4k_ceiling() {
        let wide_atlas = RgbaAtlas::new(1, MAX_SURFACE_WIDTH + 1, 1, vec![0u8; 4 * 3841]);
        assert!(wide_atlas.is_none());
        let tall_atlas = RgbaAtlas::new(2, 1, MAX_SURFACE_HEIGHT + 1, vec![0u8; 4 * 2161]);
        assert!(tall_atlas.is_none());

        let mut cache = VectorTileCache::new(4, 64 * 1024);
        assert!(!cache.insert(CachedTile {
            tile_hash: 7,
            width: MAX_SURFACE_WIDTH + 1,
            height: 1,
            pixels: vec![0u8; 4 * 3841],
        }));
        assert!(cache.is_empty());
    }

    #[test]
    fn streaming_fnv1a64_matches_encoded_ppm_digest_bit_for_bit() {
        let Ok(mut surface) = RgbaSurface::new(4, 3) else {
            panic!("surface init failed");
        };
        surface.clear(0xFF10_2030);
        assert!(surface.set_pixel_opaque(1, 2, 0xAB, 0xCD, 0xEF));
        let ppm = surface.encode_ppm();
        let mut expected = FNV1A_OFFSET_BASIS;
        for byte in ppm {
            expected ^= u64::from(byte);
            expected = expected.wrapping_mul(FNV1A_PRIME);
        }
        assert_eq!(surface.fnv1a64(), expected);
    }
}
