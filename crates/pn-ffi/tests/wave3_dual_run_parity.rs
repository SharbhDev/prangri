//! Live dual-run parity tests comparing linked Wave 3 Shulni packages
//! (`wave3/pn_seam`, `wave3/pn_core`, `wave3/pn_widgets`, `wave3/pn_layout`)
//! against the pure-Rust oracle crates.

#![cfg(feature = "link-wave3")]

use pn_core::{
    DisplayOp, GpuBackend, NormalizedTileGrid, OverlayDispatcher, OverlayEntry, OverlayLayer, Rect,
    RenderBackend, RenderBand, SafetyDecision, SrxDisplayList, TileSlot, UiTelemetryEvent,
    UiTelemetrySink, WebGpuFallbackReason, WebRenderBackend, oled_shift_px,
};
use pn_diff::{
    DiffError, PixelDiffConfig, PpmError, SWATCH_SHEET_HEIGHT, SWATCH_SHEET_WIDTH, decode_ppm,
    diff_surfaces, render_diff_heatmap, render_theme_swatch_sheet,
};
use pn_ffi::wave3::{
    SrxArrU8_16, SrxArrU8_32, SrxArrU8_64, SrxArrU8_128, SrxArrU8_256, SrxArrU32_8,
    SrxDtnSpoolHudPod, SrxG14SamplePod, SrxHostCapsPod, SrxKeyChordPod, SrxOverlayStack32,
    SrxSafetyCardColorsPod, SrxShmFrameHeader, SrxSplitRect, SrxSwatchColorsPod, core as sn_core,
    diff as sn_diff, layout as sn_layout, platform as sn_platform, render as sn_render,
    sbc as sn_sbc, seam as sn_seam, shell as sn_shell, web as sn_web, widgets as sn_widgets,
};
use pn_layout::{
    ByteOffset, CharOffset, FlexDirection, HeightIndex, LineRenderPath, OwnerId, SignalGraph,
    Utf16UnitOffset, byte_to_char_offset, byte_to_utf16_offset, char_to_byte_offset, classify_line,
    display_cell_width, split_pane_rects, utf16_to_byte_offset, wrap_line_cells,
};
use pn_platform::{
    ClipboardPayload, GpuRecoveryController, HostCapabilities, KeyAction, KeyChord, KeyContext,
    KeybindingResolver, MAX_SEQLOCK_RETRIES, PACKED_VIEWPORT_MAGIC, PACKED_VIEWPORT_VERSION,
    PackedViewportFrameV1, PackedViewportReader, QuarantineError, RecoveryOutcome,
    SanitizedClipboard, ShmError, quarantine_clipboard, viewport_fnv1a64,
};
use pn_render::{
    CachedTile, FramePacer, MAX_FAILOVER_MS, MAX_REINIT_MS, PacingMode, RgbaSurface,
    SoftwareCompositor, VectorTileCache, WebGpuFailoverMachine,
};
use pn_sbc::{
    ALL_THEMES, C8Palette, Cell, DirtyGrid, FocusRing, G14BudgetSample, GLYPH_HEIGHT, GLYPH_WIDTH,
    KeyEvent, PaneId, PixelColor, PlaneCaps, RiskTier, SbcFramebuffer, SbcScene, SbcThemeId,
    WorkspaceKind, build_theme_palette, decode_ansi_keys, evaluate_g14_budget, pack_rgb565,
    sbc_safety_badge, sbc_swap_acquire_back, sbc_swap_can_write_slot, sbc_swap_init,
    sbc_swap_present, sbc_swap_release, theme_swatches, unpack_rgb565,
};
use pn_seam::{FrameArena, IntentQueue, MAX_INTENT_QUEUE, PaneEpochArena, UiIntent};
use pn_widgets::{
    APPROVAL_ESC_MICRO_HINT, CodeEditorWidget, CommandPaletteWidget, DiffLine, DiffLineKind,
    HitMap, PaintContext, PaletteItem, RenderContext, SCROLLBAR_WIDTH_PX, SafetyCapsuleCard,
    SurfaceProfile, TileWallboardWidget, UnifiedDiffWidget, VirtualViewport, fuzzy_score,
    risk_tier_tag,
};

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
fn rollback_dual_run_soak_across_all_three_wave3_packages() -> Result<(), Box<dyn std::error::Error>>
{
    use pn_ffi::rollback::RuntimeBackend;

    let mode = RuntimeBackend::DualVerify;
    assert_eq!(mode.as_str(), "dual");

    let mut mismatches = 0u64;
    for step in 0..50u32 {
        // pn_seam
        let mut r_epoch = PaneEpochArena::new(WorkspaceKind::ThreadFirst);
        let mut s_epoch = sn_seam::observer_table_new(0);
        let r_h = r_epoch.register_observer(PaneId::Editor);
        let s_h = sn_seam::observer_register(&mut s_epoch, PaneId::Editor as u32)
            .map_err(|e| format!("register err {e}"))?;
        if r_epoch.is_live(r_h) != sn_seam::observer_is_live(&s_epoch, s_h) {
            mismatches += 1;
        }
        let r_rec = r_epoch.morph_workspace(WorkspaceKind::IdeFull);
        let s_rec = sn_seam::observer_morph_workspace(&mut s_epoch, 1) as usize;
        if r_rec != s_rec {
            mismatches += 1;
        }

        // pn_core
        let mut r_ov = OverlayDispatcher::new();
        let mut s_ov = sn_core::overlay_stack_new();
        let b = Rect::new(0, 0, 100, 50);
        r_ov.push(OverlayEntry {
            id: u64::from(step) + 1,
            layer: OverlayLayer::EmbeddedWebView,
            title: "w".into(),
            bounds: b,
            traps_focus: false,
        })?;
        let _ = sn_core::overlay_push(&mut s_ov, u64::from(step) + 1, 0, false);
        r_ov.push(OverlayEntry {
            id: u64::from(step) + 100,
            layer: OverlayLayer::SafetyModal,
            title: "m".into(),
            bounds: b,
            traps_focus: true,
        })?;
        let _ = sn_core::overlay_push(&mut s_ov, u64::from(step) + 100, 4, true);
        if r_ov.is_webview_occluded() != sn_core::overlay_is_webview_occluded(&s_ov) {
            mismatches += 1;
        }

        // pn_widgets
        let mut r_vp = VirtualViewport::from_line_heights(&[20, 10, 20, 10, 20], 40);
        let mut s_vp = sn_widgets::viewport_new(40);
        for h in [20u32, 10, 20, 10, 20] {
            let _ = sn_widgets::viewport_push_line(&mut s_vp, h);
        }
        let delta = ((step % 5) as i32) * 10;
        r_vp.scroll_by(delta);
        if sn_widgets::viewport_scroll_by(&mut s_vp, delta) != r_vp.scroll_y_px() {
            mismatches += 1;
        }
    }
    assert_eq!(mismatches, 0);
    Ok(())
}

#[test]
fn pn_layout_dual_run_matches_rust_oracle() {
    assert_eq!(sn_layout::ver_surf_36_text_verify(), 1);
    assert_eq!(sn_layout::ver_surf_36_heights_verify(), 1);
    assert_eq!(sn_layout::g12_flex_split_verify(), 1);

    let samples = [
        "hello",
        "A🚀日",
        "a\u{0301}b",
        "مرحبا",
        "한글 test",
        "शर्भ",
        "漢\u{0301}a",
    ];
    for sample in &samples {
        let mut s_line = sn_layout::line_new();
        for &b in sample.as_bytes() {
            assert!(sn_layout::line_push_byte(&mut s_line, b));
        }
        let expected_path = match classify_line(sample) {
            LineRenderPath::MonospaceGlyphGrid => 0u32,
            LineRenderPath::ShapedComplex => 1u32,
        };
        assert_eq!(sn_layout::classify_line(&s_line), expected_path);

        for byte_off in 0..=sample.len() {
            let r_ch = byte_to_char_offset(sample, ByteOffset(byte_off));
            let s_ch = sn_layout::byte_to_char_offset(&s_line, byte_off as u32);
            assert_eq!(s_ch.found != 0, r_ch.is_some());
            if let Some(c) = r_ch {
                assert_eq!(s_ch.offset as usize, c.0);
            }

            let r_u16 = byte_to_utf16_offset(sample, ByteOffset(byte_off));
            let s_u16 = sn_layout::byte_to_utf16_offset(&s_line, byte_off as u32);
            assert_eq!(s_u16.found != 0, r_u16.is_some());
            if let Some(u) = r_u16 {
                assert_eq!(s_u16.offset as usize, u.0);
            }
        }

        let max_chars = sample.chars().count();
        for ch_off in 0..=(max_chars + 1) {
            let r_b = char_to_byte_offset(sample, CharOffset(ch_off));
            let s_b = sn_layout::char_to_byte_offset(&s_line, ch_off as u32);
            assert_eq!(s_b.found != 0, r_b.is_some());
            if let Some(b) = r_b {
                assert_eq!(s_b.offset as usize, b.0);
            }
        }

        let max_u16 = sample.encode_utf16().count();
        for u16_off in 0..=(max_u16 + 1) {
            let r_b = utf16_to_byte_offset(sample, Utf16UnitOffset(u16_off));
            let s_b = sn_layout::utf16_to_byte_offset(&s_line, u16_off as u32);
            assert_eq!(s_b.found != 0, r_b.is_some());
            if let Some(b) = r_b {
                assert_eq!(s_b.offset as usize, b.0);
            }
        }

        for ch in sample.chars() {
            assert_eq!(
                sn_layout::display_cell_width(ch as u32),
                display_cell_width(ch)
            );
        }

        for max_cols in [1u32, 3, 4, 8] {
            let r_spans = wrap_line_cells(sample, max_cols);
            let s_spans = sn_layout::wrap_line_cells(&s_line, max_cols);
            assert_eq!(s_spans.count as usize, r_spans.len());
            for (i, &(rs, re)) in r_spans.iter().enumerate() {
                assert_eq!(s_spans.starts.data[i] as usize, rs);
                assert_eq!(s_spans.ends.data[i] as usize, re);
            }
        }
    }

    // HeightIndex parity (including zero-height lines and past-end visible_range)
    let heights = [20u32, 0, 10, 30, 0, 0, 15, 25];
    let r_hi = HeightIndex::from_line_heights(&heights);
    let mut s_hi = sn_layout::height_index_new();
    for &h in &heights {
        assert!(sn_layout::height_index_push(&mut s_hi, h));
    }
    assert_eq!(sn_layout::height_index_total(&s_hi), r_hi.total_height_px());
    for line in 0..=(heights.len() + 1) {
        let r_y = r_hi.y_of_line(line);
        let s_y = sn_layout::height_index_y_of_line(&s_hi, line as u32);
        assert_eq!(s_y.found != 0, r_y.is_some());
        if let Some(y) = r_y {
            assert_eq!(s_y.offset, y);
        }
    }
    for y_px in 0..=105u32 {
        let r_hit = r_hi.line_at_y(y_px);
        let s_hit = sn_layout::height_index_line_at_y(&s_hi, y_px);
        assert_eq!(s_hit.found != 0, r_hit.is_some());
        if let Some((li, off)) = r_hit {
            assert_eq!((s_hit.line_idx as usize, s_hit.offset_in_line), (li, off));
        }
    }
    for (scroll, vh) in [(0u32, 25u32), (15, 20), (20, 0), (100, 50), (0, 200)] {
        let r_vr = r_hi.visible_range(scroll, vh);
        let s_vr = sn_layout::height_index_visible_range(&s_hi, scroll, vh);
        assert_eq!(
            (s_vr.start as usize, s_vr.end as usize),
            (r_vr.start, r_vr.end)
        );
    }

    // Saturated HeightIndex parity across u32::MAX viewport and scroll bounds
    let sat_heights = [u32::MAX / 2, u32::MAX / 2, 1, 100];
    let r_sat = HeightIndex::from_line_heights(&sat_heights);
    let mut s_sat = sn_layout::height_index_new();
    for &h in &sat_heights {
        assert!(sn_layout::height_index_push(&mut s_sat, h));
    }
    assert_eq!(
        sn_layout::height_index_total(&s_sat),
        r_sat.total_height_px()
    );
    for (scroll, vh) in [
        (0u32, u32::MAX),
        (10, u32::MAX),
        (u32::MAX / 2, u32::MAX),
        (u32::MAX - 1, 1),
        (u32::MAX - 1, 2),
        (u32::MAX, 10),
    ] {
        let r_vr = r_sat.visible_range(scroll, vh);
        let s_vr = sn_layout::height_index_visible_range(&s_sat, scroll, vh);
        assert_eq!(
            (s_vr.start as usize, s_vr.end as usize),
            (r_vr.start, r_vr.end)
        );
    }

    // 2-, 3-, and 4-pane integer split parity
    struct SplitCase<'a> {
        iw: &'a [u32],
        fw: &'a [f32],
        dir: FlexDirection,
        is_col: bool,
        gap: u32,
    }
    let cases = [
        SplitCase {
            iw: &[300, 700],
            fw: &[0.3, 0.7],
            dir: FlexDirection::Row,
            is_col: false,
            gap: 8,
        },
        SplitCase {
            iw: &[250, 500, 250],
            fw: &[0.25, 0.5, 0.25],
            dir: FlexDirection::Row,
            is_col: false,
            gap: 4,
        },
        SplitCase {
            iw: &[100, 200, 300, 400],
            fw: &[0.1, 0.2, 0.3, 0.4],
            dir: FlexDirection::Column,
            is_col: true,
            gap: 6,
        },
    ];
    for case in cases {
        let r_rects = split_pane_rects(Rect::new(10, 20, 640, 480), case.dir, case.fw, case.gap);
        let mut w_data = [0u32; 8];
        w_data[..case.iw.len()].copy_from_slice(case.iw);
        let s_out = sn_layout::split_pane_rects_8(
            SrxSplitRect {
                x: 10,
                y: 20,
                width: 640,
                height: 480,
            },
            case.is_col,
            SrxArrU32_8 { data: w_data },
            case.iw.len() as u32,
            case.gap,
        );
        assert_eq!(s_out.count as usize, r_rects.len());
        for (i, rr) in r_rects.iter().enumerate() {
            assert_eq!(s_out.x.data[i], rr.x);
            assert_eq!(s_out.y.data[i], rr.y);
            assert_eq!(s_out.width.data[i], rr.width);
            assert_eq!(s_out.height.data[i], rr.height);
        }
    }

    // Extreme-extent parity against Rust `fit_rect` (P-06).
    let extreme_cases = [
        (
            Rect::new(0, 0, u32::MAX, 100),
            FlexDirection::Row,
            false,
            &[250u32, 250, 500][..],
            &[0.25f32, 0.25, 0.50][..],
            0u32,
        ),
        (
            Rect::new(i32::MAX - 10, 0, 100, 100),
            FlexDirection::Row,
            false,
            &[500u32, 500][..],
            &[0.5f32, 0.5][..],
            0u32,
        ),
        (
            Rect::new(-1_000_000_000, 0, u32::MAX, 100),
            FlexDirection::Row,
            false,
            &[750u32, 250][..],
            &[0.75f32, 0.25][..],
            0u32,
        ),
        (
            Rect::new(0, i32::MAX - 10, u32::MAX, 100),
            FlexDirection::Column,
            true,
            &[500u32, 500][..],
            &[0.5f32, 0.5][..],
            0u32,
        ),
    ];
    for (container, dir, is_col, iw, fw, gap) in extreme_cases {
        let r_rects = split_pane_rects(container, dir, fw, gap);
        let mut w_data = [0u32; 8];
        w_data[..iw.len()].copy_from_slice(iw);
        let s_out = sn_layout::split_pane_rects_8(
            SrxSplitRect {
                x: container.x,
                y: container.y,
                width: container.width,
                height: container.height,
            },
            is_col,
            SrxArrU32_8 { data: w_data },
            iw.len() as u32,
            gap,
        );
        assert_eq!(s_out.count as usize, r_rects.len());
        for (i, rr) in r_rects.iter().enumerate() {
            assert_eq!(s_out.x.data[i], rr.x);
            assert_eq!(s_out.y.data[i], rr.y);
            assert_eq!(s_out.width.data[i], rr.width);
            assert_eq!(s_out.height.data[i], rr.height);
        }
    }
}

#[test]
fn pn_widgets_safety_wallboard_and_editor_match_rust_oracle()
-> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(sn_widgets::safety_wallboard_verify(), 1);
    assert_eq!(sn_widgets::editor_verify(), 1);

    // SafetyCapsuleCard across all 4 RiskTiers x cvd_safe modes.
    for tier in [
        RiskTier::Low,
        RiskTier::Medium,
        RiskTier::High,
        RiskTier::Blocked,
    ] {
        assert_eq!(
            sn_widgets::safety_risk_tag_len(tier as u32) as usize,
            risk_tier_tag(tier).len()
        );
        for cvd_safe in [false, true] {
            let mut r_card = SafetyCapsuleCard::new(1, "Action", "Summary", tier, cvd_safe);
            let mut s_card = sn_widgets::safety_card_new(tier as u32, cvd_safe);
            let badge = r_card.badge();
            assert_eq!(s_card.bg_lut_idx, badge.bg_lut_idx);
            assert_eq!(s_card.fg_lut_idx, badge.fg_lut_idx);
            assert_eq!(s_card.border_lut_idx, badge.border_lut_idx);
            assert_eq!(s_card.sealed, badge.sealed);

            let _ = r_card.handle_escape_blocked();
            assert!(sn_widgets::safety_handle_escape_blocked(&mut s_card));
            assert_eq!(r_card.is_esc_hint_visible(), s_card.esc_hint_visible != 0);

            assert_eq!(
                r_card.toggle_minimize(),
                sn_widgets::safety_toggle_minimize(&mut s_card)
            );
            assert_eq!(r_card.is_minimized(), s_card.minimized != 0);
            assert_eq!(r_card.is_esc_hint_visible(), s_card.esc_hint_visible != 0);
            assert!(!sn_widgets::safety_handle_escape_blocked(&mut s_card));
        }
    }

    // TileWallboardWidget 5% overscan inset and OLED shift on 1920x1080.
    let viewport = Rect::new(0, 0, 1920, 1080);
    let r_safe = TileWallboardWidget::safe_inset_rect(viewport);
    let s_safe = sn_widgets::tv_safe_inset(viewport.x, viewport.y, viewport.width, viewport.height);
    assert_eq!(
        (s_safe.x, s_safe.y, s_safe.w, s_safe.h),
        (r_safe.x, r_safe.y, r_safe.width, r_safe.height)
    );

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
    let grid = NormalizedTileGrid::new(2, 2, tiles)?;
    let mut r_wall = TileWallboardWidget::new(2, "Wallboard", grid);
    r_wall.advance_oled_tick();
    let (dx, dy) = oled_shift_px(r_wall.oled_tick(), viewport.width, viewport.height);
    for (tile, r_rect) in r_wall.tile_rects(viewport) {
        let s_rect = sn_widgets::tv_tile_rect(
            s_safe,
            2,
            2,
            u32::from(tile.col),
            u32::from(tile.row),
            u32::from(tile.col_span),
            u32::from(tile.row_span),
            dx,
            dy,
        );
        assert_eq!(
            (s_rect.x, s_rect.y, s_rect.w, s_rect.h),
            (r_rect.x, r_rect.y, r_rect.width, r_rect.height)
        );
    }

    // CodeEditorWidget vs CodeEditor128 (paint stats, caret scroll, IME buffer_rev freeze).
    let lines = vec![
        "fn main() {}".to_owned(),
        "let x = 1;".to_owned(),
        "नमस्ते".to_owned(),
        "let y = 2;".to_owned(),
        "مرحبا".to_owned(),
        "end".to_owned(),
    ];
    let viewport_h = 48u32;
    let mut r_ed = CodeEditorWidget::new(3, "Editor", lines.clone(), viewport_h);
    let mut s_ed = sn_widgets::editor_new(viewport_h, GLYPH_HEIGHT as u32);
    for line in &lines {
        let complex = matches!(classify_line(line), LineRenderPath::ShapedComplex);
        assert!(sn_widgets::editor_push_line(
            &mut s_ed,
            line.len() as u32,
            complex
        ));
    }
    assert_eq!(
        sn_widgets::editor_total_height(&s_ed),
        r_ed.viewport().total_height_px()
    );
    assert_eq!(
        sn_widgets::editor_max_scroll(&s_ed),
        r_ed.viewport().max_scroll_y_px()
    );

    assert!(r_ed.set_caret(2, ByteOffset(0)));
    assert!(sn_widgets::editor_set_caret(&mut s_ed, 2, 0));
    assert!(sn_widgets::editor_set_selection(&mut s_ed, true, 1, 2));
    assert_eq!(s_ed.has_selection, 1);

    // Edit outside IME advances buffer_rev; edit during IME freezes buffer_rev.
    assert_eq!(sn_widgets::editor_record_edit(&mut s_ed), 1);
    r_ed.set_ime_preedit(true);
    assert!(sn_widgets::editor_set_ime_preedit(&mut s_ed, true));
    assert_eq!(sn_widgets::editor_record_edit(&mut s_ed), 1);

    // Editor buffer_rev saturation and forged line_count clamp
    let prev_rev = s_ed.buffer_rev;
    let prev_lc = s_ed.line_count;
    assert!(!sn_widgets::editor_set_ime_preedit(&mut s_ed, false));
    s_ed.buffer_rev = u64::MAX;
    assert_eq!(sn_widgets::editor_record_edit(&mut s_ed), u64::MAX);
    s_ed.line_count = 999;
    assert!(!sn_widgets::editor_set_selection(&mut s_ed, true, 128, 0));
    s_ed.buffer_rev = prev_rev;
    s_ed.line_count = prev_lc;
    assert!(sn_widgets::editor_set_ime_preedit(&mut s_ed, true));

    let mut list = SrxDisplayList::new();
    let r_stats = r_ed.paint(
        Rect::new(0, 0, 320, viewport_h),
        SbcThemeId::SharbhDark,
        &mut list,
    )?;
    let s_stats = sn_widgets::editor_paint_stats(&s_ed);
    assert_eq!(s_stats.visible_lines as usize, r_stats.visible_lines);
    assert_eq!(s_stats.glyph_slab_lines as usize, r_stats.glyph_slab_lines);
    assert_eq!(s_stats.shaped_run_lines as usize, r_stats.shaped_run_lines);
    assert_eq!(
        s_stats.ime_underline_emitted != 0,
        r_stats.ime_underline_emitted
    );

    // Clear IME and verify caret scrolling stays aligned.
    r_ed.set_ime_preedit(false);
    assert!(!sn_widgets::editor_set_ime_preedit(&mut s_ed, false));
    assert_eq!(sn_widgets::editor_record_edit(&mut s_ed), 2);
    assert!(r_ed.set_caret(5, ByteOffset(1)));
    assert!(sn_widgets::editor_set_caret(&mut s_ed, 5, 1));
    assert_eq!(s_ed.scroll_y_px, r_ed.viewport().scroll_y_px());
    Ok(())
}

