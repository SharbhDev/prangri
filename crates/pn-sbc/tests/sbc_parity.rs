//! Integration parity tests verifying `pn-sbc` against `wave2/sbc/abi/sbc.h`
//! and `wave2/sbc/sbc_harness.c`.

use core::mem::{offset_of, size_of};
use std::fs;
use std::process::Command;

use pn_sbc::{
    ALL_THEMES, APCA_LC_CODE_MIN, APCA_LC_HC_MIN, BG_CANVAS_SLOT, BlitError, Breakpoint, C8Palette,
    Cell, DamageRect, DirtyGrid, DirtyRowSpan, DisplaySurface, FALLBACK_GLYPH, FocusRing,
    FrameSwapState, G14BudgetSample, GLYPH_HEIGHT, GuiBackend, HeadlessDisplay, InputError,
    KeyEvent, LayoutMetricsPod, MAX_INPUT_BYTES, MAX_PALETTE_ENTRIES, MAX_SBC_IDLE_RSS_BYTES,
    MAX_SBC_STOP_LOSS_CPU_MILLIPCT, PaletteError, PaneId, PixelColor, PlaneCaps, RiskTier,
    SRX_ABI_VERSION, SWAP_SLOT_NONE, SafetyBadgePod, SbcFormat, SbcFramebuffer, SbcHost,
    SbcHostError, SbcIntent, SbcScene, SbcThemeId, SbcViewModel, Slice, SwapchainSpec,
    TARGET_SBC_DORMANT_CPU_MILLIPCT, TARGET_SBC_PROBE_RSS_BYTES, THEME_COUNT, WorkspaceKind,
    apca_lc, audit_all_quantized_themes, audit_all_quantized_themes_apca, build_theme_palette,
    decode_ansi_keys, evaluate_g14_budget, glyph_8x16, pack_rgb565, quantized_apca_lc,
    run_sbc_workloads, sanitize_paste_bytes, sbc_blitter_within_1080p_cap, sbc_coalesce_row_span,
    sbc_compute_swapchain, sbc_flush_row_rect, sbc_frame_budget_us, sbc_idle_timer_count,
    sbc_layout_metrics, sbc_pack_rgb565, sbc_pane_visible, sbc_safety_badge, sbc_select_format,
    sbc_select_gui_backend, sbc_swap_acquire_back, sbc_swap_can_write_slot, sbc_swap_init,
    sbc_swap_present, sbc_swap_release, theme_swatches, unpack_rgb565,
};

#[test]
fn abi_header_sizes_and_offsets_match_wave2() {
    assert_eq!(SRX_ABI_VERSION, 1);

    assert_eq!(size_of::<Slice>(), 16);
    assert_eq!(offset_of!(Slice, offset), 4);

    assert_eq!(size_of::<PlaneCaps>(), 4);
    assert_eq!(offset_of!(PlaneCaps, has_c8), 0);
    assert_eq!(offset_of!(PlaneCaps, has_gamma_lut), 1);
    assert_eq!(offset_of!(PlaneCaps, reserved), 2);

    assert_eq!(size_of::<SwapchainSpec>(), 24);
    assert_eq!(offset_of!(SwapchainSpec, width), 0);
    assert_eq!(offset_of!(SwapchainSpec, height), 4);
    assert_eq!(offset_of!(SwapchainSpec, format), 8);
    assert_eq!(offset_of!(SwapchainSpec, stride_bytes), 12);
    assert_eq!(offset_of!(SwapchainSpec, buffer_bytes), 16);
    assert_eq!(offset_of!(SwapchainSpec, double_buffer_bytes), 20);

    assert_eq!(size_of::<DirtyRowSpan>(), 12);
    assert_eq!(offset_of!(DirtyRowSpan, x0), 0);
    assert_eq!(offset_of!(DirtyRowSpan, x1), 4);
    assert_eq!(offset_of!(DirtyRowSpan, dirty), 8);
    assert_eq!(offset_of!(DirtyRowSpan, pad0), 9);
    assert_eq!(offset_of!(DirtyRowSpan, pad1), 10);

    assert_eq!(size_of::<DamageRect>(), 16);
    assert_eq!(offset_of!(DamageRect, x), 0);
    assert_eq!(offset_of!(DamageRect, y), 4);
    assert_eq!(offset_of!(DamageRect, width), 8);
    assert_eq!(offset_of!(DamageRect, height), 12);

    assert_eq!(size_of::<LayoutMetricsPod>(), 8);
    assert_eq!(offset_of!(LayoutMetricsPod, breakpoint), 0);
    assert_eq!(offset_of!(LayoutMetricsPod, min_touch_pt), 4);
    assert_eq!(offset_of!(LayoutMetricsPod, left_rail_open), 6);
    assert_eq!(offset_of!(LayoutMetricsPod, fold_breadcrumb), 7);

    assert_eq!(size_of::<SafetyBadgePod>(), 8);
    assert_eq!(offset_of!(SafetyBadgePod, risk_tier), 0);
    assert_eq!(offset_of!(SafetyBadgePod, bg_lut_idx), 4);
    assert_eq!(offset_of!(SafetyBadgePod, fg_lut_idx), 5);
    assert_eq!(offset_of!(SafetyBadgePod, border_lut_idx), 6);
    assert_eq!(offset_of!(SafetyBadgePod, sealed), 7);

    assert_eq!(size_of::<FrameSwapState>(), 12);
    assert_eq!(offset_of!(FrameSwapState, front_slot), 0);
    assert_eq!(offset_of!(FrameSwapState, slot0_busy), 1);
    assert_eq!(offset_of!(FrameSwapState, slot1_busy), 2);
    assert_eq!(offset_of!(FrameSwapState, pad0), 3);
    assert_eq!(offset_of!(FrameSwapState, frames_presented), 4);
    assert_eq!(offset_of!(FrameSwapState, busy_write_rejects), 8);
}

