//! Live Rust-vs-Shulni dual-run differential parity tests across all nine Wave 2 modules.
//!
//! Runs only when `--features link-wave2` compiles and statically links `libprangri_wave2.a`
//! emitted by `srx-sn` from `wave2/*/*.sn`.

#![cfg(feature = "link-wave2")]
#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use pn_core::{
    A11yCoalescer, A11yRole, DEVICE_LOST_BURST_LIMIT, DEVICE_LOST_RATE_LIMIT_MS, DisplayOp,
    GpuBackend, NormalizedTileGrid, OverlayDispatcher, OverlayEntry, OverlayLayer, Rect,
    RenderBand, RingTelemetrySink, SrxDisplayList, TileSlot, UiTelemetryEvent, UiTelemetrySink,
    WebGpuFallbackReason, WebRenderBackend, oled_shift_px,
};
use pn_diff::{PixelDiffConfig, diff_surfaces};
use pn_ffi::wave2;
use pn_ffi::{
    SrxBrowserCapsPod, SrxDirtyRowSpan, SrxInsetsPod, SrxKeyChordPod, SrxPackedViewportHeaderPod,
    SrxPlaneCaps, SrxRectPod, SrxWebBundleMetricsPod,
};
use pn_layout::{
    ByteOffset, FlexDirection, HeightIndex, LineRenderPath, classify_line, display_cell_width,
    split_pane_rects, wrap_line_cells,
};
use pn_platform::{
    ClipboardPayload, GpuRecoveryController, HostCapabilities, KeyAction, KeyChord, KeyContext,
    KeybindingResolver, MAX_CLIPBOARD_TEXT_BYTES, PACKED_VIEWPORT_MAGIC, PACKED_VIEWPORT_VERSION,
    UI_STATE_SCHEMA_VERSION, UiStateRecord, decode_ui_state_json, encode_ui_state_json,
    quarantine_clipboard, viewport_fnv1a64,
};
use pn_render::{FramePacer, PacingMode, RgbaSurface, WebGpuFailoverMachine};
use pn_sbc::{KeyEvent, PaneId, PlaneCaps, RiskTier, WorkspaceKind, abi as sbc_abi, pack_rgb565};
use pn_seam::{FrameArena, IntentQueue, MAX_INTENT_QUEUE, PaneEpochArena, UiIntent};
use pn_web::{
    BrowserCapabilities, CameraGuard, CaretOverlayRect, WebBundleMetrics, WebDomBridge,
    WebErrorCode, check_tv_soak_slope, check_w5_bundle_budget, validate_origin_isolation,
    validate_pairing_ticket, validate_relay_dial,
};
use pn_widgets::{
    DiffLine, DiffLineKind, PaletteItem, TileWallboardWidget, UnifiedDiffWidget, VirtualViewport,
    fuzzy_score, risk_tier_tag,
};

#[test]
fn dual_run_sbc_matches_pn_sbc() {
    // 32,768-color RGB565 packing sweep
    for r in (0u16..=255).step_by(8) {
        for g in (0u16..=255).step_by(8) {
            for b in (0u16..=255).step_by(8) {
                let ru = r as u8;
                let gu = g as u8;
                let bu = b as u8;
                assert_eq!(wave2::sbc_pack_rgb565(ru, gu, bu), pack_rgb565(ru, gu, bu));
                assert_eq!(
                    wave2::sbc_pack_rgb565(ru, gu, bu),
                    sbc_abi::sbc_pack_rgb565(ru, gu, bu)
                );
            }
        }
    }

    // Format and swapchain specs
    for (has_c8, has_gamma) in [(false, false), (true, false), (false, true), (true, true)] {
        let sn_caps = SrxPlaneCaps {
            has_c8: u8::from(has_c8),
            has_gamma_lut: u8::from(has_gamma),
            reserved: 0,
        };
        let rs_caps = PlaneCaps::new(has_c8, has_gamma);
        assert_eq!(
            wave2::sbc_select_format(sn_caps),
            sbc_abi::sbc_select_format(rs_caps)
        );
        for (w, h) in [(320, 240), (800, 480), (1280, 720), (1920, 1080)] {
            let sn = wave2::sbc_compute_swapchain(w, h, sn_caps);
            let rs = sbc_abi::sbc_compute_swapchain(w, h, rs_caps);
            assert_eq!(sn.width, rs.width);
            assert_eq!(sn.height, rs.height);
            assert_eq!(sn.format, rs.format);
            assert_eq!(sn.stride_bytes, rs.stride_bytes);
            assert_eq!(sn.buffer_bytes, rs.buffer_bytes);
            assert_eq!(sn.double_buffer_bytes, rs.double_buffer_bytes);
            assert_eq!(
                wave2::sbc_blitter_within_1080p_cap(w, h),
                sbc_abi::sbc_blitter_within_1080p_cap(w, h)
            );
        }
    }

    // Breakpoint and layout metrics sweep
    for w in (0u32..=4096).step_by(17) {
        let sn_bp = wave2::sbc_breakpoint_from_width(w);
        let rs_bp = sbc_abi::sbc_breakpoint_from_width(w);
        assert_eq!(sn_bp, rs_bp);
        assert_eq!(
            wave2::sbc_min_touch_target_pt(sn_bp),
            sbc_abi::sbc_min_touch_target_pt(rs_bp)
        );
        let sn_m = wave2::sbc_layout_metrics(w);
        let rs_m = sbc_abi::sbc_layout_metrics(w);
        assert_eq!(sn_m.breakpoint, rs_m.breakpoint);
        assert_eq!(sn_m.min_touch_pt, rs_m.min_touch_pt);
        assert_eq!(sn_m.left_rail_open, rs_m.left_rail_open);
        assert_eq!(sn_m.fold_breadcrumb, rs_m.fold_breadcrumb);
    }

    // Pane visibility, safety badges, budgets, and double-buffer swap state machine
    for mode in 0u32..=1 {
        for pane in 0u32..=3 {
            assert_eq!(
                wave2::sbc_pane_visible(mode, pane),
                sbc_abi::sbc_pane_visible(mode, pane)
            );
        }
    }
    for tier in 0u32..=3 {
        for cvd in [false, true] {
            let sn_b = wave2::sbc_safety_badge(tier, cvd);
            let rs_b = sbc_abi::sbc_safety_badge(tier, cvd);
            assert_eq!(sn_b.risk_tier, rs_b.risk_tier);
            assert_eq!(sn_b.bg_lut_idx, rs_b.bg_lut_idx);
            assert_eq!(sn_b.fg_lut_idx, rs_b.fg_lut_idx);
            assert_eq!(sn_b.border_lut_idx, rs_b.border_lut_idx);
            assert_eq!(sn_b.sealed, rs_b.sealed);
        }
    }
    assert_eq!(
        wave2::sbc_frame_budget_us(true),
        sbc_abi::sbc_frame_budget_us(true)
    );
    assert_eq!(
        wave2::sbc_frame_budget_us(false),
        sbc_abi::sbc_frame_budget_us(false)
    );
    assert_eq!(
        wave2::sbc_idle_timer_count(),
        sbc_abi::sbc_idle_timer_count()
    );
    for prefer_sbc in [false, true] {
        assert_eq!(
            wave2::sbc_select_gui_backend(prefer_sbc),
            sbc_abi::sbc_select_gui_backend(prefer_sbc)
        );
    }

    let sn_span = wave2::sbc_coalesce_row_span(
        SrxDirtyRowSpan {
            x0: 0,
            x1: 0,
            dirty: 0,
            pad0: 0,
            pad1: 0,
        },
        4,
        10,
        8,
        320,
    );
    let rs_span = sbc_abi::sbc_coalesce_row_span(
        sbc_abi::DirtyRowSpan {
            x0: 0,
            x1: 0,
            dirty: 0,
            pad0: 0,
            pad1: 0,
        },
        4,
        10,
        8,
        320,
    );
    assert_eq!(
        (sn_span.x0, sn_span.x1, sn_span.dirty),
        (rs_span.x0, rs_span.x1, rs_span.dirty)
    );
    let sn_rect = wave2::sbc_flush_row_rect(sn_span, 3, 16);
    let rs_rect = sbc_abi::sbc_flush_row_rect(rs_span, 3, 16);
    assert_eq!(
        (sn_rect.x, sn_rect.y, sn_rect.width, sn_rect.height),
        (rs_rect.x, rs_rect.y, rs_rect.width, rs_rect.height)
    );

    let mut sn_sw = wave2::sbc_swap_init();
    let mut rs_sw = sbc_abi::sbc_swap_init();
    let sn_back = wave2::sbc_swap_acquire_back(sn_sw);
    let rs_back = sbc_abi::sbc_swap_acquire_back(rs_sw);
    assert_eq!(sn_back, rs_back);
    assert_eq!(
        wave2::sbc_swap_can_write_slot(sn_sw, sn_back),
        sbc_abi::sbc_swap_can_write_slot(rs_sw, rs_back)
    );
    sn_sw = wave2::sbc_swap_present(sn_sw, sn_back);
    rs_sw = sbc_abi::sbc_swap_present(rs_sw, rs_back);
    assert_eq!(sn_sw.front_slot, rs_sw.front_slot);
    assert_eq!(sn_sw.frames_presented, rs_sw.frames_presented);
    sn_sw = wave2::sbc_swap_release(sn_sw, 0);
    rs_sw = sbc_abi::sbc_swap_release(rs_sw, 0);
    assert_eq!(sn_sw.slot0_busy, rs_sw.slot0_busy);
    assert_eq!(sn_sw.slot1_busy, rs_sw.slot1_busy);
}