fn assert_frames_bit_exact(
    label: &str,
    rust_comp: &SoftwareCompositor,
    shulni_comp: &SoftwareCompositor,
) -> Result<(), Box<dyn std::error::Error>> {
    let report = diff_surfaces(
        rust_comp.surface(),
        shulni_comp.surface(),
        PixelDiffConfig {
            max_channel_delta: 0,
            max_diff_ratio_ppm: 0,
        },
    )?;
    assert!(
        report.passed && report.diff_pixels == 0 && report.left_fnv1a64 == report.right_fnv1a64,
        "{label}: pixel diff mismatch: {}",
        report.to_json()
    );
    Ok(())
}

#[test]
fn wave3_widgets_pn_diff_frame_parity() -> Result<(), Box<dyn std::error::Error>> {
    let zero_damage: [Rect; 0] = [];
    let exact_bg = theme_swatches(SbcThemeId::SharbhDark).bg_canvas;

    // Scene 1: TileWallboardWidget vs wave3/pn_widgets tv_safe_inset/tv_tile_rect + pn_core offline.
    let tv_vp = Rect::new(0, 0, 320, 180);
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
    let mut r_grid = NormalizedTileGrid::new(2, 2, tiles.clone())?;
    r_grid.update_offline_duration(90);
    let mut r_wall = TileWallboardWidget::new(1, "Wallboard", r_grid);
    r_wall.advance_oled_tick();
    let mut r_tv_list = SrxDisplayList::new();
    let _ = r_wall.paint(tv_vp, SbcThemeId::SharbhDark, &mut r_tv_list)?;
    let mut r_tv_comp = SoftwareCompositor::new(tv_vp.width, tv_vp.height, exact_bg)?;
    r_tv_comp.set_glyph_buffer("STALE");
    r_tv_comp.submit_frame(&r_tv_list, &zero_damage)?;

    let mut s_grid = sn_core::tv_grid_new(2, 2).map_err(|e| format!("tv_grid_new err {e}"))?;
    for t in &tiles {
        sn_core::tv_grid_add_tile(&mut s_grid, t.id, t.col, t.row, t.col_span, t.row_span)
            .map_err(|e| format!("tv_grid_add_tile err {e}"))?;
    }
    assert_eq!(sn_core::tv_grid_update_offline(&mut s_grid, 90), 3);
    let s_safe = sn_widgets::tv_safe_inset(tv_vp.x, tv_vp.y, tv_vp.width, tv_vp.height);
    let (dx, dy) = oled_shift_px(1, tv_vp.width, tv_vp.height);
    let swatches = theme_swatches(SbcThemeId::SharbhDark);
    let mut s_tv_list = SrxDisplayList::new();
    for i in 0..s_grid.count as usize {
        let tid = s_grid.ids.data[i];
        let s_rect = sn_widgets::tv_tile_rect(
            s_safe,
            u32::from(s_grid.cols),
            u32::from(s_grid.rows),
            u32::from(s_grid.tx.data[i]),
            u32::from(s_grid.ty.data[i]),
            u32::from(s_grid.cw.data[i]),
            u32::from(s_grid.ch.data[i]),
            dx,
            dy,
        );
        let rect = Rect::new(s_rect.x, s_rect.y, s_rect.w, s_rect.h);
        let is_focused = s_grid.has_focus != 0 && s_grid.focused_id == tid;
        let is_stale = s_grid.stale.data[i] != 0;
        let border_color = if is_focused {
            swatches.accent
        } else {
            swatches.border
        };
        let bg_color = if is_stale {
            swatches.fg_muted
        } else {
            swatches.bg_recessed
        };
        s_tv_list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect,
                color_argb: border_color,
                radius_px: pn_widgets::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        let inner = Rect::new(
            rect.x.saturating_add(2),
            rect.y.saturating_add(2),
            rect.width.saturating_sub(4),
            rect.height.saturating_sub(4),
        );
        s_tv_list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: inner,
                color_argb: bg_color,
                radius_px: pn_widgets::CANONICAL_WIDGET_DEFAULTS
                    .card_radius_px
                    .saturating_sub(1),
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        if is_stale {
            s_tv_list.push(
                RenderBand::Chrome,
                DisplayOp::GlyphSlab {
                    rect: Rect::new(
                        inner.x.saturating_add(4),
                        inner.y.saturating_add(4),
                        inner.width.saturating_sub(8),
                        GLYPH_HEIGHT as u32,
                    ),
                    cols: 5,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: swatches.bg_canvas,
                    bg_argb: bg_color,
                    glyph_offset: 0,
                    glyph_len: 5,
                },
            )?;
        }
    }
    let mut s_tv_comp = SoftwareCompositor::new(tv_vp.width, tv_vp.height, exact_bg)?;
    s_tv_comp.set_glyph_buffer("STALE");
    s_tv_comp.submit_frame(&s_tv_list, &zero_damage)?;
    assert_frames_bit_exact("TileWallboardWidget", &r_tv_comp, &s_tv_comp)?;

    // Scene 2: SafetyCapsuleCard across SharbhDark (shadow) and HcDark (no shadow).
    let cap_bounds = Rect::new(16, 16, 288, 88);
    let cap_title = "Deploy Prod";
    let cap_summary = "Confirm";
    let cap_glyphs = format!(
        "{} {cap_title}{cap_summary}{APPROVAL_ESC_MICRO_HINT}",
        risk_tier_tag(RiskTier::High)
    );
    for theme in [SbcThemeId::SharbhDark, SbcThemeId::HcDark] {
        let clear = theme_swatches(theme).bg_canvas;
        let mut r_card = SafetyCapsuleCard::new(2, cap_title, cap_summary, RiskTier::High, true);
        let _ = r_card.handle_escape_blocked();
        let mut r_cap_list = SrxDisplayList::new();
        r_card.paint(cap_bounds, theme, &mut r_cap_list)?;
        let mut r_cap_comp = SoftwareCompositor::new(320, 120, clear)?;
        r_cap_comp.set_glyph_buffer(&cap_glyphs);
        r_cap_comp.submit_frame(&r_cap_list, &zero_damage)?;

        let mut s_card = sn_widgets::safety_card_new(RiskTier::High as u32, true);
        assert!(sn_widgets::safety_handle_escape_blocked(&mut s_card));
        let palette = build_theme_palette(theme);
        let bg = palette.get(s_card.bg_lut_idx).unwrap_or(0xFF3A_1010);
        let fg = palette.get(s_card.fg_lut_idx).unwrap_or(0xFFFF_FFFF);
        let border = palette.get(s_card.border_lut_idx).unwrap_or(0xFFFF_D166);
        let mut s_cap_list = SrxDisplayList::new();
        s_cap_list.begin_sealed_safety();
        s_cap_list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: cap_bounds,
                color_argb: border,
                radius_px: pn_widgets::CANONICAL_WIDGET_DEFAULTS.card_radius_px,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        let inner = Rect::new(
            cap_bounds.x.saturating_add(2),
            cap_bounds.y.saturating_add(2),
            cap_bounds.width.saturating_sub(4),
            cap_bounds.height.saturating_sub(4),
        );
        s_cap_list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: inner,
                color_argb: bg,
                radius_px: pn_widgets::CANONICAL_WIDGET_DEFAULTS
                    .card_radius_px
                    .saturating_sub(1),
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        let cols = (inner.width / (GLYPH_WIDTH as u32))
            .max(1)
            .min(u16::MAX as u32) as u16;
        let tag_len = sn_widgets::safety_risk_tag_len(s_card.risk_tier);
        let header_len = tag_len
            .saturating_add(1)
            .saturating_add(cap_title.len() as u32);
        s_cap_list.push(
            RenderBand::Overlay,
            DisplayOp::GlyphSlab {
                rect: Rect::new(
                    inner.x.saturating_add(4),
                    inner.y.saturating_add(4),
                    inner.width.saturating_sub(8),
                    GLYPH_HEIGHT as u32,
                ),
                cols,
                rows: 1,
                cell_w: GLYPH_WIDTH as u16,
                cell_h: GLYPH_HEIGHT as u16,
                fg_argb: fg,
                bg_argb: bg,
                glyph_offset: 0,
                glyph_len: header_len,
            },
        )?;
        let summary_len = cap_summary.len() as u32;
        s_cap_list.push(
            RenderBand::Overlay,
            DisplayOp::GlyphSlab {
                rect: Rect::new(
                    inner.x.saturating_add(4),
                    inner.y.saturating_add(4 + GLYPH_HEIGHT as i32),
                    inner.width.saturating_sub(8),
                    GLYPH_HEIGHT as u32,
                ),
                cols,
                rows: 1,
                cell_w: GLYPH_WIDTH as u16,
                cell_h: GLYPH_HEIGHT as u16,
                fg_argb: fg,
                bg_argb: bg,
                glyph_offset: header_len,
                glyph_len: summary_len,
            },
        )?;
        if s_card.esc_hint_visible != 0 {
            let hint_len = APPROVAL_ESC_MICRO_HINT.len() as u32;
            s_cap_list.push(
                RenderBand::Overlay,
                DisplayOp::GlyphSlab {
                    rect: Rect::new(
                        inner.x.saturating_add(4),
                        inner.y.saturating_add(4 + 2 * GLYPH_HEIGHT as i32),
                        inner.width.saturating_sub(8),
                        GLYPH_HEIGHT as u32,
                    ),
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: fg,
                    bg_argb: bg,
                    glyph_offset: header_len.saturating_add(summary_len),
                    glyph_len: hint_len,
                },
            )?;
        }
        let mut s_cap_comp = SoftwareCompositor::new(320, 120, clear)?;
        s_cap_comp.set_glyph_buffer(&cap_glyphs);
        s_cap_comp.submit_frame(&s_cap_list, &zero_damage)?;
        assert_frames_bit_exact("SafetyCapsuleCard", &r_cap_comp, &s_cap_comp)?;
    }

    // Scene 3: CodeEditorWidget vs wave3/pn_widgets CodeEditor128 + VirtualViewport128.
    let ed_bounds = Rect::new(0, 0, 320, 64);
    let lines = vec![
        "fn main() {}".to_owned(),
        "let x = 1;".to_owned(),
        "नमस्ते".to_owned(),
        "let y = 2;".to_owned(),
        "مرحبا".to_owned(),
        "end".to_owned(),
    ];
    let mut r_ed = CodeEditorWidget::new(3, "Editor", lines.clone(), ed_bounds.height);
    assert!(r_ed.set_caret(2, ByteOffset(0)));
    r_ed.set_ime_preedit(true);
    let mut r_ed_list = SrxDisplayList::new();
    let r_render = RenderContext::new(SbcThemeId::SharbhDark, SurfaceProfile::Desktop, false, 0);
    let mut r_glyph_buf = String::new();
    let mut r_shaped_runs: Vec<(u64, String)> = Vec::new();
    let mut r_hit_map = HitMap::new();
    let r_stats = {
        let mut ctx = PaintContext::new(
            &mut r_ed_list,
            &mut r_glyph_buf,
            &mut r_shaped_runs,
            &mut r_hit_map,
            None,
            &r_render,
        );
        r_ed.paint_with_context(ed_bounds, &mut ctx)?
    };
    let mut r_ed_comp = SoftwareCompositor::new(ed_bounds.width, ed_bounds.height, exact_bg)?;
    // The Rust side renders from the PaintContext glyph buffer; the hand-built `glyph_buf`
    // below feeds the Shulni-side op list and must start with the same visible bytes.
    let mut glyph_buf = String::new();
    for line in &lines {
        if matches!(classify_line(line), LineRenderPath::MonospaceGlyphGrid) {
            glyph_buf.push_str(line);
        }
    }
    assert!(glyph_buf.starts_with(r_glyph_buf.as_str()));
    r_ed_comp.set_glyph_buffer(&r_glyph_buf);
    // Register the PaintContext shaped-run table; the ShapedRun ops carry these table ids.
    for (run_id, text) in &r_shaped_runs {
        r_ed_comp.register_shaped_run(*run_id, text.as_str());
    }
    r_ed_comp.submit_frame(&r_ed_list, &zero_damage)?;

    let mut s_ed = sn_widgets::editor_new(ed_bounds.height, GLYPH_HEIGHT as u32);
    let mut s_vp = sn_widgets::viewport_new(ed_bounds.height);
    for line in &lines {
        let complex = matches!(classify_line(line), LineRenderPath::ShapedComplex);
        assert!(sn_widgets::editor_push_line(
            &mut s_ed,
            line.len() as u32,
            complex
        ));
        assert!(sn_widgets::viewport_push_line(
            &mut s_vp,
            GLYPH_HEIGHT as u32
        ));
    }
    assert!(sn_widgets::editor_set_caret(&mut s_ed, 2, 0));
    assert!(sn_widgets::editor_set_ime_preedit(&mut s_ed, true));
    let _ = sn_widgets::viewport_ensure_line_visible(&mut s_vp, 2);
    let s_range = sn_widgets::viewport_visible_range(&s_vp);
    let s_stats = sn_widgets::editor_paint_stats(&s_ed);
    assert_eq!(s_stats.visible_lines as usize, r_stats.visible_lines);
    assert_eq!(s_stats.glyph_slab_lines as usize, r_stats.glyph_slab_lines);
    assert_eq!(s_stats.shaped_run_lines as usize, r_stats.shaped_run_lines);
    assert_eq!(
        s_stats.ime_underline_emitted != 0,
        r_stats.ime_underline_emitted
    );

    let gutter_w = 40u32.min(ed_bounds.width / 4);
    let text_x = ed_bounds.x.saturating_add(gutter_w as i32);
    let text_w = ed_bounds
        .width
        .saturating_sub(gutter_w)
        .saturating_sub(SCROLLBAR_WIDTH_PX);
    let mut s_ed_list = SrxDisplayList::new();
    s_ed_list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: ed_bounds,
            color_argb: swatches.bg_canvas,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    )?;
    s_ed_list.push(
        RenderBand::Chrome,
        DisplayOp::HairlineRule {
            x0: text_x,
            y0: ed_bounds.y,
            x1: text_x,
            y1: ed_bounds.y.saturating_add(ed_bounds.height as i32),
            color_argb: swatches.border,
        },
    )?;
    s_ed_list.push(
        RenderBand::GlyphGrid,
        DisplayOp::ClipPush {
            rect: ed_bounds,
            radius_px: 0,
        },
    )?;
    let mut glyph_cursor = 0u32;
    // Mirror the PaintContext table: sequential ids from 1 in visible paint order.
    let mut s_shaped_runs: Vec<(u64, String)> = Vec::new();
    for line_idx in s_range.start_line..s_range.end_line {
        let i = line_idx as usize;
        let line = &lines[i];
        let y_rel =
            i64::from(line_idx.saturating_mul(s_ed.line_height_px)) - i64::from(s_ed.scroll_y_px);
        let y = ed_bounds.y.saturating_add(y_rel as i32);
        let row_rect = Rect::new(text_x, y, text_w, s_ed.line_height_px);
        let is_caret = line_idx == s_ed.caret_line;
        let row_bg = if is_caret {
            swatches.bg_recessed
        } else {
            swatches.bg_canvas
        };
        if is_caret {
            s_ed_list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: row_rect,
                    color_argb: swatches.bg_recessed,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )?;
        }
        if s_ed.is_complex.data[i] == 0 {
            let cols = (text_w / (GLYPH_WIDTH as u32)).max(1).min(u16::MAX as u32) as u16;
            let char_len = line.len() as u32;
            s_ed_list.push(
                RenderBand::GlyphGrid,
                DisplayOp::GlyphSlab {
                    rect: row_rect,
                    cols,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: s_ed.line_height_px as u16,
                    fg_argb: swatches.fg_primary,
                    bg_argb: row_bg,
                    glyph_offset: glyph_cursor,
                    glyph_len: char_len,
                },
            )?;
            glyph_cursor = glyph_cursor.saturating_add(char_len);
        } else {
            let run_id = (s_shaped_runs.len() as u64).saturating_add(1);
            s_shaped_runs.push((run_id, line.clone()));
            s_ed_list.push(
                RenderBand::GlyphGrid,
                DisplayOp::ShapedRun {
                    rect: row_rect,
                    fg_argb: swatches.fg_primary,
                    run_id,
                },
            )?;
        }
        if is_caret {
            let cx =
                text_x.saturating_add((s_ed.caret_col as i32).saturating_mul(GLYPH_WIDTH as i32));
            s_ed_list.push(
                RenderBand::GlyphGrid,
                DisplayOp::FillRect {
                    rect: Rect::new(cx, y, 2, s_ed.line_height_px),
                    color_argb: swatches.accent,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )?;
            if s_ed.ime_preedit_active != 0 {
                s_ed_list.push(
                    RenderBand::GlyphGrid,
                    DisplayOp::ImeUnderline {
                        x: cx,
                        y: y.saturating_add(s_ed.line_height_px.saturating_sub(2) as i32),
                        width: (GLYPH_WIDTH as u32).saturating_mul(2),
                        color_argb: swatches.accent,
                        dashed: true,
                    },
                )?;
            }
        }
    }
    s_ed_list.push(RenderBand::GlyphGrid, DisplayOp::ClipPop)?;
    let thumb = sn_widgets::viewport_scrollbar_thumb(
        &s_vp,
        ed_bounds.x,
        ed_bounds.y,
        ed_bounds.width,
        ed_bounds.height,
    );
    if thumb.visible != 0 {
        s_ed_list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(
                    thumb.bar_x,
                    ed_bounds.y,
                    SCROLLBAR_WIDTH_PX,
                    ed_bounds.height,
                ),
                color_argb: swatches.bg_recessed,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
        s_ed_list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(
                    thumb.bar_x,
                    thumb.thumb_y,
                    SCROLLBAR_WIDTH_PX,
                    thumb.thumb_h,
                ),
                color_argb: swatches.border,
                radius_px: 2,
                border_width_px: 0,
                border_argb: 0,
            },
        )?;
    }
    let mut s_ed_comp = SoftwareCompositor::new(ed_bounds.width, ed_bounds.height, exact_bg)?;
    s_ed_comp.set_glyph_buffer(&glyph_buf);
    for (run_id, text) in &s_shaped_runs {
        s_ed_comp.register_shaped_run(*run_id, text.as_str());
    }
    s_ed_comp.submit_frame(&s_ed_list, &zero_damage)?;
    assert_frames_bit_exact("CodeEditorWidget", &r_ed_comp, &s_ed_comp)?;
    Ok(())
}