#[test]
fn swapchain_sizing_and_1080p_cap() {
    let c8_caps = PlaneCaps::new(true, true);
    let no_lut = PlaneCaps::new(true, false);
    let no_c8 = PlaneCaps::new(false, true);
    let none = PlaneCaps::new(false, false);

    assert_eq!(sbc_select_format(c8_caps), SbcFormat::C8 as u32);
    assert_eq!(sbc_select_format(no_lut), SbcFormat::Rgb565 as u32);
    assert_eq!(sbc_select_format(no_c8), SbcFormat::Rgb565 as u32);
    assert_eq!(sbc_select_format(none), SbcFormat::Rgb565 as u32);

    let sc_c8 = sbc_compute_swapchain(1920, 1080, c8_caps);
    assert_eq!(sc_c8.format, SbcFormat::C8 as u32);
    assert_eq!(sc_c8.stride_bytes, 1920);
    assert_eq!(sc_c8.buffer_bytes, 2_073_600);
    assert_eq!(sc_c8.double_buffer_bytes, 4_147_200);

    let sc_fb = sbc_compute_swapchain(1920, 1080, none);
    assert_eq!(sc_fb.format, SbcFormat::Rgb565 as u32);
    assert_eq!(sc_fb.stride_bytes, 3840);
    assert_eq!(sc_fb.buffer_bytes, 4_147_200);
    assert_eq!(sc_fb.double_buffer_bytes, 8_294_400);

    assert!(sbc_blitter_within_1080p_cap(1920, 1080));
    assert!(sbc_blitter_within_1080p_cap(1280, 720));
    assert!(sbc_blitter_within_1080p_cap(800, 480));
    assert!(!sbc_blitter_within_1080p_cap(0, 1080));
    assert!(!sbc_blitter_within_1080p_cap(1920, 0));
    assert!(!sbc_blitter_within_1080p_cap(1921, 1080));
    assert!(!sbc_blitter_within_1080p_cap(1920, 1081));
    assert!(!sbc_blitter_within_1080p_cap(3840, 2160));

    assert!(matches!(
        SbcFramebuffer::new(1921, 1080, c8_caps),
        Err(BlitError::Exceeds1080pCap {
            width: 1921,
            height: 1080
        })
    ));
    assert!(matches!(
        SbcFramebuffer::new(1920, 1081, none),
        Err(BlitError::Exceeds1080pCap {
            width: 1920,
            height: 1081
        })
    ));

    let fb_c8 = SbcFramebuffer::new(1920, 1080, c8_caps);
    assert!(matches!(fb_c8, Ok(ref fb) if fb.spec().double_buffer_bytes == 4_147_200));
    let fb_565 = SbcFramebuffer::new(1920, 1080, none);
    assert!(matches!(fb_565, Ok(ref fb) if fb.spec().double_buffer_bytes == 8_294_400));
}

#[test]
fn rgb565_32768_color_sweep_and_unpack_roundtrip() {
    for r in (0u16..256).step_by(8) {
        for g in (0u16..256).step_by(8) {
            for b in (0u16..256).step_by(8) {
                let expected = ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3);
                let got = sbc_pack_rgb565(r as u8, g as u8, b as u8);
                assert_eq!(got, expected);
                assert_eq!(got, pack_rgb565(r as u8, g as u8, b as u8));
            }
        }
    }

    let endpoints = [0u8, 1, 7, 8, 127, 128, 254, 255];
    for &er in &endpoints {
        for &eg in &endpoints {
            for &eb in &endpoints {
                let expected = ((u16::from(er) >> 3) << 11)
                    | ((u16::from(eg) >> 2) << 5)
                    | (u16::from(eb) >> 3);
                assert_eq!(sbc_pack_rgb565(er, eg, eb), expected);
            }
        }
    }

    for px in 0u16..=u16::MAX {
        let (r, g, b) = unpack_rgb565(px);
        assert_eq!(pack_rgb565(r, g, b), px);
    }
}

#[test]
fn c8_palette_reserves_slot0_and_fails_closed() {
    let bg = 0xFF0A_0B0Eu32;
    let mut palette = C8Palette::new(bg);
    assert_eq!(palette.len(), 1);
    assert!(!palette.is_empty());
    assert_eq!(palette.get(BG_CANVAS_SLOT), Some(bg));
    assert_eq!(palette.find_exact(bg), Some(BG_CANVAS_SLOT));

    let accent = 0xFFFF_AA00u32;
    let inserted = palette.find_or_insert(accent);
    assert_eq!(inserted, Ok(1));
    assert_eq!(palette.find_or_insert(accent), Ok(1));

    for idx in 2..MAX_PALETTE_ENTRIES {
        let color = 0xFF00_0000 | (idx as u32);
        let res = palette.push(color);
        assert_eq!(res, Ok(idx as u8));
    }
    assert_eq!(palette.len(), MAX_PALETTE_ENTRIES);
    assert_eq!(palette.push(0xFF12_3456), Err(PaletteError::Full));
    assert_eq!(palette.find_nearest(0xFFFF_A802), 1);
}

#[test]
fn dirty_rect_coalescing_matches_wave2() {
    let mut span = DirtyRowSpan::clean();
    let empty = sbc_flush_row_rect(span, 2, 16);
    assert_eq!(empty.width, 0);
    assert_eq!(empty.height, 0);

    span = sbc_coalesce_row_span(span, 4, 0, 8, 320);
    assert_eq!(span.dirty, 0);

    span = sbc_coalesce_row_span(span, 2, 4, 8, 320);
    span = sbc_coalesce_row_span(span, 5, 3, 8, 320);
    let rect = sbc_flush_row_rect(span, 1, 16);
    assert_eq!(
        rect,
        DamageRect {
            x: 16,
            y: 16,
            width: 48,
            height: 16,
        }
    );

    span = sbc_coalesce_row_span(span, 38, 10, 8, 320);
    assert_eq!(span.x0, 16);
    assert_eq!(span.x1, 320);
    assert_eq!(span.dirty, 1);

    span = sbc_coalesce_row_span(span, 40, 2, 8, 320);
    assert_eq!(span.x0, 16);
    assert_eq!(span.x1, 320);
}