#[test]
fn dual_run_runtime_matches_pn_core_and_pn_render() {
    // 64-tick OLED shift across 3 panel resolutions
    for (w, h) in [(1920, 1080), (3840, 2160), (320, 240)] {
        for tick in 0u64..64 {
            let sn = wave2::tv_oled_shift(tick, w, h);
            let rs = oled_shift_px(tick, w, h);
            assert_eq!((sn.dx, sn.dy), rs);
        }
    }

    // Frame pacer intervals and frame simulation
    let modes = [
        (0u32, PacingMode::Interactive120Hz, 8_333u64),
        (1u32, PacingMode::Stream15Hz, 66_667u64),
        (2u32, PacingMode::TvWallboard2Hz, 500_000u64),
        (3u32, PacingMode::Dormant0Hz, 0u64),
    ];
    for (mode_id, rs_mode, expected_interval) in modes {
        assert_eq!(wave2::pacer_min_interval_us(mode_id), expected_interval);
        let mut sn_p = wave2::pacer_init(mode_id);
        let mut rs_p = FramePacer::new(rs_mode);
        let rs_interval = rs_p.interval_us().unwrap_or(0);
        assert_eq!(wave2::pacer_min_interval_us(mode_id), rs_interval);
        assert_eq!(sn_p.idle_timers, rs_p.idle_timers());

        let mut rs_frames = 0u64;
        for step in 0u32..40 {
            let now_us = u64::from(step) * 5_000;
            sn_p = wave2::pacer_mark_dirty(sn_p);
            let sn_go = wave2::pacer_should_render(sn_p, now_us);
            let rs_go = rs_p.next_deadline_us(now_us, true) == Some(now_us);
            assert_eq!(sn_go, rs_go);
            if sn_go {
                sn_p = wave2::pacer_record_present(sn_p, now_us);
                rs_p.record_present(now_us);
                rs_frames += 1;
            }
        }
        assert_eq!(sn_p.frames_presented, rs_frames);
        assert_eq!(wave2::pacer_simulate_frames(mode_id, 40, 5_000), rs_frames);
    }

    // WebGPU failover state machine
    let mut sink = RingTelemetrySink::new(64 * 1024);
    let mut rs_fo = WebGpuFailoverMachine::new();
    let mut sn_fo = wave2::failover_init();
    rs_fo.on_no_navigator_gpu(0, &mut sink);
    sn_fo = wave2::failover_on_no_gpu(sn_fo);
    assert_eq!(rs_fo.backend(), WebRenderBackend::Canvas2dFallback);
    assert_eq!(sn_fo.backend, 1);
    assert_eq!(sn_fo.reason, 1);
    assert_eq!(
        rs_fo.fallback_reason(),
        Some(WebGpuFallbackReason::NoNavigatorGpu)
    );

    let mut rs_fo2 = WebGpuFailoverMachine::new();
    let mut sn_fo2 = wave2::failover_init();
    rs_fo2.on_device_lost(100, 120, &mut sink);
    sn_fo2 = wave2::failover_on_device_lost(sn_fo2, 120);
    assert_eq!(sn_fo2.losses, rs_fo2.losses());
    assert_eq!(sn_fo2.backend, 0);
    rs_fo2.on_device_lost(200, 150, &mut sink);
    sn_fo2 = wave2::failover_on_device_lost(sn_fo2, 150);
    assert_eq!(rs_fo2.backend(), WebRenderBackend::Canvas2dFallback);
    assert_eq!(sn_fo2.losses, rs_fo2.losses());
    assert_eq!(sn_fo2.backend, 1);
    assert_eq!(sn_fo2.reason, 3);
    assert_eq!(sn_fo2.session_intact != 0, rs_fo2.session_intact());

    // A11yCoalescer streaming rate limit
    let mut rs_a11y = A11yCoalescer::default();
    let mut sn_a11y = wave2::a11y_init();
    let c1 = rs_a11y.push_stream_update(
        1,
        A11yRole::Terminal,
        "pty".to_owned(),
        "tok1".to_owned(),
        10,
    );
    sn_a11y = wave2::a11y_push_stream(sn_a11y, 10);
    assert_eq!(c1.is_some(), sn_a11y.flushed_commits == 1);
    let c2 = rs_a11y.push_stream_update(
        2,
        A11yRole::Terminal,
        "pty".to_owned(),
        "tok2".to_owned(),
        20,
    );
    sn_a11y = wave2::a11y_push_stream(sn_a11y, 20);
    assert_eq!(c2.is_some(), sn_a11y.flushed_commits == 2);
    assert_eq!(sn_a11y.has_pending, 1);
    let c3 = rs_a11y.poll_stream(90);
    sn_a11y = wave2::a11y_poll_stream(sn_a11y, 90);
    assert_eq!(c3.is_some(), sn_a11y.flushed_commits == 2);
    assert_eq!(
        wave2::a11y_check_buffer_rev(5, 5),
        A11yCoalescer::check_buffer_rev(5, 5)
    );
    assert_eq!(
        wave2::a11y_check_buffer_rev(5, 6),
        A11yCoalescer::check_buffer_rev(5, 6)
    );

    // GPU recovery controller (3 resets in 60s -> software fallback)
    let caps = HostCapabilities {
        has_display: true,
        has_tty: true,
        software_fallback_ok: true,
        is_windows: false,
    };
    let mut rs_rec = GpuRecoveryController::new("dual-rec", GpuBackend::Metal);
    let mut sn_rec = wave2::recovery_init();
    for t in [1_000u64, 5_000, 10_000] {
        let _ = rs_rec.on_device_lost(t, caps, &mut sink);
        sn_rec = wave2::recovery_on_device_lost(sn_rec, t);
    }
    assert_eq!(
        sn_rec.resets_in_window as usize,
        rs_rec.recent_reset_count()
    );
    assert_eq!(sn_rec.software_fallback, 1);
    assert_eq!(rs_rec.active_backend(), GpuBackend::VulkanLavapipe);

    // Overlay occlusion and global shortcut guard
    let mut ov = OverlayDispatcher::default();
    assert!(!ov.is_webview_occluded());
    assert!(!wave2::overlay_is_webview_occluded(false, false));
    assert!(
        ov.push(OverlayEntry {
            id: 1,
            layer: OverlayLayer::EmbeddedWebView,
            title: "web".to_owned(),
            bounds: Rect::new(0, 0, 100, 100),
            traps_focus: false,
        })
        .is_ok()
    );
    assert!(
        ov.push(OverlayEntry {
            id: 2,
            layer: OverlayLayer::SafetyModal,
            title: "confirm".to_owned(),
            bounds: Rect::new(0, 0, 100, 100),
            traps_focus: true,
        })
        .is_ok()
    );
    assert!(ov.is_webview_occluded());
    assert!(wave2::overlay_is_webview_occluded(true, true));
    assert!(wave2::overlay_blocks_global_shortcut(true));
    assert!(!wave2::overlay_blocks_global_shortcut(false));
}