struct NoopTelemetrySink;

impl UiTelemetrySink for NoopTelemetrySink {
    fn record(&mut self, _event: UiTelemetryEvent) {}
}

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
fn pn_platform_dual_run_matches_rust_oracle() {
    assert_eq!(sn_platform::recovery_verify(), 1);
    assert_eq!(sn_platform::shm_verify(), 1);
    assert_eq!(sn_platform::clipboard_verify(), 1);
    assert_eq!(sn_platform::keymap_verify(), 1);

    // GpuRecoveryController across all 5 CUJ 2 outcomes + 60 s sliding window expiry.
    let mut sink = NoopTelemetrySink;
    let scenarios = [
        (
            HostCapabilities {
                has_display: true,
                has_tty: true,
                software_fallback_ok: true,
                is_windows: false,
            },
            1u8,
            3u8,
            0i32,
        ),
        (
            HostCapabilities {
                has_display: true,
                has_tty: true,
                software_fallback_ok: true,
                is_windows: true,
            },
            1u8,
            4u8,
            0i32,
        ),
        (
            HostCapabilities {
                has_display: false,
                has_tty: true,
                software_fallback_ok: false,
                is_windows: false,
            },
            2u8,
            1u8,
            0i32,
        ),
        (
            HostCapabilities {
                has_display: false,
                has_tty: false,
                software_fallback_ok: false,
                is_windows: false,
            },
            3u8,
            1u8,
            75i32,
        ),
        (
            HostCapabilities {
                has_display: true,
                has_tty: false,
                software_fallback_ok: false,
                is_windows: false,
            },
            4u8,
            1u8,
            0i32,
        ),
    ];
    for &(caps, exp_out, exp_backend, exp_exit) in &scenarios {
        let mut r_rec = GpuRecoveryController::new("sess-1", GpuBackend::Vulkan);
        let mut s_rec = sn_platform::recovery_new(1);
        let s_caps = SrxHostCapsPod {
            has_display: u8::from(caps.has_display),
            has_tty: u8::from(caps.has_tty),
            software_fallback_ok: u8::from(caps.software_fallback_ok),
            is_windows: u8::from(caps.is_windows),
        };
        for ts in [1_000u64, 2_000, 3_000] {
            let r_out = r_rec.on_device_lost(ts, caps, &mut sink);
            let s_out = sn_platform::recovery_on_device_lost(&mut s_rec, ts, s_caps);
            let r_code = match r_out {
                RecoveryOutcome::ContinueHardware => 0u8,
                RecoveryOutcome::SwitchSoftware(_) => 1u8,
                RecoveryOutcome::LaunchTui { .. } => 2u8,
                RecoveryOutcome::ExitNonZeroWithAttachLog { .. } => 3u8,
                RecoveryOutcome::ShowCrashSafeDialog { .. } => 4u8,
            };
            assert_eq!(s_out.outcome, r_code);
            assert_eq!(s_out.recent_resets as usize, r_rec.recent_reset_count());
            assert_eq!(s_out.wal_flushes, r_rec.wal_flushes());
            if ts == 3_000 {
                assert_eq!(s_out.outcome, exp_out);
                assert_eq!(s_out.active_backend, exp_backend);
                assert_eq!(s_out.exit_code, exp_exit);
            }
        }
        // After 60 s window expires, recent reset count resets to 1 (ContinueHardware).
        let r_exp = r_rec.on_device_lost(100_000, caps, &mut sink);
        let s_exp = sn_platform::recovery_on_device_lost(&mut s_rec, 100_000, s_caps);
        assert_eq!(r_exp, RecoveryOutcome::ContinueHardware);
        assert_eq!(s_exp.outcome, 0);
        assert_eq!(s_exp.recent_resets, 1);
    }

    // Clock-regression pruning, exact 60,000 ms boundary, and wal_flushes saturation parity.
    let tui_caps = HostCapabilities {
        has_display: false,
        has_tty: true,
        software_fallback_ok: false,
        is_windows: false,
    };
    let s_tui_caps = SrxHostCapsPod {
        has_display: 0,
        has_tty: 1,
        software_fallback_ok: 0,
        is_windows: 0,
    };
    let map_outcome = |o: RecoveryOutcome| -> (u8, i32) {
        match o {
            RecoveryOutcome::ContinueHardware => (0, 0),
            RecoveryOutcome::SwitchSoftware(_) => (1, 0),
            RecoveryOutcome::LaunchTui { .. } => (2, 0),
            RecoveryOutcome::ExitNonZeroWithAttachLog { exit_code, .. } => (3, exit_code),
            RecoveryOutcome::ShowCrashSafeDialog { .. } => (4, 0),
        }
    };
    let mut r_skew = GpuRecoveryController::new("sess-skew", GpuBackend::Vulkan);
    let mut s_skew = sn_platform::recovery_new(1);
    for ts in [500_000u64, 10_000, 20_000, 30_000] {
        let (r_code, r_exit) = map_outcome(r_skew.on_device_lost(ts, tui_caps, &mut sink));
        let s_out = sn_platform::recovery_on_device_lost(&mut s_skew, ts, s_tui_caps);
        assert_eq!(s_out.outcome, r_code);
        assert_eq!(s_out.exit_code, r_exit);
        assert_eq!(s_out.recent_resets as usize, r_skew.recent_reset_count());
        assert_eq!(s_out.active_backend, 1);
        assert_eq!(s_out.wal_flushes, r_skew.wal_flushes());
    }
    let mut r_bnd = GpuRecoveryController::new("sess-bnd", GpuBackend::Vulkan);
    let mut s_bnd = sn_platform::recovery_new(1);
    for ts in [10_000u64, 70_000, 70_001] {
        let (r_code, _) = map_outcome(r_bnd.on_device_lost(ts, tui_caps, &mut sink));
        let s_out = sn_platform::recovery_on_device_lost(&mut s_bnd, ts, s_tui_caps);
        assert_eq!(s_out.outcome, r_code);
        assert_eq!(s_out.recent_resets as usize, r_bnd.recent_reset_count());
    }
    let mut s_sat = sn_platform::recovery_new(1);
    s_sat.wal_flushes = u64::MAX - 1;
    assert_eq!(
        sn_platform::recovery_on_device_lost(&mut s_sat, 1_000, s_tui_caps).wal_flushes,
        u64::MAX
    );
    assert_eq!(
        sn_platform::recovery_on_device_lost(&mut s_sat, 2_000, s_tui_caps).wal_flushes,
        u64::MAX
    );

    // PackedViewportReader seqlock parity + FNV-1a checksum parity.
    let bytes = b"hello world";
    let mut s_payload = sn_platform::shm_payload_new();
    for &b in bytes {
        assert!(sn_platform::shm_payload_push(&mut s_payload, b));
    }
    let r_hash = viewport_fnv1a64(80, 24, bytes);
    let s_hash = sn_platform::shm_viewport_fnv1a64(80, 24, &s_payload);
    assert_eq!(s_hash, r_hash);

    let r_frame = PackedViewportFrameV1 {
        magic: PACKED_VIEWPORT_MAGIC,
        version: PACKED_VIEWPORT_VERSION,
        generation: 2,
        cols: 80,
        rows: 24,
        payload: bytes.to_vec(),
        fnv1a64: r_hash,
    };
    let s_hdr = SrxShmFrameHeader {
        magic: PACKED_VIEWPORT_MAGIC,
        version: PACKED_VIEWPORT_VERSION,
        generation: 2,
        cols: 80,
        rows: 24,
        payload_len: bytes.len() as u32,
        fnv1a64: s_hash,
    };
    let mut r_reader = PackedViewportReader::new();
    let mut s_reader = sn_platform::shm_reader_new();
    assert!(
        r_reader
            .read_consistent(64, |_| (2, 2, r_frame.clone()))
            .is_ok()
    );
    let _ = sn_platform::shm_reader_begin(&mut s_reader);
    assert_eq!(
        sn_platform::shm_reader_step(&mut s_reader, 64, 2, 2, s_hdr, &s_payload),
        0
    );
    assert_eq!(s_reader.has_good, 1);
    assert_eq!(s_reader.last_fnv1a64, r_hash);

    // 4-retry exhaustion preserves last_good and increments dropped_stale_frames.
    let r_err = r_reader.read_consistent(64, |_| (1, 1, r_frame.clone()));
    assert_eq!(
        r_err,
        Err(ShmError::SeqlockExhausted {
            retries: MAX_SEQLOCK_RETRIES
        })
    );
    let _ = sn_platform::shm_reader_begin(&mut s_reader);
    for attempt in 0..MAX_SEQLOCK_RETRIES {
        let code = sn_platform::shm_reader_step(&mut s_reader, 64, 1, 1, s_hdr, &s_payload);
        if attempt + 1 < MAX_SEQLOCK_RETRIES {
            assert_eq!(code, 4);
        } else {
            assert_eq!(code, 6);
        }
    }
    assert_eq!(
        s_reader.dropped_stale_frames,
        r_reader.dropped_stale_frames()
    );

    // Bad magic / version / size / checksum checks.
    let mut bad_hdr = s_hdr;
    bad_hdr.magic = 0xDEAD_BEEF;
    let _ = sn_platform::shm_reader_begin(&mut s_reader);
    assert_eq!(
        sn_platform::shm_reader_step(&mut s_reader, 64, 2, 2, bad_hdr, &s_payload),
        1
    );
    let mut bad_ver = s_hdr;
    bad_ver.version = 99;
    assert_eq!(
        sn_platform::shm_reader_step(&mut s_reader, 64, 2, 2, bad_ver, &s_payload),
        2
    );
    assert_eq!(
        sn_platform::shm_reader_step(&mut s_reader, 4, 2, 2, s_hdr, &s_payload),
        3
    );
    let mut bad_sum = s_hdr;
    bad_sum.fnv1a64 ^= 1;
    assert_eq!(
        sn_platform::shm_reader_step(&mut s_reader, 64, 2, 2, bad_sum, &s_payload),
        5
    );

    // Torn read with corrupt magic and mismatched header generation must retry before magic check.
    let r_torn = PackedViewportFrameV1 {
        magic: 0,
        version: 99,
        generation: 3,
        cols: 0,
        rows: 0,
        payload: vec![0; 128],
        fnv1a64: 0,
    };
    let s_torn = SrxShmFrameHeader {
        magic: 0,
        version: 99,
        generation: 3,
        cols: 0,
        rows: 0,
        payload_len: 128,
        fnv1a64: 0,
    };
    let mut r_g4 = r_frame.clone();
    r_g4.generation = 4;
    let mut s_g4 = s_hdr;
    s_g4.generation = 4;
    assert_eq!(
        r_reader.read_consistent(64, |attempt| match attempt {
            0 => (4, 4, r_torn.clone()),
            _ => (4, 4, r_g4.clone()),
        }),
        Ok(&r_g4)
    );
    let _ = sn_platform::shm_reader_begin(&mut s_reader);
    assert_eq!(
        sn_platform::shm_reader_step(&mut s_reader, 64, 4, 4, s_torn, &s_payload),
        4
    );
    assert_eq!(
        sn_platform::shm_reader_step(&mut s_reader, 64, 4, 4, s_g4, &s_payload),
        0
    );
    assert_eq!(s_reader.last_generation, 4);

    // Torn reads with corrupt headers retry cleanly to a good frame (matches PR #280).
    let r_torn = PackedViewportFrameV1 {
        magic: 0,
        version: 99,
        generation: 3,
        cols: 0,
        rows: 0,
        payload: vec![0u8; 128],
        fnv1a64: 0,
    };
    let s_torn = SrxShmFrameHeader {
        magic: 0,
        version: 99,
        generation: 3,
        cols: 0,
        rows: 0,
        payload_len: 128,
        fnv1a64: 0,
    };
    let r_good4 = PackedViewportFrameV1 {
        generation: 4,
        ..r_frame.clone()
    };
    let s_good4 = SrxShmFrameHeader {
        generation: 4,
        ..s_hdr
    };
    assert!(
        r_reader
            .read_consistent(64, |attempt| match attempt {
                0 => (3, 3, r_torn.clone()),
                1 => (2, 4, r_torn.clone()),
                2 => (0, 0, r_torn.clone()),
                _ => (4, 4, r_good4.clone()),
            })
            .is_ok()
    );
    let _ = sn_platform::shm_reader_begin(&mut s_reader);
    assert_eq!(
        sn_platform::shm_reader_step(&mut s_reader, 64, 3, 3, s_torn, &s_payload),
        4
    );
    assert_eq!(
        sn_platform::shm_reader_step(&mut s_reader, 64, 2, 4, s_torn, &s_payload),
        4
    );
    assert_eq!(
        sn_platform::shm_reader_step(&mut s_reader, 64, 0, 0, s_torn, &s_payload),
        4
    );
    assert_eq!(
        sn_platform::shm_reader_step(&mut s_reader, 64, 4, 4, s_good4, &s_payload),
        0
    );
    // Stale rollback (generation 2 after committed generation 4) retries cleanly.
    let _ = sn_platform::shm_reader_begin(&mut s_reader);
    assert_eq!(
        sn_platform::shm_reader_step(&mut s_reader, 64, 2, 2, s_hdr, &s_payload),
        4
    );

    // Clipboard quarantine parity (CRLF norm, bracketed paste, C1 CSI, controls, BiDi/format/tags, UTF-8).
    let text_cases: &[(&[u8], u8)] = &[
        (b"hello\r\nworld\r!", 0),
        ("Café 日本語 🚀".as_bytes(), 0),
        (b"\x1b[200~evil\x1b[201~", 3),
        ("\u{009B}200~evil\u{009B}201~".as_bytes(), 3),
        (b"esc\x1b[31mred", 4),
        (b"del\x7fbyte", 4),
        (b"c1\xc2\x85next", 4),
        ("bidi\u{202E}spoof".as_bytes(), 4),
        ("zw\u{200B}sp".as_bytes(), 4),
        ("soft\u{00AD}hyphen".as_bytes(), 4),
        ("hangul\u{3164}fill".as_bytes(), 4),
        ("bom\u{FEFF}mark".as_bytes(), 4),
        ("fmt\u{206A}ctrl".as_bytes(), 4),
        ("ann\u{FFF9}mark".as_bytes(), 4),
        ("tag\u{E0001}char".as_bytes(), 4),
        (&[0xFF, 0xFE], 2),
    ];
    for &(raw, expected_code) in text_cases {
        let mut s_buf = sn_platform::clip_buf_new();
        for &b in raw {
            assert!(sn_platform::clip_buf_push(&mut s_buf, b));
        }
        let s_res = sn_platform::clip_quarantine_text(&s_buf);
        let r_res = quarantine_clipboard(ClipboardPayload::PlainText(raw.to_vec()));
        let r_code = match &r_res {
            Ok(_) => 0u8,
            Err(QuarantineError::OversizedPayload { .. }) => 1u8,
            Err(QuarantineError::InvalidUtf8) => 2u8,
            Err(QuarantineError::BracketedPasteEscape) => 3u8,
            Err(QuarantineError::ControlInjection) => 4u8,
            Err(QuarantineError::BlockedMime) => 5u8,
            Err(QuarantineError::MagicBytesMismatch) => 6u8,
        };
        assert_eq!(s_res.status, expected_code);
        assert_eq!(s_res.status, r_code);
        if let Ok(SanitizedClipboard::Text(t)) = r_res {
            assert_eq!(
                &s_res.out.bytes.data[..s_res.out.len as usize],
                t.as_bytes()
            );
        }
    }

    // PN-ASSURE-03 non-VS16 Variation Selectors & Cf invisible formats rejected; VS16 and neighbors preserved.
    for (hostile, exp_status) in [
        ("a\u{FE00}b", 4u8),
        ("a\u{FE0E}b", 4u8),
        ("a\u{E0100}b", 4u8),
        ("a\u{E01EF}b", 4u8),
        ("a\u{FE0F}b", 0u8),
        ("a\u{0600}b", 4u8),
        ("a\u{0605}b", 4u8),
        ("a\u{06DD}b", 4u8),
        ("a\u{070F}b", 4u8),
        ("a\u{0890}b", 4u8),
        ("a\u{0891}b", 4u8),
        ("a\u{08E2}b", 4u8),
        ("a\u{180B}b", 4u8),
        ("a\u{180D}b", 4u8),
        ("a\u{180E}b", 4u8),
        ("a\u{1BCA0}b", 4u8),
        ("a\u{1BCA3}b", 4u8),
        ("a\u{1D173}b", 4u8),
        ("a\u{1D17A}b", 4u8),
        ("a\u{05FF}b", 0u8),
        ("a\u{0710}b", 0u8),
        ("a\u{180A}b", 0u8),
    ] {
        let r_vs = quarantine_clipboard(ClipboardPayload::PlainText(hostile.as_bytes().to_vec()));
        let mut s_vs_buf = sn_platform::clip_buf_new();
        for &b in hostile.as_bytes() {
            assert!(sn_platform::clip_buf_push(&mut s_vs_buf, b));
        }
        let s_vs = sn_platform::clip_quarantine_text(&s_vs_buf);
        assert_eq!(s_vs.status, exp_status);
        match (r_vs, exp_status) {
            (Ok(SanitizedClipboard::Text(t)), 0) => {
                assert_eq!(&s_vs.out.bytes.data[..s_vs.out.len as usize], t.as_bytes());
            }
            (Err(QuarantineError::ControlInjection), 4) => {}
            (other, code) => panic!("clipboard VS16 parity mismatch: {other:?} vs {code}"),
        }
    }

    let png_hdr = [
        0x89u8, b'P', b'N', b'G', b'\r', b'\n', 0x1A, b'\n', 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    let jpg_hdr = [0xFFu8, 0xD8, 0xFF, 0xE0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let webp_hdr = [
        b'R', b'I', b'F', b'F', 1, 2, 3, 4, b'W', b'E', b'B', b'P', 0, 0, 0, 0,
    ];
    assert_eq!(
        sn_platform::clip_quarantine_image_magic(1, SrxArrU8_16 { data: png_hdr }, 16),
        0
    );
    assert_eq!(
        sn_platform::clip_quarantine_image_magic(2, SrxArrU8_16 { data: jpg_hdr }, 16),
        0
    );
    assert_eq!(
        sn_platform::clip_quarantine_image_magic(3, SrxArrU8_16 { data: webp_hdr }, 16),
        0
    );
    assert_eq!(
        sn_platform::clip_quarantine_image_magic(1, SrxArrU8_16 { data: jpg_hdr }, 16),
        6
    );
    assert_eq!(
        sn_platform::clip_quarantine_image_magic(0, SrxArrU8_16 { data: png_hdr }, 16),
        5
    );
    assert!(
        quarantine_clipboard(ClipboardPayload::Image {
            mime: "image/svg+xml".to_owned(),
            bytes: png_hdr.to_vec(),
        })
        .is_err()
    );

    // KeybindingResolver parity and SafetyModal isolation.
    let r_km = KeybindingResolver::with_defaults();
    let s_km = sn_platform::keymap_with_defaults();
    let map_act = |a: Option<KeyAction>| -> u8 {
        match a {
            None => 0,
            Some(KeyAction::FocusNext) => 1,
            Some(KeyAction::FocusPrev) => 2,
            Some(KeyAction::ToggleRail) => 3,
            Some(KeyAction::MorphWorkspace) => 4,
            Some(KeyAction::OpenCommandPalette) => 5,
            Some(KeyAction::DismissOverlay) => 6,
            Some(KeyAction::ConfirmSafetyModal) => 7,
            Some(KeyAction::MinimizeSafetyModal) => 8,
        }
    };
    let chords = [
        (
            KeyChord::plain(KeyEvent::Tab),
            SrxKeyChordPod {
                key_code: 1,
                ctrl: 0,
                alt: 0,
                shift: 0,
                meta: 0,
            },
        ),
        (
            KeyChord::plain(KeyEvent::BackTab),
            SrxKeyChordPod {
                key_code: 2,
                ctrl: 0,
                alt: 0,
                shift: 0,
                meta: 0,
            },
        ),
        (
            KeyChord::plain(KeyEvent::Escape),
            SrxKeyChordPod {
                key_code: 3,
                ctrl: 0,
                alt: 0,
                shift: 0,
                meta: 0,
            },
        ),
        (
            KeyChord::plain(KeyEvent::Enter),
            SrxKeyChordPod {
                key_code: 4,
                ctrl: 0,
                alt: 0,
                shift: 0,
                meta: 0,
            },
        ),
        (
            KeyChord::ctrl(KeyEvent::Char('b')),
            SrxKeyChordPod {
                key_code: 256 + u32::from(b'b'),
                ctrl: 1,
                alt: 0,
                shift: 0,
                meta: 0,
            },
        ),
        (
            KeyChord::ctrl(KeyEvent::Char('m')),
            SrxKeyChordPod {
                key_code: 256 + u32::from(b'm'),
                ctrl: 1,
                alt: 0,
                shift: 0,
                meta: 0,
            },
        ),
        (
            KeyChord::ctrl(KeyEvent::Char('p')),
            SrxKeyChordPod {
                key_code: 256 + u32::from(b'p'),
                ctrl: 1,
                alt: 0,
                shift: 0,
                meta: 0,
            },
        ),
        (
            KeyChord::alt(KeyEvent::Char('a')),
            SrxKeyChordPod {
                key_code: 256 + u32::from(b'a'),
                ctrl: 0,
                alt: 1,
                shift: 0,
                meta: 0,
            },
        ),
    ];
    for &(r_ctx, s_ctx) in &[
        (KeyContext::Global, 0u8),
        (KeyContext::Editor, 1u8),
        (KeyContext::Terminal, 2u8),
        (KeyContext::SafetyModal, 3u8),
    ] {
        for &(r_ch, s_ch) in &chords {
            assert_eq!(
                sn_platform::keymap_resolve(&s_km, s_ctx, s_ch),
                map_act(r_km.resolve(r_ctx, r_ch))
            );
        }
    }
}

#[test]
fn pn_diff_dual_run_matches_rust_oracle() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(sn_diff::pixeldiff_verify(), 1);
    assert_eq!(sn_diff::ppm_verify(), 1);
    assert_eq!(sn_diff::swatch_verify(), 1);

    // Dimension mismatch parity.
    let small = RgbaSurface::new(8, 8)?;
    let mut left = RgbaSurface::new(16, 16)?;
    left.clear(0xFF10_1820);
    assert!(matches!(
        diff_surfaces(&left, &small, PixelDiffConfig::default()),
        Err(DiffError::DimensionMismatch { .. })
    ));
    assert_eq!(sn_diff::pixeldiff_check_dims(16, 16, 8, 8), 1);
    assert_eq!(sn_diff::pixeldiff_check_dims(16, 16, 16, 16), 0);

    // Helper comparing Shulni streaming pixeldiff + heatmap against Rust oracle.
    let check_diff = |l: &RgbaSurface,
                      r: &RgbaSurface,
                      cfg: PixelDiffConfig|
     -> Result<(), Box<dyn std::error::Error>> {
        let rr = diff_surfaces(l, r, cfg)?;
        let rh = render_diff_heatmap(l, r, cfg.max_channel_delta)?;
        let mut acc = sn_diff::pixeldiff_init(
            l.width(),
            l.height(),
            cfg.max_channel_delta,
            cfg.max_diff_ratio_ppm,
        );
        for y in 0..l.height() {
            for x in 0..l.width() {
                let lp = l.get_pixel(x, y).ok_or("missing left pixel")?;
                let rp = r.get_pixel(x, y).ok_or("missing right pixel")?;
                let _ = sn_diff::pixeldiff_step(
                    &mut acc, lp[0], lp[1], lp[2], lp[3], rp[0], rp[1], rp[2], rp[3],
                );
                let got_argb = sn_diff::pixeldiff_heatmap_argb(
                    lp[0],
                    lp[1],
                    lp[2],
                    lp[3],
                    rp[0],
                    rp[1],
                    rp[2],
                    rp[3],
                    cfg.max_channel_delta,
                );
                let hp = rh.get_pixel(x, y).ok_or("missing heatmap pixel")?;
                let exp_argb = (u32::from(hp[3]) << 24)
                    | (u32::from(hp[0]) << 16)
                    | (u32::from(hp[1]) << 8)
                    | u32::from(hp[2]);
                assert_eq!(got_argb, exp_argb, "heatmap mismatch at ({x},{y})");
            }
        }
        let sr = sn_diff::pixeldiff_finish(&acc);
        assert_eq!(sr.width, rr.width);
        assert_eq!(sr.height, rr.height);
        assert_eq!(sr.total_pixels, rr.total_pixels);
        assert_eq!(sr.diff_pixels, rr.diff_pixels);
        assert_eq!(sr.diff_ratio_ppm, rr.diff_ratio_ppm);
        assert_eq!(sr.max_channel_delta_observed, rr.max_channel_delta_observed);
        assert_eq!(sr.mean_abs_delta_x100, rr.mean_abs_delta_x100);
        assert_eq!(sr.left_fnv1a64, rr.left_fnv1a64);
        assert_eq!(sr.right_fnv1a64, rr.right_fnv1a64);
        assert_eq!(sr.passed != 0, rr.passed);
        match rr.diff_bbox {
            None => assert_eq!(sr.has_bbox, 0),
            Some(bbox) => {
                assert_eq!(sr.has_bbox, 1);
                assert_eq!(sr.bbox_x, bbox.x);
                assert_eq!(sr.bbox_y, bbox.y);
                assert_eq!(sr.bbox_w, bbox.width);
                assert_eq!(sr.bbox_h, bbox.height);
            }
        }
        Ok(())
    };

    let mut right = left.clone();
    check_diff(&left, &right, PixelDiffConfig::default())?;

    // Single-pixel +10 red delta (tolerated and strict).
    let _ = right.blend_pixel(10, 12, 0xFF1A_1820);
    check_diff(
        &left,
        &right,
        PixelDiffConfig {
            max_channel_delta: 10,
            max_diff_ratio_ppm: 0,
        },
    )?;
    check_diff(&left, &right, PixelDiffConfig::default())?;

    // Add a high-delta pixel (+80 green) to exercise gold heatmap & multi-pixel bbox.
    let _ = right.blend_pixel(2, 4, 0xFF10_6820);
    check_diff(&left, &right, PixelDiffConfig::default())?;

    // PPM decoder parity.
    let load_ppm = |bytes: &[u8]| {
        let mut b = sn_diff::ppm_buf_new();
        for &byte in bytes {
            assert!(sn_diff::ppm_buf_push(&mut b, byte));
        }
        b
    };
    let mut tiny = RgbaSurface::new(4, 3)?;
    tiny.clear(0xFF10_2030);
    let _ = tiny.blend_pixel(2, 1, 0xFFE0_8040);
    let encoded = tiny.encode_ppm();
    let r_dec = decode_ppm(&encoded)?;
    let s_buf = load_ppm(&encoded);
    let s_hdr = sn_diff::ppm_parse_header_and_hash(&s_buf, encoded.len() as u32);
    assert_eq!(s_hdr.status, 0);
    assert_eq!(s_hdr.width, r_dec.width());
    assert_eq!(s_hdr.height, r_dec.height());
    assert_eq!(s_hdr.fnv1a64, r_dec.fnv1a64());
    for y in 0..r_dec.height() {
        for x in 0..r_dec.width() {
            let p = r_dec.get_pixel(x, y).ok_or("missing ppm pixel")?;
            let exp = (u32::from(p[3]) << 24)
                | (u32::from(p[0]) << 16)
                | (u32::from(p[1]) << 8)
                | u32::from(p[2]);
            assert_eq!(
                sn_diff::ppm_pixel_argb(&s_buf, s_hdr.data_offset, s_hdr.width, x, y),
                exp
            );
        }
    }

    let mut with_comment = b"P6\n# generated by test\n2 1\n# maxval\n255\n".to_vec();
    with_comment.extend_from_slice(&[10, 20, 30, 40, 50, 60]);
    let rc = decode_ppm(&with_comment)?;
    let sc_buf = load_ppm(&with_comment);
    let sc_hdr = sn_diff::ppm_parse_header_and_hash(&sc_buf, with_comment.len() as u32);
    assert_eq!(sc_hdr.status, 0);
    assert_eq!(sc_hdr.fnv1a64, rc.fnv1a64());

    let p3 = b"P3\n1 1\n255\n0 0 0";
    assert_eq!(decode_ppm(p3), Err(PpmError::InvalidMagic));
    assert_eq!(
        sn_diff::ppm_parse_header_and_hash(&load_ppm(p3), p3.len() as u32).status,
        1
    );
    let mv = b"P6\n1 1\n65535\n\x00\x00\x00";
    assert_eq!(decode_ppm(mv), Err(PpmError::UnsupportedMaxval(65535)));
    assert_eq!(
        sn_diff::ppm_parse_header_and_hash(&load_ppm(mv), mv.len() as u32).status,
        3
    );
    let zdim = b"P6\n0 1\n255\n";
    assert_eq!(
        decode_ppm(zdim),
        Err(PpmError::DimensionsOutOfBounds {
            width: 0,
            height: 1
        })
    );
    assert_eq!(
        sn_diff::ppm_parse_header_and_hash(&load_ppm(zdim), zdim.len() as u32).status,
        4
    );
    let short_payload = b"P6\n2 2\n255\n\x01\x02\x03";
    assert_eq!(
        decode_ppm(short_payload),
        Err(PpmError::PayloadLengthMismatch {
            expected: 12,
            actual: 3
        })
    );
    assert_eq!(
        sn_diff::ppm_parse_header_and_hash(&load_ppm(short_payload), short_payload.len() as u32)
            .status,
        5
    );

    // Strict PPM magic delimiter, comment control bytes, unterminated comment, and token delimiter.
    let no_delim = b"P61 1 255\n\x00\x00\x00";
    assert_eq!(decode_ppm(no_delim), Err(PpmError::InvalidMagic));
    assert_eq!(
        sn_diff::ppm_parse_header_and_hash(&load_ppm(no_delim), no_delim.len() as u32).status,
        1
    );
    for bad_hdr in [
        &b"P6\n# bad\x00c\n1 1\n255\n\x00\x00\x00"[..],
        &b"P6\n# bad\x7fc\n1 1\n255\n\x00\x00\x00"[..],
        &b"P6\n# unterminated"[..],
        &b"P6\n1x 1\n255\n\x00\x00\x00"[..],
    ] {
        assert_eq!(decode_ppm(bad_hdr), Err(PpmError::InvalidHeader));
        assert_eq!(
            sn_diff::ppm_parse_header_and_hash(&load_ppm(bad_hdr), bad_hdr.len() as u32).status,
            2
        );
    }

    // Overflow-free huge PixelDiffAcc arithmetic, bbox saturation, and step saturation.
    let huge_pd = pn_ffi::wave3::SrxPixelDiffAcc {
        diff_pixels: 8_000_000_000_000_000_001,
        sum_delta: 16_000_000_000_000_000_000,
        left_fnv1a64: 0,
        right_fnv1a64: 0,
        width: 4_000_000_000,
        height: 4_000_000_000,
        max_diff_ratio_ppm: 500_000,
        idx: 0,
        min_x: (i32::MAX as u32) + 1,
        min_y: 0,
        max_x: u32::MAX,
        max_y: u32::MAX,
        max_channel_delta: 0,
        max_delta_obs: 0,
    };
    let huge_rep = sn_diff::pixeldiff_finish(&huge_pd);
    assert_eq!(huge_rep.diff_ratio_ppm, 500_001);
    assert_eq!(huge_rep.mean_abs_delta_x100, 100);
    assert_eq!(huge_rep.bbox_x, i32::MAX);
    assert_eq!(huge_rep.bbox_h, u32::MAX);
    assert_eq!(huge_rep.passed, 0);

    let mut sat_pd = pn_ffi::wave3::SrxPixelDiffAcc {
        diff_pixels: u64::MAX,
        sum_delta: u64::MAX,
        left_fnv1a64: 0,
        right_fnv1a64: 0,
        width: 4,
        height: 4,
        max_diff_ratio_ppm: 0,
        idx: u32::MAX,
        min_x: 0,
        min_y: 0,
        max_x: 0,
        max_y: 0,
        max_channel_delta: 0,
        max_delta_obs: 0,
    };
    let _ = sn_diff::pixeldiff_step(&mut sat_pd, 0, 0, 0, 255, 255, 0, 0, 255);
    assert_eq!(sat_pd.diff_pixels, u64::MAX);
    assert_eq!(sat_pd.sum_delta, u64::MAX);
    assert_eq!(sat_pd.idx, u32::MAX);

    // Bit-exact swatch sheet parity across all 48 (theme, cvd_safe) states.
    for &theme in ALL_THEMES.iter() {
        let sw = theme_swatches(theme);
        let pal = build_theme_palette(theme);
        let colors = SrxSwatchColorsPod {
            bg_canvas: sw.bg_canvas,
            bg_recessed: sw.bg_recessed,
            fg_primary: sw.fg_primary,
            fg_muted: sw.fg_muted,
            border: sw.border,
            accent: sw.accent,
        };
        for cvd_safe in [false, true] {
            let (rust_surf, rust_sum) = render_theme_swatch_sheet(theme, cvd_safe)?;
            let card_for = |tier: RiskTier| {
                let badge = sbc_safety_badge(tier as u32, cvd_safe);
                SrxSafetyCardColorsPod {
                    bg: pal.get(badge.bg_lut_idx).unwrap_or(0xFF3A_1010),
                    fg: pal.get(badge.fg_lut_idx).unwrap_or(0xFFFF_FFFF),
                    border: pal.get(badge.border_lut_idx).unwrap_or(0xFFFF_D166),
                }
            };
            let low = card_for(RiskTier::Low);
            let med = card_for(RiskTier::Medium);
            let high = card_for(RiskTier::High);
            let blocked = card_for(RiskTier::Blocked);

            let mut list = SrxDisplayList::new();
            for i in 0..24u32 {
                let op = sn_diff::swatch_sheet_op(i, colors, low, med, high, blocked);
                assert_eq!(op.valid, 1);
                let band = if op.band == 1 {
                    RenderBand::Chrome
                } else {
                    RenderBand::Overlay
                };
                list.push(
                    band,
                    DisplayOp::FillRect {
                        rect: Rect::new(op.x, op.y, op.w, op.h),
                        color_argb: op.color_argb,
                        radius_px: op.radius_px,
                        border_width_px: 0,
                        border_argb: 0,
                    },
                )?;
            }
            let mut comp =
                SoftwareCompositor::new(SWATCH_SHEET_WIDTH, SWATCH_SHEET_HEIGHT, sw.bg_canvas)?;
            comp.submit_frame(
                &list,
                &[Rect::new(0, 0, SWATCH_SHEET_WIDTH, SWATCH_SHEET_HEIGHT)],
            )?;
            let shulni_surf = comp.surface();
            let rep = diff_surfaces(&rust_surf, shulni_surf, PixelDiffConfig::default())?;
            assert_eq!(
                rep.diff_pixels, 0,
                "swatch sheet pixel mismatch for {theme:?} cvd={cvd_safe}"
            );
            assert_eq!(rep.right_fnv1a64, rust_sum.fnv1a64);
        }
    }
    Ok(())
}

#[test]
fn pn_web_dual_run_matches_rust_oracle() {
    use pn_web::{
        BrowserCapabilities, CameraGuard, CaretOverlayRect, WebBundleMetrics, WebDomBridge,
        check_tv_soak_slope, check_w5_bundle_budget, validate_origin_isolation,
        validate_pairing_ticket, validate_relay_dial, virtualized_find,
    };

    assert_eq!(sn_web::web_camera_verify(), 1);
    assert_eq!(sn_web::web_dom_verify(), 1);
    assert_eq!(sn_web::web_security_verify(), 1);

    // CameraGuard32 vs pn_web::CameraGuard
    let mut r_cam = CameraGuard::new();
    let mut s_cam = sn_web::camera_new();
    for (track, clicked, perm) in [
        (1u64, false, true),
        (10, true, true),
        (10, true, true),
        (20, true, true),
        (30, true, false),
    ] {
        let r_ok = r_cam.request_track(track, clicked, perm).is_ok();
        let s_rc = sn_web::camera_request_track(&mut s_cam, track, clicked, perm);
        assert_eq!(s_rc == 0, r_ok);
        if !r_ok {
            assert_eq!(s_rc, 5);
        }
        assert_eq!(
            sn_web::camera_active_count(&s_cam) as usize,
            r_cam.active_track_count()
        );
        assert_eq!(sn_web::camera_stopped_total(&s_cam), r_cam.stopped_tracks());
    }
    assert_eq!(
        sn_web::camera_stop_all(&mut s_cam) as usize,
        r_cam.stop_all_tracks()
    );
    s_cam.stopped_tracks = u64::MAX - 1;
    assert_eq!(sn_web::camera_request_track(&mut s_cam, 40, true, true), 0);
    assert_eq!(sn_web::camera_request_track(&mut s_cam, 50, true, true), 0);
    assert_eq!(sn_web::camera_stop_all(&mut s_cam), 2);
    assert_eq!(sn_web::camera_stopped_total(&s_cam), u64::MAX);

    // DomBridge256 vs pn_web::WebDomBridge + virtualized_find
    let mut r_dom = WebDomBridge::new();
    let mut s_dom = sn_web::dom_new();
    r_dom.set_focus(true);
    r_dom.set_preedit(true);
    assert!(sn_web::dom_set_focus(&mut s_dom, true));
    assert!(sn_web::dom_set_preedit(&mut s_dom, true));
    let line = "a\u{1F600}b_ab_ab";
    let r_ime = r_dom.sync_caret_selection(
        line,
        ByteOffset(6),
        ByteOffset(1),
        CaretOverlayRect {
            x_px: 12,
            y_px: 24,
            height_px: 16,
        },
    );
    assert!(r_ime.is_some());
    let u_a = byte_to_utf16_offset(line, ByteOffset(6)).map_or(0, |u| u.0 as u32);
    let u_b = byte_to_utf16_offset(line, ByteOffset(1)).map_or(0, |u| u.0 as u32);
    let _span = sn_web::dom_sync_selection(&mut s_dom, 12, 24, 16, u_a, u_b);
    if let Some(ime) = r_ime {
        assert_eq!(s_dom.sel_u16_start as usize, ime.selection_utf16_start.0);
        assert_eq!(s_dom.sel_u16_end as usize, ime.selection_utf16_end.0);
    }
    for msg in ["ok", "ok", "done"] {
        let ann = r_dom.announce_live(msg);
        assert_eq!(
            sn_web::dom_announce_live(&mut s_dom, msg.len() as u32),
            ann.seq
        );
    }
    s_dom.aria_seq = u64::MAX;
    assert_eq!(sn_web::dom_announce_live(&mut s_dom, 4), u64::MAX);
    sn_web::dom_buf_clear(&mut s_dom);
    for &b in line.as_bytes() {
        assert!(sn_web::dom_buf_push(&mut s_dom, b));
    }
    let mut needle = [0u8; 32];
    needle[..2].copy_from_slice(b"ab");
    let r_matches = virtualized_find(&[line], "ab", 10);
    let s_matches = sn_web::dom_find_needle(&s_dom, SrxArrU8_32 { data: needle }, 2, 10);
    assert_eq!(s_matches.found != 0, !r_matches.is_empty());
    assert_eq!(s_matches.count as usize, r_matches.len());
    if let Some(first) = r_matches.first() {
        assert_eq!(s_matches.first_start as usize, first.byte_start.0);
        assert_eq!(s_matches.first_end as usize, first.byte_end.0);
    }

    // Security validators vs pn_web::security
    for iso in [false, true] {
        for wc in [false, true] {
            let caps = BrowserCapabilities {
                cross_origin_isolated: iso,
                web_crypto: wc,
                has_navigator_gpu: false,
                airgap_local: false,
            };
            assert_eq!(
                sn_web::security_validate_origin(iso, wc) == 0,
                validate_origin_isolation(&caps).is_ok()
            );
        }
    }
    for (age, rep, rl, slug) in [
        (60u64, false, false, "room-42_ok"),
        (121, false, false, "room-42_ok"),
        (10, true, false, "room-42_ok"),
        (10, false, true, "room-42_ok"),
        (10, false, false, "bad/slug"),
        (10, false, false, "-slug"),
        (10, false, false, "-"),
        (10, false, false, "_ok-1"),
        (10, false, false, ""),
        (10, false, false, "CON"),
        (10, false, false, "PRN"),
        (10, false, false, "AUX"),
        (10, false, false, "nul"),
        (10, false, false, "Com1"),
        (10, false, false, "COM9"),
        (10, false, false, "lpt1"),
        (10, false, false, "LPT9"),
        (10, false, false, "COM0"),
        (10, false, false, "LPT0"),
        (10, false, false, "con1"),
        (10, false, false, "pair_01-ok"),
    ] {
        let mut buf = [0u8; 64];
        buf[..slug.len()].copy_from_slice(slug.as_bytes());
        assert_eq!(
            sn_web::security_validate_pairing(
                age,
                rep,
                rl,
                SrxArrU8_64 { data: buf },
                slug.len() as u32
            ) == 0,
            validate_pairing_ticket(age, rep, rl, slug).is_ok()
        );
    }
    let allowlist = ["https://relay.prangri.dev"];
    for (url, airgap) in [
        ("https://relay.prangri.dev/ws", false),
        ("https://relay.prangri.dev/ws", true),
        ("https://evil.example/ws", false),
        ("https://relay.prangri.dev/*", false),
        ("https://relay.prangri.dev#frag", false),
        ("https://relay.prangri.dev@evil.example", false),
        ("https://relay.prangri.dev/r/ok?name=a%20b", false),
        ("https://relay.prangri.dev/r/ok%0d%0aX", false),
        ("https://relay.prangri.dev/r/ok%0A", false),
        ("https://relay.prangri.dev/r/ok%2f", false),
        ("https://relay.prangri.dev/r/ok%5c", false),
        ("https://relay.prangri.dev/r/ok%", false),
        ("https://relay.prangri.dev/r/ok%2", false),
        ("https://relay.prangri.dev/r/ok%ZZ", false),
    ] {
        let mut buf = [0u8; 128];
        buf[..url.len()].copy_from_slice(url.as_bytes());
        let r_res = validate_relay_dial(url, &allowlist, airgap);
        let origin_allowed = url.starts_with(allowlist[0]);
        assert_eq!(
            sn_web::security_validate_relay(
                SrxArrU8_128 { data: buf },
                url.len() as u32,
                airgap,
                origin_allowed
            ) == 0,
            r_res.is_ok()
        );
    }
    for (gz, wgpu, naga, fonts) in [
        (24_778usize, false, false, false),
        (2_097_153, false, false, false),
        (24_778, true, false, false),
        (24_778, false, true, false),
        (24_778, false, false, true),
    ] {
        let m = WebBundleMetrics {
            gzip_bytes: gz,
            contains_wgpu: wgpu,
            contains_naga: naga,
            contains_font_binaries: fonts,
        };
        assert_eq!(
            sn_web::security_check_bundle_budget(gz as u32, wgpu, naga, fonts),
            check_w5_bundle_budget(&m)
        );
    }
    for (s, e, h) in [
        (1000u64, 2000u64, 72u32),
        (1000, 2000, 71),
        (1000, 1000 + 120 * 1024 * 1024 + 1, 72),
        (5000, 1000, 80),
    ] {
        assert_eq!(
            sn_web::security_check_tv_slope(s, e, h),
            check_tv_soak_slope(s, e, h)
        );
    }

    for html in [
        "",
        "<div class=\"ok\">hello</div>",
        "<!-- don't --><div class=\"pn-sr-only\">ok</div>",
        "<div title=\"style=1\">ok</div>",
        "<div data-style=\"x\">ok</div>",
        "<stylex>ok</stylex>",
        "</style>",
        "<section class=\"pn-optical-frontier\" data-airgap=\"true\">ok</section>",
        "<div style=\"color:red\">x</div>",
        "<div STYLE = 'x'>y</div>",
        "<div/style=\"x\">y</div>",
        "<!-- don't --><div style=\"color:red\">x</div>",
        "<!-- unterminated",
        "<div class=\"unclosed",
        "<div class=\"ok\"",
        "<style>body{}</style>",
        "<svg:style>x</svg:style>",
        "<?xml-stylesheet href=\"a.css\"?>",
        "<div\0>x</div>",
        "<!--><style>body{display:none}</style>-->",
        "<!---><div style=\"color:red\">x</div>-->",
        "<!-- ok --!><style>body{display:none}</style>-->",
        "<!a '><style>body{display:none}</style><a '>",
        "<![CDATA[<style>body{display:none}</style>]]>",
        "<div title=foo\" style=\"color:red\" data-x=y\">x</div>",
        "<div title=foo' style='color:red' data-x=y'>x</div>",
        "<div title=\"a>b\" style=\"color:red\">x</div>",
        "<!DOCTYPE html><div class=\"pn-sr-only\" title=\"a>b\">ok</div>",
        "<!--><div class=\"pn-sr-only\">ok</div>",
        "<!---><div class=\"pn-sr-only\">ok</div>",
        "<!-- ok --!><div class=\"pn-sr-only\">ok</div>",
    ] {
        let mut hbuf = [0u8; 256];
        let hb = html.as_bytes();
        hbuf[..hb.len()].copy_from_slice(hb);
        assert_eq!(
            sn_web::security_validate_no_inline_style(SrxArrU8_256 { data: hbuf }, hb.len() as u32),
            pn_web::validate_no_inline_style_attr(html),
            "CSP inline-style parity mismatch for {html:?}"
        );
    }
    assert!(!sn_web::security_validate_no_inline_style(
        SrxArrU8_256 { data: [b'a'; 256] },
        257
    ));
}

#[test]
fn pn_sbc_dual_run_matches_rust_oracle() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(sn_sbc::color_verify(), 1);
    assert_eq!(sn_sbc::grid_verify(), 1);
    assert_eq!(sn_sbc::input_verify(), 1);
    assert_eq!(sn_sbc::display_verify(), 1);

    // RGB565 pack/unpack parity across sampled grid.
    for r in [0u8, 17, 128, 240, 255] {
        for g in [0u8, 33, 128, 200, 255] {
            for b in [0u8, 9, 64, 192, 255] {
                let rp = pack_rgb565(r, g, b);
                let sp = sn_sbc::pack_rgb565(r, g, b);
                assert_eq!(sp, rp);
                let ru = unpack_rgb565(rp);
                let su = sn_sbc::unpack_rgb565(sp);
                assert_eq!((su.r, su.g, su.b), ru);
            }
        }
    }

    // C8Palette push, find_exact, find_or_insert, find_nearest, and 256-entry cap.
    let mut r_pal = C8Palette::new(0xFF0E_1116);
    let mut s_pal = sn_sbc::c8_palette_new(0xFF0E_1116);
    for color in [0xFFFF_0000u32, 0xFF00_FF00, 0xFF00_00FF, 0xFFFF_D166] {
        let rs = r_pal.find_or_insert(color)?;
        let ss = sn_sbc::c8_palette_find_or_insert(&mut s_pal, color);
        assert_eq!(ss.status, 0);
        assert_eq!(ss.slot, rs);
        assert_eq!(sn_sbc::c8_palette_get(&s_pal, ss.slot), color);
        assert_eq!(
            sn_sbc::c8_palette_find_exact(&s_pal, color).slot,
            r_pal.find_exact(color).ok_or("missing exact")?
        );
    }
    for probe in [0xFFFE_1010u32, 0xFF10_F020, 0xFF00_10E0, 0xFFF0_C860] {
        assert_eq!(
            sn_sbc::c8_palette_find_nearest(&s_pal, probe),
            r_pal.find_nearest(probe)
        );
    }
    while r_pal.len() < 256 {
        let c = 0xFF00_0000 | (r_pal.len() as u32);
        let rs = r_pal.push(c)?;
        let ss = sn_sbc::c8_palette_push(&mut s_pal, c);
        assert_eq!(ss.status, 0);
        assert_eq!(ss.slot, rs);
    }
    assert!(r_pal.push(0xFFFF_FFFF).is_err());
    assert_eq!(sn_sbc::c8_palette_push(&mut s_pal, 0xFFFF_FFFF).status, 1);

    // DirtyGrid age-2 double-buffer parity.
    let fill = Cell::new(' ', PixelColor::Indexed(1), PixelColor::Indexed(0));
    let mut r_grid = DirtyGrid::new(16, 32, 12, 4, fill)?;
    let mut s_grid = sn_sbc::dirty_grid_new(16, 32, 12, 4);
    let mut fb = SbcFramebuffer::new(256, 128, PlaneCaps::new(true, true))?;
    assert_eq!(
        sn_sbc::dirty_grid_dirty_row_count(&s_grid) as usize,
        r_grid.dirty_row_count()
    );
    assert_eq!(
        sn_sbc::dirty_grid_has_pending_damage(&s_grid),
        r_grid.has_pending_damage()
    );
    let back0 = fb.acquire_back()?;
    let (rects0, _) = r_grid.flush_into(&mut fb, back0)?;
    let _ = fb.present_back(back0)?;
    let _ = fb.release_slot(back0 ^ 1)?;
    assert_eq!(
        sn_sbc::dirty_grid_commit_flush(&mut s_grid) as usize,
        rects0.len()
    );
    assert_eq!(
        sn_sbc::dirty_grid_dirty_row_count(&s_grid) as usize,
        r_grid.dirty_row_count()
    );
    assert_eq!(
        sn_sbc::dirty_grid_has_pending_damage(&s_grid),
        r_grid.has_pending_damage()
    );
    let back1 = fb.acquire_back()?;
    let (rects1, _) = r_grid.flush_into(&mut fb, back1)?;
    let _ = fb.present_back(back1)?;
    let _ = fb.release_slot(back1 ^ 1)?;
    assert_eq!(
        sn_sbc::dirty_grid_commit_flush(&mut s_grid) as usize,
        rects1.len()
    );
    assert!(!sn_sbc::dirty_grid_has_pending_damage(&s_grid));
    assert!(!r_grid.has_pending_damage());

    let _ = r_grid.set_cell(
        2,
        1,
        Cell::new('A', PixelColor::Indexed(1), PixelColor::Indexed(0)),
    )?;
    let _ = r_grid.set_cell(
        5,
        1,
        Cell::new('B', PixelColor::Indexed(1), PixelColor::Indexed(0)),
    )?;
    assert!(sn_sbc::dirty_grid_mark_span(&mut s_grid, 1, 2, 1));
    assert!(sn_sbc::dirty_grid_mark_span(&mut s_grid, 1, 5, 1));
    let s_dmg = sn_sbc::dirty_grid_row_damage(&s_grid, 1);
    let back2 = fb.acquire_back()?;
    let (rects2, _) = r_grid.flush_into(&mut fb, back2)?;
    assert_eq!(rects2.len(), 1);
    assert_eq!(s_dmg.valid, 1);
    assert_eq!(s_dmg.x, rects2[0].x);
    assert_eq!(s_dmg.y, rects2[0].y);
    assert_eq!(s_dmg.width, rects2[0].width);
    assert_eq!(s_dmg.height, rects2[0].height);

    // FocusRing parity on 4-pane SbcScene.
    let scene = SbcScene::new(
        1024,
        640,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
        PixelColor::Indexed(1),
        PixelColor::Indexed(0),
    )?;
    let mut r_ring = FocusRing::from_scene(&scene);
    let mut s_ring = sn_sbc::focus_ring_new();
    let pane_code = |p: PaneId| match p {
        PaneId::Rail => 0u32,
        PaneId::Editor => 1,
        PaneId::Diff => 2,
        PaneId::Terminal => 3,
    };
    for &p in r_ring.panes() {
        assert!(sn_sbc::focus_ring_push(&mut s_ring, pane_code(p)));
    }
    assert_eq!(
        sn_sbc::focus_ring_verify_scc(&s_ring),
        r_ring.verify_strongly_connected()
    );
    for _ in 0..8 {
        assert_eq!(
            sn_sbc::focus_ring_next(&mut s_ring),
            pane_code(r_ring.next().ok_or("empty next")?)
        );
    }
    for _ in 0..8 {
        assert_eq!(
            sn_sbc::focus_ring_prev(&mut s_ring),
            pane_code(r_ring.prev().ok_or("empty prev")?)
        );
    }
    assert_eq!(
        sn_sbc::focus_ring_focus(&mut s_ring, pane_code(PaneId::Diff)),
        r_ring.focus(PaneId::Diff)
    );
    assert_eq!(
        sn_sbc::focus_ring_active(&s_ring),
        pane_code(r_ring.active().ok_or("empty active")?)
    );

    // ANSI key decoder parity.
    let sample = b"a\x1b[A\x1b[B\x1b[C\x1b[D\x1b[H\x1b[F\x1b[Z\x1b[5~\x1b[6~\x1bOP\r\n\t\x7f\x01\xc3\xa9\xe2\x9c\x93\x1b";
    let r_keys = decode_ansi_keys(sample);
    let mut s_buf = sn_sbc::ansi_buf_new();
    for &b in sample {
        assert!(sn_sbc::ansi_buf_push(&mut s_buf, b));
    }
    let s_keys = sn_sbc::ansi_decode_keys(&s_buf);
    assert_eq!(s_keys.len as usize, r_keys.len());
    for (idx, rk) in r_keys.iter().enumerate() {
        let (ek, ec) = match *rk {
            KeyEvent::Char(ch) => (1u8, ch as u32),
            KeyEvent::Enter => (2, 0),
            KeyEvent::Backspace => (3, 0),
            KeyEvent::Tab => (4, 0),
            KeyEvent::BackTab => (5, 0),
            KeyEvent::Escape => (6, 0),
            KeyEvent::Up => (7, 0),
            KeyEvent::Down => (8, 0),
            KeyEvent::Left => (9, 0),
            KeyEvent::Right => (10, 0),
            KeyEvent::Home => (11, 0),
            KeyEvent::End => (12, 0),
            KeyEvent::PageUp => (13, 0),
            KeyEvent::PageDown => (14, 0),
            KeyEvent::Ctrl(c) => (15, u32::from(c)),
            KeyEvent::F6 => (16, 0),
        };
        assert_eq!(s_keys.kinds.data[idx], ek, "ansi kind mismatch at {idx}");
        assert_eq!(s_keys.codes.data[idx], ec, "ansi code mismatch at {idx}");
    }

    // Adversarial ANSI C1 / OSC / DCS / SOS / PM / APC / Bidi / Unicode tag / F6 parity.
    for stream in [
        b"\x1b]0;evil\x07a".as_slice(),
        b"\x1b]52;c;YQ==\x1b\\b".as_slice(),
        b"\x1b]0;unterminated".as_slice(),
        b"\x1bPq#0\x1b\\c".as_slice(),
        b"\x1bXfoo\xC2\x9Cd".as_slice(),
        b"\x1b^pm\x1b\\\x1b_apc\x1b\\e".as_slice(),
        "\u{009B}A\u{009B}17~\u{008F}P\u{009D}0;hi\u{0007}\u{0090}dcs\u{009C}z".as_bytes(),
        "a\u{00AD}\u{200B}\u{202E}\u{FEFF}\u{E0041}b".as_bytes(),
        "a\u{FE00}\u{FE0E}\u{FE0F}\u{E0100}\u{E01EF}\u{206A}\u{206F}\u{FFF9}\u{FFFB}b".as_bytes(),
        "a\u{0600}\u{0605}\u{06DD}\u{070F}\u{0890}\u{0891}\u{08E2}b".as_bytes(),
        "a\u{180B}\u{180D}\u{180E}\u{1BCA0}\u{1BCA3}\u{1D173}\u{1D17A}b".as_bytes(),
        b"\x1b[17~".as_slice(),
        b"\x1b[31\nhi".as_slice(),
        b"\x1b[31\x1b[A".as_slice(),
        b"\x1b(B\x1b#8\x1b%G\x1b[2 qok".as_slice(),
        b"\x1bO\x1b[A".as_slice(),
        "\u{008F}\x1b[B".as_bytes(),
    ] {
        let r_adv = decode_ansi_keys(stream);
        let mut s_adv_buf = sn_sbc::ansi_buf_new();
        for &byte in stream {
            assert!(sn_sbc::ansi_buf_push(&mut s_adv_buf, byte));
        }
        let s_adv = sn_sbc::ansi_decode_keys(&s_adv_buf);
        assert_eq!(
            s_adv.len as usize,
            r_adv.len(),
            "ansi len mismatch for {stream:?}"
        );
        for (idx, rk) in r_adv.iter().enumerate() {
            let (ek, ec) = match *rk {
                KeyEvent::Char(ch) => (1u8, ch as u32),
                KeyEvent::Enter => (2, 0),
                KeyEvent::Backspace => (3, 0),
                KeyEvent::Tab => (4, 0),
                KeyEvent::BackTab => (5, 0),
                KeyEvent::Escape => (6, 0),
                KeyEvent::Up => (7, 0),
                KeyEvent::Down => (8, 0),
                KeyEvent::Left => (9, 0),
                KeyEvent::Right => (10, 0),
                KeyEvent::Home => (11, 0),
                KeyEvent::End => (12, 0),
                KeyEvent::PageUp => (13, 0),
                KeyEvent::PageDown => (14, 0),
                KeyEvent::Ctrl(c) => (15, u32::from(c)),
                KeyEvent::F6 => (16, 0),
            };
            assert_eq!(s_adv.kinds.data[idx], ek, "adv kind mismatch at {idx}");
            assert_eq!(s_adv.codes.data[idx], ec, "adv code mismatch at {idx}");
        }
    }

    // G14 budget evaluator parity.
    let cases = [
        (20_000_000u64, 1280u32, 720u32, 200u32, 0u32, 0u32),
        (40_000_000, 1280, 720, 200, 0, 0),
        (20_000_000, 1280, 720, 6_000, 0, 0),
        (20_000_000, 1280, 720, 200, 1, 0),
        (20_000_000, 1280, 720, 200, 0, 2),
        (20_000_000, 2560, 1440, 200, 0, 0),
    ];
    for (rss, w, h, cpu, timers, rejects) in cases {
        let rv = evaluate_g14_budget(&G14BudgetSample {
            width: w,
            height: h,
            idle_rss_bytes: rss,
            dormant_cpu_millipct: cpu,
            idle_timers: timers,
            busy_write_rejects: rejects,
        });
        let sv = sn_sbc::g14_evaluate_budget(SrxG14SamplePod {
            idle_rss_bytes: rss,
            width: w,
            height: h,
            dormant_cpu_millipct: cpu,
            idle_timers: timers,
            busy_write_rejects: rejects,
        });
        assert_eq!(sv.within_probe_rss_target != 0, rv.within_probe_rss_target);
        assert_eq!(
            sv.within_dormant_cpu_target != 0,
            rv.within_dormant_cpu_target
        );
        assert_eq!(sv.within_1080p_cap != 0, rv.within_1080p_cap);
        assert_eq!(sv.stop_loss_triggered != 0, rv.stop_loss_triggered);
        assert_eq!(sv.passed != 0, rv.passed);
    }

    // Double-buffer swapchain parity.
    let mut r_sw = sbc_swap_init();
    let mut s_sw = sn_sbc::swap_state_new();
    for slot in [0u8, 1, 1, 0, 2] {
        assert_eq!(
            sn_sbc::swap_acquire_back(&s_sw),
            sbc_swap_acquire_back(r_sw)
        );
        assert_eq!(
            sn_sbc::swap_can_write(&s_sw, slot),
            sbc_swap_can_write_slot(r_sw, slot)
        );
        r_sw = sbc_swap_present(r_sw, slot);
        let _ = sn_sbc::swap_present(&mut s_sw, slot);
        assert_eq!(s_sw.front_slot, r_sw.front_slot);
        assert_eq!(s_sw.slot0_busy, r_sw.slot0_busy);
        assert_eq!(s_sw.slot1_busy, r_sw.slot1_busy);
        assert_eq!(s_sw.frames_presented, r_sw.frames_presented);
        assert_eq!(s_sw.busy_write_rejects, r_sw.busy_write_rejects);
        let rel = slot ^ 1;
        r_sw = sbc_swap_release(r_sw, rel);
        let _ = sn_sbc::swap_release(&mut s_sw, rel);
        assert_eq!(s_sw.slot0_busy, r_sw.slot0_busy);
        assert_eq!(s_sw.slot1_busy, r_sw.slot1_busy);
    }
    Ok(())
}

