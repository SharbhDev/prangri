// Test cases, included so that test names do not change.

#[test]
fn pn_seam_dual_run_matches_rust_oracle() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(sn_seam::g11_ring_fifo_verify(), 1);
    assert_eq!(sn_seam::slab_rw_verify(), 1);
    assert_eq!(sn_seam::w4_morph_50_verify(), 1);

    // G11 IntentQueue FIFO, cap=256 overflow, and re-entrant drain rejection.
    let mut r_q = IntentQueue::new();
    let mut s_q = sn_seam::intent_ring_new();
    for i in 0..MAX_INTENT_QUEUE {
        r_q.push(UiIntent::InsertChar {
            pane: PaneId::Editor,
            col: i as u32,
            row: 0,
            ch: 'x',
        })?;
        assert!(sn_seam::intent_ring_push(&mut s_q, 1, i as u32).is_ok());
    }
    assert!(
        r_q.push(UiIntent::InsertChar {
            pane: PaneId::Editor,
            col: 0,
            row: 0,
            ch: 'y',
        })
        .is_err()
    );
    assert!(sn_seam::intent_ring_push(&mut s_q, 1, 999).is_err());
    assert_eq!(r_q.len(), sn_seam::intent_ring_len(&s_q) as usize);

    assert!(sn_seam::intent_ring_begin_drain(&mut s_q).is_ok());
    assert!(sn_seam::intent_ring_begin_drain(&mut s_q).is_err());
    let mut drained = 0usize;
    while drained < MAX_INTENT_QUEUE {
        let item = sn_seam::intent_ring_pop(&mut s_q).map_err(|e| format!("pop err {e}"))?;
        assert_eq!(item.payload, drained as u32);
        drained += 1;
    }
    assert_eq!(sn_seam::intent_ring_finish_drain(&mut s_q), 0);

    // FrameArena allocation, read/write, and reset parity.
    let mut r_arena = FrameArena::new(4096);
    let mut s_slab = sn_seam::frame_slab_new(7);
    let payload = [0xABu8; 64];
    let _ = r_arena.alloc_bytes(&payload)?;
    let slice =
        sn_seam::frame_slab_alloc_zeroed(&mut s_slab, 64).map_err(|e| format!("alloc err {e}"))?;
    assert_eq!(
        r_arena.capacity() - r_arena.used(),
        sn_seam::frame_slab_remaining(&s_slab) as usize
    );
    assert!(sn_seam::frame_slab_write_u8(&mut s_slab, slice, 12, 0xAB).is_ok());
    assert_eq!(sn_seam::frame_slab_read_u8(&s_slab, slice, 12), Ok(0xAB));
    r_arena.reset();
    sn_seam::frame_slab_reset(&mut s_slab);
    assert_eq!(r_arena.used(), s_slab.cursor as usize);

    // W4 PaneEpochArena morph_workspace reclamation parity across 50 morphs.
    let mut r_epoch = PaneEpochArena::new(WorkspaceKind::ThreadFirst);
    let mut s_epoch = sn_seam::observer_table_new(0);
    for step in 0..50u32 {
        let r_h = r_epoch.register_observer(PaneId::Terminal);
        let s_h = sn_seam::observer_register(&mut s_epoch, PaneId::Terminal as u32)
            .map_err(|e| format!("register err {e}"))?;
        assert_eq!(
            r_epoch.is_live(r_h),
            sn_seam::observer_is_live(&s_epoch, s_h)
        );
        let next_ws = if step % 2 == 0 {
            WorkspaceKind::IdeFull
        } else {
            WorkspaceKind::ThreadFirst
        };
        let r_reclaimed = r_epoch.morph_workspace(next_ws);
        let s_reclaimed = sn_seam::observer_morph_workspace(&mut s_epoch, (step % 2) + 1);
        assert_eq!(r_reclaimed, s_reclaimed as usize);
        assert_eq!(
            r_epoch.is_live(r_h),
            sn_seam::observer_is_live(&s_epoch, s_h)
        );
    }
    assert_eq!(r_epoch.active_observer_count(), s_epoch.live_count as usize);
    assert_eq!(r_epoch.total_reclaimed(), s_epoch.total_reclaimed);

    // Saturation and forged live_count underflow guards.
    let mut s_slab_sat = sn_seam::frame_slab_new(11);
    s_slab_sat.oom_rejects = u32::MAX;
    s_slab_sat.resets = u32::MAX;
    assert!(sn_seam::frame_slab_alloc_zeroed(&mut s_slab_sat, 5000).is_err());
    sn_seam::frame_slab_reset(&mut s_slab_sat);
    assert_eq!(s_slab_sat.oom_rejects, u32::MAX);
    assert_eq!(s_slab_sat.resets, u32::MAX);

    let mut s_ep_sat = sn_seam::observer_table_new(0);
    assert!(sn_seam::observer_register(&mut s_ep_sat, 1).is_ok());
    assert!(sn_seam::observer_register(&mut s_ep_sat, 2).is_ok());
    s_ep_sat.live_count = 0;
    s_ep_sat.total_reclaimed = u64::MAX;
    assert_eq!(sn_seam::observer_invalidate_pane(&mut s_ep_sat, 1), 1);
    assert_eq!(sn_seam::observer_morph_workspace(&mut s_ep_sat, 1), 1);
    assert_eq!(s_ep_sat.live_count, 0);
    assert_eq!(s_ep_sat.total_reclaimed, u64::MAX);

    let mut s_q_sat = sn_seam::intent_ring_new();
    s_q_sat.total_pushed = u64::MAX;
    s_q_sat.total_drained = u64::MAX;
    s_q_sat.rejected_full = u64::MAX;
    s_q_sat.rejected_reentrant = u64::MAX;
    assert!(sn_seam::intent_ring_push(&mut s_q_sat, 1, 2).is_ok());
    assert!(sn_seam::intent_ring_begin_drain(&mut s_q_sat).is_ok());
    assert!(sn_seam::intent_ring_begin_drain(&mut s_q_sat).is_err());
    assert!(sn_seam::intent_ring_pop(&mut s_q_sat).is_ok());
    let _ = sn_seam::intent_ring_finish_drain(&mut s_q_sat);
    s_q_sat.len = MAX_INTENT_QUEUE as u32;
    assert!(sn_seam::intent_ring_push(&mut s_q_sat, 3, 4).is_err());
    assert_eq!(s_q_sat.total_pushed, u64::MAX);
    assert_eq!(s_q_sat.total_drained, u64::MAX);
    assert_eq!(s_q_sat.rejected_full, u64::MAX);
    assert_eq!(s_q_sat.rejected_reentrant, u64::MAX);
    Ok(())
}