#[test]
fn dual_run_layout_matches_pn_layout() {
    let a = Rect::new(-10, 20, 200, 100);
    let b = Rect::new(50, 40, 250, 150);
    let sa = wave2::rect_make(a.x, a.y, a.width, a.height);
    let sb = wave2::rect_make(b.x, b.y, b.width, b.height);

    let ax1 = i64::from(a.x).saturating_add(i64::from(a.width));
    let ay1 = i64::from(a.y).saturating_add(i64::from(a.height));
    let bx1 = i64::from(b.x).saturating_add(i64::from(b.width));
    let by1 = i64::from(b.y).saturating_add(i64::from(b.height));
    let rs_intersects = i64::from(a.x) < bx1
        && i64::from(b.x) < ax1
        && i64::from(a.y) < by1
        && i64::from(b.y) < ay1;
    assert_eq!(wave2::rect_intersects(sa, sb), rs_intersects);

    let ix0 = a.x.max(b.x);
    let iy0 = a.y.max(b.y);
    let ix1 = ax1.min(bx1);
    let iy1 = ay1.min(by1);
    let rs_clip = if ix1 > i64::from(ix0) && iy1 > i64::from(iy0) {
        Rect::new(
            ix0,
            iy0,
            (ix1 - i64::from(ix0)) as u32,
            (iy1 - i64::from(iy0)) as u32,
        )
    } else {
        Rect::new(0, 0, 0, 0)
    };
    let sn_clip = wave2::rect_clip_intersect(sa, sb);
    assert_eq!(
        (sn_clip.x, sn_clip.y, sn_clip.width, sn_clip.height),
        (rs_clip.x, rs_clip.y, rs_clip.width, rs_clip.height)
    );

    for px in [-15, -10, 0, 189, 190] {
        for py in [15, 20, 70, 119, 120] {
            let rs_in = i64::from(px) >= i64::from(a.x)
                && i64::from(px) < ax1
                && i64::from(py) >= i64::from(a.y)
                && i64::from(py) < ay1;
            assert_eq!(wave2::rect_contains_point(sa, px, py), rs_in);
        }
    }

    let sn_ins = wave2::rect_inset(
        sa,
        SrxInsetsPod {
            top: 8,
            right: 12,
            bottom: 16,
            left: 4,
        },
    );
    assert_eq!(
        (sn_ins.x, sn_ins.y, sn_ins.width, sn_ins.height),
        (-6, 28, 184, 76)
    );

    // Split parity against split_pane_rects (including extents past i32::MAX)
    let split_cases = [
        (
            Rect::new(10, 20, 640, 480),
            FlexDirection::Row,
            0u32,
            [0.3f32, 0.7],
            30u32,
            70u32,
            8u32,
        ),
        (
            Rect::new(10, 20, 640, 480),
            FlexDirection::Column,
            1u32,
            [0.3f32, 0.7],
            30u32,
            70u32,
            8u32,
        ),
        (
            Rect::new(0, 0, u32::MAX, 100),
            FlexDirection::Row,
            0u32,
            [0.5f32, 0.5],
            50u32,
            50u32,
            0u32,
        ),
        (
            Rect::new(i32::MAX - 10, 0, 100, 100),
            FlexDirection::Row,
            0u32,
            [0.5f32, 0.5],
            50u32,
            50u32,
            0u32,
        ),
        (
            Rect::new(-1_000_000_000, 0, u32::MAX, 100),
            FlexDirection::Row,
            0u32,
            [0.75f32, 0.25],
            75u32,
            25u32,
            0u32,
        ),
        (
            Rect::new(0, i32::MAX - 10, u32::MAX, 100),
            FlexDirection::Column,
            1u32,
            [0.5f32, 0.5],
            50u32,
            50u32,
            0u32,
        ),
    ];
    for (container, dir, axis, fw, w1, w2, gap) in split_cases {
        let sn_c = SrxRectPod {
            x: container.x,
            y: container.y,
            width: container.width,
            height: container.height,
        };
        let rs_splits = split_pane_rects(container, dir, &fw, gap);
        let sn_splits = wave2::split_rect_2(sn_c, axis, w1, w2, gap);
        if let (Some(r0), Some(r1)) = (rs_splits.first(), rs_splits.get(1)) {
            assert_eq!(
                (
                    sn_splits.first.x,
                    sn_splits.first.y,
                    sn_splits.first.width,
                    sn_splits.first.height
                ),
                (r0.x, r0.y, r0.width, r0.height)
            );
            assert_eq!(
                (
                    sn_splits.second.x,
                    sn_splits.second.y,
                    sn_splits.second.width,
                    sn_splits.second.height
                ),
                (r1.x, r1.y, r1.width, r1.height)
            );
        } else {
            panic!("split_pane_rects returned fewer than two rects");
        }
    }

    // TV safe 5% overscan inset
    let vp = Rect::new(0, 0, 1920, 1080);
    let rs_safe = TileWallboardWidget::safe_inset_rect(vp);
    let sn_safe = wave2::tv_safe_inset_rect(SrxRectPod {
        x: vp.x,
        y: vp.y,
        width: vp.width,
        height: vp.height,
    });
    assert_eq!(
        (sn_safe.x, sn_safe.y, sn_safe.width, sn_safe.height),
        (rs_safe.x, rs_safe.y, rs_safe.width, rs_safe.height)
    );
}

