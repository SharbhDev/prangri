// Test cases, included so that test names do not change.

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
