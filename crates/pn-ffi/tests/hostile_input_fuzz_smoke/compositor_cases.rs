// Test cases, included so that test names do not change.

#[test]
fn fuzz_smoke_display_list_compositor_overlay_and_layout() {
    let mut rng = SplitMix64(0x0010_C0DE_5AFE_1010);
    let Ok(mut comp) = SoftwareCompositor::new(64, 64, 0xFF00_0000) else {
        panic!("compositor init failed");
    };
    let Ok(mut c2d) = Canvas2dBackend::new(64, 64) else {
        panic!("canvas2d init failed");
    };
    if let Some(atlas) = RgbaAtlas::new(1, 4, 4, vec![0xCCu8; 4 * 4 * 4]) {
        comp.register_atlas(atlas);
    }
    let _ = comp.tile_cache_mut().insert(CachedTile {
        tile_hash: 1,
        width: 4,
        height: 4,
        pixels: vec![0xAAu8; 4 * 4 * 4],
    });

    // Oversized damage slices fail closed on both SoftwareCompositor and Canvas2dBackend.
    let empty_list = SrxDisplayList::new();
    let too_many_render = vec![Rect::new(0, 0, 1, 1); RENDER_MAX_DAMAGE_RECTS + 1];
    assert_eq!(
        comp.submit_frame(&empty_list, &too_many_render),
        Err(RenderError::InvalidDisplayList(
            DisplayListError::CapacityExceeded {
                max: RENDER_MAX_DAMAGE_RECTS,
            }
        ))
    );
    let too_many_web = vec![Rect::new(0, 0, 1, 1); WEB_MAX_DAMAGE_RECTS + 1];
    assert_eq!(
        c2d.submit_frame(&empty_list, &too_many_web),
        Err(RenderError::InvalidDisplayList(
            DisplayListError::CapacityExceeded {
                max: WEB_MAX_DAMAGE_RECTS,
            }
        ))
    );

    const HOSTILE_RATIOS: &[f32] = &[
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        -1.0,
        0.0,
        0.5,
        1e30,
    ];
    let extreme_coords = [i32::MIN, -100, -1, 0, 1, 63, i32::MAX];
    let extreme_spans = [0u32, 1, 4, 64, (i32::MAX as u32) + 1, u32::MAX];

    for i in 0..ITERS_PER_BOUNDARY {
        let mut list = SrxDisplayList::new();
        let text = rng.next_adversarial_text(24);
        comp.set_glyph_buffer(text.clone());
        comp.register_shaped_run(1, text);

        if i % 16 == 0 {
            list.begin_sealed_safety();
        }
        let op_count = 1 + rng.next_usize(12);
        let mut open_clips = 0u16;
        for _ in 0..op_count {
            let band = match rng.next_usize(3) {
                0 => RenderBand::Chrome,
                1 => RenderBand::GlyphGrid,
                _ => RenderBand::Overlay,
            };
            let rx = extreme_coords[rng.next_usize(extreme_coords.len())];
            let ry = extreme_coords[rng.next_usize(extreme_coords.len())];
            let rw = extreme_spans[rng.next_usize(extreme_spans.len())];
            let rh = extreme_spans[rng.next_usize(extreme_spans.len())];
            let rect = Rect::new(rx, ry, rw, rh);
            let op = match rng.next_usize(10) {
                0 => DisplayOp::FillRect {
                    rect,
                    color_argb: rng.next_u64() as u32,
                    radius_px: rng.next_u64() as u16,
                    border_width_px: 0,
                    border_argb: 0,
                },
                1 => DisplayOp::ShadowRect {
                    rect,
                    spread_px: (rng.next_u64() % 8) as u16,
                    blur_px: (rng.next_u64() % 8) as u16,
                    radius_px: 0,
                    color_argb: rng.next_u64() as u32,
                },
                2 => DisplayOp::HairlineRule {
                    x0: extreme_coords[rng.next_usize(extreme_coords.len())],
                    y0: extreme_coords[rng.next_usize(extreme_coords.len())],
                    x1: extreme_coords[rng.next_usize(extreme_coords.len())],
                    y1: extreme_coords[rng.next_usize(extreme_coords.len())],
                    color_argb: rng.next_u64() as u32,
                },
                3 => {
                    if open_clips < 4 {
                        open_clips += 1;
                    }
                    DisplayOp::ClipPush {
                        rect,
                        radius_px: rng.next_u64() as u16,
                    }
                }
                4 => {
                    open_clips = open_clips.saturating_sub(1);
                    DisplayOp::ClipPop
                }
                5 => DisplayOp::GlyphSlab {
                    rect,
                    cols: rng.next_u64() as u16,
                    rows: rng.next_u64() as u16,
                    cell_w: rng.next_u64() as u16,
                    cell_h: rng.next_u64() as u16,
                    fg_argb: rng.next_u64() as u32,
                    bg_argb: rng.next_u64() as u32,
                    glyph_offset: rng.next_u64() as u32,
                    glyph_len: rng.next_u64() as u32,
                },
                6 => DisplayOp::ShapedRun {
                    rect,
                    fg_argb: rng.next_u64() as u32,
                    run_id: u64::from((rng.next_u64() & 1) == 0),
                },
                7 => DisplayOp::ImeUnderline {
                    x: rx,
                    y: ry,
                    width: rw,
                    color_argb: rng.next_u64() as u32,
                    dashed: (rng.next_u64() & 1) != 0,
                },
                8 => DisplayOp::AtlasQuad {
                    dst: rect,
                    src: Rect::new(
                        extreme_coords[rng.next_usize(extreme_coords.len())],
                        extreme_coords[rng.next_usize(extreme_coords.len())],
                        rw,
                        rh,
                    ),
                    atlas_id: (rng.next_u64() & 1) as u32,
                    tint_argb: rng.next_u64() as u32,
                },
                _ => DisplayOp::CachedVectorTile {
                    rect,
                    tile_hash: rng.next_u64() & 1,
                },
            };
            let _ = list.push(band, op);
        }
        let damage = [Rect::new(
            extreme_coords[rng.next_usize(extreme_coords.len())],
            extreme_coords[rng.next_usize(extreme_coords.len())],
            extreme_spans[rng.next_usize(extreme_spans.len())],
            extreme_spans[rng.next_usize(extreme_spans.len())],
        )];
        let _ = comp.submit_frame(&list, &damage);
        let _ = c2d.submit_frame(&list, &damage);

        // OverlayDispatcher invariants under hostile coordinates and sequences.
        let mut overlays = OverlayDispatcher::new();
        let safety_id = 100u64 + (i as u64 % 8);
        let _ = overlays.push(OverlayEntry {
            id: 1,
            layer: OverlayLayer::EmbeddedWebView,
            title: "webview".to_owned(),
            bounds: Rect::new(0, 0, 64, 64),
            traps_focus: false,
        });
        let _ = overlays.push_safety_modal(
            OverlayEntry {
                id: safety_id,
                layer: OverlayLayer::SafetyModal,
                title: "safety".to_owned(),
                bounds: Rect::new(10, 10, 32, 24),
                traps_focus: true,
            },
            SafetyModalMeta {
                summary: "check".to_owned(),
                risk_tier_code: (i % 4) as u8,
                cvd_safe: (i & 1) != 0,
            },
        );
        let px = extreme_coords[rng.next_usize(extreme_coords.len())];
        let py = extreme_coords[rng.next_usize(extreme_coords.len())];
        let _ = overlays.hit_test(px, py);
        let _ = overlays.dispatch_pointer_click(px, py);
        assert!(overlays.contains_layer(OverlayLayer::SafetyModal));
        assert!(overlays.is_webview_occluded());
        assert_eq!(overlays.pop_protected(), None);
        if i % 3 == 0 {
            let _ = overlays.toggle_minimize_top_safety_modal();
            assert!(overlays.is_webview_occluded());
        }
        let decision = if i % 2 == 0 {
            SafetyDecision::Allow
        } else {
            SafetyDecision::Deny
        };
        assert!(overlays.resolve_safety_modal(safety_id, decision).is_some());
        assert!(!overlays.contains_layer(OverlayLayer::SafetyModal));

        // LayoutTree and split_pane_rects invariants with hostile ratios and bounds.
        let mut tree = LayoutTree::new();
        if let Ok(root) = tree.add_root(LayoutStyle {
            direction: if i % 2 == 0 {
                FlexDirection::Row
            } else {
                FlexDirection::Column
            },
            width: SizeSpec::Fill(1),
            height: SizeSpec::Fill(1),
            padding: Insets {
                top: extreme_spans[rng.next_usize(extreme_spans.len())],
                right: extreme_spans[rng.next_usize(extreme_spans.len())],
                bottom: extreme_spans[rng.next_usize(extreme_spans.len())],
                left: extreme_spans[rng.next_usize(extreme_spans.len())],
            },
            gap: extreme_spans[rng.next_usize(extreme_spans.len())],
            hidden: false,
        }) {
            for _ in 0..(1 + rng.next_usize(4)) {
                let spec = match rng.next_usize(3) {
                    0 => SizeSpec::Fixed(extreme_spans[rng.next_usize(extreme_spans.len())]),
                    1 => SizeSpec::Fill((rng.next_u64() % 4) as u16),
                    _ => SizeSpec::MinMax {
                        min: extreme_spans[rng.next_usize(extreme_spans.len())],
                        max: extreme_spans[rng.next_usize(extreme_spans.len())],
                    },
                };
                let _ = tree.add_child(
                    root,
                    LayoutStyle {
                        width: spec,
                        height: spec,
                        ..LayoutStyle::default()
                    },
                );
            }
            if let Ok(boxes) = tree.compute(Rect::new(
                extreme_coords[rng.next_usize(extreme_coords.len())],
                extreme_coords[rng.next_usize(extreme_coords.len())],
                extreme_spans[rng.next_usize(extreme_spans.len())],
                extreme_spans[rng.next_usize(extreme_spans.len())],
            )) {
                let limit = i64::from(i32::MAX) + 1;
                for b in &boxes {
                    assert!(i64::from(b.rect.x) + i64::from(b.rect.width) <= limit);
                    assert!(i64::from(b.rect.y) + i64::from(b.rect.height) <= limit);
                }
                let kids: Vec<Rect> = boxes
                    .iter()
                    .skip(1)
                    .filter(|b| b.visible && b.rect.width > 0 && b.rect.height > 0)
                    .map(|b| b.rect)
                    .collect();
                for (i, a) in kids.iter().enumerate() {
                    let ax1 = i64::from(a.x) + i64::from(a.width);
                    let ay1 = i64::from(a.y) + i64::from(a.height);
                    for b in kids.iter().skip(i + 1) {
                        let bx1 = i64::from(b.x) + i64::from(b.width);
                        let by1 = i64::from(b.y) + i64::from(b.height);
                        let x_hit = i64::from(a.x) < bx1 && i64::from(b.x) < ax1;
                        let y_hit = i64::from(a.y) < by1 && i64::from(b.y) < ay1;
                        assert!(!(x_hit && y_hit), "sibling {a:?} overlaps {b:?}");
                    }
                }
            }
        }

        let rcount = 1 + rng.next_usize(5);
        let mut ratios = Vec::with_capacity(rcount);
        for _ in 0..rcount {
            ratios.push(HOSTILE_RATIOS[rng.next_usize(HOSTILE_RATIOS.len())]);
        }
        let dir = if i % 2 == 0 {
            FlexDirection::Row
        } else {
            FlexDirection::Column
        };
        let container_span = 128u32;
        let container = Rect::new(0, 0, container_span, container_span);
        let gap = (rng.next_u64() % 8) as u32;
        let rects = split_pane_rects(container, dir, &ratios, gap);
        assert_eq!(rects.len(), ratios.len());
        let total_span: u64 = rects
            .iter()
            .map(|r| {
                if dir == FlexDirection::Row {
                    u64::from(r.width)
                } else {
                    u64::from(r.height)
                }
            })
            .sum();
        assert!(total_span <= u64::from(container_span));

        // NormalizedTileGrid iterative Tarjan SCC under adversarial tile layouts.
        let grid_cols = (rng.next_usize(12) + 1) as u8;
        let grid_rows = (rng.next_usize(12) + 1) as u8;
        let tile_count = 1 + rng.next_usize(8);
        let mut tiles = Vec::with_capacity(tile_count);
        for t in 0..tile_count {
            tiles.push(TileSlot {
                id: if i % 17 == 0 && t > 0 {
                    1
                } else {
                    (t + 1) as u32
                },
                col: (rng.next_usize(usize::from(grid_cols) + 2)) as u8,
                row: (rng.next_usize(usize::from(grid_rows) + 2)) as u8,
                col_span: (rng.next_usize(4)) as u8,
                row_span: (rng.next_usize(4)) as u8,
                stale: (t & 1) != 0,
            });
        }
        if let Ok(mut grid) = NormalizedTileGrid::new(grid_cols, grid_rows, tiles) {
            assert!(grid.tarjan_scc_count() >= 1);
            let dir = match i % 4 {
                0 => Direction::Up,
                1 => Direction::Down,
                2 => Direction::Left,
                _ => Direction::Right,
            };
            let _ = grid.move_focus(dir);
        }
    }
}

