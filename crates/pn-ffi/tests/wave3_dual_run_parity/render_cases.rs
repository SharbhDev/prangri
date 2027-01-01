// Test cases, included so that test names do not change.

#[test]
fn pn_render_dual_run_matches_rust_oracle() {
    assert_eq!(sn_render::pacer_verify(), 1);
    assert_eq!(sn_render::failover_verify(), 1);
    assert_eq!(sn_render::tile_cache_verify(), 1);

    // FramePacer across all 4 pacing modes, clean/dirty, before/after present, and idle timers.
    let modes = [
        (PacingMode::Interactive120Hz, 0u8),
        (PacingMode::Stream15Hz, 1u8),
        (PacingMode::TvWallboard2Hz, 2u8),
        (PacingMode::Dormant0Hz, 3u8),
    ];
    for &(r_mode, s_mode) in &modes {
        let mut r_p = FramePacer::new(r_mode);
        let mut s_p = sn_render::pacer_new(s_mode);
        assert_eq!(
            sn_render::pacer_interval_us(s_mode),
            r_p.interval_us().unwrap_or(0)
        );
        assert_eq!(sn_render::pacer_idle_timers(&s_p), r_p.idle_timers());

        for dirty in [false, true] {
            let r_dl = r_p.next_deadline_us(1_000, dirty);
            let s_dl = sn_render::pacer_next_deadline_us(&s_p, 1_000, dirty);
            assert_eq!(s_dl.has_deadline != 0, r_dl.is_some());
            assert_eq!(s_dl.deadline_us, r_dl.unwrap_or(0));
        }

        r_p.record_present(10_000);
        assert_eq!(sn_render::pacer_record_present(&mut s_p, 10_000), 10_000);
        for now_us in [12_000u64, 50_000, 600_000] {
            let r_dl = r_p.next_deadline_us(now_us, true);
            let s_dl = sn_render::pacer_next_deadline_us(&s_p, now_us, true);
            assert_eq!(s_dl.has_deadline != 0, r_dl.is_some());
            assert_eq!(s_dl.deadline_us, r_dl.unwrap_or(0));
        }

        r_p.set_mode(PacingMode::Dormant0Hz);
        assert_eq!(sn_render::pacer_set_mode(&mut s_p, 3), 3);
        assert_eq!(
            sn_render::pacer_next_deadline_us(&s_p, 999_999, true).has_deadline,
            0
        );
        assert!(r_p.next_deadline_us(999_999, true).is_none());
    }

    // WebGpuFailoverMachine across all 4 fallback reasons.
    let mut sink = NoopTelemetrySink;
    let map_backend = |b: WebRenderBackend| -> u8 {
        match b {
            WebRenderBackend::WebGpu => 0,
            WebRenderBackend::Canvas2dFallback => 1,
        }
    };
    let map_reason = |r: Option<WebGpuFallbackReason>| -> u8 {
        match r {
            None => 0,
            Some(WebGpuFallbackReason::NoNavigatorGpu) => 1,
            Some(WebGpuFallbackReason::AdapterInitFailed) => 2,
            Some(WebGpuFallbackReason::DeviceLostTwice) => 3,
            Some(WebGpuFallbackReason::UserForced) => 4,
        }
    };

    let mut r_f1 = WebGpuFailoverMachine::new();
    let mut s_f1 = sn_render::failover_new();
    assert_eq!(
        sn_render::failover_on_device_lost(&mut s_f1, 250),
        map_backend(r_f1.on_device_lost(1_000, 250, &mut sink))
    );
    assert_eq!(s_f1.atlas_rebuilds, r_f1.atlas_rebuilds());
    assert_eq!(
        sn_render::failover_on_device_lost(&mut s_f1, 900),
        map_backend(r_f1.on_device_lost(2_000, 900, &mut sink))
    );
    assert_eq!(s_f1.fallback_reason, map_reason(r_f1.fallback_reason()));
    assert_eq!(s_f1.session_intact != 0, r_f1.session_intact());

    let mut r_f2 = WebGpuFailoverMachine::new();
    let mut s_f2 = sn_render::failover_new();
    assert_eq!(
        sn_render::failover_on_device_lost(&mut s_f2, 700),
        map_backend(r_f2.on_device_lost(1_000, 700, &mut sink))
    );
    assert_eq!(s_f2.fallback_reason, map_reason(r_f2.fallback_reason()));

    let mut r_f3 = WebGpuFailoverMachine::new();
    let mut s_f3 = sn_render::failover_new();
    r_f3.on_no_navigator_gpu(1_000, &mut sink);
    assert_eq!(sn_render::failover_on_no_navigator_gpu(&mut s_f3), 1);
    assert_eq!(s_f3.fallback_reason, map_reason(r_f3.fallback_reason()));

    let mut r_f4 = WebGpuFailoverMachine::new();
    let mut s_f4 = sn_render::failover_new();
    r_f4.force_canvas2d(1_000, &mut sink);
    assert_eq!(sn_render::failover_force_canvas2d(&mut s_f4), 1);
    assert_eq!(s_f4.fallback_reason, map_reason(r_f4.fallback_reason()));

    // MAX_FAILOVER_MS budget flag parity (#322): in-budget, over-budget, and post-latch.
    for failover_ms in [
        MAX_FAILOVER_MS - 1,
        MAX_FAILOVER_MS,
        MAX_FAILOVER_MS + 1,
        u64::MAX,
    ] {
        let mut r_b = WebGpuFailoverMachine::new();
        let mut s_b = sn_render::failover_new();
        assert_eq!(
            sn_render::failover_on_device_lost(&mut s_b, MAX_REINIT_MS),
            map_backend(r_b.on_device_lost(1_000, MAX_REINIT_MS, &mut sink))
        );
        assert_eq!(
            sn_render::failover_on_device_lost(&mut s_b, failover_ms),
            map_backend(r_b.on_device_lost(2_000, failover_ms, &mut sink))
        );
        assert_eq!(s_b.over_budget != 0, r_b.failover_over_budget());
        assert_eq!(s_b.last_failover_ms, r_b.last_failover_ms().unwrap_or(0));
        r_b.force_canvas2d(3_000, &mut sink);
        assert_eq!(sn_render::failover_force_canvas2d(&mut s_b), 1);
        assert_eq!(s_b.over_budget != 0, r_b.failover_over_budget());
        assert_eq!(s_b.fallback_reason, map_reason(r_b.fallback_reason()));
        assert_eq!(s_b.last_failover_ms, r_b.last_failover_ms().unwrap_or(0));
    }
    let mut r_b1 = WebGpuFailoverMachine::new();
    let mut s_b1 = sn_render::failover_new();
    assert_eq!(
        sn_render::failover_on_device_lost(&mut s_b1, MAX_FAILOVER_MS + 7),
        map_backend(r_b1.on_device_lost(1_000, MAX_FAILOVER_MS + 7, &mut sink))
    );
    assert_eq!(s_b1.over_budget != 0, r_b1.failover_over_budget());
    assert!(r_b1.failover_over_budget());

    // VectorTileCache LRU eviction, MRU hit promotion, duplicate update, and byte-cap parity.
    let mut r_c = VectorTileCache::new(3, 128);
    let mut s_c = sn_render::tile_cache_new(3, 128);
    let make_tile = |hash: u64, bytes: u32| CachedTile {
        tile_hash: hash,
        width: bytes / 4,
        height: 1,
        pixels: vec![0u8; bytes as usize],
    };

    assert!(!r_c.insert(make_tile(999, 256)));
    assert!(!sn_render::tile_cache_insert(&mut s_c, 999, 256));

    for (h, sz) in [(10u64, 40u32), (20, 40), (30, 40)] {
        assert!(r_c.insert(make_tile(h, sz)));
        assert!(sn_render::tile_cache_insert(&mut s_c, h, sz));
    }
    assert_eq!(s_c.used_bytes as usize, r_c.used_bytes());

    // Hit 10 to promote to MRU, then insert 40 (evicts 20).
    assert_eq!(
        r_c.get(10).is_some(),
        sn_render::tile_cache_get(&mut s_c, 10)
    );
    assert!(r_c.insert(make_tile(40, 40)));
    assert!(sn_render::tile_cache_insert(&mut s_c, 40, 40));
    assert_eq!(
        r_c.get(20).is_some(),
        sn_render::tile_cache_get(&mut s_c, 20)
    );
    assert_eq!(
        r_c.get(10).is_some(),
        sn_render::tile_cache_get(&mut s_c, 10)
    );

    // Refresh 30 with larger byte size (60 B -> evicts LRU 40 to stay <= 128 B).
    assert!(r_c.insert(make_tile(30, 60)));
    assert!(sn_render::tile_cache_insert(&mut s_c, 30, 60));
    assert_eq!(s_c.count as usize, r_c.len());
    assert_eq!(s_c.used_bytes as usize, r_c.used_bytes());
    assert_eq!(s_c.hits, r_c.hits());
    assert_eq!(s_c.misses, r_c.misses());
    assert_eq!(s_c.evictions, r_c.evictions());

    // Forged used_bytes resets on empty-cache insert; hits/misses/evictions saturate at u64::MAX.
    let mut s_sat = sn_render::tile_cache_new(2, 100);
    s_sat.used_bytes = u32::MAX;
    assert!(sn_render::tile_cache_insert(&mut s_sat, 1, 40));
    assert_eq!(s_sat.used_bytes, 40);
    assert_eq!(s_sat.count, 1);
    s_sat.hits = u64::MAX;
    s_sat.misses = u64::MAX;
    s_sat.evictions = u64::MAX;
    assert!(sn_render::tile_cache_get(&mut s_sat, 1));
    assert_eq!(s_sat.hits, u64::MAX);
    assert!(!sn_render::tile_cache_get(&mut s_sat, 999));
    assert_eq!(s_sat.misses, u64::MAX);
    assert!(sn_render::tile_cache_insert(&mut s_sat, 2, 40));
    assert!(sn_render::tile_cache_insert(&mut s_sat, 3, 40));
    assert_eq!(s_sat.evictions, u64::MAX);
}

