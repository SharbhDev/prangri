//! Unit tests for the software compositor.

use pn_core::{
    DisplayOp, GlyphKey, GlyphProvider, Rect, RenderBackend, RenderBand, RenderError,
    SrxDisplayList,
};

use super::geometry::{
    intersect_rect, point_in_rect, rect_covers, rect_distance_axis, rect_distance_axis_span,
};
use super::*;
use crate::rom_glyph::Rom8x16Provider;
use crate::surface::{RgbaAtlas, RgbaSurface};

#[test]
fn draw_line_and_geometry_helpers_do_not_overflow_on_extreme_i32_coords() {
    let Ok(mut comp) = SoftwareCompositor::new(32, 32, 0xFF00_0000) else {
        panic!("compositor init failed");
    };
    let mut list = SrxDisplayList::new();
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::HairlineRule {
                x0: i32::MIN,
                y0: i32::MIN,
                x1: i32::MAX,
                y1: i32::MAX,
                color_argb: 0xFFFF_FFFF,
            },
        )
        .is_ok()
    );
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(i32::MIN + 2, i32::MIN + 2, 100, 100),
                color_argb: 0xFFFF_0000,
                radius_px: 10,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_ok()
    );
    assert!(comp.submit_frame(&list, &[]).is_ok());
    // The diagonal crosses (0, 0)..(31, 31); the fill rect stays off-screen.
    assert_eq!(comp.stats().pixels_written, 32);
    assert_eq!(
        comp.surface().get_pixel(0, 0),
        Some([0xFF, 0xFF, 0xFF, 0xFF])
    );
    assert_eq!(
        comp.surface().get_pixel(31, 31),
        Some([0xFF, 0xFF, 0xFF, 0xFF])
    );
    assert_eq!(rect_distance_axis(i32::MIN, i32::MAX, i32::MAX), i32::MAX);
    assert_eq!(rect_distance_axis(i32::MAX, i32::MIN, i32::MIN), i32::MAX);
}

/// Renders one white hairline on a black surface and returns the written
/// pixel count plus the row-major list of white pixel coordinates.
fn hairline_pixels(
    width: u32,
    height: u32,
    (x0, y0, x1, y1): (i32, i32, i32, i32),
) -> (u64, Vec<(u32, u32)>) {
    let Ok(mut comp) = SoftwareCompositor::new(width, height, 0xFF00_0000) else {
        panic!("compositor init failed");
    };
    let mut list = SrxDisplayList::new();
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::HairlineRule {
                x0,
                y0,
                x1,
                y1,
                color_argb: 0xFFFF_FFFF,
            },
        )
        .is_ok()
    );
    assert!(comp.submit_frame(&list, &[]).is_ok());
    let mut lit = Vec::new();
    for y in 0..height {
        for x in 0..width {
            if comp.surface().get_pixel(x, y) == Some([0xFF, 0xFF, 0xFF, 0xFF]) {
                lit.push((x, y));
            }
        }
    }
    (comp.stats().pixels_written, lit)
}

#[test]
fn draw_line_reaches_the_clip_when_the_start_lies_far_outside_it() {
    // Both endpoint orders must paint the same 64 pixels on row 5.
    let (forward_count, forward) = hairline_pixels(64, 64, (-20_000, 5, 100, 5));
    let (reverse_count, reverse) = hairline_pixels(64, 64, (100, 5, -20_000, 5));
    assert_eq!(forward_count, 64);
    assert_eq!(reverse_count, 64);
    assert_eq!(forward.len(), 64);
    assert!(forward.iter().all(|&(_, y)| y == 5));
    assert_eq!(forward, reverse);

    // A line that never enters the clip writes nothing.
    let (outside_count, outside) = hairline_pixels(64, 64, (-20_000, 70, 100, 70));
    assert_eq!(outside_count, 0);
    assert!(outside.is_empty());

    // A diagonal from far outside paints its visible part (0, 0)..(10, 10).
    let (diag_count, diag) = hairline_pixels(64, 64, (-20_000, -20_000, 10, 10));
    assert_eq!(diag_count, 11);
    assert_eq!(diag, (0u32..=10).map(|i| (i, i)).collect::<Vec<_>>());
}