#[test]
fn fuzz_smoke_os_fidelity_parsers() {
    assert_eq!(
        parse_linux_psi_some_avg10_bps("some fakeavg10=99.00\n"),
        None
    );
    assert_eq!(parse_linux_psi_some_avg10_bps("some avg10=12.\n"), None);
    assert_eq!(parse_macos_pmset_power("AC Power Battery Power"), None);
    assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 999"), None);

    let mut rng = SplitMix64(0x05F1_DE11_7100_0011);
    for i in 0..ITERS_PER_BOUNDARY {
        let adv = rng.next_adversarial_text(24);
        let psi_in = if i % 2 == 0 {
            format!("some avg10={adv} total=0\n")
        } else {
            adv.clone()
        };
        if let Some(bps) = parse_linux_psi_some_avg10_bps(&psi_in) {
            assert!(bps <= 10_000);
        }
        if let Some(mc) = parse_linux_thermal_milli_c(&adv) {
            assert!((-50_000..=200_000).contains(&mc));
        }
        let drm_in = if i % 2 == 0 {
            format!("1920x1080@{adv}\n")
        } else {
            adv.clone()
        };
        if let Some(hz) = parse_linux_drm_mode_hz(&drm_in) {
            assert!((1..=1_000).contains(&hz));
        }
        let _ = parse_macos_pmset_power(&adv);
        if let Some(level) = parse_macos_pmset_thermal(&format!("CPU_Speed_Limit = {adv}")) {
            assert!(level <= 3);
        }
        let _ = parse_macos_bool_default(&adv);
        let _ = is_software_or_vdd_adapter(&adv);

        let report = build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                gpu_adapter_name: Some(&adv),
                refresh_hz: Some((rng.next_u64() % 2_000) as u32),
                psi_some_avg10_bps: Some((rng.next_u64() % 12_000) as u16),
                thermal_temp_milli_c: Some(rng.next_u64() as i64),
                ..OsFidelityProbeInput::default()
            },
            if i % 2 == 0 {
                "fuzz\n\x00src"
            } else {
                "fuzz-src"
            },
        );
        assert!(
            !report.to_json().chars().any(|c| (c as u32) < 0x20),
            "raw C0 control character leaked in OsFidelityProbeReport JSON"
        );
    }
}