#[test]
fn pn_core_dual_run_matches_rust_oracle() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(sn_core::g12_signals_verify(), 1);
    assert_eq!(sn_core::inv_gui_08_overlay_verify(), 1);
    assert_eq!(sn_core::ver_surf_50_tv_scc_verify(), 1);

    // G12 SignalGraph cycle detection, propagation count, and owner disposal.
    let mut r_sig = SignalGraph::new();
    let mut s_sig = sn_core::signal_graph_new();
    let r0 = r_sig.create_signal(OwnerId(1), 10)?;
    let r1 = r_sig.create_signal(OwnerId(2), 20)?;
    let r2 = r_sig.create_signal(OwnerId(2), 30)?;
    let s0 = sn_core::signal_create(&mut s_sig, 1, 10).map_err(|e| format!("sig err {e}"))?;
    let s1 = sn_core::signal_create(&mut s_sig, 2, 20).map_err(|e| format!("sig err {e}"))?;
    let s2 = sn_core::signal_create(&mut s_sig, 2, 30).map_err(|e| format!("sig err {e}"))?;
    assert!(r_sig.add_dependency(r0, r0).is_err());
    assert!(sn_core::signal_add_dep(&mut s_sig, s0, s0).is_err());
    r_sig.add_dependency(r1, r0)?;
    r_sig.add_dependency(r2, r1)?;
    assert!(sn_core::signal_add_dep(&mut s_sig, s1, s0).is_ok());
    assert!(sn_core::signal_add_dep(&mut s_sig, s2, s1).is_ok());
    assert!(r_sig.add_dependency(r0, r2).is_err());
    assert!(sn_core::signal_add_dep(&mut s_sig, s0, s2).is_err());
    let r_dirty = r_sig.set(r0, 99)?;
    let s_mask = sn_core::signal_set(&mut s_sig, s0, 99).map_err(|e| format!("set err {e}"))?;
    assert_eq!(r_dirty.len(), s_mask.count_ones() as usize);
    assert_eq!(
        r_sig.dispose_owner(OwnerId(2)),
        sn_core::signal_dispose_owner(&mut s_sig, 2) as usize
    );
    assert_eq!(r_sig.len(), s_sig.live_count as usize);
    assert!(sn_core::signal_get(&s_sig, s1).is_err());

    // INV-GUI-08 OverlayDispatcher WebView occlusion and modal focus owner.
    let mut r_ov = OverlayDispatcher::new();
    let mut s_ov = sn_core::overlay_stack_new();
    let b = Rect::new(0, 0, 200, 100);
    r_ov.push(OverlayEntry {
        id: 10,
        layer: OverlayLayer::EmbeddedWebView,
        title: "web".into(),
        bounds: b,
        traps_focus: false,
    })?;
    assert!(
        sn_core::overlay_push(&mut s_ov, 10, OverlayLayer::EmbeddedWebView as u8, false).is_ok()
    );
    assert_eq!(
        r_ov.is_webview_occluded(),
        sn_core::overlay_is_webview_occluded(&s_ov)
    );
    r_ov.push(OverlayEntry {
        id: 20,
        layer: OverlayLayer::CommandPalette,
        title: "pal".into(),
        bounds: b,
        traps_focus: true,
    })?;
    assert!(sn_core::overlay_push(&mut s_ov, 20, OverlayLayer::CommandPalette as u8, true).is_ok());
    r_ov.push(OverlayEntry {
        id: 30,
        layer: OverlayLayer::SafetyModal,
        title: "safe".into(),
        bounds: b,
        traps_focus: true,
    })?;
    assert!(sn_core::overlay_push(&mut s_ov, 30, OverlayLayer::SafetyModal as u8, true).is_ok());
    for id in [10u64, 20, 30, 999] {
        assert_eq!(
            sn_core::overlay_mount_generation(&s_ov, id),
            r_ov.mount_generation(id).unwrap_or(0)
        );
    }
    assert_eq!(
        r_ov.is_webview_occluded(),
        sn_core::overlay_is_webview_occluded(&s_ov)
    );
    assert_eq!(
        r_ov.active_focus_owner(),
        sn_core::overlay_active_focus_owner(&s_ov).ok()
    );
    // ADR-0008 parity: both Rust and Shulni reject dismiss/pop_protected on SafetyModal and resolve explicitly.
    assert_eq!(r_ov.dismiss(30), None);
    assert!(sn_core::overlay_dismiss(&mut s_ov, 30).is_err());
    assert_eq!(r_ov.pop_protected(), None);
    assert!(sn_core::overlay_pop_protected(&mut s_ov).is_err());
    // Minimize parity: keeps WebView occluded, releases focus to palette 20, rejects dismiss(30), restores 30.
    assert!(r_ov.set_minimized(30, true));
    assert!(sn_core::overlay_set_minimized(&mut s_ov, 30, true));
    assert_eq!(
        r_ov.overlay_state(30),
        Some(pn_core::OverlayState::Minimized)
    );
    assert!(sn_core::overlay_is_minimized(&s_ov, 30));
    assert_eq!(
        r_ov.is_webview_occluded(),
        sn_core::overlay_is_webview_occluded(&s_ov)
    );
    assert!(r_ov.is_webview_occluded());
    assert_eq!(r_ov.active_focus_owner(), Some(20));
    assert_eq!(
        r_ov.active_focus_owner(),
        sn_core::overlay_active_focus_owner(&s_ov).ok()
    );
    assert_eq!(r_ov.dismiss(30), None);
    assert!(sn_core::overlay_dismiss(&mut s_ov, 30).is_err());
    assert_eq!(r_ov.restore_minimized_safety_modal(), Some(30));
    assert_eq!(
        sn_core::overlay_restore_minimized_safety_modal(&mut s_ov),
        Ok(30)
    );
    assert!(!sn_core::overlay_is_minimized(&s_ov, 30));
    assert_eq!(r_ov.active_focus_owner(), Some(30));
    assert_eq!(
        r_ov.active_focus_owner(),
        sn_core::overlay_active_focus_owner(&s_ov).ok()
    );
    assert!(
        r_ov.resolve_safety_modal(30, pn_core::SafetyDecision::Allow)
            .is_some()
    );
    assert!(sn_core::overlay_resolve_safety_modal(&mut s_ov, 30).is_ok());
    assert_eq!(
        r_ov.active_focus_owner(),
        sn_core::overlay_active_focus_owner(&s_ov).ok()
    );
    // Unmounted / resolved SafetyModal reports 0; re-pushing same id yields monotonic gen >= 4.
    assert_eq!(r_ov.mount_generation(30), None);
    assert_eq!(sn_core::overlay_mount_generation(&s_ov, 30), 0);
    r_ov.push(OverlayEntry {
        id: 30,
        layer: OverlayLayer::CommandPalette,
        title: "pal-re".into(),
        bounds: b,
        traps_focus: true,
    })?;
    assert!(sn_core::overlay_push(&mut s_ov, 30, OverlayLayer::CommandPalette as u8, true).is_ok());
    assert_eq!(
        Some(sn_core::overlay_mount_generation(&s_ov, 30)),
        r_ov.mount_generation(30)
    );
    assert_eq!(sn_core::overlay_mount_generation(&s_ov, 30), 4);
    assert!(sn_core::overlay_dismiss(&mut s_ov, 30).is_ok());
    assert!(r_ov.dismiss(30).is_some());
    assert_eq!(sn_core::overlay_mount_generation(&s_ov, 30), 0);
    // Exhausted next_order fails closed with GenerationOverflow (discriminant 3).
    let mut s_ov_max = sn_core::overlay_stack_new();
    s_ov_max.next_order = u64::MAX;
    assert_eq!(
        sn_core::overlay_push(&mut s_ov_max, 99, OverlayLayer::Tooltip as u8, false),
        Err(3)
    );
    assert_eq!(s_ov_max.len, 0);
    assert_eq!(s_ov_max.next_order, u64::MAX);

    // INV-GUI-08 geometry (#321): rect intersection plus layer order; SafetyModal always occludes.
    {
        let mut r_g = OverlayDispatcher::new();
        let mut s_g = sn_core::overlay_stack_new();
        let step = |r_g: &mut OverlayDispatcher,
                    s_g: &mut SrxOverlayStack32,
                    id: u64,
                    layer: OverlayLayer,
                    rect: Rect|
         -> Result<(), String> {
            let traps = layer >= OverlayLayer::CommandPalette;
            let r_ok = r_g
                .push(OverlayEntry {
                    id,
                    layer,
                    title: format!("g{id}"),
                    bounds: rect,
                    traps_focus: traps,
                })
                .is_ok();
            let s_ok = sn_core::overlay_push_rect(
                s_g,
                id,
                layer as u8,
                traps,
                (rect.x, rect.y, rect.width, rect.height),
            )
            .is_ok();
            if r_ok != s_ok {
                return Err(format!("push parity mismatch id={id}"));
            }
            if r_g.is_webview_occluded() != sn_core::overlay_is_webview_occluded(s_g) {
                return Err(format!("occlusion parity mismatch after id={id}"));
            }
            Ok(())
        };
        let web = Rect::new(-50, -50, 400, 300);
        step(&mut r_g, &mut s_g, 1, OverlayLayer::EmbeddedWebView, web)?;
        assert!(!r_g.is_webview_occluded());
        // Edge-adjacent tooltip: no overlap.
        step(
            &mut r_g,
            &mut s_g,
            2,
            OverlayLayer::Tooltip,
            Rect::new(350, -50, 80, 20),
        )?;
        assert!(!r_g.is_webview_occluded());
        // Zero-area bounds rejected by both.
        step(
            &mut r_g,
            &mut s_g,
            3,
            OverlayLayer::Tooltip,
            Rect::new(0, 0, 0, 10),
        )?;
        // Overlapping menu at the i32 extremes uses overflow-safe math.
        step(
            &mut r_g,
            &mut s_g,
            4,
            OverlayLayer::ContextMenu,
            Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        )?;
        assert!(r_g.is_webview_occluded());
        assert!(r_g.dismiss(4).is_some());
        assert!(sn_core::overlay_dismiss(&mut s_g, 4).is_ok());
        assert_eq!(
            r_g.is_webview_occluded(),
            sn_core::overlay_is_webview_occluded(&s_g)
        );
        // Far-away overlay at the positive extreme: no overlap.
        step(
            &mut r_g,
            &mut s_g,
            5,
            OverlayLayer::CommandPalette,
            Rect::new(i32::MAX - 1, i32::MAX - 1, u32::MAX, u32::MAX),
        )?;
        assert!(!r_g.is_webview_occluded());
        // Non-overlapping SafetyModal occludes fail-closed, also while minimized.
        step(
            &mut r_g,
            &mut s_g,
            6,
            OverlayLayer::SafetyModal,
            Rect::new(9_000, 9_000, 10, 10),
        )?;
        assert!(r_g.is_webview_occluded());
        assert!(r_g.set_minimized(6, true));
        assert!(sn_core::overlay_set_minimized(&mut s_g, 6, true));
        assert_eq!(
            r_g.is_webview_occluded(),
            sn_core::overlay_is_webview_occluded(&s_g)
        );
        assert!(r_g.resolve_safety_modal(6, SafetyDecision::Deny).is_some());
        assert!(sn_core::overlay_resolve_safety_modal(&mut s_g, 6).is_ok());
        assert_eq!(
            r_g.is_webview_occluded(),
            sn_core::overlay_is_webview_occluded(&s_g)
        );
        assert!(!r_g.is_webview_occluded());
        assert_eq!(
            sn_core::overlay_push_rect(&mut s_g, 77, 1, false, (0, 0, 10, 0)),
            Err(4)
        );
    }

    // VER-SURF-50 NormalizedTileGrid SCC and offline stale focus retention.
    let tiles = vec![
        TileSlot {
            id: 1,
            col: 0,
            row: 0,
            col_span: 2,
            row_span: 1,
            stale: false,
        },
        TileSlot {
            id: 2,
            col: 0,
            row: 1,
            col_span: 1,
            row_span: 1,
            stale: false,
        },
        TileSlot {
            id: 3,
            col: 1,
            row: 1,
            col_span: 1,
            row_span: 1,
            stale: false,
        },
    ];
    let mut r_grid = NormalizedTileGrid::new(2, 2, tiles)?;
    let mut s_grid = sn_core::tv_grid_new(2, 2).map_err(|e| format!("tv err {e}"))?;
    assert!(sn_core::tv_grid_add_tile(&mut s_grid, 1, 0, 0, 2, 1).is_ok());
    assert!(sn_core::tv_grid_add_tile(&mut s_grid, 2, 0, 1, 1, 1).is_ok());
    assert!(sn_core::tv_grid_add_tile(&mut s_grid, 3, 1, 1, 1, 1).is_ok());
    assert_eq!(
        r_grid.tarjan_scc_count(),
        sn_core::tv_grid_scc_count(&s_grid) as usize
    );
    assert_eq!(
        r_grid.is_strongly_connected(),
        sn_core::tv_grid_is_strongly_connected(&s_grid)
    );
    r_grid.update_offline_duration(120);
    assert_eq!(sn_core::tv_grid_update_offline(&mut s_grid, 120), 3);
    assert_eq!(r_grid.focused(), Some(s_grid.focused_id));
    Ok(())
}