#[test]
fn breakpoints_morph50_safety_badge_and_idle_timers() {
    let cases = [
        (0u32, Breakpoint::Compact as u32, 44u16, 0u8, 1u8),
        (320, Breakpoint::Compact as u32, 44, 0, 1),
        (599, Breakpoint::Compact as u32, 44, 0, 1),
        (600, Breakpoint::NarrowDesktop as u32, 44, 0, 1),
        (767, Breakpoint::NarrowDesktop as u32, 44, 0, 1),
        (768, Breakpoint::Medium as u32, 44, 1, 0),
        (1023, Breakpoint::Medium as u32, 44, 1, 0),
        (1024, Breakpoint::Expanded as u32, 28, 1, 0),
        (1919, Breakpoint::Expanded as u32, 28, 1, 0),
        (1920, Breakpoint::TenFoot as u32, 64, 1, 0),
        (3840, Breakpoint::TenFoot as u32, 64, 1, 0),
    ];

    for (width, bp, touch, rail, fold) in cases {
        let m = sbc_layout_metrics(width);
        assert_eq!(m.breakpoint, bp);
        assert_eq!(m.min_touch_pt, touch);
        assert_eq!(m.left_rail_open, rail);
        assert_eq!(m.fold_breadcrumb, fold);
    }

    let mut mode = WorkspaceKind::ThreadFirst as u32;
    for _ in 0..50 {
        mode = if mode == WorkspaceKind::ThreadFirst as u32 {
            WorkspaceKind::IdeFull as u32
        } else {
            WorkspaceKind::ThreadFirst as u32
        };
        if mode == WorkspaceKind::IdeFull as u32 {
            assert!(sbc_pane_visible(mode, 0));
            assert!(sbc_pane_visible(mode, 1));
            assert!(sbc_pane_visible(mode, 3));
            assert!(!sbc_pane_visible(mode, 4));
        } else {
            assert!(!sbc_pane_visible(mode, 0));
            assert!(!sbc_pane_visible(mode, 1));
            assert!(sbc_pane_visible(mode, 3));
            assert!(sbc_pane_visible(mode, 4));
        }
    }

    let mut used_normal = [false; MAX_PALETTE_ENTRIES];
    let mut used_cvd = [false; MAX_PALETTE_ENTRIES];
    for tier in 0u32..4 {
        let bn = sbc_safety_badge(tier, false);
        let bc = sbc_safety_badge(tier, true);
        assert_eq!(bn.sealed, 1);
        assert_eq!(bc.sealed, 1);
        assert!(!used_normal[usize::from(bn.bg_lut_idx)]);
        assert!(!used_normal[usize::from(bn.fg_lut_idx)]);
        assert!(!used_normal[usize::from(bn.border_lut_idx)]);
        assert!(!used_cvd[usize::from(bc.bg_lut_idx)]);
        assert!(!used_cvd[usize::from(bc.fg_lut_idx)]);
        assert!(!used_cvd[usize::from(bc.border_lut_idx)]);
        assert_ne!(bn.bg_lut_idx, bc.bg_lut_idx);
        used_normal[usize::from(bn.bg_lut_idx)] = true;
        used_normal[usize::from(bn.fg_lut_idx)] = true;
        used_normal[usize::from(bn.border_lut_idx)] = true;
        used_cvd[usize::from(bc.bg_lut_idx)] = true;
        used_cvd[usize::from(bc.fg_lut_idx)] = true;
        used_cvd[usize::from(bc.border_lut_idx)] = true;
    }

    assert_eq!(sbc_idle_timer_count(), 0);
    assert_eq!(sbc_frame_budget_us(true), 33_333);
    assert_eq!(sbc_frame_budget_us(false), 16_667);
    assert_eq!(sbc_select_gui_backend(false), GuiBackend::Gpui as u32);
    assert_eq!(sbc_select_gui_backend(true), GuiBackend::SrxSbc as u32);
}

#[test]
fn swapchain_1000_frames_zero_busy_mutations() {
    let mut state = sbc_swap_init();
    assert_eq!(state.front_slot, 0);
    assert_eq!(state.slot0_busy, 1);
    assert_eq!(state.slot1_busy, 0);
    assert_eq!(state.frames_presented, 0);
    assert_eq!(state.busy_write_rejects, 0);

    for frame in 0u32..1000 {
        let prev_front = state.front_slot;
        let back = sbc_swap_acquire_back(state);
        assert!(back <= 1 && back != prev_front && sbc_swap_can_write_slot(state, back));
        state = sbc_swap_present(state, back);
        assert_eq!(state.front_slot, back);
        assert!(!sbc_swap_can_write_slot(state, back));
        assert_eq!(state.frames_presented, frame + 1);
        assert_eq!(state.busy_write_rejects, 0);
        state = sbc_swap_release(state, prev_front);
    }

    let cur_front = state.front_slot;
    let back = sbc_swap_acquire_back(state);
    let rejected = sbc_swap_present(state, cur_front);
    let both_busy = sbc_swap_present(state, back);
    let bad_slot = sbc_swap_present(state, 2);
    assert_eq!(rejected.front_slot, cur_front);
    assert_eq!(rejected.busy_write_rejects, 1);
    assert_eq!(bad_slot.front_slot, cur_front);
    assert_eq!(bad_slot.busy_write_rejects, 1);
    assert_eq!(sbc_swap_acquire_back(both_busy), SWAP_SLOT_NONE);
}

#[test]
fn framebuffer_fill_glyph_scroll_and_fail_closed_guards() -> Result<(), BlitError> {
    let mut fb = SbcFramebuffer::new(64, 48, PlaneCaps::new(true, true))?;
    assert_eq!(fb.format(), SbcFormat::C8);

    // Writing to the scanned-out front slot must fail closed.
    assert!(matches!(
        fb.fill_rect(0, 0, 0, 4, 4, PixelColor::Indexed(7)),
        Err(BlitError::SlotBusyOrFront { slot: 0 })
    ));
    assert_eq!(fb.swap_state().busy_write_rejects, 1);

    let back = fb.acquire_back()?;
    assert_eq!(back, 1);
    assert!(matches!(
        fb.fill_rect(back, 0, 0, 4, 4, PixelColor::Rgb565(0xFFFF)),
        Err(BlitError::FormatMismatch)
    ));

    let dmg_fill = fb.fill_rect(back, 2, 2, 4, 3, PixelColor::Indexed(9))?;
    assert_eq!(
        dmg_fill,
        DamageRect {
            x: 2,
            y: 2,
            width: 4,
            height: 3,
        }
    );

    let glyph = [0b1010_0101u8; GLYPH_HEIGHT];
    let dmg_glyph = fb.blit_glyph_8x16(
        back,
        8,
        4,
        &glyph,
        PixelColor::Indexed(42),
        Some(PixelColor::Indexed(1)),
    )?;
    assert_eq!(
        dmg_glyph,
        DamageRect {
            x: 8,
            y: 4,
            width: 8,
            height: 16,
        }
    );

    // Scroll copy moves rows down with overlap safety.
    let dmg_scroll = fb.scroll_copy_rows(back, 4, 6, 8)?;
    assert_eq!(
        dmg_scroll,
        DamageRect {
            x: 0,
            y: 6,
            width: 64,
            height: 8,
        }
    );

    let state = fb.present_back(back)?;
    assert_eq!(state.front_slot, back);
    assert_eq!(state.frames_presented, 1);
    let front = fb.front_bytes();
    assert_eq!(front[2 * 64 + 2], 9);
    assert_eq!(front[6 * 64 + 8], 42);
    assert_eq!(front[6 * 64 + 9], 1);
    assert_eq!(front[6 * 64 + 10], 42);

    // Releasing the active front slot fails closed.
    assert!(matches!(
        fb.release_slot(back),
        Err(BlitError::SlotBusyOrFront { slot: 1 })
    ));
    fb.release_slot(0)?;
    assert_eq!(fb.acquire_back()?, 0);

    // Verify RGB565 little-endian blitting as well.
    let mut fb565 = SbcFramebuffer::new(32, 32, PlaneCaps::new(false, false))?;
    let back565 = fb565.acquire_back()?;
    let px = pack_rgb565(255, 128, 0);
    fb565.fill_rect(back565, 1, 1, 2, 2, PixelColor::Rgb565(px))?;
    fb565.present_back(back565)?;
    let offset = (32 + 1) * 2;
    assert_eq!(&fb565.front_bytes()[offset..offset + 2], &px.to_le_bytes());

    Ok(())
}

