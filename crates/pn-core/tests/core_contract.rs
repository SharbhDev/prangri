//! Integration contract tests for `pn-core` covering `design/renderer.md` invariants.

use pn_core::{
    A11yCoalescer, A11yNodeSpec, A11yRole, DEVICE_LOST_BURST_LIMIT, DEVICE_LOST_RATE_LIMIT_MS,
    Direction, DisplayListError, DisplayOp, GpuBackend, MAX_CLIP_DEPTH, MAX_OLED_SHIFT_PX,
    MIN_STREAM_INTERVAL_MS, NormalizedTileGrid, OverlayDispatcher, OverlayEntry, OverlayError,
    OverlayLayer, Rect, RenderBackend, RenderBand, RenderError, RingTelemetrySink,
    STALE_OFFLINE_SECS, SrxDisplayList, TileSlot, TvGridError, UiTelemetryEvent, UiTelemetrySink,
    WebGpuFallbackReason, WebRenderBackend, oled_shift_px, scrub_k_inv_12, validate_node_spec,
};

struct MockBackend {
    frames: usize,
    last_ops: usize,
}

impl RenderBackend for MockBackend {
    fn submit_frame(&mut self, list: &SrxDisplayList, _damage: &[Rect]) -> Result<(), RenderError> {
        list.finalize()?;
        self.frames = self.frames.saturating_add(1);
        self.last_ops = list.len();
        Ok(())
    }
}

struct SampleNode {
    id: u64,
    role: A11yRole,
    label: &'static str,
}

impl A11yNodeSpec for SampleNode {
    fn a11y_id(&self) -> u64 {
        self.id
    }

    fn a11y_role(&self) -> A11yRole {
        self.role
    }

    fn a11y_label(&self) -> &str {
        self.label
    }
}

#[test]
fn display_list_10_primitives_clip_balance_and_band_counts() -> Result<(), RenderError> {
    let mut list = SrxDisplayList::new();
    let r = Rect::new(0, 0, 120, 40);

    // Unbalanced pop fails closed.
    assert_eq!(
        list.push(RenderBand::Chrome, DisplayOp::ClipPop),
        Err(DisplayListError::UnbalancedClipPop)
    );

    // Push all ten distinct primitives across the three bands.
    list.push(
        RenderBand::Chrome,
        DisplayOp::ShadowRect {
            rect: r,
            spread_px: 2,
            blur_px: 6,
            radius_px: 0,
            color_argb: 0x4400_0000,
        },
    )?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: r,
            color_argb: 0xFF10_1418,
            radius_px: 4,
            border_width_px: 0,
            border_argb: 0,
        },
    )?;
    list.push(
        RenderBand::Chrome,
        DisplayOp::HairlineRule {
            x0: 0,
            y0: 39,
            x1: 120,
            y1: 39,
            color_argb: 0xFF28_3038,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::ClipPush {
            rect: r,
            radius_px: 2,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: r,
            cols: 15,
            rows: 2,
            cell_w: 8,
            cell_h: 16,
            fg_argb: 0xFFEB_EDF0,
            bg_argb: 0xFF10_1418,
            glyph_offset: 0,
            glyph_len: 30,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::ShapedRun {
            rect: r,
            fg_argb: 0xFFEB_EDF0,
            run_id: 7,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::AtlasQuad {
            dst: r,
            src: r,
            atlas_id: 1,
            tint_argb: 0xFFFF_FFFF,
        },
    )?;
    list.push(
        RenderBand::GlyphGrid,
        DisplayOp::CachedVectorTile {
            rect: r,
            tile_hash: 0xDEAD_BEEF,
        },
    )?;
    list.push(
        RenderBand::Overlay,
        DisplayOp::ImeUnderline {
            x: 8,
            y: 16,
            width: 32,
            color_argb: 0xFFFF_AA00,
            dashed: true,
        },
    )?;

    // Unclosed clip fails finalization.
    assert_eq!(list.clip_depth(), 1);
    assert_eq!(
        list.finalize(),
        Err(DisplayListError::UnclosedClips { depth: 1 })
    );

    list.push(RenderBand::GlyphGrid, DisplayOp::ClipPop)?;
    assert_eq!(list.clip_depth(), 0);
    assert_eq!(list.len(), 10);
    assert_eq!(list.band_counts(), [3, 6, 1]);

    let mut backend = MockBackend {
        frames: 0,
        last_ops: 0,
    };
    backend.submit_frame(&list, &[r])?;
    assert_eq!(backend.frames, 1);
    assert_eq!(backend.last_ops, 10);

    // Clip stack overflow fails closed at MAX_CLIP_DEPTH.
    list.clear();
    assert!(list.is_empty());
    for _ in 0..MAX_CLIP_DEPTH {
        list.push(
            RenderBand::Chrome,
            DisplayOp::ClipPush {
                rect: r,
                radius_px: 0,
            },
        )?;
    }
    assert_eq!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::ClipPush {
                rect: r,
                radius_px: 0,
            },
        ),
        Err(DisplayListError::ClipStackOverflow {
            max: MAX_CLIP_DEPTH
        })
    );
    Ok(())
}