#[test]
fn dual_run_seam_matches_pn_seam() {
    // IntentQueue 256-cap saturation + re-entrant drain rejection
    let mut rs_q = IntentQueue::new();
    let mut sn_q = wave2::intent_queue_init();
    for _ in 0..MAX_INTENT_QUEUE {
        assert!(rs_q.push(UiIntent::FocusPane(PaneId::Editor)).is_ok());
        let res = wave2::intent_queue_push(sn_q);
        assert_eq!(res.status, 0);
        sn_q = res.state;
    }
    assert!(rs_q.push(UiIntent::FocusPane(PaneId::Editor)).is_err());
    let overflow = wave2::intent_queue_push(sn_q);
    assert_eq!(overflow.status, 1);
    assert_eq!(overflow.state.rejected_full, 1);
    sn_q = overflow.state;

    let drain = wave2::intent_queue_begin_drain(sn_q);
    assert_eq!(drain.status, 0);
    let reentrant = wave2::intent_queue_begin_drain(drain.state);
    assert_eq!(reentrant.status, 2);
    assert_eq!(reentrant.state.rejected_reentrant, 1);
    let finished = wave2::intent_queue_finish_drain(reentrant.state, MAX_INTENT_QUEUE as u32);
    assert_eq!(finished.len, 0);
    assert_eq!(finished.total_drained, MAX_INTENT_QUEUE as u64);

    // FrameArena allocation, OOM rejection, and reset
    let mut rs_arena = FrameArena::new(64);
    let mut sn_arena = wave2::frame_arena_init(64);
    assert!(rs_arena.alloc_bytes(&[1u8; 32]).is_ok());
    let a1 = wave2::frame_arena_alloc(sn_arena, 32);
    assert_eq!((a1.status, a1.offset, a1.state.used), (0, 0, 32));
    assert!(rs_arena.alloc_bytes(&[2u8; 40]).is_err());
    let a2 = wave2::frame_arena_alloc(a1.state, 40);
    assert_eq!((a2.status, a2.state.oom_rejects), (3, 1));
    rs_arena.reset();
    sn_arena = wave2::frame_arena_reset(a2.state);
    assert_eq!(
        (sn_arena.used, sn_arena.resets, sn_arena.peak_used),
        (0, 1, 32)
    );

    // PaneEpoch workspace morph reclamation
    let mut rs_ep = PaneEpochArena::new(WorkspaceKind::ThreadFirst);
    let mut sn_ep = wave2::epoch_init(0);
    for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
        let _ = rs_ep.register_observer(pane);
        sn_ep = wave2::epoch_register_observer(sn_ep);
    }
    let rs_reclaimed = rs_ep.morph_workspace(WorkspaceKind::IdeFull);
    sn_ep = wave2::epoch_morph_workspace(sn_ep, 1);
    assert_eq!(sn_ep.total_reclaimed as usize, rs_reclaimed);
    assert_eq!(
        sn_ep.active_observers as usize,
        rs_ep.active_observer_count()
    );
    let sim = wave2::epoch_simulate_morphs(10, 4);
    assert_eq!(sim.total_reclaimed, 40);
    assert_eq!(sim.active_observers, 4);
}