#[test]
fn font_rom_printable_ascii_distinct_and_box_drawing_connectors() {
    assert_eq!(glyph_8x16(' '), [0u8; GLYPH_HEIGHT]);
    let mut seen: Vec<[u8; GLYPH_HEIGHT]> = Vec::new();
    for code in 0x21u8..=0x7Eu8 {
        let ch = char::from(code);
        let bmp = glyph_8x16(ch);
        assert_ne!(bmp, [0u8; GLYPH_HEIGHT], "empty glyph for {ch:?}");
        assert!(!seen.contains(&bmp), "duplicate bitmap for {ch:?}");
        seen.push(bmp);
    }
    assert_eq!(seen.len(), 94);

    // Horizontal and vertical connectors meet exact cell boundaries.
    let hline = glyph_8x16('─');
    assert_ne!(hline[7] & 0x80, 0);
    assert_ne!(hline[7] & 0x01, 0);
    assert_eq!(hline[0], 0);
    assert_eq!(hline[15], 0);

    let vline = glyph_8x16('│');
    assert_ne!(vline[0] & 0x18, 0);
    assert_ne!(vline[15] & 0x18, 0);
    assert_eq!(vline[7] & 0x80, 0);
    assert_eq!(vline[7] & 0x01, 0);

    let cross = glyph_8x16('┼');
    assert_ne!(cross[0] & 0x18, 0);
    assert_ne!(cross[15] & 0x18, 0);
    assert_ne!(cross[7] & 0x80, 0);
    assert_ne!(cross[7] & 0x01, 0);

    assert_eq!(glyph_8x16('█'), [0xFF; GLYPH_HEIGHT]);
    assert_eq!(glyph_8x16('\n'), FALLBACK_GLYPH);
    assert_eq!(glyph_8x16('☃'), FALLBACK_GLYPH);
}

#[test]
fn dirty_grid_coalesces_flushes_minimal_damage_and_preserves_state_on_busy_slot()
-> Result<(), BlitError> {
    let fg = PixelColor::Indexed(15);
    let bg = PixelColor::Indexed(0);
    let mut fb = SbcFramebuffer::new(128, 64, PlaneCaps::new(true, true))?;
    let mut grid = DirtyGrid::new(0, 0, 16, 4, Cell::new(' ', fg, bg))?;

    // Busy/front slot must reject and preserve all dirty state intact.
    let dirty_before = grid.dirty_row_count();
    assert!(matches!(
        grid.flush_into(&mut fb, 0),
        Err(BlitError::SlotBusyOrFront { slot: 0 })
    ));
    assert_eq!(grid.dirty_row_count(), dirty_before);
    assert_eq!(fb.swap_state().busy_write_rejects, 1);

    // Sync both swapchain slots.
    let back1 = fb.acquire_back()?;
    let (_, painted1) = grid.flush_into(&mut fb, back1)?;
    assert_eq!(painted1, 64);
    fb.present_back(back1)?;
    fb.release_slot(0)?;

    let back2 = fb.acquire_back()?;
    let (_, painted2) = grid.flush_into(&mut fb, back2)?;
    assert_eq!(painted2, 64);
    fb.present_back(back2)?;
    fb.release_slot(1)?;
    assert!(!grid.has_pending_damage());

    // Writing an identical cell produces zero dirty rows.
    assert!(!grid.set_cell(2, 1, Cell::new(' ', fg, bg))?);
    assert_eq!(grid.dirty_row_count(), 0);

    // Coalesce two cells on row 1, flush only that row span, and sync the other slot once.
    assert!(grid.set_cell(2, 1, Cell::new('A', fg, bg))?);
    assert!(grid.set_cell(4, 1, Cell::new('B', fg, bg))?);
    assert_eq!(grid.dirty_row_count(), 1);

    let slot_a = fb.acquire_back()?;
    let (dmg_a, painted_a) = grid.flush_into(&mut fb, slot_a)?;
    assert_eq!(painted_a, 3);
    assert_eq!(
        dmg_a,
        vec![DamageRect {
            x: 16,
            y: 16,
            width: 24,
            height: 16,
        }]
    );
    fb.present_back(slot_a)?;
    fb.release_slot(1 - slot_a)?;

    let slot_b = fb.acquire_back()?;
    let (_, painted_b) = grid.flush_into(&mut fb, slot_b)?;
    assert_eq!(painted_b, 3);
    fb.present_back(slot_b)?;
    fb.release_slot(1 - slot_b)?;

    let slot_c = fb.acquire_back()?;
    let (dmg_c, painted_c) = grid.flush_into(&mut fb, slot_c)?;
    assert_eq!(painted_c, 0);
    assert!(dmg_c.is_empty());

    // Scroll shifts text upward and marks grid dirty.
    grid.scroll_up_lines(1, Cell::new(' ', fg, bg));
    assert_eq!(grid.cell(2, 0).map(|c| c.ch), Some('A'));
    assert_eq!(grid.cell(4, 0).map(|c| c.ch), Some('B'));
    assert_eq!(grid.dirty_row_count(), 4);
    Ok(())
}