#[test]
fn pn_render_sdf_dual_run_bit_exact() {
    use pn_core::Rect;
    use pn_ffi::wave3::SrxSdfRectPod;
    use pn_render::RgbaSurface;
    use pn_render::sdf as r_sdf;

    assert_eq!(sn_render::sdf_verify(), 1);

    let to_pod = |r: Rect| SrxSdfRectPod {
        x: r.x,
        y: r.y,
        width: r.width,
        height: r.height,
    };

    // mul_cov grid.
    let covs = [0u8, 1, 64, 127, 128, 254, 255];
    for &a in &covs {
        for &b in &covs {
            assert_eq!(sn_render::sdf_mul_cov(a, b), r_sdf::mul_cov(a, b));
        }
    }

    // clamp_radius and inset_rect (normal, collapsed, zero-size, extreme saturation).
    let rects = [
        Rect::new(0, 0, 3_840, 2_160),
        Rect::new(0, 0, 10, 20),
        Rect::new(2, 2, 16, 16),
        Rect::new(10, 10, 0, 20),
        Rect::new(10, 10, 20, 0),
        Rect::new(0, 0, 0, 0),
        Rect::new(i32::MAX - 3, i32::MAX - 1, 100, 100),
        Rect::new(i32::MIN / 2, i32::MIN / 2, u32::MAX, u32::MAX),
    ];
    for &r in &rects {
        for &rad in &[0u16, 1, 4, 5, 6, 192, u16::MAX] {
            assert_eq!(
                sn_render::sdf_clamp_radius(to_pod(r), rad),
                r_sdf::clamp_radius(r, rad)
            );
        }
        for &inset in &[0u16, 1, 2, 5, 10, u16::MAX] {
            let s_in = sn_render::sdf_inset_rect(to_pod(r), inset);
            match r_sdf::inset_rect(r, inset) {
                None => assert_eq!(s_in.valid, 0),
                Some(exp) => {
                    assert_eq!(s_in.valid, 1);
                    assert_eq!(s_in.x, exp.x);
                    assert_eq!(s_in.y, exp.y);
                    assert_eq!(s_in.width, exp.width);
                    assert_eq!(s_in.height, exp.height);
                }
            }
        }
    }

    // rounded_rect_sdf_q8, sdf_q8_to_coverage, rounded_rect_coverage across 4K and extreme inputs.
    let pts = [
        (0, 0),
        (1_920, 1_080),
        (2, 2),
        (10, 10),
        (i32::MIN / 2, i32::MIN / 2),
        (i32::MAX / 2, i32::MAX / 2),
    ];
    for &r in &rects {
        for &rad in &[0u16, 4, 192, u16::MAX] {
            for &(x, y) in &pts {
                let expected = r_sdf::rounded_rect_sdf_q8(x, y, r, rad);
                let got = sn_render::sdf_rounded_rect_q8(x, y, to_pod(r), rad);
                assert_eq!(
                    got, expected,
                    "sdf_q8 mismatch at ({x},{y}) r={r:?} rad={rad}"
                );
                assert_eq!(
                    sn_render::sdf_q8_to_coverage(got),
                    r_sdf::sdf_q8_to_coverage(expected)
                );
                for sdf_aa in [false, true] {
                    assert_eq!(
                        sn_render::sdf_rounded_rect_coverage(x, y, to_pod(r), rad, sdf_aa),
                        r_sdf::rounded_rect_coverage(x, y, r, rad, sdf_aa)
                    );
                }
            }
        }
    }

    // evaluate_shadow_coverage across interior, spread, blur falloff, zero blur, and empty rects.
    let sh_rect = Rect::new(10, 10, 20, 20);
    for &r in &[sh_rect, Rect::new(10, 10, 0, 20), Rect::new(10, 10, 20, 0)] {
        for &(x, y) in &[(20, 20), (7, 20), (2, 20), (0, 0), (10, 10)] {
            for &blur in &[0u16, 1, 8, 24] {
                for sdf_aa in [false, true] {
                    assert_eq!(
                        sn_render::sdf_evaluate_shadow_coverage(
                            x,
                            y,
                            to_pod(r),
                            6,
                            4,
                            blur,
                            sdf_aa
                        ),
                        r_sdf::evaluate_shadow_coverage(x, y, r, 6, 4, blur, sdf_aa)
                    );
                }
            }
        }
    }

    // Full 24x24 pixel sweep matching RgbaSurface blend_fill_and_border_pixel.
    let cases = [
        (
            Rect::new(2, 2, 16, 16),
            4u16,
            0xFF00_FF00u32,
            6u16,
            0xFFFF_0000u32,
            255u8,
            true,
        ),
        (
            Rect::new(2, 2, 20, 20),
            0u16,
            0x8000_00FFu32,
            2u16,
            0xFFFF_0000u32,
            255u8,
            true,
        ),
        (
            Rect::new(3, 3, 18, 18),
            5u16,
            0x9933_AA77u32,
            3u16,
            0xCCEE_4422u32,
            173u8,
            true,
        ),
        (
            Rect::new(2, 2, 20, 20),
            6u16,
            0xCC11_2233u32,
            2u16,
            0xEE44_5566u32,
            255u8,
            false,
        ),
    ];
    for &(rect, rad, fill, bw, border, clip_cov, sdf_aa) in &cases {
        let Ok(mut surf) = RgbaSurface::new(24, 24) else {
            panic!("surface init");
        };
        surf.clear(0xAA10_2030);
        for y in 0..24i32 {
            for x in 0..24i32 {
                let Some(before) = surf.get_pixel(x as u32, y as u32) else {
                    panic!("before");
                };
                let painted = r_sdf::blend_fill_and_border_pixel(
                    &mut surf, x, y, rect, rad, fill, bw, border, clip_cov, sdf_aa,
                );
                let Some(after) = surf.get_pixel(x as u32, y as u32) else {
                    panic!("after");
                };
                let got = sn_render::sdf_blend_fill_and_border_pixel(
                    before[0],
                    before[1],
                    before[2],
                    before[3],
                    x,
                    y,
                    to_pod(rect),
                    rad,
                    fill,
                    bw,
                    border,
                    clip_cov,
                    sdf_aa,
                );
                assert_eq!(got.painted != 0, painted);
                assert_eq!([got.r, got.g, got.b, got.a], after);
            }
        }
    }
}

