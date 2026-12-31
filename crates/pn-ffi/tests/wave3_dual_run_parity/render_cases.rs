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