#[test]
fn scene_w2_four_pane_500_keystroke_isolation_and_sealed_badge() -> Result<(), BlitError> {
    let mut palette = C8Palette::new(0xFF0A_0B0Eu32);
    for idx in 1..32u32 {
        let color = 0xFF00_0000 | (idx * 7) << 16 | (idx * 5) << 8 | (idx * 3);
        let _ = palette.push(color);
    }

    for (caps, fg, bg) in [
        (
            PlaneCaps::new(true, true),
            PixelColor::Indexed(15),
            PixelColor::Indexed(0),
        ),
        (
            PlaneCaps::new(false, false),
            PixelColor::Rgb565(pack_rgb565(220, 224, 230)),
            PixelColor::Rgb565(pack_rgb565(10, 11, 14)),
        ),
    ] {
        let width = 800u32;
        let height = 240u32;
        let mut fb = SbcFramebuffer::new(width, height, caps)?;
        let mut scene = SbcScene::new(
            width,
            height,
            WorkspaceKind::IdeFull,
            RiskTier::Medium,
            false,
            fg,
            bg,
        )?;
        assert_eq!(scene.metrics().breakpoint, Breakpoint::Medium as u32);
        assert_eq!(scene.metrics().left_rail_open, 1);
        assert_eq!(scene.safety_badge().sealed, 1);
        assert!(scene.pane(PaneId::Rail).is_some());
        assert!(scene.pane(PaneId::Editor).is_some());
        assert!(scene.pane(PaneId::Diff).is_some());
        assert!(scene.pane(PaneId::Terminal).is_some());

        // Populate initial text in all four panes.
        if let Some(rail) = scene.pane_mut(PaneId::Rail) {
            rail.write_str(0, 0, "RAIL", fg, bg)?;
        }
        if let Some(diff) = scene.pane_mut(PaneId::Diff) {
            diff.write_str(0, 0, "DIFF", fg, bg)?;
        }
        if let Some(term) = scene.pane_mut(PaneId::Terminal) {
            term.write_str(0, 0, "TERM", fg, bg)?;
        }

        // Initial 2-frame double-buffer sync.
        for _ in 0..2 {
            let prev = fb.swap_state().front_slot;
            let back = fb.acquire_back()?;
            let (_, stats) = scene.render_dirty(&mut fb, back, &palette)?;
            assert!(stats.badge_repainted);
            assert_eq!(stats.idle_timers, 0);
            fb.present_back(back)?;
            fb.release_slot(prev)?;
        }

        let bpp = if fb.format() == SbcFormat::C8 { 1 } else { 2 };
        let stride = fb.spec().stride_bytes as usize;
        let rail_bounds = scene.pane(PaneId::Rail).map(|g| {
            (
                g.origin_x() as usize,
                g.origin_y() as usize,
                g.cols() as usize * 8,
                g.rows() as usize * 16,
            )
        });
        let diff_bounds = scene.pane(PaneId::Diff).map(|g| {
            (
                g.origin_x() as usize,
                g.origin_y() as usize,
                g.cols() as usize * 8,
                g.rows() as usize * 16,
            )
        });
        let term_bounds = scene.pane(PaneId::Terminal).map(|g| {
            (
                g.origin_x() as usize,
                g.origin_y() as usize,
                g.cols() as usize * 8,
                g.rows() as usize * 16,
            )
        });
        let snap = |buf: &[u8], bounds: Option<(usize, usize, usize, usize)>| -> Vec<u8> {
            let Some((ox, oy, w, h)) = bounds else {
                return Vec::new();
            };
            let mut out = Vec::with_capacity(w * h * bpp);
            for y in oy..oy + h {
                let s = y * stride + ox * bpp;
                out.extend_from_slice(&buf[s..s + w * bpp]);
            }
            out
        };
        let rail_before = snap(fb.front_bytes(), rail_bounds);
        let diff_before = snap(fb.front_bytes(), diff_bounds);
        let term_before = snap(fb.front_bytes(), term_bounds);

        // 500 keystrokes in Editor only: untouched panes never repaint.
        for k in 0u32..500 {
            if let Some(editor) = scene.pane_mut(PaneId::Editor) {
                let col = k % editor.cols();
                let row = (k / 13) % editor.rows();
                let base_ch = char::from(b'a' + (k % 26) as u8);
                let alt_ch = char::from(b'A' + (k % 26) as u8);
                let next_ch = if editor.cell(col, row).map(|c| c.ch) == Some(base_ch) {
                    alt_ch
                } else {
                    base_ch
                };
                assert!(editor.set_cell(col, row, Cell::new(next_ch, fg, bg))?);
            }
            let prev = fb.swap_state().front_slot;
            let back = fb.acquire_back()?;
            let (_, stats) = scene.render_dirty(&mut fb, back, &palette)?;
            assert_eq!(stats.panes_repainted, 1, "expected 1 pane at frame {k}");
            assert!(!stats.badge_repainted);
            assert_eq!(stats.idle_timers, 0);
            fb.present_back(back)?;
            fb.release_slot(prev)?;
        }

        assert_eq!(snap(fb.front_bytes(), rail_bounds), rail_before);
        assert_eq!(snap(fb.front_bytes(), diff_bounds), diff_before);
        assert_eq!(snap(fb.front_bytes(), term_bounds), term_before);
        assert_eq!(fb.swap_state().busy_write_rejects, 0);

        // Flush one idle sync frame so both swapchain slots carry keystroke 499.
        let prev = fb.swap_state().front_slot;
        let back = fb.acquire_back()?;
        let (_, sync_stats) = scene.render_dirty(&mut fb, back, &palette)?;
        assert_eq!(sync_stats.panes_repainted, 1);
        assert!(!sync_stats.badge_repainted);
        fb.present_back(back)?;
        fb.release_slot(prev)?;

        // Switching to cvd_safe badge triggers sealed header repaint with zero pane repaints.
        let normal_bg = scene.safety_badge().bg_lut_idx;
        scene.set_safety_badge(RiskTier::High, true);
        assert_eq!(scene.safety_badge().sealed, 1);
        assert_ne!(scene.safety_badge().bg_lut_idx, normal_bg);
        let back = fb.acquire_back()?;
        let (_, stats) = scene.render_dirty(&mut fb, back, &palette)?;
        assert!(stats.badge_repainted);
        assert_eq!(stats.panes_repainted, 0);
    }
    Ok(())
}

#[test]
fn scene_compact_breakpoint_collapses_rail_and_folds_breadcrumb() -> Result<(), BlitError> {
    let fg = PixelColor::Indexed(15);
    let bg = PixelColor::Indexed(0);
    let scene = SbcScene::new(
        320,
        160,
        WorkspaceKind::ThreadFirst,
        RiskTier::Low,
        false,
        fg,
        bg,
    )?;
    assert_eq!(scene.metrics().breakpoint, Breakpoint::Compact as u32);
    assert_eq!(scene.metrics().left_rail_open, 0);
    assert_eq!(scene.metrics().fold_breadcrumb, 1);
    assert!(scene.pane(PaneId::Rail).is_none());
    assert!(scene.pane(PaneId::Diff).is_none());
    assert!(scene.pane(PaneId::Editor).is_some());
    assert!(scene.pane(PaneId::Terminal).is_some());
    Ok(())
}