#[test]
fn pn_render_glyph_atlas_dual_run_bit_exact() {
    use pn_core::{GlyphKey, GlyphMetrics};
    use pn_render::{
        GLYPH_ATLAS_PAGE_DIM, GlyphAtlas, GlyphAtlasError, MAX_GLYPH_ATLAS_ENTRIES,
        MAX_GLYPH_ATLAS_PAGES,
    };
    use std::collections::HashMap;

    const ATLAS_NO_PAGE: u8 = 255;
    const STATUS_OK: u8 = 0;
    const STATUS_DISABLED: u8 = 1;
    const STATUS_OVERSIZED: u8 = 2;
    const STATUS_BITMAP_LEN_MISMATCH: u8 = 3;
    const STATUS_PINNED_PAGE_FULL: u8 = 4;
    const STATUS_ATLAS_FULL: u8 = 5;
    const ACTION_CACHE_HIT_TOUCH: u8 = 4;
    const ACTION_EVICT_AND_ALLOC: u8 = 3;

    let mk_key = |cp: u32| GlyphKey {
        codepoint: cp,
        font_role: 0,
        px_size_q4: 16 << 4,
        scale_q8: 1 << 8,
    };
    let mk_metrics = |w: u16, h: u16| GlyphMetrics {
        width: w,
        height: h,
        bearing_x: 0,
        bearing_y: 0,
        advance_q8: w.saturating_mul(256),
    };

    assert_eq!(sn_render::glyph_atlas_verify(), 1);
    for cp in [0x00u32, 0x1F, 0x20, 0x41, 0x7E, 0x7F, 0x4E01] {
        assert_eq!(
            sn_render::glyph_atlas_is_safety_pinned(cp),
            GlyphAtlas::is_safety_pinned(cp),
            "safety pin mismatch for U+{cp:04X}"
        );
    }

    let check_insert = |rust: &mut GlyphAtlas,
                        sn: &mut pn_ffi::wave3::SrxGlyphAtlasState,
                        shadow: &mut HashMap<GlyphKey, (u8, bool)>,
                        cp: u32,
                        w: u16,
                        h: u16,
                        bitmap: &[u8],
                        pin: bool| {
        let key = mk_key(cp);
        let metrics = mk_metrics(w, h);
        let existing = shadow.get(&key).copied();
        let (exists, ex_page, ex_pinned) = match existing {
            Some((p, pinned)) => (true, p, pinned),
            None => (false, ATLAS_NO_PAGE, false),
        };
        let r_res = rust.insert(key, metrics, bitmap, pin);
        let s_out = sn_render::glyph_atlas_plan_insert(
            sn,
            cp,
            w,
            h,
            bitmap.len() as u32,
            pin,
            exists,
            ex_page,
            ex_pinned,
        );
        match r_res {
            Ok(entry) => {
                assert_eq!(s_out.status, STATUS_OK);
                assert_eq!(s_out.page, entry.page);
                assert_eq!(s_out.pinned != 0, entry.pinned);
                if s_out.action == ACTION_EVICT_AND_ALLOC {
                    let ev = s_out.evicted_page;
                    shadow.retain(|_, (p, pinned)| *p != ev || *pinned);
                }
                if s_out.action != ACTION_CACHE_HIT_TOUCH {
                    assert_eq!(s_out.x, entry.x);
                    assert_eq!(s_out.y, entry.y);
                }
                shadow.insert(key, (entry.page, entry.pinned));
            }
            Err(GlyphAtlasError::Disabled) => assert_eq!(s_out.status, STATUS_DISABLED),
            Err(GlyphAtlasError::OversizedGlyph { .. }) => {
                assert_eq!(s_out.status, STATUS_OVERSIZED);
            }
            Err(GlyphAtlasError::BitmapLenMismatch { expected, .. }) => {
                assert_eq!(s_out.status, STATUS_BITMAP_LEN_MISMATCH);
                assert_eq!(s_out.expected_bytes as usize, expected);
            }
            Err(GlyphAtlasError::PinnedPageFull) => {
                assert_eq!(s_out.status, STATUS_PINNED_PAGE_FULL);
            }
            Err(GlyphAtlasError::AtlasFull) => assert_eq!(s_out.status, STATUS_ATLAS_FULL),
        }
        assert_eq!(
            sn_render::glyph_atlas_allocated_pages(sn) as usize,
            rust.allocated_pages()
        );
        assert_eq!(
            sn_render::glyph_atlas_allocated_bytes(sn) as usize,
            rust.allocated_bytes()
        );
        assert_eq!(
            sn_render::glyph_atlas_entry_count(sn) as usize,
            rust.entry_count()
        );
        assert_eq!(sn.evictions, rust.evictions());
    };

    // 0-page disabled SBC baseline.
    let mut r_sbc = GlyphAtlas::new(0);
    let mut s_sbc = sn_render::glyph_atlas_new(0);
    let mut sh_sbc = HashMap::new();
    let bmp8x16 = vec![0xAAu8; 8 * 16];
    check_insert(
        &mut r_sbc,
        &mut s_sbc,
        &mut sh_sbc,
        0x41,
        8,
        16,
        &bmp8x16,
        false,
    );

    // 1-page pinned-only atlas rejects unpinned glyphs with AtlasFull.
    let mut r_one = GlyphAtlas::new(1);
    let mut s_one = sn_render::glyph_atlas_new(1);
    let mut sh_one = HashMap::new();
    check_insert(
        &mut r_one,
        &mut s_one,
        &mut sh_one,
        0x41,
        8,
        16,
        &bmp8x16,
        false,
    );
    check_insert(
        &mut r_one,
        &mut s_one,
        &mut sh_one,
        0x4E01,
        8,
        16,
        &bmp8x16,
        false,
    );

    // 4-page desktop: error precedence, shelf row wrapping, LRU eviction, and read_r8 validation.
    let mut r_desk = GlyphAtlas::new(MAX_GLYPH_ATLAS_PAGES);
    let mut s_desk = sn_render::glyph_atlas_new(MAX_GLYPH_ATLAS_PAGES as u8);
    let mut sh_desk = HashMap::new();
    let full_page = vec![0x5Au8; (GLYPH_ATLAS_PAGE_DIM as usize) * (GLYPH_ATLAS_PAGE_DIM as usize)];
    check_insert(
        &mut r_desk,
        &mut s_desk,
        &mut sh_desk,
        0x41,
        GLYPH_ATLAS_PAGE_DIM + 1,
        16,
        &bmp8x16,
        false,
    );
    check_insert(
        &mut r_desk,
        &mut s_desk,
        &mut sh_desk,
        0x41,
        8,
        16,
        &bmp8x16[..127],
        false,
    );
    // Pack multiple rows on pinned page 0.
    let row_wide = vec![0x33u8; 300 * 40];
    check_insert(
        &mut r_desk,
        &mut s_desk,
        &mut sh_desk,
        b'A' as u32,
        300,
        40,
        &row_wide,
        false,
    );
    check_insert(
        &mut r_desk,
        &mut s_desk,
        &mut sh_desk,
        b'B' as u32,
        300,
        40,
        &row_wide,
        false,
    );
    // Validate read_r8 parity on valid, zero-area, short-dst, unallocated page, and out-of-bounds.
    let Some(entry_a) = r_desk.get(mk_key(b'A' as u32)) else {
        panic!("entry_a missing");
    };
    let _ = sn_render::glyph_atlas_touch_page(&mut s_desk, entry_a.page);
    for &(page, x, y, w, h, dst_len) in &[
        (entry_a.page, entry_a.x, entry_a.y, 300u16, 40u16, 12_000u32),
        (entry_a.page, entry_a.x, entry_a.y, 300, 40, 11_999),
        (entry_a.page, 400, 0, 200, 10, 2_000),
        (1u8, 0, 0, 8, 16, 128),
        (1u8, 0, 0, 0, 0, 0),
        (4u8, 0, 0, 1, 1, 1),
    ] {
        let probe = pn_render::GlyphAtlasEntry {
            key: mk_key(b'A' as u32),
            page,
            x,
            y,
            width: w,
            height: h,
            metrics: mk_metrics(w, h),
            pinned: page == 0,
        };
        let mut dst = vec![0u8; dst_len as usize];
        assert_eq!(
            sn_render::glyph_atlas_validate_read_r8(&s_desk, page, x, y, w, h, dst_len),
            r_desk.read_r8(probe, &mut dst),
            "read_r8 parity mismatch page={page} ({x},{y}) {w}x{h} dst={dst_len}"
        );
    }

    // Fill unpinned pages 1..=3, touch page 1, then evict page 2.
    check_insert(
        &mut r_desk,
        &mut s_desk,
        &mut sh_desk,
        0x4E01,
        512,
        512,
        &full_page,
        false,
    );
    r_desk.advance_epoch();
    assert_eq!(sn_render::glyph_atlas_advance_epoch(&mut s_desk), 2);
    check_insert(
        &mut r_desk,
        &mut s_desk,
        &mut sh_desk,
        0x4E02,
        512,
        512,
        &full_page,
        false,
    );
    r_desk.advance_epoch();
    assert_eq!(sn_render::glyph_atlas_advance_epoch(&mut s_desk), 3);
    check_insert(
        &mut r_desk,
        &mut s_desk,
        &mut sh_desk,
        0x4E03,
        512,
        512,
        &full_page,
        false,
    );
    r_desk.advance_epoch();
    assert_eq!(sn_render::glyph_atlas_advance_epoch(&mut s_desk), 4);
    // Touch 0x4E01 via insert cache-hit so page 2 (0x4E02) becomes LRU.
    check_insert(
        &mut r_desk,
        &mut s_desk,
        &mut sh_desk,
        0x4E01,
        512,
        512,
        &full_page,
        false,
    );
    r_desk.advance_epoch();
    assert_eq!(sn_render::glyph_atlas_advance_epoch(&mut s_desk), 5);
    check_insert(
        &mut r_desk,
        &mut s_desk,
        &mut sh_desk,
        0x4E04,
        512,
        512,
        &full_page,
        false,
    );
    assert!(r_desk.get(mk_key(b'A' as u32)).is_some());
    assert!(r_desk.get(mk_key(0x4E02)).is_none());
    assert!(r_desk.get(mk_key(0x4E04)).is_some());

    // Pin upgrade + 8,192 entry cap triggers AtlasFull without phantom eviction.
    let mut r_pin = GlyphAtlas::new(MAX_GLYPH_ATLAS_PAGES);
    let mut s_pin = sn_render::glyph_atlas_new(MAX_GLYPH_ATLAS_PAGES as u8);
    let mut sh_pin = HashMap::new();
    check_insert(
        &mut r_pin,
        &mut s_pin,
        &mut sh_pin,
        0x4E50,
        8,
        16,
        &bmp8x16,
        false,
    );
    check_insert(
        &mut r_pin,
        &mut s_pin,
        &mut sh_pin,
        0x4E50,
        8,
        16,
        &bmp8x16,
        true,
    );
    for i in 0..(MAX_GLYPH_ATLAS_ENTRIES as u32 - 1) {
        check_insert(
            &mut r_pin,
            &mut s_pin,
            &mut sh_pin,
            0x30_000 + i,
            0,
            0,
            &[],
            true,
        );
    }
    check_insert(
        &mut r_pin,
        &mut s_pin,
        &mut sh_pin,
        0x40_000,
        0,
        0,
        &[],
        false,
    );
    assert_eq!(s_pin.evictions, 0);
    assert_eq!(r_pin.evictions(), 0);
}