#[test]
fn pn_shell_dual_run_matches_rust_oracle() -> Result<(), Box<dyn std::error::Error>> {
    use pn_seam::{
        AirgapBadgeState, AirgapViewModel, ProximityPairingSheet, ProximityViewModel, RadioAdvisory,
    };
    use pn_shell::workbench::{LaneBDecision, OpticalFrontierSheet};
    use pn_shell::{DtnSpoolHudView, DtnTransportMode, PrangriWorkbench};

    assert_eq!(sn_shell::posture_verify(), 1);
    assert_eq!(sn_shell::modals_verify(), 1);
    assert_eq!(sn_shell::workbench_verify(), 1);
    assert_eq!(sn_shell::gates_verify(), 1);

    // Posture and DTN spool HUD parity.
    let mut r_wb = PrangriWorkbench::new(
        1280,
        720,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    let mut s_posture = sn_shell::posture_new();
    r_wb.set_proximity_view(ProximityViewModel::active(60, None));
    assert!(!r_wb.proximity_view().radio_active);
    assert!(!sn_shell::posture_set_radio(&mut s_posture, true));

    r_wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Active,
    ));
    let _ = sn_shell::posture_set_egress(&mut s_posture, 1);
    r_wb.set_proximity_view(ProximityViewModel::active(60, None));
    assert!(sn_shell::posture_set_radio(&mut s_posture, true));
    r_wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::Gatt,
        queued_bundles: 1,
        control_bundles: 2,
        bulk_bundles: 3,
        tombstones: 4,
    });
    let s_dtn = sn_shell::posture_set_dtn(
        &mut s_posture,
        SrxDtnSpoolHudPod {
            queued_bundles: 1,
            control_bundles: 2,
            bulk_bundles: 3,
            tombstones: 4,
            transport: 1,
        },
    );
    assert_eq!(s_dtn.queued_bundles, r_wb.dtn_spool_hud().queued_bundles);
    assert_eq!(s_dtn.queued_bundles, 5);
    assert_eq!(s_dtn.transport, 1);
    let flags = sn_shell::posture_badges(&s_posture, true);
    assert_eq!(
        flags.show_proximity != 0,
        r_wb.proximity_view().radio_active
    );
    assert_eq!(
        flags.show_dtn_hud != 0,
        r_wb.dtn_spool_hud_summary().is_some()
    );

    // DTN u32 overflow, exact u32::MAX boundary, and invalid wire tags fail closed.
    r_wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::Gatt,
        queued_bundles: u32::MAX,
        control_bundles: u32::MAX,
        bulk_bundles: 1,
        tombstones: 0,
    });
    let s_ovf = sn_shell::posture_set_dtn(
        &mut s_posture,
        SrxDtnSpoolHudPod {
            queued_bundles: u32::MAX,
            control_bundles: u32::MAX,
            bulk_bundles: 1,
            tombstones: 0,
            transport: 1,
        },
    );
    assert_eq!(r_wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
    assert_eq!(s_ovf.transport, 0);
    assert_eq!(s_ovf.queued_bundles, 0);
    assert_eq!(s_ovf.control_bundles, 0);
    assert_eq!(s_ovf.bulk_bundles, 0);
    assert_eq!(s_ovf.tombstones, 0);
    assert_eq!(sn_shell::posture_badges(&s_posture, true).show_dtn_hud, 0);

    r_wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::L2capCoc,
        queued_bundles: 1,
        control_bundles: u32::MAX - 5,
        bulk_bundles: 5,
        tombstones: 2,
    });
    let s_max = sn_shell::posture_set_dtn(
        &mut s_posture,
        SrxDtnSpoolHudPod {
            queued_bundles: 1,
            control_bundles: u32::MAX - 5,
            bulk_bundles: 5,
            tombstones: 2,
            transport: 2,
        },
    );
    assert_eq!(s_max.transport, 2);
    assert_eq!(s_max.queued_bundles, u32::MAX);
    assert_eq!(r_wb.dtn_spool_hud().queued_bundles, u32::MAX);
    assert_eq!(r_wb.dtn_spool_hud().transport, DtnTransportMode::L2capCoc);

    let s_bad_tx = sn_shell::posture_set_dtn(
        &mut s_posture,
        SrxDtnSpoolHudPod {
            queued_bundles: 5,
            control_bundles: 2,
            bulk_bundles: 3,
            tombstones: 0,
            transport: 99,
        },
    );
    assert_eq!(s_bad_tx.transport, 0);
    assert_eq!(s_bad_tx.queued_bundles, 0);
    assert_eq!(sn_shell::posture_set_egress(&mut s_posture, 99), 0);
    assert_eq!(s_posture.radio_active, 0);
    assert_eq!(s_posture.dtn.transport, 0);

    r_wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::AirgapLocal,
        RadioAdvisory::Partial,
    ));
    let _ = sn_shell::posture_set_egress(&mut s_posture, 0);
    assert_eq!(s_posture.radio_active, 0);
    assert_eq!(s_posture.dtn.transport, 0);
    assert_eq!(r_wb.dtn_spool_hud(), DtnSpoolHudView::disabled());

    // Modals parity (optical frontier, Lane B quarantine, proximity pairing).
    let mut s_modals = sn_shell::modals_new(1280, 720);
    assert!(!r_wb.open_optical_frontier_modal(
        OpticalFrontierSheet {
            workspace_id: "".to_owned(),
            repo_head_short: "abc1234".to_owned(),
            frame_count: 2,
            signature_verified: true,
            airgap_enforced: false,
        },
        10,
    )?);
    assert!(!sn_shell::modals_open_optical(
        &mut s_modals,
        false,
        true,
        2,
        true,
        true
    ));
    assert!(!r_wb.open_optical_frontier_modal(
        OpticalFrontierSheet {
            workspace_id: "ws-1".to_owned(),
            repo_head_short: "abc1234".to_owned(),
            frame_count: 9,
            signature_verified: true,
            airgap_enforced: false,
        },
        11,
    )?);
    assert!(!sn_shell::modals_open_optical(
        &mut s_modals,
        true,
        true,
        9,
        true,
        true
    ));
    assert!(r_wb.open_optical_frontier_modal(
        OpticalFrontierSheet {
            workspace_id: "ws-1".to_owned(),
            repo_head_short: "abc1234".to_owned(),
            frame_count: 3,
            signature_verified: true,
            airgap_enforced: false,
        },
        12,
    )?);
    assert!(sn_shell::modals_open_optical(
        &mut s_modals,
        true,
        true,
        3,
        true,
        true
    ));
    assert!(sn_shell::modals_is_safety_active(&s_modals));
    assert_eq!(s_modals.optical_airgap_enforced, 1);
    assert!(
        r_wb.optical_frontier_sheet()
            .ok_or("missing optical sheet")?
            .airgap_enforced
    );
    let r_top_bounds = r_wb.overlays().top().ok_or("missing top modal")?.bounds;
    let s_bounds = sn_shell::modal_safety_bounds(1280, 720);
    assert_eq!(
        (s_bounds.x, s_bounds.y, s_bounds.w, s_bounds.h),
        (
            r_top_bounds.x,
            r_top_bounds.y,
            r_top_bounds.width,
            r_top_bounds.height
        )
    );
    assert!(r_wb.dismiss_optical_frontier_modal().is_some());
    assert!(sn_shell::modals_dismiss_optical(&mut s_modals));
    assert!(!sn_shell::modals_is_safety_active(&s_modals));

    // Proximity pairing fails closed under AirgapLocal or non-manual.
    let pairing = ProximityPairingSheet {
        peer_short_fingerprint: "deadbeef".to_owned(),
        session_ttl_secs: 60,
        foreground_manual_only: true,
    };
    assert!(!r_wb.open_proximity_pairing_modal(pairing.clone())?);
    assert!(!sn_shell::modals_open_proximity_pairing(
        &mut s_modals,
        true,
        true
    ));
    assert!(!sn_shell::modals_open_proximity_pairing(
        &mut s_modals,
        false,
        false
    ));
    assert!(sn_shell::modals_open_proximity_pairing(
        &mut s_modals,
        false,
        true
    ));

    // Lane B quarantine blocks clipboard until resolved.
    let stripped = r_wb.open_lane_b_quarantine_diff("b-1", "ok\x1b[31m!", 20)?;
    assert!(sn_shell::modals_open_lane_b(&mut s_modals, stripped));
    assert!(!sn_shell::modals_clipboard_allowed(&s_modals));
    assert!(!r_wb.handle_clipboard(ClipboardPayload::PlainText(b"hi".to_vec()), 21)?);
    assert!(
        r_wb.resolve_lane_b_quarantine(LaneBDecision::Rejected)
            .is_some()
    );
    assert!(sn_shell::modals_resolve_lane_b(&mut s_modals, 1));
    assert!(sn_shell::modals_clipboard_allowed(&s_modals));

    // Pane geometry parity across resolutions and workspace modes.
    for &(w, h) in &[(1280u32, 720u32), (1024, 640), (1920, 1080), (800, 480)] {
        for &(r_ws, s_ws) in &[
            (WorkspaceKind::IdeFull, 1u8),
            (WorkspaceKind::ThreadFirst, 0u8),
        ] {
            let wb =
                PrangriWorkbench::new(w, h, SbcThemeId::SharbhDark, r_ws, RiskTier::Low, false)?;
            for &(r_pane, s_pane) in &[
                (PaneId::Rail, 0u8),
                (PaneId::Editor, 1u8),
                (PaneId::Diff, 2u8),
                (PaneId::Terminal, 3u8),
            ] {
                let rr = wb.pane_rect(r_pane);
                let sr = sn_shell::workbench_pane_rect(w, h, s_ws, s_pane);
                match rr {
                    None => assert_eq!(sr.visible, 0, "{w}x{h} ws={s_ws} pane={s_pane}"),
                    Some(rect) => {
                        assert_eq!(sr.visible, 1, "{w}x{h} ws={s_ws} pane={s_pane}");
                        assert_eq!(
                            (sr.x, sr.y, sr.w, sr.h),
                            (rect.x, rect.y, rect.width, rect.height),
                            "pane rect mismatch at {w}x{h} ws={s_ws} pane={s_pane}"
                        );
                    }
                }
            }
        }
    }

    // Workbench step_frame, IME preedit freeze/commit, and focus cycle parity.
    let mut r_w = PrangriWorkbench::new(
        1280,
        720,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    let mut s_w = sn_shell::workbench_new(1280, 720, 1);
    let rf0 = r_w.step_frame(1_000)?;
    let sf0 = sn_shell::workbench_step_frame(&mut s_w);
    assert_eq!(sf0.painted != 0, rf0.painted);
    assert_eq!(sf0.dirty_panes, rf0.dirty_panes);
    assert_eq!(sf0.untouched_panes, rf0.untouched_panes);

    r_w.set_ime_preedit(true);
    let _ = sn_shell::workbench_set_ime_preedit(&mut s_w, true);
    r_w.set_ime_preedit(false);
    let _ = sn_shell::workbench_set_ime_preedit(&mut s_w, false);
    assert_eq!(s_w.buffer_rev, r_w.render_guard().buffer_rev());

    r_w.set_pane_text(PaneId::Editor, "hi");
    let _ = sn_shell::workbench_mark_pane_dirty(&mut s_w, 1);
    let rf1 = r_w.step_frame(20_000)?;
    let sf1 = sn_shell::workbench_step_frame(&mut s_w);
    assert_eq!(sf1.painted != 0, rf1.painted);
    assert_eq!(sf1.dirty_panes, rf1.dirty_panes);
    assert_eq!(sf1.untouched_panes, rf1.untouched_panes);

    r_w.morph_workspace(WorkspaceKind::ThreadFirst);
    assert_eq!(sn_shell::workbench_morph_workspace(&mut s_w, 0), 2);
    let _ = sn_shell::workbench_step_frame(&mut s_w);
    let _ = r_w.step_frame(40_000)?;

    // Two-tick 0 Hz settle parity (max_ticks=0, insufficient budget, dirty, clean, post-edit).
    let mut r_s0 = PrangriWorkbench::new(
        1280,
        720,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    let mut s_s0 = sn_shell::workbench_new(1280, 720, 1);
    assert!(r_s0.settle(1_000, 0).is_err());
    let s_zero = sn_shell::workbench_settle(&mut s_s0, 0);
    assert_eq!(s_zero.settled, 0);
    assert_eq!(s_zero.ticks_executed, 0);
    assert_eq!(s_zero.frames_painted, 0);

    assert!(r_s0.settle(1_000, 2).is_err());
    let s_short = sn_shell::workbench_settle(&mut s_s0, 2);
    assert_eq!(s_short.settled, 0);
    assert_eq!(s_short.ticks_executed, 2);
    assert_eq!(s_short.frames_painted, 1);

    let r_clean = r_s0.settle(20_000, 8)?;
    let s_clean = sn_shell::workbench_settle(&mut s_s0, 8);
    assert_eq!(s_clean.settled, 1);
    assert_eq!(s_clean.ticks_executed, 2);
    assert_eq!(s_clean.frames_painted, 1);
    assert!(r_clean.ticks_executed >= 2);

    let mut r_sd = PrangriWorkbench::new(
        1280,
        720,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    let mut s_sd = sn_shell::workbench_new(1280, 720, 1);
    let r_dirty = r_sd.settle(1_000, 8)?;
    let s_dirty = sn_shell::workbench_settle(&mut s_sd, 8);
    assert_eq!(s_dirty.settled, 1);
    assert_eq!(s_dirty.ticks_executed, r_dirty.ticks_executed);
    assert_eq!(s_dirty.ticks_executed, 3);
    assert_eq!(s_dirty.frames_painted, 1);

    r_sd.set_pane_text(PaneId::Editor, "after-settle");
    let _ = sn_shell::workbench_record_edit(&mut s_sd, 1);
    let r_edit = r_sd.settle(r_dirty.final_now_us.saturating_add(20_000), 8)?;
    let s_edit = sn_shell::workbench_settle(&mut s_sd, 8);
    assert_eq!(s_edit.settled, 1);
    assert_eq!(s_edit.ticks_executed, r_edit.ticks_executed);
    assert_eq!(s_edit.ticks_executed, 3);
    assert_eq!(s_edit.frames_painted, 2);

    // Gate suite aggregator parity.
    let mut gs = sn_shell::gate_suite_new(22);
    for g in 0..22u32 {
        assert!(sn_shell::gate_suite_record(&mut gs, g, true, false));
    }
    let v_ok = sn_shell::gate_suite_verdict(&gs);
    assert_eq!(v_ok.all_passed, 1);
    assert_eq!(v_ok.passed_count, 22);
    assert!(sn_shell::gate_suite_record(&mut gs, 5, false, false));
    let v_soft = sn_shell::gate_suite_verdict(&gs);
    assert_eq!(v_soft.all_passed, 0);
    assert_eq!(v_soft.hard_fail_breached, 0);
    assert!(sn_shell::gate_suite_record(&mut gs, 5, false, true));
    let v_hard = sn_shell::gate_suite_verdict(&gs);
    assert_eq!(v_hard.all_passed, 0);
    assert_eq!(v_hard.hard_fail_breached, 1);
    let forged_gs = pn_ffi::wave3::SrxGateSuiteState {
        recorded_mask: 0x7FFF_FFFF,
        passed_mask: 0x7FFF_FFFF,
        hard_fail_mask: 1u32 << 31,
        total_gates: 99,
    };
    let v_forged = sn_shell::gate_suite_verdict(&forged_gs);
    assert_eq!(v_forged.total_gates, 31);
    assert_eq!(v_forged.passed_count, 31);
    assert_eq!(v_forged.failed_count, 0);
    assert_eq!(v_forged.hard_fail_breached, 0);
    assert_eq!(v_forged.all_passed, 1);
    Ok(())
}

#[test]
fn pn_core_fidelity_and_native_pacer_dual_run_parity() -> Result<(), Box<dyn std::error::Error>> {
    use pn_core::{
        EffectiveBackdropPresentation, FidelityAdapterKind, FidelityBackdropMode,
        FidelityHostSnapshot, FidelityMode, FidelityPolicyKernel, FidelityPowerSource,
        FidelityPressureEvent, FidelityProbeHealthMap, FidelityProfile, FidelityRemoteKind,
        FidelityThermalLevel, HostPolicyCeiling, RefreshRate, THEME_COUNT, TierRange,
        theme_scrim_min_bps,
    };
    use pn_ffi::wave3::{SrxFidelityPressurePod, SrxFidelitySnapshotPod};

    assert_eq!(sn_core::fidelity_verify(), 1);
    assert_eq!(sn_render::native_pacer_verify(), 1);

    // 24-theme APCA scrim LUT parity.
    for idx in 0..THEME_COUNT {
        assert_eq!(
            sn_core::fidelity_theme_scrim_min_bps(idx as u8),
            theme_scrim_min_bps(idx as u8).value()
        );
    }
    assert_eq!(sn_core::fidelity_theme_scrim_min_bps(99), 10_000);

    // 1..=1000 Hz VRR pacer and clock-regression parity.
    for hz in [1u32, 60, 120, 144, 240, 480, 1_000] {
        let rate = RefreshRate::from_hz(hz);
        let mut r_p = FramePacer::new(PacingMode::InteractiveNative {
            refresh_mhz: rate.millihertz(),
        });
        let mut s_p = sn_render::pacer_native_new(0, rate.millihertz());
        assert_eq!(
            sn_render::pacer_native_interval_ns(0, rate.millihertz()),
            r_p.interval_ns().unwrap_or(0)
        );
        assert_eq!(sn_render::pacer_native_idle_timers(&s_p), r_p.idle_timers());
        r_p.record_present_ns(10_000_000_000);
        let _ = sn_render::pacer_native_record_present_ns(&mut s_p, 10_000_000_000);
        for (now_ns, dirty) in [
            (10_000_500_000u64, true),
            (10_000_500_000, false),
            (100, true),
            (100, false),
        ] {
            let r_dl = r_p.next_deadline_ns(now_ns, dirty);
            let s_dl = sn_render::pacer_native_next_deadline_ns(&s_p, now_ns, dirty);
            assert_eq!(s_dl.has_deadline != 0, r_dl.is_some());
            assert_eq!(s_dl.deadline_ns, r_dl.unwrap_or(0));
        }
    }

    // All 28 curated conformance vectors bit-for-bit across Rust and Wave 3 .sn.
    let vectors = include_str!("../../../.srx/morph-vectors-v1.txt");
    let mut checked = 0usize;
    for raw_line in vectors.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('|').collect();
        assert_eq!(cols.len(), 26);
        let id = cols[0];
        let min_u8: u8 = cols[1].parse()?;
        let max_u8: u8 = cols[2].parse()?;
        let mhz: u32 = cols[3].parse()?;
        let (adapter_r, adapter_s) = match cols[4] {
            "hw_d" => (FidelityAdapterKind::HardwareDiscrete, 0u8),
            "hw_i" => (FidelityAdapterKind::HardwareIntegrated, 1u8),
            "sw" => (FidelityAdapterKind::Software, 2u8),
            "headless" => (FidelityAdapterKind::Headless, 3u8),
            other => panic!("{id}: bad adapter {other}"),
        };
        let (power_r, power_s) = match cols[5] {
            "ac" => (FidelityPowerSource::Ac, 0u8),
            "bat" => (FidelityPowerSource::Battery, 1u8),
            "low" => (FidelityPowerSource::LowPowerBattery, 2u8),
            "unk" => (FidelityPowerSource::Unknown, 3u8),
            other => panic!("{id}: bad power {other}"),
        };
        let (thermal_r, thermal_s) = match cols[6] {
            "nom" => (FidelityThermalLevel::Nominal, 0u8),
            "fair" => (FidelityThermalLevel::Fair, 1u8),
            "ser" => (FidelityThermalLevel::Serious, 2u8),
            "crit" => (FidelityThermalLevel::Critical, 3u8),
            other => panic!("{id}: bad thermal {other}"),
        };
        let (remote_r, remote_s) = match cols[7] {
            "local" => (FidelityRemoteKind::Local, 0u8),
            "rdp" => (FidelityRemoteKind::Rdp, 1u8),
            "vnc" => (FidelityRemoteKind::Vnc, 2u8),
            "ssh" => (FidelityRemoteKind::Ssh, 3u8),
            "headless" => (FidelityRemoteKind::Headless, 4u8),
            other => panic!("{id}: bad remote {other}"),
        };
        let probe_ok = cols[8] == "1";
        let (bm_r, bm_s) = match cols[9] {
            "auto" => (FidelityBackdropMode::Auto, 0u8),
            "opaque" => (FidelityBackdropMode::Opaque, 1u8),
            "scrim" => (FidelityBackdropMode::ScrimOnly, 2u8),
            "vib" => (FidelityBackdropMode::Vibrancy, 3u8),
            other => panic!("{id}: bad backdrop {other}"),
        };
        let theme_idx: u8 = cols[10].parse()?;
        let rm = cols[11] == "1";
        let rt = cols[12] == "1";
        let hc = cols[13] == "1";
        let oled = cols[14] == "1";
        let mem = cols[15] == "1";
        let sw_fb = cols[16] == "1";

        let r_snap = FidelityHostSnapshot {
            surface_range: TierRange::new(
                FidelityProfile::from_u8(min_u8).ok_or("bad min tier")?,
                FidelityProfile::from_u8(max_u8).ok_or("bad max tier")?,
            ),
            refresh_rate: RefreshRate::from_millihertz(mhz),
            adapter_kind: adapter_r,
            power_source: power_r,
            thermal_level: thermal_r,
            remote_kind: remote_r,
            probe_health: if probe_ok {
                FidelityProbeHealthMap::all_ok()
            } else {
                FidelityProbeHealthMap::headless_unsupported()
            },
            backdrop_mode: bm_r,
            theme_index: theme_idx,
            reduced_motion: rm,
            reduced_transparency: rt,
            high_contrast: hc,
            true_black_oled: oled,
            memory_pressure: mem,
            software_fallback: sw_fb,
        };
        let s_snap = SrxFidelitySnapshotPod {
            min_tier: min_u8,
            max_tier: max_u8,
            refresh_mhz: mhz,
            adapter_kind: adapter_s,
            power_source: power_s,
            thermal_level: thermal_s,
            remote_kind: remote_s,
            probe_ok: u8::from(probe_ok),
            backdrop_mode: bm_s,
            theme_index: theme_idx,
            reduced_motion: u8::from(rm),
            reduced_transparency: u8::from(rt),
            high_contrast: u8::from(hc),
            true_black_oled: u8::from(oled),
            memory_pressure: u8::from(mem),
            software_fallback: u8::from(sw_fb),
        };
        let mut r_eng = FidelityPolicyKernel::new(r_snap, 0);
        let mut s_eng = sn_core::fidelity_engine_new(s_snap, 0);

        let (req_mode_r, req_mode_s, req_pin_s) = match cols[17] {
            "auto" => (FidelityMode::Auto, 0u8, 0u8),
            "p0" => (FidelityMode::Pinned(FidelityProfile::F0), 1, 0),
            "p1" => (FidelityMode::Pinned(FidelityProfile::F1), 1, 1),
            "p2" => (FidelityMode::Pinned(FidelityProfile::F2), 1, 2),
            "p3" => (FidelityMode::Pinned(FidelityProfile::F3), 1, 3),
            "p4" => (FidelityMode::Pinned(FidelityProfile::F4), 1, 4),
            "p5" => (FidelityMode::Pinned(FidelityProfile::F5), 1, 5),
            other => panic!("{id}: bad req_mode {other}"),
        };
        let _ = r_eng.set_mode(req_mode_r, 0);
        let _ = sn_core::fidelity_set_mode(&mut s_eng, req_mode_s, req_pin_s, 0);

        if cols[18] != "none" {
            let max_c: u8 = cols[18].parse()?;
            let _ = r_eng.apply_external_pressure(
                FidelityPressureEvent {
                    host_ceiling: Some(HostPolicyCeiling {
                        max_tier: FidelityProfile::from_u8(max_c).ok_or("bad host ceil")?,
                        domain_id: 1,
                        reason_code: 1,
                    }),
                    pressure_active: true,
                    ..FidelityPressureEvent::default()
                },
                10,
            );
            let _ = sn_core::fidelity_apply_pressure(
                &mut s_eng,
                SrxFidelityPressurePod {
                    has_host_ceiling: 1,
                    host_max_tier: max_c,
                    software_fallback: 0,
                    memory_pressure: 0,
                    has_thermal: 0,
                    thermal_level: 0,
                    has_power: 0,
                    power_source: 0,
                    pressure_active: 1,
                },
                10,
            );
        }

        if cols[19] != "none" {
            let mut now_ms = 0u64;
            for stage in cols[19].split(';') {
                let parts: Vec<&str> = stage.split(':').collect();
                let count: u32 = parts[0].parse()?;
                let frame_us: u64 = parts[1].parse()?;
                let step_ms: u64 = parts[2].parse()?;
                for _ in 0..count {
                    now_ms = now_ms.saturating_add(step_ms);
                    let _ = r_eng.record_frame(frame_us, now_ms);
                    let _ = sn_core::fidelity_record_frame(&mut s_eng, frame_us, now_ms);
                }
            }
        }

        let r_st = r_eng.state();
        let s_st = sn_core::fidelity_state(&s_eng);
        assert_eq!(s_st.effective, r_st.effective.as_u8(), "{id}: effective");
        assert_eq!(s_st.clamp_mask, r_st.clamp_mask.bits(), "{id}: clamp_mask");
        let (r_opaque, r_scrim) = match r_st.backdrop {
            EffectiveBackdropPresentation::OpaqueOccluded => (1u8, 10_000u16),
            EffectiveBackdropPresentation::TranslucentWithScrim { scrim_min_bps } => {
                (0u8, scrim_min_bps.value())
            }
        };
        assert_eq!(s_st.backdrop_opaque, r_opaque, "{id}: backdrop_opaque");
        assert_eq!(s_st.scrim_min_bps, r_scrim, "{id}: scrim_min_bps");
        assert_eq!(
            s_st.oscillation_level, r_st.oscillation_level,
            "{id}: oscillation_level"
        );
        assert_eq!(
            s_st.session_latched != 0,
            r_st.session_latched,
            "{id}: session_latched"
        );
        assert_eq!(s_st.ewma_p95_us, r_st.ewma_p95_us, "{id}: ewma_p95_us");
        checked += 1;
    }
    assert!(checked >= 30, "expected >= 30 vectors, got {checked}");
    Ok(())
}

#[test]
fn os_fidelity_probe_reports_match_wave3_shulni_and_rust_kernel()
-> Result<(), Box<dyn std::error::Error>> {
    use pn_core::{
        EffectiveBackdropPresentation, FidelityAdapterKind, FidelityBackdropMode,
        FidelityHostSnapshot, FidelityPolicyKernel, FidelityPowerSource, FidelityProbeHealthMap,
        FidelityProfile, FidelityRemoteKind, FidelityThermalLevel, RefreshRate, TierRange,
    };
    use pn_ffi::os_fidelity::{
        OsFidelityProbeInput, build_os_fidelity_probe_report, probe_live_os_fidelity,
    };

    let scenarios = [
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                gpu_adapter_name: Some("AMD Radeon RX 7900 XTX"),
                gpu_is_discrete: Some(true),
                refresh_hz: Some(240),
                on_ac_power: Some(true),
                thermal_temp_milli_c: Some(55_000),
                psi_some_avg10_bps: Some(100),
                reduced_motion: Some(false),
                ..OsFidelityProbeInput::default()
            },
            "full-240hz",
        ),
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                on_ac_power: Some(true),
                thermal_temp_milli_c: Some(55_000),
                psi_some_avg10_bps: Some(0),
                reduced_motion: Some(false),
                ..OsFidelityProbeInput::default()
            },
            "unprobed",
        ),
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                gpu_adapter_name: Some("llvmpipe"),
                refresh_hz: Some(60),
                on_ac_power: Some(true),
                thermal_temp_milli_c: Some(50_000),
                psi_some_avg10_bps: Some(0),
                reduced_motion: Some(false),
                ..OsFidelityProbeInput::default()
            },
            "software",
        ),
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                ssh_connection: true,
                ..OsFidelityProbeInput::default()
            },
            "ssh",
        ),
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                rdp_session: true,
                ..OsFidelityProbeInput::default()
            },
            "rdp",
        ),
        probe_live_os_fidelity(0, 0),
    ];

    for report in &scenarios {
        let pod = report.snapshot;
        let r_snap = FidelityHostSnapshot {
            surface_range: TierRange::new(
                FidelityProfile::from_u8(pod.min_tier).ok_or("bad min_tier")?,
                FidelityProfile::from_u8(pod.max_tier).ok_or("bad max_tier")?,
            ),
            refresh_rate: RefreshRate::from_millihertz(pod.refresh_mhz),
            adapter_kind: match pod.adapter_kind {
                0 => FidelityAdapterKind::HardwareDiscrete,
                1 => FidelityAdapterKind::HardwareIntegrated,
                2 => FidelityAdapterKind::Software,
                _ => FidelityAdapterKind::Headless,
            },
            power_source: match pod.power_source {
                0 => FidelityPowerSource::Ac,
                1 => FidelityPowerSource::Battery,
                2 => FidelityPowerSource::LowPowerBattery,
                _ => FidelityPowerSource::Unknown,
            },
            thermal_level: match pod.thermal_level {
                0 => FidelityThermalLevel::Nominal,
                1 => FidelityThermalLevel::Fair,
                2 => FidelityThermalLevel::Serious,
                _ => FidelityThermalLevel::Critical,
            },
            remote_kind: match pod.remote_kind {
                0 => FidelityRemoteKind::Local,
                1 => FidelityRemoteKind::Rdp,
                2 => FidelityRemoteKind::Vnc,
                3 => FidelityRemoteKind::Ssh,
                _ => FidelityRemoteKind::Headless,
            },
            probe_health: if pod.probe_ok != 0 {
                FidelityProbeHealthMap::all_ok()
            } else {
                FidelityProbeHealthMap::headless_unsupported()
            },
            backdrop_mode: match pod.backdrop_mode {
                0 => FidelityBackdropMode::Auto,
                1 => FidelityBackdropMode::Opaque,
                2 => FidelityBackdropMode::ScrimOnly,
                _ => FidelityBackdropMode::Vibrancy,
            },
            theme_index: pod.theme_index,
            reduced_motion: pod.reduced_motion != 0,
            reduced_transparency: pod.reduced_transparency != 0,
            high_contrast: pod.high_contrast != 0,
            true_black_oled: pod.true_black_oled != 0,
            memory_pressure: pod.memory_pressure != 0,
            software_fallback: pod.software_fallback != 0,
        };
        let r_st = FidelityPolicyKernel::new(r_snap, 0).state();
        let s_eng = sn_core::fidelity_engine_new(pod, 0);
        let s_st = sn_core::fidelity_state(&s_eng);
        assert_eq!(
            s_st.effective,
            r_st.effective.as_u8(),
            "{}: effective",
            report.source
        );
        assert_eq!(
            s_st.clamp_mask,
            r_st.clamp_mask.bits(),
            "{}: clamp_mask",
            report.source
        );
        let (r_opaque, r_scrim) = match r_st.backdrop {
            EffectiveBackdropPresentation::OpaqueOccluded => (1u8, 10_000u16),
            EffectiveBackdropPresentation::TranslucentWithScrim { scrim_min_bps } => {
                (0u8, scrim_min_bps.value())
            }
        };
        assert_eq!(
            s_st.backdrop_opaque, r_opaque,
            "{}: backdrop_opaque",
            report.source
        );
        assert_eq!(
            s_st.scrim_min_bps, r_scrim,
            "{}: scrim_min_bps",
            report.source
        );
    }

    // VRAM headroom threshold dual-run parity (None, budget=0, healthy, 80%, <1 GiB free, 90%, <512 MiB free, usage > budget).
    let gib = 1_024 * 1_024 * 1_024u64;
    let mib = 1_024 * 1_024u64;
    let vram_cases = [
        (None, Some(4 * gib)),
        (Some(0), Some(4 * gib)),
        (Some(10 * gib), None),
        (Some(10 * gib), Some(2 * gib)),
        (Some(10 * gib), Some(8 * gib)),
        (Some(2 * gib), Some(gib + 1)),
        (Some(10 * gib), Some(9 * gib)),
        (Some(2 * gib), Some(2 * gib - 256 * mib)),
        (Some(8 * gib), Some(9 * gib)),
    ];
    let base_snap = FidelityHostSnapshot {
        surface_range: TierRange::new(FidelityProfile::Flat, FidelityProfile::Optical),
        refresh_rate: RefreshRate::from_millihertz(120_000),
        adapter_kind: FidelityAdapterKind::HardwareDiscrete,
        power_source: FidelityPowerSource::Ac,
        thermal_level: FidelityThermalLevel::Nominal,
        remote_kind: FidelityRemoteKind::Local,
        probe_health: FidelityProbeHealthMap::all_ok(),
        backdrop_mode: FidelityBackdropMode::Auto,
        theme_index: 0,
        ..FidelityHostSnapshot::default()
    };
    let r_base = FidelityPolicyKernel::new(base_snap, 0).state();
    let s_base = sn_core::fidelity_state(&sn_core::fidelity_engine_new(
        pn_ffi::wave3::SrxFidelitySnapshotPod {
            min_tier: 2,
            max_tier: 5,
            refresh_mhz: 120_000,
            adapter_kind: 0,
            power_source: 0,
            thermal_level: 0,
            remote_kind: 0,
            probe_ok: 1,
            backdrop_mode: 0,
            theme_index: 0,
            reduced_motion: 0,
            reduced_transparency: 0,
            high_contrast: 0,
            true_black_oled: 0,
            memory_pressure: 0,
            software_fallback: 0,
        },
        0,
    ));
    for (budget, usage) in vram_cases {
        let pod = pn_ffi::wave3::SrxVramHeadroomPod {
            has_budget: u8::from(budget.is_some()),
            has_usage: u8::from(usage.is_some()),
            budget_bytes: budget.unwrap_or(0),
            usage_bytes: usage.unwrap_or(0),
        };
        let r_lvl = pn_core::classify_vram_pressure(budget, usage);
        let s_lvl = sn_core::fidelity_classify_vram_pressure(pod);
        assert_eq!(
            s_lvl,
            r_lvl.as_u8(),
            "vram level mismatch for ({budget:?}, {usage:?})"
        );
        let r_out = pn_core::apply_vram_pressure_to_control_state(r_base, budget, usage);
        let s_out = sn_core::fidelity_apply_vram_to_state(s_base, pod);
        assert_eq!(s_out.effective, r_out.effective.as_u8());
        assert_eq!(s_out.clamp_mask, r_out.clamp_mask.bits());
        let (r_op, r_sc) = match r_out.backdrop {
            EffectiveBackdropPresentation::OpaqueOccluded => (1u8, 10_000u16),
            EffectiveBackdropPresentation::TranslucentWithScrim { scrim_min_bps } => {
                (0u8, scrim_min_bps.value())
            }
        };
        assert_eq!(s_out.backdrop_opaque, r_op);
        assert_eq!(s_out.scrim_min_bps, r_sc);
    }
    Ok(())
}