#[cfg(feature = "desktop-host")]
#[test]
fn fuzz_smoke_desktop_host_a11y_and_shaper() {
    use std::collections::BTreeSet;

    use pn_core::A11yRole;
    use pn_ffi::desktop_host::{
        DesktopHost, MAX_A11Y_LABEL_BYTES as DH_MAX_LABEL_BYTES, MAX_A11Y_NODES,
        MAX_SHAPED_CACHE_ENTRIES, ROOT_NODE_ID,
    };

    let Ok(mut host) = DesktopHost::new(32, 32, 0xFF00_0000, "fuzz-dh") else {
        panic!("DesktopHost::new failed");
    };
    let mut rng = SplitMix64(0xDEAD_BEEF_F055_0012);
    let dims = [0u32, 1, 16, 64, 3_840, 3_841, u32::MAX];
    let sizes = [-10.0f32, 0.0, 12.5, 1e9, f32::NAN, f32::INFINITY];

    for i in 0..64usize {
        let w = dims[rng.next_usize(dims.len())];
        let h = dims[rng.next_usize(dims.len())];
        let _ = host.resize(w, h);
        let (cur_w, cur_h) = host.dimensions();
        assert!((1..=3_840).contains(&cur_w));
        assert!((1..=2_160).contains(&cur_h));

        let root_label = rng.next_adversarial_text(24);
        let label_a = rng.next_adversarial_text(28);
        let label_b = rng.next_adversarial_text(28);
        let nodes = [
            (0, A11yRole::Button, label_a.as_str()),
            (ROOT_NODE_ID, A11yRole::Window, label_b.as_str()),
            (2, A11yRole::TextInput, label_a.as_str()),
            (2, A11yRole::Button, label_b.as_str()),
            (3, A11yRole::SafetyBanner, label_b.as_str()),
        ];
        let update = host.build_accesskit_tree(&root_label, i % 2 == 0, &nodes);
        assert!(update.nodes.len() <= MAX_A11Y_NODES + 1);
        let mut seen = BTreeSet::new();
        for (id, node) in &update.nodes {
            assert!(seen.insert(id.0), "duplicate AccessKit NodeId {}", id.0);
            if let Some(label) = node.label() {
                assert!(label.len() <= DH_MAX_LABEL_BYTES);
                assert!(!label.chars().any(|c| {
                    c.is_control()
                        || matches!(
                            c,
                            '\u{200B}'..='\u{200F}'
                                | '\u{2028}'..='\u{202E}'
                                | '\u{2066}'..='\u{2069}'
                                | '\u{FEFF}'
                                | '\u{E0000}'..='\u{E007F}'
                        )
                }));
            }
        }

        let size = sizes[rng.next_usize(sizes.len())];
        let _ = host.shape_text_run(&label_a, size);
        assert!(host.shaper().len() <= MAX_SHAPED_CACHE_ENTRIES);
    }
}