#[test]
fn g13_24_theme_48_state_quantized_rgb565_and_c8_audit() {
    assert_eq!(ALL_THEMES.len(), THEME_COUNT);
    assert_eq!(THEME_COUNT, 24);

    let report = audit_all_quantized_themes();
    assert_eq!(report.states_checked, 48);
    assert!(report.all_under_256_slots);
    assert!(
        report.all_aa_passed,
        "min_fg={} min_cap={}",
        report.min_fg_canvas_ratio, report.min_capsule_ratio
    );
    assert!(report.hc_aaa_passed);
    assert!(report.min_fg_canvas_ratio >= 4.5);
    assert!(report.min_capsule_ratio >= 4.5);
    assert!(report.passed);

    for id in ALL_THEMES {
        let palette = build_theme_palette(id);
        assert!(palette.len() <= MAX_PALETTE_ENTRIES);
        assert_eq!(
            palette.get(BG_CANVAS_SLOT),
            Some(theme_swatches(id).bg_canvas)
        );
        assert!(!id.slug().is_empty());

        for tier in [
            RiskTier::Low,
            RiskTier::Medium,
            RiskTier::High,
            RiskTier::Blocked,
        ] {
            let base = sbc_safety_badge(tier as u32, false);
            let cvd = sbc_safety_badge(tier as u32, true);
            assert_eq!(base.sealed, 1);
            assert_eq!(cvd.sealed, 1);
            assert_ne!(palette.get(base.bg_lut_idx), palette.get(cvd.bg_lut_idx));
        }
    }

    assert!(SbcThemeId::HcDark.is_high_contrast());
    assert!(SbcThemeId::HcLight.is_high_contrast());
    assert!(SbcThemeId::PrangriDark.is_dark());
    assert!(!SbcThemeId::PrangriLight.is_dark());
}

#[test]
fn g13_apca_lc_perceptual_contrast_across_all_48_quantized_states() {
    let bow = apca_lc((0, 0, 0), (255, 255, 255));
    assert!((105.9..=106.2).contains(&bow), "unexpected BoW Lc: {bow}");
    let wob = apca_lc((255, 255, 255), (0, 0, 0));
    assert!((-108.0..=-107.7).contains(&wob), "unexpected WoB Lc: {wob}");
    assert_eq!(apca_lc((128, 128, 128), (128, 128, 128)), 0.0);

    for id in ALL_THEMES {
        let sw = theme_swatches(id);
        let lc = quantized_apca_lc(sw.fg_primary, sw.bg_canvas);
        if id.is_dark() {
            assert!(
                lc <= -APCA_LC_CODE_MIN,
                "{id:?} dark polarity APCA Lc failed: {lc:.2}"
            );
        } else {
            assert!(
                lc >= APCA_LC_CODE_MIN,
                "{id:?} light polarity APCA Lc failed: {lc:.2}"
            );
        }
    }

    let report = audit_all_quantized_themes_apca();
    assert_eq!(report.states_checked, 48);
    assert!(
        report.all_code_passed,
        "min_fg={} min_rec={} min_cap={}",
        report.min_fg_canvas_lc, report.min_fg_recessed_lc, report.min_capsule_lc
    );
    assert!(report.all_hc_passed, "min_hc={}", report.min_hc_lc);
    assert!(report.passed);
    assert!(report.min_fg_canvas_lc >= APCA_LC_CODE_MIN);
    assert!(report.min_fg_recessed_lc >= APCA_LC_CODE_MIN);
    assert!(report.min_capsule_lc >= APCA_LC_CODE_MIN);
    assert!(report.min_hc_lc >= APCA_LC_HC_MIN);
}

#[test]
fn headless_display_1000_frame_ping_pong_and_w1_to_w4_workloads() -> Result<(), BlitError> {
    let report = run_sbc_workloads()?;
    assert!(report.all_passed, "expected SBC W1-W4 pass: {report:?}");
    assert_eq!(report.w1_idle_timers, 0);
    assert_eq!(report.w2_keystrokes, 500);
    assert_eq!(report.w2_editor_repaints, 500);
    assert_eq!(report.w2_untouched_pane_repaints, 0);
    assert_eq!(report.w3_pty_lines, 10_000);
    assert!(report.w4_frames_presented >= 1_000);
    assert_eq!(report.w4_morph_cycles, 50);
    assert_eq!(report.w4_busy_write_rejects, 0);
    assert!(report.theme_audit.passed);

    let mut display = HeadlessDisplay::new(320, 240, PlaneCaps::new(false, false))?;
    assert_eq!(display.format(), SbcFormat::Rgb565);
    assert_eq!(display.spec().width, 320);
    let palette = build_theme_palette(SbcThemeId::SharbhDark);
    let mut scene = SbcScene::new(
        320,
        240,
        WorkspaceKind::IdeFull,
        RiskTier::High,
        true,
        PixelColor::Rgb565(pack_rgb565(240, 240, 240)),
        PixelColor::Rgb565(pack_rgb565(12, 16, 24)),
    )?;
    let (damage, stats) = display.render_and_present(&mut scene, &palette)?;
    assert!(!damage.is_empty());
    assert_eq!(stats.idle_timers, 0);
    assert_eq!(display.presented_frames(), 1);
    assert_eq!(display.swap_state().busy_write_rejects, 0);
    Ok(())
}