#[test]
fn pn_layout_text_exhaustive_unicode_and_wrap_dual_run_parity() {
    for cp in 0u32..=0x10_FFFF {
        let Some(ch) = char::from_u32(cp) else {
            continue;
        };
        assert_eq!(
            sn_layout::display_cell_width(cp),
            display_cell_width(ch),
            "display_cell_width mismatch at U+{cp:04X}"
        );
    }

    let samples = [
        "漢\u{0301}a",
        "😀\u{FE0F}b",
        "शर्भ",
        "สวัสดี",
        "ខ្មែរ",
        "a\u{00AD}b",
        "a\u{1100}b",
        "a\u{20000}b",
        "a\u{F0000}b",
        "a\u{3164}b",
        "a\u{FFA0}b",
        "a\u{0600}b",
        "a\u{06DD}b",
        "a\u{070F}b",
        "a\u{0890}b",
        "a\u{08E2}b",
        "a\u{180B}b",
        "a\u{FFF9}b",
        "a\u{1BCA0}b",
        "a\u{1D173}b",
    ];
    for sample in samples {
        let mut s_line = sn_layout::line_new();
        for &b in sample.as_bytes() {
            assert!(sn_layout::line_push_byte(&mut s_line, b));
        }
        let expected_path = match classify_line(sample) {
            LineRenderPath::MonospaceGlyphGrid => 0u32,
            LineRenderPath::ShapedComplex => 1u32,
        };
        assert_eq!(
            sn_layout::classify_line(&s_line),
            expected_path,
            "classify_line mismatch for {sample:?}"
        );
        for max_cols in [1u32, 2, 3, 4] {
            let r_spans = wrap_line_cells(sample, max_cols);
            let s_spans = sn_layout::wrap_line_cells(&s_line, max_cols);
            assert_eq!(
                s_spans.count as usize,
                r_spans.len(),
                "wrap span count mismatch for {sample:?} max_cols={max_cols}"
            );
            for (i, &(rs, re)) in r_spans.iter().enumerate() {
                assert_eq!(s_spans.starts.data[i] as usize, rs);
                assert_eq!(s_spans.ends.data[i] as usize, re);
            }
        }
    }
}