#[test]
fn draw_line_clipped_start_matches_the_unclipped_walk_bit_for_bit() {
    // Bresenham is translation invariant. Render each segment once with the
    // start inside a large surface, then shifted by (-40, -40) so the start
    // lies outside a 64x64 surface. The visible pixels must be identical.
    // The fixtures cover all eight octants in both major-axis directions.
    let segments: [(i32, i32, i32, i32); 10] = [
        (2, 9, 102, 56),
        (2, 9, 56, 102),
        (122, 66, 22, 19),
        (66, 122, 19, 22),
        (3, 100, 101, 7),
        (100, 3, 7, 101),
        (121, 3, 22, 70),
        (3, 121, 70, 22),
        (2, 2, 102, 102),
        (2, 3, 101, 70),
    ];
    for (x0, y0, x1, y1) in segments {
        // The shifted start must lie outside the 64 px span on the major
        // axis, so the clip skips at least one step before the walk.
        let x_major = (x1 - x0).abs() >= (y1 - y0).abs();
        let start_major = if x_major { x0 - 40 } else { y0 - 40 };
        assert!(
            !(0..64).contains(&start_major),
            "segment {x0},{y0}->{x1},{y1} must start outside the span"
        );
        let (_, reference) = hairline_pixels(128, 128, (x0, y0, x1, y1));
        let expected: Vec<(u32, u32)> = reference
            .into_iter()
            .filter(|&(x, y)| (40..104).contains(&x) && (40..104).contains(&y))
            .map(|(x, y)| (x - 40, y - 40))
            .collect();
        let (count, shifted) = hairline_pixels(64, 64, (x0 - 40, y0 - 40, x1 - 40, y1 - 40));
        assert!(
            !expected.is_empty(),
            "segment {x0},{y0}->{x1},{y1} must be visible"
        );
        assert_eq!(shifted, expected, "segment {x0},{y0}->{x1},{y1}");
        assert_eq!(
            count as usize,
            expected.len(),
            "segment {x0},{y0}->{x1},{y1}"
        );
    }
}

#[test]
fn glyph_slab_uses_validated_utf8_byte_offsets_and_exposes_readonly_getters() {
    let Ok(mut comp) = SoftwareCompositor::new(64, 32, 0xFF00_0000) else {
        panic!("compositor init failed");
    };
    let buf = "café─中";
    comp.set_glyph_buffer(buf);
    assert_eq!(comp.glyph_text(), buf);
    assert!(comp.shaped_runs().is_empty());
    assert!(comp.atlases().is_empty());

    let mut list = SrxDisplayList::new();
    // Valid byte slice covering "─中" starting after "café" (5 bytes).
    assert!(
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(0, 0, 32, 16),
                cols: 4,
                rows: 1,
                cell_w: 8,
                cell_h: 16,
                fg_argb: 0xFFFF_FFFF,
                bg_argb: 0xFF00_0000,
                glyph_offset: "café".len() as u32,
                glyph_len: "─中".len() as u32,
            },
        )
        .is_ok()
    );
    // Invalid mid-character byte offset must fail closed without panicking.
    assert!(
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(0, 16, 32, 16),
                cols: 4,
                rows: 1,
                cell_w: 8,
                cell_h: 16,
                fg_argb: 0xFFFF_FFFF,
                bg_argb: 0xFF00_0000,
                glyph_offset: 4, // mid-'é'
                glyph_len: 2,
            },
        )
        .is_ok()
    );
    assert!(comp.submit_frame(&list, &[]).is_ok());
}