#[test]
fn dual_run_render_and_diff_match_pn_render_and_pn_diff() {
    // Source-over ARGB blending parity against RgbaSurface::blend_pixel
    for sa in [0u8, 1, 64, 128, 200, 255] {
        for (dst, src_rgb) in [
            (0xFF10_2030u32, 0x00F0_8040u32),
            (0x8020_4060u32, 0x0033_77BBu32),
            (0x0000_0000u32, 0x00FF_FFFFu32),
        ] {
            let src = (u32::from(sa) << 24) | src_rgb;
            let Ok(mut surf) = RgbaSurface::new(1, 1) else {
                panic!("RgbaSurface::new failed");
            };
            surf.clear(dst);
            let _ = surf.blend_pixel(0, 0, src);
            let px = surf.get_pixel(0, 0).unwrap_or([0; 4]);
            let rs_argb = (u32::from(px[3]) << 24)
                | (u32::from(px[0]) << 16)
                | (u32::from(px[1]) << 8)
                | u32::from(px[2]);
            assert_eq!(wave2::argb_blend_source_over(dst, src), rs_argb);
        }
    }

    // FNV-1a 64-bit hash parity against pn_platform::viewport_fnv1a64
    let sample = b"prangri-wave2-dual-run";
    let mut h = wave2::fnv1a64_init();
    for b in (80u16)
        .to_le_bytes()
        .into_iter()
        .chain((24u16).to_le_bytes())
    {
        h = wave2::fnv1a64_step(h, b);
    }
    for &b in sample {
        h = wave2::fnv1a64_step(h, b);
    }
    assert_eq!(h, viewport_fnv1a64(80, 24, sample));

    // Display list band ordering parity
    let mut rs_dl = SrxDisplayList::new();
    let mut sn_dl = wave2::dl_init();
    assert!(
        rs_dl
            .push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: Rect::new(0, 0, 10, 10),
                    color_argb: 0xFF00_0000,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                }
            )
            .is_ok()
    );
    sn_dl = wave2::dl_push(sn_dl, 0, 0);
    assert!(
        rs_dl
            .push(
                RenderBand::Overlay,
                DisplayOp::FillRect {
                    rect: Rect::new(0, 0, 10, 10),
                    color_argb: 0xFFFF_FFFF,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                }
            )
            .is_ok()
    );
    sn_dl = wave2::dl_push(sn_dl, 2, 0);
    assert_eq!(wave2::dl_finalize(sn_dl), 0);
    assert_eq!(sn_dl.op_count, rs_dl.len() as u32);

    // Pixel diff ratio ppm parity
    let Ok(left) = RgbaSurface::new(10, 10) else {
        panic!("RgbaSurface::new left failed");
    };
    let Ok(mut right) = RgbaSurface::new(10, 10) else {
        panic!("RgbaSurface::new right failed");
    };
    let _ = right.blend_pixel(0, 0, 0xFF14_0000);
    let report = diff_surfaces(
        &left,
        &right,
        PixelDiffConfig {
            max_channel_delta: 2,
            max_diff_ratio_ppm: 50_000,
        },
    );
    assert!(report.is_ok());
    if let Ok(r) = report {
        assert_eq!(
            wave2::pixel_max_channel_delta(0x0000_0000, 0xFF14_0000),
            r.max_channel_delta_observed
        );
        assert_eq!(
            wave2::diff_ratio_ppm(r.diff_pixels, r.total_pixels),
            r.diff_ratio_ppm
        );
    }
}

#[test]
fn dual_run_web_matches_pn_web() {
    for coi in [false, true] {
        for crypto in [false, true] {
            let rs_res = validate_origin_isolation(&BrowserCapabilities {
                cross_origin_isolated: coi,
                web_crypto: crypto,
                has_navigator_gpu: true,
                airgap_local: false,
            });
            let sn_code = wave2::web_validate_origin_isolation(SrxBrowserCapsPod {
                cross_origin_isolated: u8::from(coi),
                web_crypto: u8::from(crypto),
                has_navigator_gpu: 1,
                airgap_local: 0,
            });
            let expected = match rs_res {
                Ok(()) => 0,
                Err(WebErrorCode::OriginIsolationMissing) => 1,
                Err(_) => 99,
            };
            assert_eq!(sn_code, expected);
        }
    }

    assert_eq!(
        wave2::web_validate_pairing_ticket_meta(30, false, false, 12, true) == 0,
        validate_pairing_ticket(30, false, false, "abcd1234efgh").is_ok()
    );
    assert_eq!(
        wave2::web_validate_pairing_ticket_meta(150, false, false, 12, true) == 0,
        validate_pairing_ticket(150, false, false, "abcd1234efgh").is_ok()
    );
    assert_eq!(
        wave2::web_validate_relay_policy(true, true, false) == 0,
        validate_relay_dial("wss://relay.example", &["wss://relay.example"], true).is_ok()
    );
    assert_eq!(
        wave2::web_validate_relay_policy(false, true, false) == 0,
        validate_relay_dial("wss://relay.example", &["wss://relay.example"], false).is_ok()
    );

    for (gzip, wgpu, naga, fonts) in [
        (1_500_000usize, false, false, false),
        (2_500_000usize, false, false, false),
        (1_000_000usize, true, false, false),
    ] {
        assert_eq!(
            wave2::web_check_w5_bundle_budget(SrxWebBundleMetricsPod {
                gzip_bytes: gzip as u32,
                contains_wgpu: u8::from(wgpu),
                contains_naga: u8::from(naga),
                contains_font_binaries: u8::from(fonts),
                pad0: 0,
            }),
            check_w5_bundle_budget(&WebBundleMetrics {
                gzip_bytes: gzip,
                contains_wgpu: wgpu,
                contains_naga: naga,
                contains_font_binaries: fonts,
            })
        );
    }

    for (start, end, hrs) in [
        (100_000_000u64, 100_500_000u64, 72u32),
        (100_000_000u64, 300_000_000u64, 72u32),
        (100_000_000u64, 100_000_000u64, 12u32),
    ] {
        assert_eq!(
            wave2::web_check_tv_soak_slope(start, end, hrs),
            check_tv_soak_slope(start, end, hrs)
        );
    }

    // CameraGuard, ImeCaret, and AriaLive
    let mut rs_cam = CameraGuard::default();
    let mut sn_cam = wave2::web_camera_init();
    assert_eq!(
        rs_cam.request_track(1, false, true).is_ok(),
        wave2::web_camera_request_track(sn_cam, false, true).error_code == 0
    );
    let _ = rs_cam.request_track(1, true, true);
    let sn_req = wave2::web_camera_request_track(sn_cam, true, true);
    assert_eq!(sn_req.error_code, 0);
    sn_cam = sn_req.state;
    assert_eq!(sn_cam.active_tracks as usize, rs_cam.active_track_count());
    let _ = rs_cam.stop_all_tracks();
    sn_cam = wave2::web_camera_stop_all(sn_cam);
    assert_eq!(sn_cam.active_tracks, 0);

    let mut rs_dom = WebDomBridge::default();
    let mut sn_ime = wave2::web_ime_init();
    let rs_ime = rs_dom.sync_caret_selection(
        "abcdefghijklmnop",
        ByteOffset(12),
        ByteOffset(4),
        CaretOverlayRect {
            x_px: 10,
            y_px: 20,
            height_px: 16,
        },
    );
    sn_ime = wave2::web_ime_sync_selection(sn_ime, 10, 20, 16, 12, 4);
    assert!(rs_ime.is_some());
    assert_eq!((sn_ime.utf16_start, sn_ime.utf16_end), (4, 12));
    rs_dom.set_focus(true);
    rs_dom.set_preedit(true);
    sn_ime = wave2::web_ime_set_focus(sn_ime, true);
    sn_ime = wave2::web_ime_set_preedit(sn_ime, true);
    assert_eq!((sn_ime.focused, sn_ime.preedit_active), (1, 1));

    let ann = rs_dom.announce_live("ready");
    let sn_aria = wave2::web_aria_announce(wave2::web_aria_init());
    assert_eq!(sn_aria.seq, ann.seq);
}