#[test]
fn pn_core_text_fold_exhaustive_bmp_and_supplementary_parity() {
    assert_eq!(sn_core::text_fold_verify(), 1);
    let mut checked = 0u32;
    for code in 0u32..=0xFFFFu32 {
        let Some(ch) = char::from_u32(code) else {
            continue;
        };
        let (r_buf, r_len) = pn_core::fold_char(ch);
        let s_out = sn_core::text_fold_scalar(code);
        assert_eq!(s_out.len, r_len, "len mismatch at U+{code:04X}");
        let expected = [
            if r_len > 0 { r_buf[0] as u32 } else { 0 },
            if r_len > 1 { r_buf[1] as u32 } else { 0 },
            if r_len > 2 { r_buf[2] as u32 } else { 0 },
        ];
        assert_eq!(
            [s_out.c0, s_out.c1, s_out.c2],
            expected,
            "scalars mismatch at U+{code:04X}"
        );
        assert_eq!(
            sn_core::text_fold_is_combining(code),
            r_len == 0,
            "combining mismatch at U+{code:04X}"
        );
        checked += 1;
    }
    assert_eq!(checked, 63_488);
    for code in [0x10000u32, 0x1F600u32, 0x10FFFFu32] {
        let Some(ch) = char::from_u32(code) else {
            panic!("invalid supplementary test scalar U+{code:X}");
        };
        let (r_buf, r_len) = pn_core::fold_char(ch);
        let s_out = sn_core::text_fold_scalar(code);
        assert_eq!(s_out.len, r_len, "len mismatch at U+{code:X}");
        assert_eq!(s_out.c0, r_buf[0] as u32, "c0 mismatch at U+{code:X}");
    }
}