#[test]
fn g14_misery_floor_budget_fail_closed() {
    let target = G14BudgetSample {
        width: 1280,
        height: 720,
        idle_rss_bytes: TARGET_SBC_PROBE_RSS_BYTES,
        dormant_cpu_millipct: TARGET_SBC_DORMANT_CPU_MILLIPCT,
        idle_timers: 0,
        busy_write_rejects: 0,
    };
    let ok = evaluate_g14_budget(&target);
    assert!(ok.passed);
    assert!(ok.within_probe_rss_target);
    assert!(ok.within_dormant_cpu_target);
    assert!(ok.within_1080p_cap);
    assert!(!ok.stop_loss_triggered);

    let stop_loss_edge = G14BudgetSample {
        idle_rss_bytes: MAX_SBC_IDLE_RSS_BYTES,
        dormant_cpu_millipct: MAX_SBC_STOP_LOSS_CPU_MILLIPCT,
        ..target
    };
    let edge = evaluate_g14_budget(&stop_loss_edge);
    assert!(edge.passed);
    assert!(!edge.within_probe_rss_target);
    assert!(!edge.within_dormant_cpu_target);
    assert!(!edge.stop_loss_triggered);

    let bad_rss = G14BudgetSample {
        idle_rss_bytes: MAX_SBC_IDLE_RSS_BYTES + 1,
        ..target
    };
    assert!(!evaluate_g14_budget(&bad_rss).passed);
    assert!(evaluate_g14_budget(&bad_rss).stop_loss_triggered);

    let bad_cpu = G14BudgetSample {
        dormant_cpu_millipct: MAX_SBC_STOP_LOSS_CPU_MILLIPCT + 1,
        ..target
    };
    assert!(!evaluate_g14_budget(&bad_cpu).passed);
    assert!(evaluate_g14_budget(&bad_cpu).stop_loss_triggered);

    let bad_timer = G14BudgetSample {
        idle_timers: 1,
        ..target
    };
    assert!(!evaluate_g14_budget(&bad_timer).passed);

    let bad_swap = G14BudgetSample {
        busy_write_rejects: 1,
        ..target
    };
    assert!(!evaluate_g14_budget(&bad_swap).passed);

    let bad_dim = G14BudgetSample {
        width: 3840,
        height: 2160,
        ..target
    };
    assert!(!evaluate_g14_budget(&bad_dim).passed);
    assert!(!evaluate_g14_budget(&bad_dim).within_1080p_cap);
}

#[test]
fn input_sanitize_rejects_bracketed_paste_osc_csi_and_oversized_payloads() {
    assert_eq!(
        sanitize_paste_bytes(b"hello\r\nworld\rline\t3"),
        Ok("hello\nworld\nline\t3".to_owned())
    );
    assert_eq!(
        sanitize_paste_bytes(b"bad\x1b[200~inject"),
        Err(InputError::BracketedPasteEscape)
    );
    assert_eq!(
        sanitize_paste_bytes(b"bad\x1b[201~inject"),
        Err(InputError::BracketedPasteEscape)
    );
    assert_eq!(
        sanitize_paste_bytes(b"bad\x1b]52;c;evil\x07"),
        Err(InputError::ControlInjection)
    );
    assert_eq!(
        sanitize_paste_bytes(b"bad\x1b[31mred"),
        Err(InputError::ControlInjection)
    );
    assert_eq!(
        sanitize_paste_bytes(b"bad\x7fdel"),
        Err(InputError::ControlInjection)
    );
    assert_eq!(
        sanitize_paste_bytes(b"bad\x00nul"),
        Err(InputError::ControlInjection)
    );
    assert_eq!(
        sanitize_paste_bytes(&[0xFF, 0xFE]),
        Err(InputError::InvalidUtf8)
    );
    let oversized = vec![b'a'; MAX_INPUT_BYTES + 1];
    assert_eq!(
        sanitize_paste_bytes(&oversized),
        Err(InputError::OversizedPayload {
            len: MAX_INPUT_BYTES + 1,
            max: MAX_INPUT_BYTES,
        })
    );
}

#[test]
fn ansi_key_decoder_and_focus_ring_scc_reachability_across_breakpoints() -> Result<(), BlitError> {
    let stream =
        b"a\x1b[A\x1b[B\x1b[C\x1b[D\x1b[H\x1b[F\x1b[5~\x1b[6~\x1b[Z\r\n\t\x7f\x03\x1b[999~Z\x1b";
    let keys = decode_ansi_keys(stream);
    assert_eq!(
        keys,
        vec![
            KeyEvent::Char('a'),
            KeyEvent::Up,
            KeyEvent::Down,
            KeyEvent::Right,
            KeyEvent::Left,
            KeyEvent::Home,
            KeyEvent::End,
            KeyEvent::PageUp,
            KeyEvent::PageDown,
            KeyEvent::BackTab,
            KeyEvent::Enter,
            KeyEvent::Tab,
            KeyEvent::Backspace,
            KeyEvent::Ctrl(b'c'),
            KeyEvent::Char('Z'),
            KeyEvent::Escape,
        ]
    );
    // Truncated escape sequence fails closed without panicking.
    assert!(decode_ansi_keys(b"\x1b[").is_empty());

    for (w, h, expected_len) in [(320, 160, 2), (640, 240, 2), (800, 240, 4), (1280, 720, 4)] {
        let scene = SbcScene::new(
            w,
            h,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
            PixelColor::Indexed(15),
            PixelColor::Indexed(0),
        )?;
        let ring = FocusRing::from_scene(&scene);
        assert_eq!(ring.panes().len(), expected_len);
        assert!(ring.verify_strongly_connected());
    }
    Ok(())
}

#[test]
fn strangler_seam_host_tickless_0hz_idle_theme_swap_and_ppm_golden_digest()
-> Result<(), SbcHostError> {
    for caps in [PlaneCaps::new(true, true), PlaneCaps::new(false, false)] {
        let width = 320u32;
        let height = 160u32;
        let mut host_a = SbcHost::new(
            width,
            height,
            caps,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )?;
        let mut host_b = SbcHost::new(
            width,
            height,
            caps,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )?;
        let vm = SbcViewModel::sample_ide(SbcThemeId::PrangriDark, false);
        assert!(host_a.apply_view_model(&vm)?);
        assert!(host_b.apply_view_model(&vm)?);

        assert_eq!(host_a.flush_to_idle()?, 2);
        assert_eq!(host_b.flush_to_idle()?, 2);
        assert_eq!(host_a.pending_sync_frames(), 0);
        // Strictly 0 Hz tickless idle once both ping-pong slots are synchronized.
        assert!(host_a.render_if_dirty()?.is_none());

        let ppm_a = host_a.encode_front_ppm();
        let header = format!("P6\n{width} {height}\n255\n");
        assert!(ppm_a.starts_with(header.as_bytes()));
        assert_eq!(ppm_a.len(), header.len() + (width * height * 3) as usize);

        let digest_a = host_a.front_fnv1a64();
        let digest_b = host_b.front_fnv1a64();
        assert_eq!(digest_a, digest_b);

        // Hostile paste fails closed without modifying pending sync state.
        assert!(matches!(
            host_a.dispatch(SbcIntent::Paste(b"\x1b[201~evil".to_vec())),
            Err(SbcHostError::Input(InputError::BracketedPasteEscape))
        ));
        assert_eq!(host_a.pending_sync_frames(), 0);

        // Theme swap and risk-tier swap mutate the deterministic frame digest.
        assert!(host_a.dispatch(SbcIntent::SetTheme(SbcThemeId::SharbhLight))?);
        assert_eq!(host_a.flush_to_idle()?, 2);
        let digest_light = host_a.front_fnv1a64();
        assert_ne!(digest_light, digest_a);

        assert!(host_a.dispatch(SbcIntent::SetRiskTier(RiskTier::Blocked))?);
        assert_eq!(host_a.flush_to_idle()?, 2);
        let digest_blocked = host_a.front_fnv1a64();
        assert_ne!(digest_blocked, digest_light);

        // Morph and resize keep the host valid and tickless after flush.
        assert!(host_a.dispatch(SbcIntent::MorphWorkspace(WorkspaceKind::ThreadFirst))?);
        assert_eq!(host_a.flush_to_idle()?, 2);
        assert!(host_a.dispatch(SbcIntent::Resize {
            width: 640,
            height: 240,
        })?);
        assert_eq!(host_a.flush_to_idle()?, 2);
        assert!(host_a.render_if_dirty()?.is_none());
    }

    assert_eq!(
        SbcThemeId::from_slug("prangri-dark"),
        Some(SbcThemeId::PrangriDark)
    );
    assert_eq!(SbcThemeId::from_slug("nonexistent"), None);
    Ok(())
}