#[test]
fn dual_run_platform_matches_pn_platform_and_telemetry() {
    // SHM header FNV-1a and validation
    for (cols, rows) in [(80u16, 24u16), (120, 40), (200, 60)] {
        assert_eq!(
            wave2::shm_viewport_header_fnv1a64(cols, rows),
            viewport_fnv1a64(cols, rows, &[])
        );
    }
    let crc = wave2::shm_viewport_header_fnv1a64(80, 24);
    let hdr = SrxPackedViewportHeaderPod {
        magic: PACKED_VIEWPORT_MAGIC,
        version: PACKED_VIEWPORT_VERSION,
        cols: 80,
        rows: 24,
        pad0: 0,
        pad1: 0,
        generation: 2,
        payload_len: 16,
        fnv1a64: crc,
    };
    let ok = wave2::shm_validate_sample(wave2::shm_reader_init(), hdr, 2, 2, 16, crc);
    assert_eq!(ok.status, 0);
    let torn = wave2::shm_validate_sample(wave2::shm_reader_init(), hdr, 2, 4, 16, crc);
    assert_ne!(torn.status, 0);

    // Clipboard quarantine byte & length checks
    assert_eq!(
        wave2::clip_check_text_byte(b'A') == 0,
        quarantine_clipboard(ClipboardPayload::PlainText(vec![b'A'])).is_ok()
    );
    assert_eq!(
        wave2::clip_check_text_byte(0x1B) == 0,
        quarantine_clipboard(ClipboardPayload::PlainText(vec![0x1B])).is_ok()
    );
    assert_ne!(wave2::clip_check_text_len(0), 0);
    assert_eq!(wave2::clip_check_text_len(64), 0);
    assert_ne!(
        wave2::clip_check_text_len((MAX_CLIPBOARD_TEXT_BYTES + 1) as u64),
        0
    );
    // Blocked SVG image MIME (code 4) vs valid PNG magic
    assert_ne!(wave2::clip_check_image_header(4, 32, 0, 0, 0), 0);
    assert_eq!(
        wave2::clip_check_image_header(1, 32, 0x8950_4E47, 0x0D0A_1A0A, 0),
        0
    );

    // KeybindingResolver default parity including SafetyModal isolation
    let resolver = KeybindingResolver::with_defaults();
    let rs_global_p = resolver.resolve(KeyContext::Global, KeyChord::ctrl(KeyEvent::Char('p')));
    let sn_global_p = wave2::keymap_resolve_default(
        0,
        SrxKeyChordPod {
            key: 7,
            ctrl: 1,
            alt: 0,
            shift: 0,
            meta: 0,
        },
    );
    assert_eq!(rs_global_p, Some(KeyAction::OpenCommandPalette));
    assert_eq!(sn_global_p, 5);

    let rs_modal_p = resolver.resolve(KeyContext::SafetyModal, KeyChord::ctrl(KeyEvent::Char('p')));
    let sn_modal_p = wave2::keymap_resolve_default(
        3,
        SrxKeyChordPod {
            key: 7,
            ctrl: 1,
            alt: 0,
            shift: 0,
            meta: 0,
        },
    );
    assert_eq!(rs_modal_p, None);
    assert_eq!(sn_modal_p, 0);

    // ui-state.v1.json header validation parity
    let rec = UiStateRecord {
        schema_ver: UI_STATE_SCHEMA_VERSION,
        repo_root_hash: "deadbeef".to_owned(),
        mode: WorkspaceKind::IdeFull,
        left_rail_open: true,
        split_ratios: vec![0.2, 0.5, 0.3],
    };
    let encoded = encode_ui_state_json(&rec);
    assert!(decode_ui_state_json(&encoded).is_ok());
    assert_eq!(
        wave2::ui_state_validate_header(UI_STATE_SCHEMA_VERSION, 1, 5000),
        0
    );
    assert_ne!(wave2::ui_state_validate_header(99, 1, 5000), 0);

    // Telemetry device_lost burst + 1/s rate limit parity
    let mut rs_sink = RingTelemetrySink::new(64 * 1024);
    let mut sn_tel = wave2::telemetry_init();
    for i in 0u64..DEVICE_LOST_BURST_LIMIT as u64 {
        let now_ms = i * 50;
        rs_sink.record(UiTelemetryEvent {
            backend: GpuBackend::Metal,
            adapter_name: "apple".to_owned(),
            is_software_fallback: false,
            device_lost_events: 1,
            web_gpu_fallback_reason: None,
            frame_p99_us: 1000,
            untouched_pane_repaints: 0,
            timestamp_ms: now_ms,
            is_startup: false,
            note: String::new(),
        });
        let dec = wave2::telemetry_record_device_lost(sn_tel, now_ms);
        assert_eq!(dec.accepted, 1);
        sn_tel = dec.state;
    }
    let burst_ts = 200u64;
    let dropped_dec = wave2::telemetry_record_device_lost(sn_tel, burst_ts);
    assert_eq!(dropped_dec.accepted, 0);
    let after_window = wave2::telemetry_record_device_lost(
        dropped_dec.state,
        burst_ts + DEVICE_LOST_RATE_LIMIT_MS,
    );
    assert_eq!(after_window.accepted, 1);
}