#[test]
fn pn_widgets_action_list_dual_run_matches_rust_oracle() {
    use pn_core::{KeyModifiers, WidgetEvent, WidgetId, WidgetKey};
    use pn_widgets::{ActionItem, ActionList, ActionListOrientation};

    assert_eq!(sn_widgets::action_list_verify(), 1);

    let items: Vec<(&str, Option<&str>, bool)> = vec![
        ("Disabled", None, true),
        ("Café", None, false),
        ("Skip", Some("hidden"), true),
        ("Straße", None, false),
        ("Menu", Some("open ﬁle"), false),
        ("İstanbul", None, false),
        ("Alpha", Some("café note"), false),
    ];

    let rust_items: Vec<ActionItem> = items
        .iter()
        .enumerate()
        .map(|(i, &(label, detail, disabled))| {
            let mut item = ActionItem::new(i as u64, label).with_disabled(disabled);
            if let Some(d) = detail {
                item = item.with_detail(d);
            }
            item
        })
        .collect();
    let mut r_list = ActionList::new(
        WidgetId(7),
        "Actions",
        rust_items,
        ActionListOrientation::Vertical,
    );
    r_list.set_focused(true);

    let mut s_list = sn_widgets::action_list_new();
    for &(label, detail, disabled) in &items {
        let idx = sn_widgets::action_list_push_item(&mut s_list, disabled);
        assert_ne!(idx, u32::MAX);
        for &b in label.as_bytes() {
            assert!(sn_widgets::action_list_append_label_byte(
                &mut s_list,
                idx,
                b
            ));
        }
        if let Some(d) = detail {
            for &b in d.as_bytes() {
                assert!(sn_widgets::action_list_append_detail_byte(
                    &mut s_list,
                    idx,
                    b
                ));
            }
        }
    }

    assert_eq!(Some(s_list.focus_idx as usize), r_list.active_index());
    let down = WidgetEvent::Key {
        key: WidgetKey::Down,
        modifiers: KeyModifiers::default(),
        now_ms: 0,
    };
    let up = WidgetEvent::Key {
        key: WidgetKey::Up,
        modifiers: KeyModifiers::default(),
        now_ms: 0,
    };
    for _ in 0..8 {
        let _ = r_list.handle_event(&down);
        let s_idx = sn_widgets::action_list_move_next(&mut s_list);
        assert_eq!(Some(s_idx as usize), r_list.active_index());
    }
    for _ in 0..8 {
        let _ = r_list.handle_event(&up);
        let s_idx = sn_widgets::action_list_move_prev(&mut s_list);
        assert_eq!(Some(s_idx as usize), r_list.active_index());
    }

    let queries = [
        "", "\u{0301}", "cafe", "CAFE", "straße", "STRASSE", "file", "istanbul", "note", "alpha",
        "hidden", "nomatch",
    ];
    let mut r_out = Vec::new();
    for q in queries {
        let q_bytes = q.as_bytes();
        assert!(q_bytes.len() <= 16);
        let mut s_q = SrxArrU8_16 { data: [0; 16] };
        s_q.data[..q_bytes.len()].copy_from_slice(q_bytes);
        r_list.matching_indices(q, &mut r_out);
        let s_out = sn_widgets::action_list_filter(&s_list, s_q, q_bytes.len() as u32);
        let s_indices: Vec<usize> = s_out.indices.data[..s_out.count as usize]
            .iter()
            .map(|&i| i as usize)
            .collect();
        assert_eq!(s_indices, r_out, "filter parity mismatch for query {q:?}");
    }
}