#[test]
fn hostile_glyph_slab_ime_atlas_and_shadow_bounds_do_not_panic_or_spin() {
    let Ok(mut comp) = SoftwareCompositor::new(32, 32, 0xFF00_0000) else {
        panic!("compositor init failed");
    };
    comp.set_glyph_buffer("A".repeat(2_048));
    let Some(atlas) = RgbaAtlas::new(1, 2, 2, vec![0xFFu8; 2 * 2 * 4]) else {
        panic!("atlas init failed");
    };
    comp.register_atlas(atlas);

    let mut list = SrxDisplayList::new();
    assert!(
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(0, 0, 32, 32),
                cols: u16::MAX,
                rows: u16::MAX,
                cell_w: u16::MAX,
                cell_h: u16::MAX,
                fg_argb: 0xFFFF_FFFF,
                bg_argb: 0xFF00_0000,
                glyph_offset: 0,
                glyph_len: 2_048,
            },
        )
        .is_ok()
    );
    assert!(
        list.push(
            RenderBand::Overlay,
            DisplayOp::ImeUnderline {
                x: -10,
                y: 4,
                width: u32::MAX,
                color_argb: 0xFF00_FF00,
                dashed: true,
            },
        )
        .is_ok()
    );
    assert!(
        list.push(
            RenderBand::Overlay,
            DisplayOp::AtlasQuad {
                dst: Rect::new(-5, -5, u32::MAX, u32::MAX),
                src: Rect::new(0, 0, u32::MAX, u32::MAX),
                atlas_id: 1,
                tint_argb: 0xFFFF_FFFF,
            },
        )
        .is_ok()
    );
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::ShadowRect {
                rect: Rect::new(0, 0, u32::MAX, u32::MAX),
                spread_px: 4,
                blur_px: 4,
                radius_px: 0,
                color_argb: 0x8000_0000,
            },
        )
        .is_ok()
    );
    assert!(comp.submit_frame(&list, &[]).is_ok());

    let huge = Rect::new(0, 0, u32::MAX, u32::MAX);
    assert!(point_in_rect(10, 10, huge));
    assert_eq!(
        intersect_rect(huge, Rect::new(2, 3, 10, 12)),
        Rect::new(2, 3, 10, 12)
    );
    assert_eq!(rect_distance_axis_span(10, 0, u32::MAX), 0);
    assert_eq!(rect_distance_axis_span(-3, 0, u32::MAX), 3);
}

#[test]
fn submit_frame_rejects_oversized_damage_without_mutating_stats() {
    let Ok(mut comp) = SoftwareCompositor::new(16, 16, 0xFF00_0000) else {
        panic!("compositor init failed");
    };
    let list = SrxDisplayList::new();
    let too_many = vec![Rect::new(0, 0, 1, 1); MAX_DAMAGE_RECTS + 1];
    assert_eq!(
        comp.submit_frame(&list, &too_many),
        Err(RenderError::InvalidDisplayList(
            pn_core::DisplayListError::CapacityExceeded {
                max: MAX_DAMAGE_RECTS,
            },
        ))
    );
    assert_eq!(comp.stats().frames_submitted, 0);
}

