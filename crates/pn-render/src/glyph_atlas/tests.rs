use pn_core::{GlyphError, GlyphKey, GlyphMetrics, GlyphProvider};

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
fn zero_area_glyphs_respect_max_entry_cap_and_evict_without_oom() -> Result<(), GlyphAtlasError> {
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