#[test]
fn dual_run_widgets_matches_pn_widgets() {
    // VirtualViewport scroll parity
    let mut rs_vp = VirtualViewport::uniform(100, 20, 200);
    let mut sn_vp = wave2::viewport_init(2000, 200);
    assert_eq!(sn_vp.total_height_px, rs_vp.total_height_px());
    assert_eq!(wave2::viewport_max_scroll(sn_vp), rs_vp.max_scroll_y_px());
    for delta in [150i32, -50, 5000, -9000, 320] {
        rs_vp.scroll_by(delta);
        sn_vp = wave2::viewport_scroll_by(sn_vp, delta);
        assert_eq!(sn_vp.scroll_y_px, rs_vp.scroll_y_px());
    }
    rs_vp.ensure_line_visible(50);
    sn_vp = wave2::viewport_ensure_line_visible(sn_vp, 50 * 20, 20);
    assert_eq!(sn_vp.scroll_y_px, rs_vp.scroll_y_px());
    let thumb = wave2::viewport_scrollbar_thumb(sn_vp, 0, 0, 400, 200);
    assert_eq!(thumb.visible, 1);
    assert_eq!(thumb.bar_x, 394);
    assert!(thumb.thumb_h >= 16);

    // UnifiedDiff sigils and summary counts
    let lines = vec![
        DiffLine {
            kind: DiffLineKind::HunkHeader,
            old_line: None,
            new_line: None,
            text: "@@ -1 +1 @@".to_owned(),
        },
        DiffLine {
            kind: DiffLineKind::Removed,
            old_line: Some(1),
            new_line: None,
            text: "old".to_owned(),
        },
        DiffLine {
            kind: DiffLineKind::Added,
            old_line: None,
            new_line: Some(1),
            text: "new".to_owned(),
        },
        DiffLine {
            kind: DiffLineKind::Context,
            old_line: Some(2),
            new_line: Some(2),
            text: "ctx".to_owned(),
        },
    ];
    let diff_w = UnifiedDiffWidget::new(1, "diff", lines.clone(), 20);
    let rs_sum = diff_w.summary();
    let mut sn_sum = wave2::diff_summary_init();
    for line in &lines {
        let k = match line.kind {
            DiffLineKind::Context => 0,
            DiffLineKind::Added => 1,
            DiffLineKind::Removed => 2,
            DiffLineKind::HunkHeader => 3,
        };
        assert_eq!(wave2::diff_line_sigil_ascii(k) as char, line.kind.sigil());
        sn_sum = wave2::diff_summary_record(sn_sum, k);
    }
    assert_eq!(sn_sum.additions as usize, rs_sum.additions);
    assert_eq!(sn_sum.deletions as usize, rs_sum.deletions);
    assert_eq!(sn_sum.hunks as usize, rs_sum.hunks);

    // Palette roving selection wrap
    let _item = PaletteItem {
        id: 1,
        label: "Open".to_owned(),
        shortcut: "Ctrl+O".to_owned(),
        category: "File".to_owned(),
    };
    let mut sn_pal = wave2::palette_init(5, 3);
    sn_pal = wave2::palette_move_up(sn_pal);
    assert_eq!(sn_pal.selected, 4);
    sn_pal = wave2::palette_move_down(sn_pal);
    assert_eq!(sn_pal.selected, 0);

    // Fuzzy score parity on exact match sequences
    let rs_go = fuzzy_score("go", "git_open");
    let mut sn_f = wave2::fuzzy_init();
    sn_f = wave2::fuzzy_step_match(sn_f, 0, false); // 'g' at index 0
    sn_f = wave2::fuzzy_step_match(sn_f, 4, true); // 'o' after '_' at index 4
    assert_eq!(rs_go, Some(sn_f.score));

    // Safety risk tag length parity
    for (id, tier) in [
        (0u32, RiskTier::Low),
        (1, RiskTier::Medium),
        (2, RiskTier::High),
        (3, RiskTier::Blocked),
    ] {
        assert_eq!(
            wave2::safety_risk_tag_len(id) as usize,
            risk_tier_tag(tier).len()
        );
    }

    // TV tile cell rect parity against TileWallboardWidget::tile_rects
    let grid = NormalizedTileGrid::new(
        2,
        2,
        vec![TileSlot {
            id: 1,
            col: 1,
            row: 0,
            col_span: 1,
            row_span: 2,
            stale: false,
        }],
    );
    assert!(grid.is_ok());
    if let Ok(g) = grid {
        let mut wall = TileWallboardWidget::new(10, "wall", g);
        wall.advance_oled_tick();
        let vp = Rect::new(0, 0, 1920, 1080);
        let rs_rects = wall.tile_rects(vp);
        let (dx, dy) = oled_shift_px(1, vp.width, vp.height);
        let sn_tile =
            wave2::tv_tile_cell_rect(vp.x, vp.y, vp.width, vp.height, 2, 2, 1, 0, 1, 2, dx, dy);
        if let Some((_, r)) = rs_rects.first() {
            assert_eq!(
                (sn_tile.x, sn_tile.y, sn_tile.width, sn_tile.height),
                (r.x, r.y, r.width, r.height)
            );
        }
    }
}