#[test]
fn pn_core_theme_lut_dual_run_bit_exact() {
    use pn_core::theme::{PRANGRI_DARK, PRANGRI_LIGHT};
    use pn_core::theme_lut::{
        CvdKind, apca_lc_abs_q16, oklab_delta_e_q16, simulate_machado_oklab_q16,
    };

    assert_eq!(sn_core::theme_lut_verify(), 1);

    let bad = sn_core::theme_simulate_machado_oklab_q16(0xFFFF_FFFF, 99);
    assert_eq!(
        (bad.l, bad.a, bad.b, bad.pad),
        (0, 0, 0, 0),
        "invalid cvd_kind must fail closed"
    );

    let mut samples: Vec<u32> = vec![
        0xFF00_0000,
        0xFF01_0101,
        0xFF10_1010,
        0xFF20_2020,
        0xFF80_8080,
        0xFFFF_FFFF,
    ];
    for t in [&PRANGRI_DARK, &PRANGRI_LIGHT] {
        samples.extend([
            t.bg_canvas,
            t.bg_recessed,
            t.bg_elevated,
            t.bg_overlay,
            t.fg_primary,
            t.fg_secondary,
            t.fg_muted,
            t.fg_disabled,
            t.accent_primary,
            t.accent_on_primary,
            t.cvd_status_pass,
            t.cvd_status_warn,
            t.cvd_status_fail,
            t.cvd_status_info,
        ]);
    }
    for &theme_id in &pn_sbc::ALL_THEMES {
        let sw = pn_sbc::theme_swatches(theme_id);
        samples.extend([
            sw.bg_canvas,
            sw.bg_recessed,
            sw.fg_primary,
            sw.fg_muted,
            sw.accent,
            sw.border,
        ]);
    }

    for &fg in &samples {
        for &bg in &samples {
            assert_eq!(
                sn_core::theme_apca_lc_abs_q16(fg, bg),
                apca_lc_abs_q16(fg, bg),
                "APCA Q16.16 mismatch for fg=0x{fg:08x} bg=0x{bg:08x}"
            );
        }
    }

    for kind in [CvdKind::Protan, CvdKind::Deutan, CvdKind::Tritan] {
        let mut r_labs = Vec::with_capacity(samples.len());
        let mut s_labs = Vec::with_capacity(samples.len());
        for &argb in &samples {
            let r_lab = simulate_machado_oklab_q16(argb, kind);
            let s_lab = sn_core::theme_simulate_machado_oklab_q16(argb, kind as u8);
            assert_eq!(
                (s_lab.l, s_lab.a, s_lab.b, s_lab.pad),
                (r_lab[0], r_lab[1], r_lab[2], 0),
                "Machado OKLab mismatch for {kind:?} argb=0x{argb:08x}"
            );
            r_labs.push(r_lab);
            s_labs.push(s_lab);
        }
        for i in 0..r_labs.len() {
            for j in 0..r_labs.len() {
                assert_eq!(
                    sn_core::theme_oklab_delta_e_q16(s_labs[i], s_labs[j]),
                    oklab_delta_e_q16(r_labs[i], r_labs[j]),
                    "OKLab delta_E mismatch for {kind:?} pair ({i}, {j})"
                );
            }
        }
    }
}