#[test]
fn ime_underline_clipping_preserves_dash_phase_and_cached_tile_clips_negative_origin() {
    let Ok(mut unclipped) = SoftwareCompositor::new(32, 16, 0xFF00_0000) else {
        panic!("compositor init failed");
    };
    let Ok(mut clipped) =
        SoftwareCompositor::new_with_tile_budget(32, 16, 0xFF00_0000, 4, 4096, true)
    else {
        panic!("compositor init failed");
    };
    let mut full_list = SrxDisplayList::new();
    assert!(
        full_list
            .push(
                RenderBand::Overlay,
                DisplayOp::ImeUnderline {
                    x: 2,
                    y: 6,
                    width: 24,
                    color_argb: 0xFFFF_AA00,
                    dashed: true,
                },
            )
            .is_ok()
    );
    assert!(unclipped.submit_frame(&full_list, &[]).is_ok());

    let mut clip_list = SrxDisplayList::new();
    let sub_clip = Rect::new(5, 0, 18, 16);
    assert!(
        clip_list
            .push(
                RenderBand::Overlay,
                DisplayOp::ClipPush {
                    rect: sub_clip,
                    radius_px: 0,
                },
            )
            .is_ok()
    );
    assert!(
        clip_list
            .push(
                RenderBand::Overlay,
                DisplayOp::ImeUnderline {
                    x: 2,
                    y: 6,
                    width: 24,
                    color_argb: 0xFFFF_AA00,
                    dashed: true,
                },
            )
            .is_ok()
    );
    assert!(
        clip_list
            .push(RenderBand::Overlay, DisplayOp::ClipPop)
            .is_ok()
    );
    assert!(clipped.submit_frame(&clip_list, &[]).is_ok());
    for x in 5u32..23u32 {
        assert_eq!(
            clipped.surface().get_pixel(x, 6),
            unclipped.surface().get_pixel(x, 6)
        );
        assert_eq!(
            clipped.surface().get_pixel(x, 7),
            unclipped.surface().get_pixel(x, 7)
        );
    }

    // CachedVectorTile at (-2, -2) paints its bottom-right 2x2 texels at (0..2, 0..2).
    let mut tile_px = vec![0u8; 4 * 4 * 4];
    for y in 0usize..4 {
        for x in 0usize..4 {
            let idx = (y * 4 + x) * 4;
            tile_px[idx] = (x * 60) as u8;
            tile_px[idx + 1] = (y * 60) as u8;
            tile_px[idx + 2] = 0xAA;
            tile_px[idx + 3] = 0xFF;
        }
    }
    assert!(clipped.tile_cache_mut().insert(crate::surface::CachedTile {
        tile_hash: 99,
        width: 4,
        height: 4,
        pixels: tile_px,
    }));
    let mut tile_list = SrxDisplayList::new();
    assert!(
        tile_list
            .push(
                RenderBand::Overlay,
                DisplayOp::CachedVectorTile {
                    rect: Rect::new(-2, -2, 4, 4),
                    tile_hash: 99,
                },
            )
            .is_ok()
    );
    assert!(clipped.submit_frame(&tile_list, &[]).is_ok());
    assert_eq!(
        clipped.surface().get_pixel(0, 0),
        Some([120, 120, 0xAA, 0xFF])
    );
    assert_eq!(
        clipped.surface().get_pixel(1, 1),
        Some([180, 180, 0xAA, 0xFF])
    );
}

#[test]
fn shaped_run_handles_u32_max_width_zero_height_and_unsafe_ui_chars() {
    let Ok(mut comp) = SoftwareCompositor::new(32, 16, 0xFF00_0000) else {
        panic!("compositor init failed");
    };
    comp.register_shaped_run(1, "\x1b\u{202E}\u{E0041}A");
    let mut zero_h = SrxDisplayList::new();
    assert!(
        zero_h
            .push(
                RenderBand::GlyphGrid,
                DisplayOp::ShapedRun {
                    rect: Rect::new(0, 0, 32, 0),
                    fg_argb: 0xFFFF_FFFF,
                    run_id: 1,
                },
            )
            .is_ok()
    );
    assert!(comp.submit_frame(&zero_h, &[]).is_ok());
    assert_eq!(comp.stats().pixels_written, 0);

    let mut wide = SrxDisplayList::new();
    assert!(
        wide.push(
            RenderBand::GlyphGrid,
            DisplayOp::ShapedRun {
                rect: Rect::new(0, 0, u32::MAX, 16),
                fg_argb: 0xFFFF_FFFF,
                run_id: 1,
            },
        )
        .is_ok()
    );
    assert!(comp.submit_frame(&wide, &[]).is_ok());
    // With unsafe control/BiDi/Tag chars stripped, 'A' renders in cell 0 (x in 0..8).
    assert!(comp.stats().pixels_written > 0);
    let mut cell0_lit = false;
    let mut cell1_lit = false;
    for y in 0..16u32 {
        for x in 0..8u32 {
            if comp.surface().get_pixel(x, y) == Some([0xFF, 0xFF, 0xFF, 0xFF]) {
                cell0_lit = true;
            }
        }
        for x in 8..16u32 {
            if comp.surface().get_pixel(x, y) == Some([0xFF, 0xFF, 0xFF, 0xFF]) {
                cell1_lit = true;
            }
        }
    }
    assert!(cell0_lit);
    assert!(!cell1_lit);
}