#[test]
fn dual_run_text_matches_pn_layout_text() {
    // Codepoint sweep across ASCII, Latin, combining marks, BiDi, CJK, Hangul, fullwidth, and emoji
    let ranges = [
        0u32..=0x0900,
        0x1100..=0x1165,
        0x1780..=0x1815,
        0x2000..=0x2015,
        0x2025..=0x2075,
        0x2E80..=0x2F00,
        0xAC00..=0xAC40,
        0xF900..=0xF920,
        0xFF00..=0xFF70,
        0x1F300..=0x1F650,
        0xF0000..=0xF0005,
    ];
    for range in ranges {
        for cp in range {
            let Some(ch) = char::from_u32(cp) else {
                continue;
            };
            let mut buf = [0u8; 4];
            let s = ch.encode_utf8(&mut buf);
            assert_eq!(
                wave2::text_is_complex_codepoint(cp),
                classify_line(s) == LineRenderPath::ShapedComplex,
                "complex mismatch at U+{cp:04X}"
            );
            assert_eq!(
                wave2::text_display_cell_width(cp),
                display_cell_width(ch),
                "width mismatch at U+{cp:04X}"
            );
            assert_eq!(
                wave2::text_utf16_len(cp),
                ch.len_utf16() as u32,
                "utf16 len mismatch at U+{cp:04X}"
            );
            assert_eq!(
                wave2::text_utf8_len(cp),
                ch.len_utf8() as u32,
                "utf8 len mismatch at U+{cp:04X}"
            );
        }
    }

    for b in 0u8..=255 {
        assert_eq!(wave2::text_is_utf8_cont(b), (b & 0xC0) == 0x80);
    }

    // Wrap line cells parity
    let line = "ab中cd😀ef";
    let rs_wraps = wrap_line_cells(line, 5);
    let mut sn_wraps = Vec::new();
    let mut st = wave2::text_wrap_init();
    for (idx, ch) in line.char_indices() {
        let step = wave2::text_wrap_step(st, ch as u32, idx as u32, 5);
        if step.wrapped != 0 {
            sn_wraps.push((st.line_start_byte as usize, step.emit_end_byte as usize));
        }
        st = step.state;
    }
    sn_wraps.push((st.line_start_byte as usize, line.len()));
    assert_eq!(sn_wraps, rs_wraps);

    // Uniform line-height index lookup parity
    let heights = vec![20u32; 50];
    let idx = HeightIndex::from_line_heights(&heights);
    for y in [0u32, 19, 20, 45, 999, 1000, 1500] {
        let rs_l = idx.line_at_y(y);
        let sn_l = wave2::text_height_uniform_line_at_y(50, 20, y);
        match rs_l {
            Some((li, off)) => {
                assert_eq!(sn_l.found, 1);
                assert_eq!(sn_l.line_idx as usize, li);
                assert_eq!(sn_l.offset_in_line_px, off);
            }
            None => assert_eq!(sn_l.found, 0),
        }
    }
    for (scroll, vh) in [(0u32, 100u32), (35, 100), (900, 200), (1200, 100)] {
        let rs_r = idx.visible_range(scroll, vh);
        let sn_r = wave2::text_height_uniform_visible_range(50, 20, scroll, vh);
        assert_eq!(sn_r.start_line as usize..sn_r.end_line as usize, rs_r);
    }
}

#[test]
fn dual_run_slab_matches_flat_slab_abi_and_120hz_marshaling_budget() {
    // Power-of-two and overflow-safe alignment sweep
    for v in 0u32..=256 {
        assert_eq!(wave2::slab_is_power_of_two(v), v.is_power_of_two());
    }
    for offset in [0u32, 1, 7, 15, 16, 17, 1023, u32::MAX] {
        for align in [1u32, 4, 8, 16, 64, 4096] {
            let expected = if align <= 1 {
                u64::from(offset)
            } else {
                let o = u64::from(offset);
                let a = u64::from(align);
                o.div_ceil(a) * a
            };
            assert_eq!(wave2::slab_align_up(offset, align), expected);
        }
    }

    // Generational handle table lifecycle + O(1) epoch reset
    let mut tbl = wave2::slab_table_init(4);
    let a0 = wave2::slab_table_alloc(tbl, 3, 1);
    assert_eq!(a0.status, 0);
    assert_eq!((a0.handle.index, a0.handle.generation), (0, 1));
    assert_eq!(
        wave2::slab_table_validate_handle(a0.state, a0.handle, 1, true),
        0
    );
    assert_eq!(
        wave2::slab_table_validate_handle(a0.state, a0.handle, 2, true),
        3
    );
    let freed = wave2::slab_table_free(a0.state, a0.handle, 1, true);
    assert_eq!(freed.status, 0);
    tbl = wave2::slab_table_reset_epoch(freed.state);
    assert_eq!((tbl.live_count, tbl.free_count, tbl.epoch), (0, 0, 2));

    // Aligned flat-slab arena + SrxSlice conversion + FNV-1a batch checksum
    let mut arena = wave2::slab_arena_init(9, 4096);
    let r1 = wave2::slab_arena_alloc_aligned(arena, 128, 64);
    assert_eq!(r1.status, 0);
    assert!(wave2::slab_region_valid(r1.region, 4096));
    let slice = r1.region.to_slice();
    assert_eq!(
        (slice.arena_id, slice.offset, slice.len, slice.reserved),
        (9, 0, 128, 0)
    );
    arena = wave2::slab_arena_reset(r1.cursor);
    assert_eq!(
        (arena.cursor_bytes, arena.peak_bytes, arena.reset_count),
        (0, 128, 1)
    );

    let mut expected_hash = 0xcbf2_9ce4_8422_2325u64;
    let seq = 42u64;
    let ops = 64u32;
    let panes = 1u32;
    let used = 3072u32;
    let epoch_lo = 2u32;
    for b in seq
        .to_le_bytes()
        .into_iter()
        .chain(ops.to_le_bytes())
        .chain(panes.to_le_bytes())
        .chain(used.to_le_bytes())
        .chain(epoch_lo.to_le_bytes())
    {
        expected_hash ^= u64::from(b);
        expected_hash = expected_hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let batch = wave2::slab_marshal_frame_batch(seq, ops, panes, used, epoch_lo);
    assert_eq!(batch.fnv1a64, expected_hash);

    // 1,200-frame (10 s @ 120 Hz) zero-malloc live C11 marshaling loop
    let start = std::time::Instant::now();
    let mut loop_tbl = wave2::slab_table_init(256);
    let mut loop_arena = wave2::slab_arena_init(1, 65_536);
    for frame in 0u64..1_200 {
        let al = wave2::slab_table_alloc(loop_tbl, 1, 0);
        assert_eq!(al.status, 0);
        let fr = wave2::slab_table_free(al.state, al.handle, al.handle.generation, true);
        assert_eq!(fr.status, 0);
        loop_tbl = fr.state;

        let b_chrome = wave2::slab_arena_alloc_aligned(loop_arena, 64, 16);
        let b_glyph = wave2::slab_arena_alloc_aligned(b_chrome.cursor, 256, 64);
        let b_overlay = wave2::slab_arena_alloc_aligned(b_glyph.cursor, 32, 8);
        assert_eq!(
            (b_chrome.status, b_glyph.status, b_overlay.status),
            (0, 0, 0)
        );
        let _ = b_overlay.region.to_slice();
        let sealed = wave2::slab_marshal_frame_batch(
            frame,
            3,
            1,
            b_overlay.cursor.cursor_bytes,
            loop_tbl.epoch as u32,
        );
        assert_ne!(sealed.fnv1a64, 0);
        loop_arena = wave2::slab_arena_reset(b_overlay.cursor);
    }
    let mean_us = start.elapsed().as_micros() / 1_200;
    assert!(
        mean_us < 500,
        "120 Hz marshaling mean latency too high: {mean_us} us"
    );
}