#[test]
fn pn_widgets_dual_run_matches_rust_oracle() {
    assert_eq!(sn_widgets::viewport_verify(), 1);
    assert_eq!(sn_widgets::diff_verify(), 1);
    assert_eq!(sn_widgets::palette_verify(), 1);

    // VirtualViewport128 vs pn_widgets::VirtualViewport
    let heights: [u32; 10] = [20, 10, 20, 10, 20, 10, 20, 10, 20, 10];
    let mut r_vp = VirtualViewport::from_line_heights(&heights, 50);
    let mut s_vp = sn_widgets::viewport_new(50);
    for &h in &heights {
        assert!(sn_widgets::viewport_push_line(&mut s_vp, h));
    }
    assert_eq!(
        sn_widgets::viewport_total_height(&s_vp),
        r_vp.total_height_px()
    );
    assert_eq!(
        sn_widgets::viewport_max_scroll(&s_vp),
        r_vp.max_scroll_y_px()
    );
    for delta in [40i32, -15, 200, -500] {
        r_vp.scroll_by(delta);
        assert_eq!(
            sn_widgets::viewport_scroll_by(&mut s_vp, delta),
            r_vp.scroll_y_px()
        );
        let r_range = r_vp.visible_range();
        let s_range = sn_widgets::viewport_visible_range(&s_vp);
        assert_eq!(
            (s_range.start_line as usize, s_range.end_line as usize),
            (r_range.start, r_range.end)
        );
    }
    for line in [7u32, 0, 9, 3] {
        r_vp.ensure_line_visible(line as usize);
        assert_eq!(
            sn_widgets::viewport_ensure_line_visible(&mut s_vp, line),
            r_vp.scroll_y_px()
        );
    }
    let thumb = sn_widgets::viewport_scrollbar_thumb(&s_vp, 10, 20, 400, 50);
    assert_eq!(thumb.visible, 1);
    assert_eq!(thumb.bar_x, 404);
    assert!(thumb.thumb_h >= 16);

    // UnifiedDiff64 vs pn_widgets::UnifiedDiffWidget
    let kinds = [
        (DiffLineKind::HunkHeader, 3u8),
        (DiffLineKind::Removed, 2u8),
        (DiffLineKind::Added, 1u8),
        (DiffLineKind::Added, 1u8),
        (DiffLineKind::Context, 0u8),
    ];
    let r_lines: Vec<DiffLine> = kinds
        .iter()
        .map(|&(kind, _)| DiffLine {
            kind,
            old_line: None,
            new_line: None,
            text: "row".to_owned(),
        })
        .collect();
    let r_diff = UnifiedDiffWidget::new(1, "diff", r_lines, 160);
    let mut s_diff = sn_widgets::diff_new();
    for &(r_k, s_k) in &kinds {
        assert_eq!(sn_widgets::diff_sigil(s_k), r_k.sigil() as u8);
        assert!(sn_widgets::diff_push_line(&mut s_diff, s_k));
    }
    let r_sum = r_diff.summary();
    let s_sum = sn_widgets::diff_summary(&s_diff);
    assert_eq!(s_sum.additions as usize, r_sum.additions);
    assert_eq!(s_sum.deletions as usize, r_sum.deletions);
    assert_eq!(s_sum.hunks as usize, r_sum.hunks);
    assert_eq!(s_sum.context_lines, 1);

    // Saturated VirtualViewport parity and forged line_count clamp
    let sat_heights = [u32::MAX / 2, u32::MAX / 2, 1, 100];
    let r_sat_vp = VirtualViewport::from_line_heights(&sat_heights, u32::MAX);
    let mut s_sat_vp = sn_widgets::viewport_new(u32::MAX);
    for &h in &sat_heights {
        assert!(sn_widgets::viewport_push_line(&mut s_sat_vp, h));
    }
    let r_sat_vr = r_sat_vp.visible_range();
    let s_sat_vr = sn_widgets::viewport_visible_range(&s_sat_vp);
    assert_eq!(
        (s_sat_vr.start_line as usize, s_sat_vr.end_line as usize),
        (r_sat_vr.start, r_sat_vr.end)
    );
    s_sat_vp.line_count = 999;
    assert!(sn_widgets::viewport_visible_range(&s_sat_vp).end_line <= 128);

    // Forged UnifiedDiff64 summary counter saturation
    s_diff.summary.additions = u32::MAX;
    s_diff.summary.deletions = u32::MAX;
    s_diff.summary.hunks = u32::MAX;
    s_diff.summary.context_lines = u32::MAX;
    for kind in [1u8, 2, 3, 0] {
        assert!(sn_widgets::diff_push_line(&mut s_diff, kind));
    }
    let s_sat_sum = sn_widgets::diff_summary(&s_diff);
    assert_eq!(s_sat_sum.additions, u32::MAX);
    assert_eq!(s_sat_sum.deletions, u32::MAX);
    assert_eq!(s_sat_sum.hunks, u32::MAX);
    assert_eq!(s_sat_sum.context_lines, u32::MAX);

    // Palette32 vs pn_widgets::CommandPaletteWidget ("git_open" scores 47 vs "go_top" 43)
    let labels = ["git_open", "go_top", "save_file", "git_diff"];
    let r_items: Vec<PaletteItem> = labels
        .iter()
        .enumerate()
        .map(|(i, label)| PaletteItem {
            id: i as u32,
            label: (*label).to_owned(),
            shortcut: String::new(),
            category: String::new(),
        })
        .collect();
    let mut r_pal = CommandPaletteWidget::new(2, "palette", r_items, 5);
    let mut s_pal = sn_widgets::palette_new(5);
    for label in &labels {
        let idx = sn_widgets::palette_push_empty_item(&mut s_pal);
        for &b in label.as_bytes() {
            assert!(sn_widgets::palette_append_label_byte(&mut s_pal, idx, b));
        }
    }
    let mut q_data = [0u8; 16];
    q_data[..2].copy_from_slice(b"go");
    let q = SrxArrU8_16 { data: q_data };
    for (idx, label) in labels.iter().enumerate() {
        let r_score = fuzzy_score("go", label);
        let s_m = sn_widgets::palette_score_item(&s_pal, idx as u32, q, 2);
        assert_eq!(s_m.matched != 0, r_score.is_some());
        if let Some(score) = r_score {
            assert_eq!(s_m.score, score);
        }
    }
    r_pal.set_query("go");
    assert_eq!(
        sn_widgets::palette_filter(&mut s_pal, q, 2) as usize,
        r_pal.matches().len()
    );
    assert_eq!(sn_widgets::palette_selected_item(&s_pal), 0);
    for _ in 0..3 {
        r_pal.move_down();
        let _ = sn_widgets::palette_move_down(&mut s_pal);
        assert_eq!(
            sn_widgets::palette_selected_item(&s_pal),
            r_pal.selected_item().map_or(u32::MAX, |it| it.id)
        );
    }
    for _ in 0..3 {
        r_pal.move_up();
        let _ = sn_widgets::palette_move_up(&mut s_pal);
        assert_eq!(
            sn_widgets::palette_selected_item(&s_pal),
            r_pal.selected_item().map_or(u32::MAX, |it| it.id)
        );
    }

    // Unicode case/diacritic/combining-mark/ligature folded fuzzy scoring parity.
    let u_labels = [
        "Café",
        "Cafe\u{0301}s",
        "Straße",
        "oﬃce",
        "_Þorn",
        "İstanbul",
        "naïve",
        "Æther",
        "a×b",
    ];
    let u_items: Vec<PaletteItem> = u_labels
        .iter()
        .enumerate()
        .map(|(i, label)| PaletteItem {
            id: i as u32,
            label: (*label).into(),
            shortcut: String::new(),
            category: String::new(),
        })
        .collect();
    let mut ru_pal = CommandPaletteWidget::new(3, "upalette", u_items, 9);
    let mut su_pal = sn_widgets::palette_new(9);
    for label in &u_labels {
        assert!(label.len() <= 16);
        let idx = sn_widgets::palette_push_empty_item(&mut su_pal);
        for &b in label.as_bytes() {
            assert!(sn_widgets::palette_append_label_byte(&mut su_pal, idx, b));
        }
    }
    for query in [
        "", "\u{0301}", "cafe", "cafes", "ss", "strasse", "ffi", "office", "th", "ist", "naive",
        "ae", "a×b", "zzz",
    ] {
        let mut qd = [0u8; 16];
        let qb = query.as_bytes();
        assert!(qb.len() <= 16);
        qd[..qb.len()].copy_from_slice(qb);
        let qu = SrxArrU8_16 { data: qd };
        for (idx, label) in u_labels.iter().enumerate() {
            let r_score = fuzzy_score(query, label);
            let s_m = sn_widgets::palette_score_item(&su_pal, idx as u32, qu, qb.len() as u32);
            assert_eq!(
                s_m.matched != 0,
                r_score.is_some(),
                "match mismatch for query={query:?} label={label:?}"
            );
            if let Some(score) = r_score {
                assert_eq!(
                    s_m.score, score,
                    "score mismatch for query={query:?} label={label:?}"
                );
            }
        }
        ru_pal.set_query(query);
        let s_count = sn_widgets::palette_filter(&mut su_pal, qu, qb.len() as u32) as usize;
        assert_eq!(
            s_count,
            ru_pal.matches().len(),
            "count mismatch for {query:?}"
        );
        for (rank, rm) in ru_pal.matches().iter().enumerate() {
            assert_eq!(
                su_pal.match_idx.data[rank] as usize, rm.item_idx,
                "rank {rank} mismatch for query={query:?}"
            );
            assert_eq!(
                su_pal.match_score.data[rank], rm.score,
                "rank {rank} score mismatch for query={query:?}"
            );
        }
    }
}