#[test]
fn overlay_dispatcher_inv_gui_08_occludes_webview_under_safety_modal() -> Result<(), OverlayError> {
    let mut dispatcher = OverlayDispatcher::new();
    let bounds = Rect::new(0, 0, 800, 600);

    dispatcher.push(OverlayEntry {
        id: 1,
        layer: OverlayLayer::EmbeddedWebView,
        title: "Docs preview".to_owned(),
        bounds,
        traps_focus: false,
    })?;
    assert!(!dispatcher.is_webview_occluded());
    assert_eq!(dispatcher.active_focus_owner(), None);

    // Duplicate IDs fail closed.
    assert_eq!(
        dispatcher.push(OverlayEntry {
            id: 1,
            layer: OverlayLayer::Tooltip,
            title: "Dup".to_owned(),
            bounds,
            traps_focus: false,
        }),
        Err(OverlayError::DuplicateId(1))
    );

    dispatcher.push(OverlayEntry {
        id: 2,
        layer: OverlayLayer::CommandPalette,
        title: "Commands".to_owned(),
        bounds,
        traps_focus: true,
    })?;
    assert!(dispatcher.is_webview_occluded());
    assert_eq!(dispatcher.active_focus_owner(), Some(2));

    dispatcher.push(OverlayEntry {
        id: 3,
        layer: OverlayLayer::SafetyModal,
        title: "Cedar approval".to_owned(),
        bounds,
        traps_focus: true,
    })?;
    // Even if a lower layer is pushed afterward, SafetyModal remains top and paints last.
    dispatcher.push(OverlayEntry {
        id: 4,
        layer: OverlayLayer::Tooltip,
        title: "Hint".to_owned(),
        bounds,
        traps_focus: false,
    })?;

    assert_eq!(dispatcher.top().map(|e| e.id), Some(3));
    assert_eq!(dispatcher.active_focus_owner(), Some(3));
    let ids: Vec<u64> = dispatcher
        .render_order()
        .into_iter()
        .map(|e| e.id)
        .collect();
    assert_eq!(ids, vec![1, 4, 2, 3]);

    assert_eq!(dispatcher.dismiss(3), None);
    assert_eq!(
        dispatcher
            .resolve_safety_modal(3, pn_core::SafetyDecision::Allow)
            .map(|(e, d)| (e.id, d)),
        Some((3, pn_core::SafetyDecision::Allow))
    );
    assert_eq!(dispatcher.active_focus_owner(), Some(2));
    assert!(dispatcher.is_webview_occluded());
    assert_eq!(dispatcher.dismiss(4).map(|e| e.id), Some(4));
    assert_eq!(dispatcher.dismiss(2).map(|e| e.id), Some(2));
    assert!(!dispatcher.is_webview_occluded());
    assert_eq!(dispatcher.pop().map(|e| e.id), Some(1));
    assert!(dispatcher.is_empty());
    Ok(())
}