fn naive_reference_fill(
    surface: &mut RgbaSurface,
    rect: Rect,
    argb: u32,
    clip: Rect,
    damage: &[Rect],
) -> u64 {
    let clipped = intersect_rect(rect, clip);
    let mut written = 0u64;
    for py in i64::from(clipped.y)..(i64::from(clipped.y) + i64::from(clipped.height)) {
        let Ok(y) = i32::try_from(py) else { continue };
        for px in i64::from(clipped.x)..(i64::from(clipped.x) + i64::from(clipped.width)) {
            let Ok(x) = i32::try_from(px) else { continue };
            if !damage.is_empty() && !damage.iter().any(|d| point_in_rect(x, y, *d)) {
                continue;
            }
            if surface.blend_pixel(x, y, argb) {
                written = written.saturating_add(1);
            }
        }
    }
    written
}

#[test]
fn stage_a_fast_paths_match_naive_reference_bit_for_bit() {
    let vp = Rect::new(0, 0, 64, 48);
    let mut list = SrxDisplayList::new();
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: vp,
                color_argb: 0xFF10_2030,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_ok()
    );
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(4, 4, 24, 20),
                color_argb: 0x00AA_BBCC,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_ok()
    );
    assert!(
        list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: Rect::new(8, 8, 48, 32),
                color_argb: 0x8020_4080,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_ok()
    );

    let damage_cases: &[&[Rect]] = &[
        &[],
        &[vp],
        &[Rect::new(10, 10, 20, 16)],
        &[Rect::new(0, 0, 20, 20), Rect::new(24, 12, 24, 24)],
        &[Rect::new(8, 8, 24, 20), Rect::new(16, 12, 24, 20)],
    ];

    for damage in damage_cases {
        let Ok(mut comp) = SoftwareCompositor::new(64, 48, 0xFF00_0000) else {
            panic!("compositor init");
        };
        assert!(comp.submit_frame(&list, damage).is_ok());

        let Ok(mut ref_surf) = RgbaSurface::new(64, 48) else {
            panic!("surface init");
        };
        ref_surf.clear(0xFF00_0000);
        let mut ref_written = 0u64;
        ref_written += naive_reference_fill(&mut ref_surf, vp, 0xFF10_2030, vp, damage);
        ref_written += naive_reference_fill(
            &mut ref_surf,
            Rect::new(4, 4, 24, 20),
            0x00AA_BBCC,
            vp,
            damage,
        );
        ref_written += naive_reference_fill(
            &mut ref_surf,
            Rect::new(8, 8, 48, 32),
            0x8020_4080,
            vp,
            damage,
        );

        assert_eq!(comp.surface().pixels(), ref_surf.pixels());
        assert_eq!(comp.stats().pixels_written, ref_written);
        if damage.is_empty() || (damage.len() == 1 && rect_covers(damage[0], vp)) {
            assert_eq!(comp.stats().band0_clears, 1);
            assert_eq!(comp.stats().flat_rect_fast_fills, 1);
        }
    }
}

#[test]
fn default_tile_cache_budget_tracks_feature_flag() {
    let Ok(comp) = SoftwareCompositor::new(32, 32, 0xFF00_0000) else {
        panic!("compositor init");
    };
    #[cfg(feature = "desktop-vector-tiles")]
    assert_eq!(comp.tile_cache().max_bytes(), 4 * 1024 * 1024);
    #[cfg(not(feature = "desktop-vector-tiles"))]
    assert_eq!(comp.tile_cache().max_bytes(), 0);
}