#[test]
fn pn_core_theme_pack_dual_run_bit_exact() {
    use pn_core::theme::{
        PRANGRI_DARK, PRANGRI_LIGHT, PRANGRI_METRICS, ThemeValidationError, composite_srgb_bps,
    };
    use pn_core::theme_pack::{
        THEME_PACK_HEADER_BYTES, THEME_PACK_PAYLOAD_BYTES, ThemePackError, decode_theme_pack_v1,
        encode_theme_pack_v1, parse_theme_pack_header_v1, theme_pack_fnv1a64,
    };

    assert_eq!(sn_core::theme_pack_verify(), 1);

    // 1. composite_srgb_bps across dark/light pairs and alpha_bps extremes.
    let pairs = [
        (PRANGRI_DARK.bg_hover, PRANGRI_DARK.bg_canvas),
        (PRANGRI_DARK.bg_active, PRANGRI_DARK.bg_elevated),
        (PRANGRI_LIGHT.bg_selection, PRANGRI_LIGHT.bg_canvas),
        (0xFFFF_FFFF, 0xFF00_0000),
        (0xFF00_0000, 0xFFFF_FFFF),
    ];
    for &(fg, bg) in &pairs {
        for &bps in &[0u16, 1, 3_500, 4_500, 5_000, 10_000, 15_000, u16::MAX] {
            assert_eq!(
                sn_core::theme_pack_composite_srgb_bps(fg, bg, bps),
                composite_srgb_bps(fg, bg, bps),
                "composite_srgb_bps mismatch for fg={fg:#x} bg={bg:#x} bps={bps}"
            );
        }
    }

    let to_arr = |bytes: &[u8]| -> SrxArrU8_256 {
        let mut arr = SrxArrU8_256 { data: [0u8; 256] };
        let n = bytes.len().min(256);
        arr.data[..n].copy_from_slice(&bytes[..n]);
        arr
    };

    let map_err = |err: ThemePackError| -> u8 {
        match err {
            ThemePackError::CapacityExceeded { .. } => 1,
            ThemePackError::TruncatedHeader => 2,
            ThemePackError::BadMagic => 3,
            ThemePackError::UnsupportedVersion(_) => 4,
            ThemePackError::UnsupportedFlags(_) => 5,
            ThemePackError::TruncatedPayload => 6,
            ThemePackError::ChecksumMismatch => 7,
            ThemePackError::InvalidPolarity(_) => 8,
            ThemePackError::InvalidBool(_) => 9,
            ThemePackError::Validation(ThemeValidationError::AntiSpoofRejected) => 10,
            ThemePackError::Validation(_) => 99,
        }
    };

    // 2. FNV-1a empty and "PNT1".
    let empty_arr = SrxArrU8_256 { data: [0u8; 256] };
    assert_eq!(
        sn_core::theme_pack_fnv1a64(&empty_arr, 0, 0),
        theme_pack_fnv1a64(&[])
    );
    let pnt1_arr = to_arr(b"PNT1");
    assert_eq!(
        sn_core::theme_pack_fnv1a64(&pnt1_arr, 0, 4),
        theme_pack_fnv1a64(b"PNT1")
    );

    // 3. Valid PRANGRI_DARK and PRANGRI_LIGHT round-trip parity.
    for &(tokens, expected_polarity) in &[(&PRANGRI_DARK, 0u8), (&PRANGRI_LIGHT, 1u8)] {
        let mut wire = Vec::new();
        let Ok(hdr) = encode_theme_pack_v1(tokens, &PRANGRI_METRICS, &mut wire) else {
            panic!("encode_theme_pack_v1");
        };
        let arr = to_arr(&wire);
        assert_eq!(
            sn_core::theme_pack_fnv1a64(
                &arr,
                THEME_PACK_HEADER_BYTES as u32,
                THEME_PACK_PAYLOAD_BYTES as u32
            ),
            hdr.fnv1a64
        );
        let parsed = sn_core::theme_pack_parse_header_v1(&arr, wire.len() as u32);
        assert_eq!(parsed.err_code, 0);
        assert_eq!(parsed.fnv1a64, hdr.fnv1a64);
        assert_eq!(parsed.payload_len, hdr.payload_len);
        assert_eq!(parsed.version, hdr.version);
        assert_eq!(parsed.flags, hdr.flags);

        let Ok(r_ds) = decode_theme_pack_v1(&wire) else {
            panic!("decode_theme_pack_v1");
        };
        let admitted = sn_core::theme_pack_admit_untrusted_v1(&arr, wire.len() as u32);
        assert_eq!(admitted.err_code, 0);
        assert_eq!(admitted.polarity, expected_polarity);
        assert_eq!(admitted.polarity, r_ds.tokens.polarity as u8);
    }

    // 4. Error parity across all header, checksum, polarity, bool, and anti-spoof mutations.
    let mut base_wire = Vec::new();
    let Ok(_) = encode_theme_pack_v1(&PRANGRI_DARK, &PRANGRI_METRICS, &mut base_wire) else {
        panic!("encode base");
    };
    let resign = |buf: &mut [u8]| {
        let h = theme_pack_fnv1a64(&buf[THEME_PACK_HEADER_BYTES..]);
        buf[12..20].copy_from_slice(&h.to_le_bytes());
    };

    // CapacityExceeded (4097 bytes)
    let big = vec![0u8; 4_097];
    let Err(r_cap) = parse_theme_pack_header_v1(&big) else {
        panic!("expected capacity err");
    };
    assert_eq!(
        sn_core::theme_pack_parse_header_v1(&empty_arr, 4_097).err_code,
        map_err(r_cap)
    );

    // TruncatedHeader (19 bytes)
    let Err(r_th) = parse_theme_pack_header_v1(&base_wire[..19]) else {
        panic!("expected truncated header");
    };
    assert_eq!(
        sn_core::theme_pack_parse_header_v1(&to_arr(&base_wire[..19]), 19).err_code,
        map_err(r_th)
    );

    // Header/checksum mutation cases
    let mut bad_magic = base_wire.clone();
    bad_magic[0] = b'X';
    let mut bad_ver = base_wire.clone();
    bad_ver[4..6].copy_from_slice(&2u16.to_le_bytes());
    let mut bad_flags = base_wire.clone();
    bad_flags[6..8].copy_from_slice(&1u16.to_le_bytes());
    let mut bad_len = base_wire.clone();
    bad_len[8..12].copy_from_slice(&196u32.to_le_bytes());
    let mut bad_crc = base_wire.clone();
    bad_crc[40] ^= 0xFF;

    for case in [&bad_magic, &bad_ver, &bad_flags, &bad_len, &bad_crc] {
        let Err(r_err) = decode_theme_pack_v1(case) else {
            panic!("expected decode error");
        };
        let s_out = sn_core::theme_pack_admit_untrusted_v1(&to_arr(case), case.len() as u32);
        assert_eq!(s_out.err_code, map_err(r_err));
    }

    // Payload mutations (re-signed so checksum passes and payload checks execute)
    let mut bad_pol = base_wire.clone();
    bad_pol[20] = 2;
    resign(&mut bad_pol);

    let mut bad_bool = base_wire.clone();
    bad_bool[143] = 2;
    resign(&mut bad_bool);

    // Precedence check: BOTH translucent color AND invalid bool -> must return InvalidBool (9)
    let mut bool_and_alpha = base_wire.clone();
    bool_and_alpha[24] = 0x80;
    bool_and_alpha[144] = 7;
    resign(&mut bool_and_alpha);

    let mut bad_alpha = base_wire.clone();
    bad_alpha[24] = 0x7F;
    resign(&mut bad_alpha);

    let mut bad_focus = base_wire.clone();
    bad_focus[81..85].copy_from_slice(&0xFFFF_00FFu32.to_le_bytes());
    resign(&mut bad_focus);

    let mut bad_focus_outer = base_wire.clone();
    bad_focus_outer[85..89].copy_from_slice(&0xFF00_0000u32.to_le_bytes());
    resign(&mut bad_focus_outer);

    let mut bad_reduced = base_wire.clone();
    bad_reduced[143] = 1;
    resign(&mut bad_reduced);

    let mut bad_cvd = base_wire.clone();
    bad_cvd[144] = 1;
    resign(&mut bad_cvd);

    let mut bad_hover_bps = base_wire.clone();
    bad_hover_bps[137..139].copy_from_slice(&10_001u16.to_le_bytes());
    resign(&mut bad_hover_bps);

    let mut bad_lh = base_wire.clone();
    bad_lh[147..149].copy_from_slice(&10u16.to_le_bytes());
    resign(&mut bad_lh);

    let mut bad_body = base_wire.clone();
    bad_body[157..159].copy_from_slice(&11u16.to_le_bytes());
    resign(&mut bad_body);

    let mut bad_focus_px = base_wire.clone();
    bad_focus_px[183..185].copy_from_slice(&1u16.to_le_bytes());
    resign(&mut bad_focus_px);

    let mut bad_spread = base_wire.clone();
    bad_spread[187..189].copy_from_slice(&17u16.to_le_bytes());
    resign(&mut bad_spread);

    let mut bad_blur = base_wire.clone();
    bad_blur[189..191].copy_from_slice(&49u16.to_le_bytes());
    resign(&mut bad_blur);

    let mut bad_elev_bps = base_wire.clone();
    bad_elev_bps[191..193].copy_from_slice(&10_001u16.to_le_bytes());
    resign(&mut bad_elev_bps);

    for case in [
        &bad_pol,
        &bad_bool,
        &bool_and_alpha,
        &bad_alpha,
        &bad_focus,
        &bad_focus_outer,
        &bad_reduced,
        &bad_cvd,
        &bad_hover_bps,
        &bad_lh,
        &bad_body,
        &bad_focus_px,
        &bad_spread,
        &bad_blur,
        &bad_elev_bps,
    ] {
        let Err(r_err) = decode_theme_pack_v1(case) else {
            panic!("expected payload decode/anti-spoof error");
        };
        let s_out = sn_core::theme_pack_admit_untrusted_v1(&to_arr(case), case.len() as u32);
        assert_eq!(s_out.err_code, map_err(r_err));
    }
}
