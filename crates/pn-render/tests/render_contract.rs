//! Integration contract tests for `pn-render`.

use pn_core::{
    DisplayListError, DisplayOp, Rect, RenderBackend, RenderBand, RenderError, RingTelemetrySink,
    SrxDisplayList, WebGpuFallbackReason, WebRenderBackend,
};
use pn_render::{
    CachedTile, FramePacer, MAX_FAILOVER_MS, MAX_REINIT_MS, PacingMode, RgbaAtlas,
    SoftwareCompositor, VectorTileCache, WebGpuFailoverMachine,
};

#[test]
fn compositor_renders_all_10_primitives_respects_clips_and_exports_ppm() -> Result<(), RenderError>
{
    let mut comp = SoftwareCompositor::new_with_tile_budget(160, 80, 0xFF10_1418, 4, 4096, true)?;
    comp.set_glyph_buffer("HI!");
    comp.register_shaped_run(7, "OK");

    // 2x2 opaque white atlas for AtlasQuad tinting.
    if let Some(atlas) = RgbaAtlas::new(1, 2, 2, vec![255u8; 2 * 2 * 4]) {
        comp.register_atlas(atlas);
    }

    // 4x4 opaque cyan tile for CachedVectorTile.
    let mut tile_px = Vec::with_capacity(4 * 4 * 4);
    for _ in 0..16 {
        tile_px.extend_from_slice(&[0x00, 0xDD, 0xEE, 0xFF]);
    }
    assert!(comp.tile_cache_mut().insert(CachedTile {
        tile_hash: 0xABCD,
        width: 4,
        height: 4,
        pixels: tile_px,
    }));

    let mut list = SrxDisplayList::new();
    list.push(
        RenderBand::Chrome,
        DisplayOp::ShadowRect {
            rect: Rect::new(10, 10, 40, 20),
            spread_px: 1,
            blur_px: 2,
            radius_px: 0,
            color_argb: 0x8000_0000,
        },
    )?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(10, 10, 40, 20),
            color_argb: 0xFF20_4080,
            radius_px: 4,
            border_width_px: 0,
            border_argb: 0,
        },
    )?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::HairlineRule {
            x0: 0,
            y0: 0,
            x1: 20,
            y1: 0,
            color_argb: 0xFFFF_0000,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::ClipPush {
            rect: Rect::new(0, 0, 120, 60),
            radius_px: 0,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: Rect::new(4, 24, 32, 16),
            cols: 4,
            rows: 1,
            cell_w: 8,
            cell_h: 16,
            fg_argb: 0xFFFF_FFFF,
            bg_argb: 0xFF18_1C20,
            glyph_offset: 0,
            glyph_len: 3,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::ShapedRun {
            rect: Rect::new(40, 24, 32, 16),
            fg_argb: 0xFF00_FF88,
            run_id: 7,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::AtlasQuad {
            dst: Rect::new(80, 10, 8, 8),
            src: Rect::new(0, 0, 2, 2),
            atlas_id: 1,
            tint_argb: 0xFFFF_AA00,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::CachedVectorTile {
            rect: Rect::new(96, 10, 4, 4),
            tile_hash: 0xABCD,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::CachedVectorTile {
            rect: Rect::new(104, 10, 4, 4),
            tile_hash: 0x9999, // miss
        },
    )?;
    list.push(RenderBand::GlyphGrid, DisplayOp::ClipPop)?;
    list.push(
        RenderBand::Overlay,
        DisplayOp::ImeUnderline {
            x: 4,
            y: 42,
            width: 24,
            color_argb: 0xFFFF_AA00,
            dashed: true,
        },
    )?;

    comp.submit_frame(&list, &[])?;
    assert_eq!(comp.stats().frames_submitted, 1);
    assert_eq!(comp.stats().ops_executed, 11);
    assert_eq!(comp.stats().tile_hits, 1);
    assert_eq!(comp.stats().tile_misses, 1);
    assert!(comp.stats().pixels_written > 0);
    assert_eq!(comp.stats().band_ops, [3, 7, 1]);

    // Verify rendered pixels from distinct bands/primitives.
    assert_eq!(
        comp.surface().get_pixel(5, 0),
        Some([0xFF, 0x00, 0x00, 0xFF])
    );
    assert_eq!(
        comp.surface().get_pixel(25, 20),
        Some([0x20, 0x40, 0x80, 0xFF])
    );
    assert_eq!(
        comp.surface().get_pixel(82, 12),
        Some([0xFF, 0xAA, 0x00, 0xFF])
    );
    assert_eq!(
        comp.surface().get_pixel(97, 11),
        Some([0x00, 0xDD, 0xEE, 0xFF])
    );
    assert_eq!(
        comp.surface().get_pixel(4, 42),
        Some([0xFF, 0xAA, 0x00, 0xFF])
    );
    // Dash gap at dx = 4 stays background color.
    assert_eq!(
        comp.surface().get_pixel(8, 42),
        Some([0x10, 0x14, 0x18, 0xFF])
    );

    let ppm = comp.surface().encode_ppm();
    let header = b"P6\n160 80\n255\n";
    assert!(ppm.starts_with(header));
    assert_eq!(ppm.len(), header.len() + 160 * 80 * 3);
    assert_ne!(comp.surface().fnv1a64(), 0);
    Ok(())
}

#[test]
fn compositor_damage_scissoring_preserves_untouched_pixels_and_rejects_unclosed_clips()
-> Result<(), RenderError> {
    let mut comp = SoftwareCompositor::new(64, 64, 0xFF00_0000)?;
    let mut list = SrxDisplayList::new();
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(0, 0, 64, 64),
            color_argb: 0xFFFF_00FF,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    )?;

    // Damage covers only [8..16, 8..16]. Pixels outside must stay black.
    comp.submit_frame(&list, &[Rect::new(8, 8, 8, 8)])?;
    assert_eq!(
        comp.surface().get_pixel(10, 10),
        Some([0xFF, 0x00, 0xFF, 0xFF])
    );
    assert_eq!(
        comp.surface().get_pixel(0, 0),
        Some([0x00, 0x00, 0x00, 0xFF])
    );
    assert_eq!(
        comp.surface().get_pixel(20, 20),
        Some([0x00, 0x00, 0x00, 0xFF])
    );

    // Unclosed clip fails closed without advancing frames_submitted.
    let mut bad = SrxDisplayList::new();
    bad.push(
        RenderBand::Chrome,
        DisplayOp::ClipPush {
            rect: Rect::new(0, 0, 16, 16),
            radius_px: 0,
        },
    )?;
    assert_eq!(
        comp.submit_frame(&bad, &[]),
        Err(RenderError::InvalidDisplayList(
            DisplayListError::UnclosedClips { depth: 1 }
        ))
    );
    assert_eq!(comp.stats().frames_submitted, 1);
    Ok(())
}

#[test]
fn vector_tile_cache_bounded_lru_hits_and_evictions_without_leak() {
    let mut cache = VectorTileCache::new(3, 3 * 16);
    let mk_tile = |hash: u64| CachedTile {
        tile_hash: hash,
        width: 2,
        height: 2,
        pixels: vec![0xAA; 16],
    };

    assert!(cache.insert(mk_tile(1)));
    assert!(cache.insert(mk_tile(2)));
    assert!(cache.insert(mk_tile(3)));
    assert_eq!(cache.len(), 3);
    assert_eq!(cache.used_bytes(), 48);

    // Touch hash 1 so hash 2 becomes LRU.
    assert!(cache.get(1).is_some());
    assert!(cache.insert(mk_tile(4)));
    assert_eq!(cache.len(), 3);
    assert_eq!(cache.evictions(), 1);
    assert!(cache.get(2).is_none());
    assert!(cache.get(1).is_some());
    assert_eq!(cache.hits(), 2);
    assert_eq!(cache.misses(), 1);

    // Oversized tile fails closed without evicting existing entries.
    let huge = CachedTile {
        tile_hash: 99,
        width: 4,
        height: 4,
        pixels: vec![0; 64],
    };
    assert!(!cache.insert(huge));
    assert_eq!(cache.len(), 3);
    assert_eq!(cache.used_bytes(), 48);
}

#[test]
fn frame_pacer_adaptive_cadence_and_0hz_dormant_idle() {
    let mut pacer = FramePacer::new(PacingMode::Interactive120Hz);
    assert_eq!(pacer.idle_timers(), 0);
    assert_eq!(pacer.interval_us(), Some(8_333));
    assert_eq!(pacer.next_deadline_us(1_000, false), None);
    assert_eq!(pacer.next_deadline_us(1_000, true), Some(1_000));

    pacer.record_present(1_000);
    assert_eq!(pacer.next_deadline_us(2_000, true), Some(9_333));
    assert_eq!(pacer.next_deadline_us(10_000, true), Some(10_000));

    pacer.set_mode(PacingMode::Stream15Hz);
    assert_eq!(pacer.interval_us(), Some(66_667));
    pacer.set_mode(PacingMode::TvWallboard2Hz);
    assert_eq!(pacer.interval_us(), Some(500_000));
    pacer.set_mode(PacingMode::Dormant0Hz);
    assert_eq!(pacer.interval_us(), None);
    assert_eq!(pacer.next_deadline_us(999_999, true), None);
    assert_eq!(pacer.idle_timers(), 0);
}

#[test]
fn webgpu_failover_machine_covers_all_four_reasons_and_emits_telemetry() {
    let mut sink = RingTelemetrySink::new(64 * 1024);

    // Path 1: loss #1 succeeds within 500 ms; loss #2 latches DeviceLostTwice within 1.5 s.
    let mut m1 = WebGpuFailoverMachine::new();
    assert_eq!(
        m1.on_device_lost(100, MAX_REINIT_MS, &mut sink),
        WebRenderBackend::WebGpu
    );
    assert_eq!(m1.atlas_rebuilds(), 1);
    assert_eq!(m1.fallback_reason(), None);
    assert_eq!(
        m1.on_device_lost(200, MAX_FAILOVER_MS, &mut sink),
        WebRenderBackend::Canvas2dFallback
    );
    assert_eq!(
        m1.fallback_reason(),
        Some(WebGpuFallbackReason::DeviceLostTwice)
    );
    assert_eq!(m1.last_failover_ms(), Some(MAX_FAILOVER_MS));
    assert!(m1.session_intact());

    // Path 2: loss #1 exceeds 500 ms -> latches AdapterInitFailed.
    let mut m2 = WebGpuFailoverMachine::new();
    assert_eq!(
        m2.on_device_lost(300, MAX_REINIT_MS + 1, &mut sink),
        WebRenderBackend::Canvas2dFallback
    );
    assert_eq!(
        m2.fallback_reason(),
        Some(WebGpuFallbackReason::AdapterInitFailed)
    );
    assert!(m2.session_intact());

    // Path 3: missing navigator.gpu.
    let mut m3 = WebGpuFailoverMachine::new();
    m3.on_no_navigator_gpu(400, &mut sink);
    assert_eq!(m3.backend(), WebRenderBackend::Canvas2dFallback);
    assert_eq!(
        m3.fallback_reason(),
        Some(WebGpuFallbackReason::NoNavigatorGpu)
    );

    // Path 4: user forced Canvas2D.
    let mut m4 = WebGpuFailoverMachine::new();
    m4.force_canvas2d(500, &mut sink);
    assert_eq!(m4.backend(), WebRenderBackend::Canvas2dFallback);
    assert_eq!(m4.fallback_reason(), Some(WebGpuFallbackReason::UserForced));

    assert_eq!(sink.events().len(), 5);
}

#[test]
fn shadow_spread_band_stays_solid_and_blur_ramps_outside_it() -> Result<(), RenderError> {
    // `SealedSafety` accepts a zero-blur opaque shadow, so its spread band must
    // paint a hard opaque edge (`specs/morph.md` section 3, ADR-0011).
    let mut sealed = SoftwareCompositor::new(64, 64, 0xFFFF_FFFF)?;
    let mut list = SrxDisplayList::new();
    list.begin_sealed_safety();
    list.push(
        RenderBand::Overlay,
        DisplayOp::ShadowRect {
            rect: Rect::new(10, 10, 20, 20),
            spread_px: 2,
            blur_px: 0,
            radius_px: 0,
            color_argb: 0xFF00_0000,
        },
    )?;
    sealed.submit_frame(&list, &[])?;
    let black = Some([0x00, 0x00, 0x00, 0xFF]);
    let white = Some([0xFF, 0xFF, 0xFF, 0xFF]);
    assert_eq!(sealed.surface().get_pixel(9, 10), black);
    assert_eq!(sealed.surface().get_pixel(8, 10), black);
    assert_eq!(sealed.surface().get_pixel(31, 29), black);
    assert_eq!(sealed.surface().get_pixel(7, 10), white);
    // ADR-0014 removes the axis-aligned interior cutout beneath rounded panels.
    assert_eq!(sealed.surface().get_pixel(10, 10), black);

    // Unsealed `spread 1, blur 2`: one solid pixel, then half-pixel SDF blur ramp.
    let mut soft = SoftwareCompositor::new(64, 64, 0xFFFF_FFFF)?;
    let mut list = SrxDisplayList::new();
    list.push(
        RenderBand::Chrome,
        DisplayOp::ShadowRect {
            rect: Rect::new(10, 10, 20, 20),
            spread_px: 1,
            blur_px: 2,
            radius_px: 0,
            color_argb: 0xFF00_0000,
        },
    )?;
    soft.submit_frame(&list, &[])?;
    assert_eq!(soft.surface().get_pixel(9, 10), black);
    assert_eq!(
        soft.surface().get_pixel(8, 10),
        Some([0x40, 0x40, 0x40, 0xFF])
    );
    assert_eq!(
        soft.surface().get_pixel(7, 10),
        Some([0xC0, 0xC0, 0xC0, 0xFF])
    );
    assert_eq!(soft.surface().get_pixel(6, 10), white);
    Ok(())
}