#[test]
fn atlas_quad_uses_rgba_atlas() {
    let Ok(mut comp) = SoftwareCompositor::new(16, 16, 0xFF00_0000) else {
        panic!("compositor init");
    };
    let Some(atlas) = RgbaAtlas::new(7, 2, 2, [0x80, 0x40, 0x20, 0xFF].repeat(4)) else {
        panic!("atlas init");
    };
    comp.register_atlas(atlas);
    let mut list = SrxDisplayList::new();
    assert!(
        list.push(
            RenderBand::Overlay,
            DisplayOp::AtlasQuad {
                dst: Rect::new(2, 2, 4, 4),
                src: Rect::new(0, 0, 2, 2),
                atlas_id: 7,
                tint_argb: 0xFFFF_FFFF,
            },
        )
        .is_ok()
    );
    assert!(comp.submit_frame(&list, &[]).is_ok());
    assert_eq!(
        comp.surface().get_pixel(3, 3),
        Some([0x80, 0x40, 0x20, 0xFF])
    );
}

#[test]
fn shaped_runs_caps_at_2048() {
    let Ok(mut comp) = SoftwareCompositor::new(16, 16, 0xFF00_0000) else {
        panic!("compositor init");
    };
    for id in 0..(MAX_SHAPED_RUNS as u64 + 16) {
        comp.register_shaped_run(id, "ok");
    }
    assert_eq!(comp.shaped_runs().len(), MAX_SHAPED_RUNS);
    // Existing ID update still works at capacity.
    comp.register_shaped_run(0, "updated");
    assert_eq!(comp.shaped_runs()[0].1, "updated");
    assert_eq!(comp.shaped_runs().len(), MAX_SHAPED_RUNS);
}

#[derive(Clone, Debug)]
struct CountingProvider {
    calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl GlyphProvider for CountingProvider {
    fn rasterize_into(
        &mut self,
        key: GlyphKey,
        dst_r8: &mut [u8],
    ) -> Result<pn_core::GlyphMetrics, pn_core::GlyphError> {
        self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Rom8x16Provider.rasterize_into(key, dst_r8)
    }

    fn clone_box(&self) -> Box<dyn GlyphProvider> {
        Box::new(self.clone())
    }
}

#[test]
fn zero_area_shadow_and_transparent_glyph_ops_skip_provider() -> Result<(), RenderError> {
    let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut comp = SoftwareCompositor::new(32, 32, 0xFF00_0000)?;
    comp.set_glyph_provider(Box::new(CountingProvider {
        calls: std::sync::Arc::clone(&calls),
    }));
    comp.set_glyph_buffer("ABCD");
    comp.register_shaped_run(1, "EFGH");

    let mut list = SrxDisplayList::new();
    // Zero-area shadow with non-zero spread/blur must paint nothing.
    list.push(
        RenderBand::Chrome,
        DisplayOp::ShadowRect {
            rect: Rect::new(8, 8, 0, 12),
            spread_px: 4,
            blur_px: 4,
            radius_px: 2,
            color_argb: 0xFFFF_0000,
        },
    )?;
    // Zero-area GlyphSlab must paint nothing and skip glyph rasterization.
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: Rect::new(0, 0, 0, 16),
            cols: 4,
            rows: 1,
            cell_w: 8,
            cell_h: 16,
            fg_argb: 0xFFFF_FFFF,
            bg_argb: 0xFF10_2030,
            glyph_offset: 0,
            glyph_len: 4,
        },
    )?;
    // Transparent foreground GlyphSlab and ShapedRun must skip glyph provider calls.
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: Rect::new(0, 0, 32, 16),
            cols: 4,
            rows: 1,
            cell_w: 8,
            cell_h: 16,
            fg_argb: 0x00FF_FFFF,
            bg_argb: 0x0000_0000,
            glyph_offset: 0,
            glyph_len: 4,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::ShapedRun {
            rect: Rect::new(0, 16, 32, 16),
            fg_argb: 0x00FF_FFFF,
            run_id: 1,
        },
    )?;
    comp.submit_frame(&list, &[])?;
    assert_eq!(comp.stats().pixels_written, 0);
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert_eq!(comp.surface().get_pixel(8, 8), Some([0, 0, 0, 255]));
    Ok(())
}