#[test]
fn tv_tile_grid_tarjan_scc_tie_break_oled_shift_and_stale_focus_retention()
-> Result<(), TvGridError> {
    // Reject invalid geometries fail-closed.
    assert_eq!(
        NormalizedTileGrid::new(0, 2, Vec::new()),
        Err(TvGridError::ZeroDimensions)
    );
    assert_eq!(
        NormalizedTileGrid::new(
            2,
            2,
            vec![TileSlot {
                id: 1,
                col: 1,
                row: 0,
                col_span: 2,
                row_span: 1,
                stale: false,
            }]
        ),
        Err(TvGridError::OutOfBounds(1))
    );
    assert_eq!(
        NormalizedTileGrid::new(
            2,
            2,
            vec![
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
                    col: 1,
                    row: 0,
                    col_span: 1,
                    row_span: 1,
                    stale: false,
                },
            ]
        ),
        Err(TvGridError::OverlappingTile(2))
    );

    // Spanning tile (id=10) at col 0 spans rows 0..2; Right ties between id=20 (row 0) and id=30 (row 1).
    let mut grid = NormalizedTileGrid::new(
        3,
        2,
        vec![
            TileSlot {
                id: 30,
                col: 1,
                row: 1,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
            TileSlot {
                id: 10,
                col: 0,
                row: 0,
                col_span: 1,
                row_span: 2,
                stale: false,
            },
            TileSlot {
                id: 20,
                col: 1,
                row: 0,
                col_span: 2,
                row_span: 1,
                stale: false,
            },
            TileSlot {
                id: 40,
                col: 2,
                row: 1,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
        ],
    )?;

    assert_eq!(grid.focused(), Some(10));
    assert!(grid.is_strongly_connected());
    assert_eq!(grid.tarjan_scc_count(), 1);
    // Spanning-tile Right tie-break picks lowest row, then lowest col -> tile 20.
    assert_eq!(grid.move_focus(Direction::Right), Some(20));
    assert_eq!(grid.move_focus(Direction::Down), Some(30));
    assert_eq!(grid.move_focus(Direction::Right), Some(40));

    // Offline >= 60 s marks all tiles stale while preserving focused tile 40.
    grid.update_offline_duration(STALE_OFFLINE_SECS - 1);
    assert!(grid.tiles().iter().all(|t| !t.stale));
    grid.update_offline_duration(STALE_OFFLINE_SECS);
    assert!(grid.tiles().iter().all(|t| t.stale));
    assert_eq!(grid.focused(), Some(40));

    // OLED shift stays bounded inside [-6, 6] and 5% overscan inset.
    for tick in 0..64u64 {
        let (dx, dy) = oled_shift_px(tick, 1920, 1080);
        assert!((-MAX_OLED_SHIFT_PX..=MAX_OLED_SHIFT_PX).contains(&dx));
        assert!((-MAX_OLED_SHIFT_PX..=MAX_OLED_SHIFT_PX).contains(&dy));
        let (sx, sy) = oled_shift_px(tick, 60, 60);
        assert!((-3..=3).contains(&sx));
        assert!((-3..=3).contains(&sy));
    }
    assert_eq!(oled_shift_px(5, 10, 10), (0, 0));
    Ok(())
}

#[test]
fn a11y_coalescer_0ms_input_flush_15hz_stream_cap_and_buffer_rev_cas() {
    let valid = SampleNode {
        id: 42,
        role: A11yRole::Terminal,
        label: "Primary terminal",
    };
    let invalid_id = SampleNode {
        id: 0,
        role: A11yRole::Button,
        label: "Run",
    };
    let invalid_label = SampleNode {
        id: 7,
        role: A11yRole::Pane,
        label: "   ",
    };
    assert!(validate_node_spec(&valid));
    assert!(!validate_node_spec(&invalid_id));
    assert!(!validate_node_spec(&invalid_label));

    let mut coalescer = A11yCoalescer::new();
    let input = coalescer.push_input_update(
        1,
        A11yRole::TextInput,
        "Editor".to_owned(),
        "hello".to_owned(),
        10,
    );
    assert!(input.immediate);
    assert_eq!(input.timestamp_ms, 10);

    // First stream update emits immediately; rapid follow-ups coalesce to >= 67 ms.
    let s1 = coalescer.push_stream_update(
        2,
        A11yRole::Terminal,
        "PTY".to_owned(),
        "line 1".to_owned(),
        100,
    );
    assert!(s1.is_some());
    assert!(
        coalescer
            .push_stream_update(
                2,
                A11yRole::Terminal,
                "PTY".to_owned(),
                "line 2".to_owned(),
                120
            )
            .is_none()
    );
    assert!(
        coalescer
            .push_stream_update(
                2,
                A11yRole::Terminal,
                "PTY".to_owned(),
                "line 3".to_owned(),
                150
            )
            .is_none()
    );
    assert!(
        coalescer
            .poll_stream(100 + MIN_STREAM_INTERVAL_MS - 1)
            .is_none()
    );

    let flushed = coalescer.poll_stream(100 + MIN_STREAM_INTERVAL_MS);
    assert_eq!(flushed.as_ref().map(|c| c.text.as_str()), Some("line 3"));
    assert_eq!(flushed.as_ref().map(|c| c.immediate), Some(false));
    assert!(coalescer.poll_stream(500).is_none());

    assert!(A11yCoalescer::check_buffer_rev(9, 9));
    assert!(!A11yCoalescer::check_buffer_rev(9, 10));
}

#[test]
fn telemetry_sink_pins_startup_scrubs_k_inv_12_rate_limits_and_rotates_ring() {
    let scrubbed = scrub_k_inv_12(
        "auth=Bearer abc.def.ghi key=sk-1234567890 gh=ghp_abcdef12345 aws=AKIAIOSFODNN7EXAMPLE password=hunter2 token=xyz987 secret=top API_KEY=k123",
    );
    assert!(!scrubbed.contains("abc.def.ghi"));
    assert!(!scrubbed.contains("sk-1234567890"));
    assert!(!scrubbed.contains("ghp_abcdef12345"));
    assert!(!scrubbed.contains("AKIAIOSFODNN7EXAMPLE"));
    assert!(!scrubbed.contains("hunter2"));
    assert!(!scrubbed.contains("xyz987"));
    assert!(!scrubbed.contains("top"));
    assert!(!scrubbed.contains("k123"));
    assert!(scrubbed.contains("[REDACTED:secret]"));

    let mut sink = RingTelemetrySink::new(260);
    // Keep WebRenderBackend referenced cleanly in contract verification.
    let _web = WebRenderBackend::WebGpu;

    sink.record(UiTelemetryEvent {
        backend: GpuBackend::Metal,
        adapter_name: "Apple M3 Bearer secret_hdr".to_owned(),
        is_software_fallback: false,
        device_lost_events: 0,
        web_gpu_fallback_reason: None,
        frame_p99_us: 8_000,
        untouched_pane_repaints: 0,
        timestamp_ms: 0,
        is_startup: true,
        note: "password=bootpass".to_owned(),
        backdrop_cap: None,
        presentation_regime: None,
        graphics_clamp_reason: None,
    });
    assert!(sink.pinned_startup().is_some());
    assert!(sink.events().is_empty());

    // Emit burst of 3 device-lost events + 2 rate-limited events within 1 s + 1 allowed after 1 s.
    for i in 0..(DEVICE_LOST_BURST_LIMIT + 2) {
        sink.record(UiTelemetryEvent {
            backend: GpuBackend::VulkanLavapipe,
            adapter_name: "llvmpipe".to_owned(),
            is_software_fallback: true,
            device_lost_events: 1,
            web_gpu_fallback_reason: Some(WebGpuFallbackReason::DeviceLostTwice),
            frame_p99_us: 15_000,
            untouched_pane_repaints: 0,
            timestamp_ms: 1_000 + u64::from(i) * 50,
            is_startup: false,
            note: "token=loss_tok".to_owned(),
            backdrop_cap: None,
            presentation_regime: None,
            graphics_clamp_reason: None,
        });
    }
    assert_eq!(sink.dropped_rate_limited(), 2);

    sink.record(UiTelemetryEvent {
        backend: GpuBackend::Warp,
        adapter_name: "WARP".to_owned(),
        is_software_fallback: true,
        device_lost_events: 1,
        web_gpu_fallback_reason: None,
        frame_p99_us: 12_000,
        untouched_pane_repaints: 0,
        timestamp_ms: 1_000 + 2 * 50 + DEVICE_LOST_RATE_LIMIT_MS,
        is_startup: false,
        note: "ok".to_owned(),
        backdrop_cap: None,
        presentation_regime: None,
        graphics_clamp_reason: None,
    });
    assert_eq!(sink.dropped_rate_limited(), 2);

    // Pinned startup record survived ring rotation and is fully scrubbed.
    let startup = sink.pinned_startup();
    assert!(
        startup
            .map(|e| !e.adapter_name.contains("secret_hdr") && !e.note.contains("bootpass"))
            .unwrap_or(false)
    );
    assert!(sink.approx_bytes() <= 260);
    assert!(
        sink.events()
            .iter()
            .all(|e| !e.note.contains("loss_tok") && e.untouched_pane_repaints == 0)
    );
}