#[test]
fn fuzz_smoke_m2_controls_aria_mirror_and_cell_backend() {
    use std::collections::BTreeSet;

    use pn_core::{
        AriaMirrorBuilder, KeyModifiers, PointerButton, WidgetEvent, WidgetId, WidgetKey,
    };
    use pn_render::DisplayListCellBackend;
    use pn_sbc::build_theme_palette;
    use pn_web::{MAX_ARIA_MIRROR_NODES, WebDomBridge, validate_no_inline_style_attr};
    use pn_widgets::{
        ActionItem, ActionList, ActionListOrientation, HitMap, PaintContext, RenderContext,
        SplitTabStrip, SurfaceProfile, TabItem, TextField,
    };

    let mut rng = SplitMix64(0x51A0_0012_0000_0012);
    let palette = build_theme_palette(SbcThemeId::PrangriDark);
    let Ok(mut cell) = DisplayListCellBackend::new(40, 12, palette) else {
        panic!("DisplayListCellBackend::new failed");
    };
    let mut dom = WebDomBridge::new();
    let overlays = OverlayDispatcher::new();
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);

    let mut field = TextField::new(WidgetId(101), "Filter", "Type", 64);
    let mut actions = ActionList::new(
        WidgetId(102),
        "Actions",
        vec![ActionItem::new(201, "Apply"), ActionItem::new(202, "Reset")],
        ActionListOrientation::Vertical,
    );
    let mut strip = SplitTabStrip::new(
        WidgetId(u64::MAX),
        "Views",
        vec![TabItem::new(301, "Code"), TabItem::new(302, "Diff")],
        FlexDirection::Column,
        5_000,
        6,
    );

    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(-50, -20, 400, 180),
        Rect::new(10, 10, u32::MAX, u32::MAX),
        Rect::new(i32::MAX - 4, i32::MAX - 4, 200, 100),
    ];

    for i in 0..128usize {
        let adv = rng.next_adversarial_text(24);
        let ev = match i % 6 {
            0 => WidgetEvent::FocusChanged {
                focused: Some(WidgetId(101 + (i as u64 % 3))),
            },
            1 => WidgetEvent::Paste {
                text: adv.clone(),
                now_ms: i as u64,
            },
            2 => WidgetEvent::ImePreedit {
                text: adv.clone(),
                clauses: Vec::new(),
                cursor_byte: rng.next_usize(adv.len().saturating_add(4)),
            },
            3 => WidgetEvent::Key {
                key: WidgetKey::Enter,
                modifiers: KeyModifiers::none(),
                now_ms: i as u64,
            },
            4 => WidgetEvent::PointerDown {
                x: rng.next_u64() as i32,
                y: rng.next_u64() as i32,
                button: PointerButton::Primary,
                now_ms: i as u64,
            },
            _ => WidgetEvent::ImeCommit {
                text: adv.clone(),
                now_ms: i as u64,
            },
        };
        let _ = field.handle_event(&ev);
        let _ = actions.handle_event(&ev);
        let _ = strip.handle_event(&ev);

        let bounds = rects[rng.next_usize(rects.len())];
        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::new();
        let mut shaped_runs = Vec::new();
        let mut hit_map = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        {
            let mut ctx = PaintContext::new(
                &mut list,
                &mut glyph_buf,
                &mut shaped_runs,
                &mut hit_map,
                Some(&mut aria),
                &render,
            );
            let _ = field.paint(&mut ctx, bounds);
            let _ = actions.paint(&mut ctx, bounds);
            let _ = strip.paint(&mut ctx, bounds);
            let _ = ctx.finalize();
        }
        let mut snap = aria.finish();
        // Inject duplicate ID and dangling focus ID on alternating iterations.
        if i % 2 == 0 {
            if let Some(first) = snap.nodes.first().cloned() {
                snap.nodes.push(first);
            }
            snap.focus_node_id = Some(999_999_999);
        }
        let _ = dom.sync_aria_mirror(&snap, &overlays);
        assert!(dom.mirror_nodes().len() <= MAX_ARIA_MIRROR_NODES);
        let mut ids = BTreeSet::new();
        for node in dom.mirror_nodes() {
            assert!(ids.insert(node.id), "duplicate ARIA mirror id {}", node.id);
        }
        let html = dom.render_aria_mirror_html();
        assert!(
            validate_no_inline_style_attr(&html),
            "ARIA mirror HTML failed inline style validation"
        );

        let _ = list.push(
            RenderBand::Chrome,
            DisplayOp::HairlineRule {
                x0: i32::MIN,
                y0: (i % 12) as i32 * 16,
                x1: i32::MAX,
                y1: (i % 12) as i32 * 16,
                color_argb: 0xFFFF_FFFF,
            },
        );
        cell.set_glyph_buffer(adv.clone());
        cell.register_shaped_run(i as u64 % 32, adv);
        if list.finalize().is_ok() {
            let _ = cell.submit_frame(&list, &[]);
        }
        assert_eq!(cell.vector_tile_bytes(), 0);
    }
}