#[test]
fn srx_sbc_cli_subcommands_exit_zero_and_emit_valid_ppm() -> Result<(), std::io::Error> {
    let bin = env!("CARGO_BIN_EXE_srx-sbc");

    let audit = Command::new(bin)
        .args(["audit-themes", "--json"])
        .output()?;
    assert!(audit.status.success(), "audit-themes failed: {audit:?}");
    let audit_out = String::from_utf8_lossy(&audit.stdout);
    assert!(audit_out.contains("\"states_checked\":48"));
    assert!(audit_out.contains("\"passed\":true"));

    let wl = Command::new(bin).args(["workloads", "--json"]).output()?;
    assert!(wl.status.success(), "workloads failed: {wl:?}");
    let wl_out = String::from_utf8_lossy(&wl.stdout);
    assert!(wl_out.contains("\"w2_editor_repaints\":500"));
    assert!(wl_out.contains("\"all_passed\":true"));

    let g14 = Command::new(bin)
        .args([
            "g14-check",
            "--width",
            "1280",
            "--height",
            "720",
            "--rss-bytes",
            "20971520",
            "--cpu-millipct",
            "250",
            "--json",
        ])
        .output()?;
    assert!(g14.status.success(), "g14-check failed: {g14:?}");
    let g14_out = String::from_utf8_lossy(&g14.stdout);
    assert!(g14_out.contains("\"passed\":true"));

    let out_path = std::env::temp_dir().join(format!(
        "srx_sbc_cli_test_{}_{}.ppm",
        std::process::id(),
        320
    ));
    let out_str = out_path.to_string_lossy().into_owned();
    let render = Command::new(bin)
        .args([
            "render-ppm",
            "--out",
            &out_str,
            "--width",
            "320",
            "--height",
            "160",
            "--theme",
            "prangri-dark",
        ])
        .output()?;
    assert!(render.status.success(), "render-ppm failed: {render:?}");
    let render_out = String::from_utf8_lossy(&render.stdout);
    assert!(render_out.contains("OK ppm="));
    assert!(render_out.contains("fnv1a64=0x"));

    let bytes = fs::read(&out_path)?;
    let _ = fs::remove_file(&out_path);
    let expected_header = b"P6\n320 160\n255\n";
    assert!(bytes.starts_with(expected_header));
    assert_eq!(bytes.len(), expected_header.len() + 320 * 160 * 3);
    Ok(())
}

#[test]
fn srx_sbc_cli_rejects_duplicates_trailing_help_hostile_tokens_and_symlink_ancestors()
-> std::io::Result<()> {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_srx-sbc");
    for argv in [
        vec!["--help", "--extra"],
        vec!["--version", "--extra"],
        vec!["audit-themes", "--json", "--json"],
        vec!["workloads", "--json", "--json"],
        vec!["render-ppm", "--out", ""],
        vec!["render-ppm", "--out", "   "],
        vec!["render-ppm", "--out", "CON.ppm"],
        vec!["render-ppm", "--out", "a.ppm", "--width", "+320"],
        vec!["render-ppm", "--out", "a.ppm", "--out", "b.ppm"],
    ] {
        let out = Command::new(bin).args(&argv).output()?;
        assert!(
            !out.status.success(),
            "expected non-zero exit for args {argv:?}"
        );
    }

    let hostile = format!("bad\x1b[31m\u{202E}\u{0600}\u{E0041}{}", "x".repeat(8_192));
    for argv in [
        vec![hostile.clone()],
        vec![
            "render-ppm".to_owned(),
            "--out".to_owned(),
            "out.ppm".to_owned(),
            "--theme".to_owned(),
            hostile,
        ],
    ] {
        let out = Command::new(bin).args(&argv).output()?;
        assert!(
            !out.status.success(),
            "expected non-zero exit for hostile argv"
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.len() < 256,
            "unbounded stderr ({} bytes): {stderr}",
            stderr.len()
        );
        for forbidden in ['\x1b', '\u{202E}', '\u{0600}', '\u{E0041}'] {
            assert!(
                !stderr.contains(forbidden),
                "forbidden U+{:04X} leaked into stderr: {stderr:?}",
                forbidden as u32
            );
        }
    }

    #[cfg(unix)]
    {
        use std::fs;
        use std::time::{SystemTime, UNIX_EPOCH};

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("pn-sbc-m27-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir)?;
        let real_dir = dir.join("real_dir");
        fs::create_dir_all(&real_dir)?;
        let evil_link = dir.join("evil_link");
        std::os::unix::fs::symlink(&real_dir, &evil_link)?;
        let through_link = evil_link.join("nested").join("frame.ppm");
        let out = Command::new(bin)
            .args([
                "render-ppm",
                "--out",
                &through_link.to_string_lossy(),
                "--width",
                "64",
                "--height",
                "64",
            ])
            .output()?;
        assert!(
            !out.status.success(),
            "expected symlink-ancestor write rejected"
        );
        assert!(
            !real_dir.join("nested").exists(),
            "symlink target must not gain nested directory"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    Ok(())
}
