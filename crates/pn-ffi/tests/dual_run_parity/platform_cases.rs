// Test cases, included so that test names do not change.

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
            backdrop_cap: None,
            presentation_regime: None,
            graphics_clamp_reason: None,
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