#[test]
fn fuzz_smoke_sbc_c1_clipboard_html_and_workbench_bounds() {
    use pn_platform::KeyChord;
    use pn_sbc::{KeyEvent, PaneId, PlaneCaps, SbcHost, SbcViewModel};
    use pn_shell::MAX_WORKBENCH_PANE_TEXT_BYTES;

    let mut rng = SplitMix64(0xC1A5_C10B_0012_0012);
    let c1_samples = [
        "\u{009B}A",
        "\u{009B}31m",
        "\u{009D}0;evil\x07",
        "\u{009D}0;evil\u{009C}",
        "\u{0090}dcs_body\u{009C}",
        "\u{0098}sos_body\u{009C}",
        "\u{009E}pm_body\u{009C}",
        "\u{009F}apc_body\u{009C}",
        "\u{008F}P",
        "\u{009D}unterminated_evil",
    ];
    for i in 0..128usize {
        let sample = c1_samples[rng.next_usize(c1_samples.len())];
        let payload = format!("{sample}ok");
        let keys = decode_ansi_keys(payload.as_bytes());
        for ev in keys {
            if let KeyEvent::Char(ch) = ev {
                assert!(!ch.is_control(), "leaked control char U+{:04X}", ch as u32);
                assert!(
                    !matches!(ch, '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{E0000}'..='\u{E007F}'),
                    "leaked invisible char U+{:04X}",
                    ch as u32
                );
            }
        }
        let html = match i % 4 {
            0 => "<div title=\"1 > 2\">ok</div>",
            1 => "<script data-x=\"</script>\">alert(1)</script>safe",
            2 => "<style title=\"</style>\">body{}</style>ok",
            _ => "<svg data-x=\"</svg>\"><text>hidden</text></svg>end",
        };
        let sanitized = quarantine_clipboard(ClipboardPayload::Html(html.as_bytes().to_vec()));
        if let Ok(SanitizedClipboard::Text(out)) = sanitized {
            assert!(!out.contains("alert(1)"));
            assert!(!out.contains("hidden"));
        }
    }

    let Ok(mut sbc) = SbcHost::new(
        320,
        160,
        PlaneCaps::new(true, true),
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        panic!("SbcHost::new failed");
    };
    let long_line = "z".repeat(SbcHost::MAX_LINE_CHARS + 32);
    let mut vm = SbcViewModel::sample_ide(SbcThemeId::PrangriDark, false);
    vm.editor = (0..(SbcHost::MAX_EDITOR_LINES + 16))
        .map(|_| format!("x\u{2028}\u{00AD}\u{3164}{long_line}"))
        .collect();
    assert!(sbc.apply_view_model(&vm).is_ok());
    let _ = sbc.flush_to_idle();

    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) else {
        panic!("PrangriWorkbench::new failed");
    };
    wb.set_pane_text(
        PaneId::Editor,
        "a".repeat(MAX_WORKBENCH_PANE_TEXT_BYTES + 128),
    );
    assert_eq!(
        wb.handle_key_chord(KeyChord::plain(KeyEvent::Char('\u{202E}')), 1),
        None
    );
    assert_eq!(
        wb.handle_clipboard(ClipboardPayload::PlainText(b"overflow".to_vec()), 2),
        Ok(false)
    );
    let rep = wb.step_frame(16_667);
    assert!(rep.is_ok());
    assert_eq!(rep.map(|r| r.frame_arena_used_after_reset), Ok(0));
}