#[test]
fn pn_core_a11y_guard_exhaustive_dual_run_parity() {
    use pn_core::{A11yCoalescer, LocalEditGuard};
    use pn_ffi::wave3::SrxLocalEditGuardPod;

    assert_eq!(sn_core::a11y_guard_verify(), 1);
    let mut checked = 0usize;
    for flags in 0u8..32u8 {
        let is_focused = (flags & 1) != 0;
        let is_enabled = (flags & 2) != 0;
        let is_readonly = (flags & 4) != 0;
        let safety_modal_active = (flags & 8) != 0;
        let ime_preedit_active = (flags & 16) != 0;
        for rev_match in [false, true] {
            let (expected_rev, current_rev) = if rev_match { (7, 7) } else { (6, 7) };
            for gen_match in [false, true] {
                let (expected_gen, current_gen) = if gen_match { (2, 2) } else { (1, 2) };
                for utf8_bytes in [0usize, 1, 1_023, 1_024, 4_096] {
                    let r_guard = LocalEditGuard {
                        expected_rev,
                        current_rev,
                        expected_gen,
                        current_gen,
                        is_focused,
                        is_enabled,
                        is_readonly,
                        safety_modal_active,
                        ime_preedit_active,
                        utf8_bytes,
                    };
                    let s_guard = SrxLocalEditGuardPod {
                        expected_rev,
                        current_rev,
                        expected_gen,
                        current_gen,
                        utf8_bytes: utf8_bytes as u32,
                        is_focused: u8::from(is_focused),
                        is_enabled: u8::from(is_enabled),
                        is_readonly: u8::from(is_readonly),
                        safety_modal_active: u8::from(safety_modal_active),
                        ime_preedit_active: u8::from(ime_preedit_active),
                    };
                    assert_eq!(
                        sn_core::validate_local_edit(&s_guard),
                        A11yCoalescer::validate_local_edit(r_guard),
                        "validate_local_edit mismatch flags={flags} rev={rev_match} gen={gen_match} len={utf8_bytes}"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 640);
}

#[test]
fn pn_widgets_focus_modality_exhaustive_dual_run_parity() {
    use pn_widgets::{FocusModality, focus_ring_visible};

    assert_eq!(sn_widgets::focus_verify(), 1);
    let profiles = [
        (SurfaceProfile::Desktop, 0u8),
        (SurfaceProfile::WebCanvas, 1u8),
        (SurfaceProfile::WebAria, 2u8),
        (SurfaceProfile::MobileTablet, 3u8),
        (SurfaceProfile::Tv10Foot, 4u8),
        (SurfaceProfile::Sbc512MiB, 5u8),
    ];
    let modalities = [
        (FocusModality::Pointer, 0u8),
        (FocusModality::Keyboard, 1u8),
        (FocusModality::Programmatic, 2u8),
    ];
    let triggers = [
        (None, 255u8),
        (Some(FocusModality::Pointer), 0u8),
        (Some(FocusModality::Keyboard), 1u8),
        (Some(FocusModality::Programmatic), 2u8),
    ];
    let mut checked = 0usize;
    for (profile, p_code) in profiles {
        for theme in ALL_THEMES {
            let hc = theme.is_high_contrast();
            for (modality, m_code) in modalities {
                for is_editable in [false, true] {
                    for (trigger, t_code) in triggers {
                        assert_eq!(
                            sn_widgets::focus_ring_visible(p_code, hc, m_code, is_editable, t_code),
                            focus_ring_visible(profile, theme, modality, is_editable, trigger),
                            "focus_ring_visible mismatch profile={profile:?} theme={theme:?} modality={modality:?} editable={is_editable} trigger={trigger:?}"
                        );
                        checked += 1;
                    }
                }
            }
        }
    }
    assert_eq!(checked, 3_456);
}

#[test]
fn pn_diff_fg_iou_dual_run_matches_rust_oracle() -> Result<(), Box<dyn std::error::Error>> {
    use pn_diff::diff_surfaces_with_bg;

    assert_eq!(sn_diff::fg_iou_verify(), 1);
    let bg = 0xFF10_2030u32;
    let hdr = 0xFF20_3040u32;
    let fg = 0xFFFF_D166u32;
    let near_bg = 0xFF12_2030u32; // delta = 2 from bg

    let run_case = |left: &RgbaSurface,
                    right: &RgbaSurface,
                    max_delta: u8,
                    max_ratio_ppm: u32,
                    min_iou_ppm: u32|
     -> Result<pn_diff::PixelDiffReport, Box<dyn std::error::Error>> {
        let cfg = PixelDiffConfig {
            max_channel_delta: max_delta,
            max_diff_ratio_ppm: max_ratio_ppm,
        };
        let r_rep = diff_surfaces_with_bg(left, right, cfg, bg)?;
        let mut s_acc = sn_diff::fg_iou_init(bg, max_delta);
        for (lp, rp) in left
            .pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .zip(right.pixels().as_chunks::<4>().0.iter())
        {
            sn_diff::fg_iou_step(
                &mut s_acc, lp[0], lp[1], lp[2], lp[3], rp[0], rp[1], rp[2], rp[3],
            );
        }
        let s_rep = sn_diff::fg_iou_finish(&s_acc);
        assert_eq!(s_rep.fg_left_pixels, r_rep.fg_left_pixels);
        assert_eq!(s_rep.fg_right_pixels, r_rep.fg_right_pixels);
        assert_eq!(s_rep.fg_iou_ppm, r_rep.fg_iou_ppm);
        assert_eq!(
            sn_diff::fg_iou_passed(&s_rep, min_iou_ppm),
            r_rep.passed_with_min_fg_iou(min_iou_ppm)
        );
        Ok(r_rep)
    };

    // Case 1: Identical frames with header bar at (0, 0).
    let mut with_hdr = RgbaSurface::new(16, 16)?;
    with_hdr.clear(bg);
    with_hdr.fill_rect_opaque(Rect::new(0, 0, 16, 2), hdr);
    with_hdr.fill_rect_opaque(Rect::new(4, 4, 4, 4), fg);
    let rep_id = run_case(&with_hdr, &with_hdr, 0, 0, 1_000_000)?;
    assert_eq!(rep_id.fg_iou_ppm, 1_000_000);

    // Case 2: Both blank.
    let mut blank = RgbaSurface::new(16, 16)?;
    blank.clear(bg);
    let rep_both = run_case(&blank, &blank, 0, 0, 1_000_000)?;
    assert_eq!(rep_both.fg_left_pixels, 0);
    assert_eq!(rep_both.fg_right_pixels, 0);
    assert_eq!(rep_both.fg_iou_ppm, 1_000_000);

    // Case 3: Blank vs foreground.
    let rep_blank = run_case(&with_hdr, &blank, 0, 1_000_000, 1)?;
    assert_eq!(rep_blank.fg_right_pixels, 0);
    assert_eq!(rep_blank.fg_iou_ppm, 0);

    // Case 4: Sparse shifted foreground (pixel diff passes, IoU == 0).
    let mut left_s = RgbaSurface::new(16, 16)?;
    left_s.clear(bg);
    left_s.fill_rect_opaque(Rect::new(2, 2, 2, 2), fg);
    let mut right_s = RgbaSurface::new(16, 16)?;
    right_s.clear(bg);
    right_s.fill_rect_opaque(Rect::new(10, 10, 2, 2), fg);
    let rep_shift = run_case(&left_s, &right_s, 0, 50_000, 1)?;
    assert!(rep_shift.passed);
    assert_eq!(rep_shift.fg_iou_ppm, 0);

    // Case 5: 1/3 overlap (333_333 ppm).
    let mut left_p = RgbaSurface::new(4, 1)?;
    left_p.clear(bg);
    left_p.fill_rect_opaque(Rect::new(0, 0, 2, 1), fg);
    let mut right_p = RgbaSurface::new(4, 1)?;
    right_p.clear(bg);
    right_p.fill_rect_opaque(Rect::new(1, 0, 2, 1), fg);
    let rep_part = run_case(&left_p, &right_p, 0, 1_000_000, 333_333)?;
    assert_eq!(rep_part.fg_iou_ppm, 333_333);

    // Case 6: Non-zero max_channel_delta tolerance (delta = 2 ignored).
    let mut noisy = RgbaSurface::new(4, 4)?;
    noisy.clear(near_bg);
    noisy.fill_rect_opaque(Rect::new(1, 1, 2, 2), fg);
    let mut clean = RgbaSurface::new(4, 4)?;
    clean.clear(bg);
    clean.fill_rect_opaque(Rect::new(1, 1, 2, 2), fg);
    let rep_tol = run_case(&noisy, &clean, 2, 0, 1_000_000)?;
    assert_eq!(rep_tol.fg_left_pixels, 4);
    assert_eq!(rep_tol.fg_right_pixels, 4);
    assert_eq!(rep_tol.fg_iou_ppm, 1_000_000);
    Ok(())
}

#[test]
fn pn_widgets_esc_precedence_exhaustive_dual_run_parity() {
    use pn_widgets::{EscOutcome, EscPrecedence};

    assert_eq!(sn_widgets::input_verify(), 1);
    let mut checked = 0usize;
    for mask in 0u8..64u8 {
        let has_safety = (mask & 1) != 0;
        let focus_inside = (mask & 2) != 0;
        let ime_preedit = (mask & 4) != 0;
        let popover = (mask & 8) != 0;
        let filter_or_sel = (mask & 16) != 0;
        let dismissible = (mask & 32) != 0;

        let mut overlays = OverlayDispatcher::new();
        if dismissible {
            let _ = overlays.push(OverlayEntry {
                id: 1,
                layer: OverlayLayer::CommandPalette,
                title: "Palette".to_owned(),
                bounds: Rect::new(0, 0, 200, 100),
                traps_focus: true,
            });
        }
        if has_safety {
            let _ = overlays.push(OverlayEntry {
                id: 2,
                layer: OverlayLayer::SafetyModal,
                title: "Safety".to_owned(),
                bounds: Rect::new(0, 0, 200, 100),
                traps_focus: true,
            });
        }

        let r_code = match EscPrecedence::resolve(
            &mut overlays,
            focus_inside,
            ime_preedit,
            popover,
            filter_or_sel,
        ) {
            EscOutcome::BlockedBySafetyModal { .. } => 0u8,
            EscOutcome::CancelledImePreedit => 1u8,
            EscOutcome::ClosedTransientPopover => 2u8,
            EscOutcome::ClearedFilterOrSelection => 3u8,
            EscOutcome::DismissedOverlay { .. } => 4u8,
            EscOutcome::Unhandled => 5u8,
        };
        let s_code = sn_widgets::esc_precedence_resolve(
            has_safety,
            focus_inside,
            ime_preedit,
            popover,
            filter_or_sel,
            dismissible,
        );
        assert_eq!(s_code, r_code, "esc_precedence mismatch mask={mask}");
        checked += 1;
    }
    assert_eq!(checked, 64);
}

#[test]
fn pn_widgets_pointer_capture_dual_run_matches_rust_oracle() {
    use pn_core::{PointerButton, WidgetId};
    use pn_widgets::{ModalConfirmInput, PointerCapture};

    let mut r_cap = PointerCapture::new();
    let mut s_cap = sn_widgets::pointer_capture_new();

    // Dead-zone boundary check across small offsets and negative deltas.
    for (sx, sy) in [(10, 20), (-5, -5)] {
        r_cap.begin(WidgetId(42), PointerButton::Primary, sx, sy);
        assert!(sn_widgets::pointer_capture_begin(&mut s_cap, 42, 0, sx, sy));
        for dist in 0..=6 {
            let rx = sx + dist;
            let ry = sy;
            assert_eq!(
                sn_widgets::pointer_capture_update_move(&mut s_cap, rx, ry),
                r_cap.update_move(rx, ry),
                "dead-zone mismatch at dist={dist}"
            );
        }
        let r_end = r_cap.end();
        let s_end = sn_widgets::pointer_capture_end(&mut s_cap);
        assert_eq!(s_end.had_owner != 0, r_end.is_some());
        if let Some((owner, dragging)) = r_end {
            assert_eq!(s_end.owner_id, owner.0);
            assert_eq!(s_end.was_dragging != 0, dragging);
        }
    }

    // Extreme i32 coordinates must not overflow or trap.
    r_cap.begin(WidgetId(99), PointerButton::Secondary, i32::MIN, i32::MIN);
    assert!(sn_widgets::pointer_capture_begin(
        &mut s_cap,
        99,
        1,
        i32::MIN,
        i32::MIN
    ));
    assert_eq!(
        sn_widgets::pointer_capture_update_move(&mut s_cap, i32::MAX, i32::MAX),
        r_cap.update_move(i32::MAX, i32::MAX)
    );

    // Cancel clears owner and dragging.
    let r_cancel = r_cap.cancel();
    let s_cancel = sn_widgets::pointer_capture_cancel(&mut s_cap);
    assert_eq!(s_cancel.had_owner != 0, r_cancel.is_some());
    assert_eq!(s_cancel.owner_id, r_cancel.map_or(0, |id| id.0));
    assert_eq!(s_cancel.was_dragging, 0);

    // SafetyModal mount aborts active drag and enforces 300 ms lazy cooldown.
    r_cap.begin(WidgetId(7), PointerButton::Primary, 0, 0);
    assert!(sn_widgets::pointer_capture_begin(&mut s_cap, 7, 0, 0, 0));
    assert!(r_cap.update_move(5, 0));
    assert!(sn_widgets::pointer_capture_update_move(&mut s_cap, 5, 0));

    let r_abort = r_cap.on_safety_modal_mounted(1_000);
    let s_abort = sn_widgets::pointer_capture_on_safety_modal_mounted(&mut s_cap, 1_000);
    assert_eq!(s_abort.had_owner != 0, r_abort.is_some());
    assert_eq!(s_abort.owner_id, r_abort.map_or(0, |id| id.0));
    assert_eq!(s_abort.was_dragging, 0);

    let steps = [
        (ModalConfirmInput::PointerDown, 0u8, 1_299u64),
        (ModalConfirmInput::KeyConfirm, 2u8, 900u64), // clock regression re-anchors
        (ModalConfirmInput::PointerDown, 0u8, 1_199u64),
        (ModalConfirmInput::PointerUp, 1u8, 1_200u64), // no fresh down
        (ModalConfirmInput::PointerDown, 0u8, 1_200u64),
        (ModalConfirmInput::PointerUp, 1u8, 1_201u64),
        (ModalConfirmInput::PointerUp, 1u8, 1_202u64), // flag consumed
        (ModalConfirmInput::KeyConfirm, 2u8, 1_203u64),
    ];
    for (r_in, s_in, now_ms) in steps {
        assert_eq!(
            sn_widgets::pointer_capture_allow_modal_confirm(&mut s_cap, s_in, now_ms),
            r_cap.allow_modal_confirm(r_in, now_ms),
            "modal confirm mismatch at now_ms={now_ms} input={r_in:?}"
        );
        assert_eq!(s_cap.cooldown_rejections, r_cap.cooldown_rejections());
    }

    // Saturation at u64::MAX - 10.
    let _ = r_cap.on_safety_modal_mounted(u64::MAX - 10);
    let _ = sn_widgets::pointer_capture_on_safety_modal_mounted(&mut s_cap, u64::MAX - 10);
    assert_eq!(
        s_cap.modal_cooldown_until_ms,
        r_cap.modal_cooldown_until_ms().unwrap_or(0)
    );
    assert_eq!(
        sn_widgets::pointer_capture_allow_modal_confirm(&mut s_cap, 0, u64::MAX - 1),
        r_cap.allow_modal_confirm(ModalConfirmInput::PointerDown, u64::MAX - 1)
    );

    r_cap.on_safety_modal_closed();
    assert!(sn_widgets::pointer_capture_on_safety_modal_closed(
        &mut s_cap
    ));
    assert_eq!(
        sn_widgets::pointer_capture_allow_modal_confirm(&mut s_cap, 1, 0),
        r_cap.allow_modal_confirm(ModalConfirmInput::PointerUp, 0)
    );
}

#[test]
fn pn_widgets_split_ratio_dual_run_matches_rust_oracle() {
    use pn_core::WidgetId;
    use pn_widgets::{SplitRatioKernel, SplitTabStrip, WidgetAction};

    assert_eq!(sn_widgets::split_ratio_verify(), 1);
    for init in [0u16, 499, 500, 5_000, 9_500, 9_501, u16::MAX] {
        let r_k = SplitRatioKernel::new(FlexDirection::Row, init, 4);
        let s_k = sn_widgets::split_ratio_new(0, u32::from(init), 4);
        assert_eq!(s_k.ratio_bp, u32::from(r_k.ratio_bp()));
        assert_eq!(
            sn_widgets::split_clamp_ratio_bp(u32::from(init)),
            u32::from(r_k.ratio_bp())
        );
    }

    let mut r_k = SplitRatioKernel::new(FlexDirection::Row, 5_000, 4);
    let mut s_k = sn_widgets::split_ratio_new(0, 5_000, 4);
    for preview in [0u16, 499, 7_250, 9_501, u16::MAX] {
        r_k.set_preview_bp(preview);
        let s_p = sn_widgets::split_ratio_set_preview(&mut s_k, u32::from(preview));
        assert_eq!(s_p, u32::from(r_k.effective_ratio_bp()));
        assert_eq!(
            sn_widgets::split_ratio_effective_bp(&s_k),
            u32::from(r_k.effective_ratio_bp())
        );
    }
    r_k.revert_preview();
    assert_eq!(
        sn_widgets::split_ratio_revert_preview(&mut s_k),
        u32::from(r_k.ratio_bp())
    );
    r_k.set_preview_bp(8_000);
    let _ = sn_widgets::split_ratio_set_preview(&mut s_k, 8_000);
    assert_eq!(
        sn_widgets::split_ratio_commit_preview(&mut s_k),
        u32::from(r_k.commit_preview())
    );

    let mut r_strip = SplitTabStrip::new(
        WidgetId(1),
        "split",
        Vec::new(),
        FlexDirection::Row,
        8_000,
        4,
    );
    for delta in [i32::MIN, -10_000, -500, 0, 500, 10_000, i32::MAX] {
        let r_next = match r_strip.nudge_split(delta) {
            WidgetAction::SplitChanged { ratio_bp, .. } => u32::from(ratio_bp),
            other => panic!("unexpected action: {other:?}"),
        };
        let s_next = sn_widgets::split_ratio_nudge_bp(&mut s_k, delta);
        assert_eq!(s_next, r_next, "nudge mismatch delta={delta}");
    }
}
