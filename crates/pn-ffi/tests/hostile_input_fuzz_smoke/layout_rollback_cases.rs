// Test cases, included so that test names do not change.

#[test]
fn fuzz_smoke_layout_zero_width_signal_caps_and_rollback_sanitizer() {
    use pn_core::is_unsafe_ui_char;
    use pn_ffi::rollback::{GuiBackend, RuntimeBackend};
    use pn_layout::{
        HeightIndex, LineRenderPath, MAX_HEIGHT_INDEX_LINES, MAX_SIGNAL_EDGES_PER_NODE, OwnerId,
        SignalError, SignalGraph, display_cell_width, wrap_line_cells,
    };

    // 1. Invisible, filler, line/paragraph separator, and Unicode Tag characters in pn-layout.
    let invisibles = [
        '\u{00AD}',
        '\u{034F}',
        '\u{061C}',
        '\u{115F}',
        '\u{1160}',
        '\u{17B4}',
        '\u{17B5}',
        '\u{180E}',
        '\u{200B}',
        '\u{200F}',
        '\u{2028}',
        '\u{2029}',
        '\u{202E}',
        '\u{2060}',
        '\u{2066}',
        '\u{2069}',
        '\u{3164}',
        '\u{FEFF}',
        '\u{FFA0}',
        '\u{E0000}',
        '\u{E0041}',
        '\u{E007F}',
    ];
    for ch in invisibles {
        assert!(is_unsafe_ui_char(ch), "expected unsafe U+{:04X}", ch as u32);
        let s = format!("a{ch}b");
        assert_eq!(
            classify_line(&s),
            LineRenderPath::ShapedComplex,
            "U+{:04X} must promote off MonospaceGlyphGrid",
            ch as u32
        );
        assert_eq!(
            display_cell_width(ch),
            0,
            "U+{:04X} must contribute zero cells",
            ch as u32
        );
        let wrapped = wrap_line_cells(&s, 4);
        assert_eq!(wrapped.len(), 1);
    }

    // 2. HeightIndex caps overly large line slices at MAX_HEIGHT_INDEX_LINES without panicking.
    let big_heights = vec![16u32; MAX_HEIGHT_INDEX_LINES + 16];
    let idx = HeightIndex::from_line_heights(&big_heights);
    assert_eq!(idx.line_count(), MAX_HEIGHT_INDEX_LINES);

    // 3. SignalGraph enforces MAX_SIGNAL_EDGES_PER_NODE atomically without orphaning nodes.
    let mut graph = SignalGraph::new();
    let owner = OwnerId(1);
    let mut deps = Vec::with_capacity(MAX_SIGNAL_EDGES_PER_NODE + 1);
    for i in 0..=MAX_SIGNAL_EDGES_PER_NODE {
        let Ok(sig) = graph.create_signal(owner, i as u64) else {
            panic!("create_signal failed at {i}");
        };
        deps.push(sig);
    }
    let nodes_before = graph.len();
    let err = graph.create_derived(owner, &deps);
    assert_eq!(
        err,
        Err(SignalError::CapacityExceeded {
            max: MAX_SIGNAL_EDGES_PER_NODE
        })
    );
    assert_eq!(
        graph.len(),
        nodes_before,
        "failed create_derived must not orphan a node"
    );

    let Ok(exact) = graph.create_derived(owner, &deps[..MAX_SIGNAL_EDGES_PER_NODE]) else {
        panic!("expected exact MAX_SIGNAL_EDGES_PER_NODE derived signal to succeed");
    };
    assert_eq!(
        graph.add_dependency(exact, deps[MAX_SIGNAL_EDGES_PER_NODE]),
        Err(SignalError::CapacityExceeded {
            max: MAX_SIGNAL_EDGES_PER_NODE
        })
    );

    // 4. RuntimeBackend::parse and GuiBackend::parse strip every unsafe UI char.
    for ch in invisibles {
        let raw = format!("bad{ch}val");
        let Err(core_err) = RuntimeBackend::parse(&raw) else {
            panic!("expected core backend error for U+{:04X}", ch as u32);
        };
        let Err(gui_err) = GuiBackend::parse(&raw) else {
            panic!("expected gui backend error for U+{:04X}", ch as u32);
        };
        for rendered in [core_err.to_string(), gui_err.to_string()] {
            assert!(
                !rendered.contains(ch),
                "rollback error leaked U+{:04X}: {rendered:?}",
                ch as u32
            );
            assert!(
                rendered.contains("'badval'"),
                "rollback error mangled safe text for U+{:04X}: {rendered:?}",
                ch as u32
            );
        }
    }
}

#[test]
fn fuzz_smoke_wire_v1_sdf_aa_and_m3b_batch2_widgets() {
    use pn_core::{KeyModifiers, WidgetEvent, WidgetId, WidgetKey};
    use pn_render::RgbaSurface;
    use pn_render::sdf::{
        blend_fill_and_border_pixel, evaluate_shadow_coverage, rounded_rect_sdf_q8,
    };
    use pn_web::wire::{
        MAX_WIRE_CLIP_DEPTH, TAG_CLIP_POP, TAG_CLIP_PUSH, TAG_IME_UNDERLINE, WIRE_HEADER_BYTES,
        WIRE_MAGIC, WIRE_VERSION, WireError, encode_wire_v1, validate_wire_v1,
    };
    use pn_widgets::{
        AccordionGroup, AccordionSection, ActionItem, BreadcrumbSegment, BreadcrumbTrail,
        DataTable, DialogSheet, HitMap, MAX_PROGRESS_BPS, MAX_SPARKLINE_SAMPLES, PaintContext,
        ProgressMeter, RenderContext, SortOrder, SurfaceProfile, TableColumn, TableRow,
    };

    // 1. DisplayListWireV1 validation over explicit vectors and deterministic byte corruptions.
    let make_wire = |flags: u16, op_count: u32, ops: &[u8], slab: &[u8]| -> Vec<u8> {
        let mut out = Vec::with_capacity(WIRE_HEADER_BYTES + ops.len() + slab.len());
        out.extend_from_slice(&WIRE_MAGIC);
        out.extend_from_slice(&WIRE_VERSION.to_le_bytes());
        out.extend_from_slice(&flags.to_le_bytes());
        out.extend_from_slice(&op_count.to_le_bytes());
        out.extend_from_slice(&((WIRE_HEADER_BYTES + ops.len()) as u32).to_le_bytes());
        out.extend_from_slice(&(slab.len() as u32).to_le_bytes());
        out.extend_from_slice(ops);
        out.extend_from_slice(slab);
        out
    };

    assert_eq!(
        validate_wire_v1(&make_wire(1, 0, &[], &[])),
        Err(WireError::UnsupportedFlags(1))
    );
    let mut trailing = make_wire(0, 0, &[], b"ok");
    trailing.push(0xFF);
    assert_eq!(validate_wire_v1(&trailing), Err(WireError::InvalidTextSlab));

    assert_eq!(
        validate_wire_v1(&make_wire(0, 1, &[TAG_CLIP_POP], &[])),
        Err(WireError::UnbalancedClipStack)
    );
    let mut clip_push = vec![TAG_CLIP_PUSH];
    clip_push.extend_from_slice(&[0u8; 20]);
    assert_eq!(
        validate_wire_v1(&make_wire(0, 1, &clip_push, &[])),
        Err(WireError::UnbalancedClipStack)
    );
    let mut too_deep = Vec::new();
    for _ in 0..=MAX_WIRE_CLIP_DEPTH {
        too_deep.extend_from_slice(&clip_push);
    }
    too_deep.extend(std::iter::repeat_n(TAG_CLIP_POP, MAX_WIRE_CLIP_DEPTH + 1));
    assert_eq!(
        validate_wire_v1(&make_wire(
            0,
            ((MAX_WIRE_CLIP_DEPTH + 1) * 2) as u32,
            &too_deep,
            &[]
        )),
        Err(WireError::UnbalancedClipStack)
    );

    let mut bad_ime = vec![TAG_IME_UNDERLINE];
    bad_ime.extend_from_slice(&[0u8; 16]);
    bad_ime.push(2);
    bad_ime.extend_from_slice(&[1, 0, 0]);
    assert_eq!(
        validate_wire_v1(&make_wire(0, 1, &bad_ime, &[])),
        Err(WireError::InvalidPayload { index: 0 })
    );

    // Valid encoded wire round-trips and mutating arbitrary bytes never panics.
    let Ok(mut canvas) = pn_web::Canvas2dBackend::new(640, 360) else {
        panic!("Canvas2dBackend::new failed");
    };
    canvas.set_glyph_buffer("hello · 😀");
    let mut list = SrxDisplayList::new();
    let _ = list.push(
        RenderBand::Chrome,
        DisplayOp::ClipPush {
            rect: Rect::new(0, 0, 320, 180),
            radius_px: 8,
        },
    );
    let _ = list.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: Rect::new(4, 4, 120, 16),
            cols: 12,
            rows: 1,
            cell_w: 8,
            cell_h: 16,
            fg_argb: 0xFFFF_FFFF,
            bg_argb: 0,
            glyph_offset: 0,
            glyph_len: "hello · 😀".len() as u32,
        },
    );
    let _ = list.push(RenderBand::Chrome, DisplayOp::ClipPop);
    assert!(
        canvas
            .submit_frame(&list, &[Rect::new(0, 0, 640, 360)])
            .is_ok()
    );
    let mut encoded = Vec::new();
    assert_eq!(encode_wire_v1(&canvas, &mut encoded), Ok(()));
    assert!(validate_wire_v1(&encoded).is_ok());

    let mut state = 0x5EED_F00D_u64;
    for _ in 0..ITERS_PER_BOUNDARY {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let idx = (state as usize) % encoded.len();
        let mut mutated = encoded.clone();
        mutated[idx] ^= ((state >> 32) as u8).max(1);
        let _ = validate_wire_v1(&mutated);
    }

    // 2. SDF AA functions handle extreme coordinates without overflow or panic.
    let Ok(mut surf) = RgbaSurface::new(16, 16) else {
        panic!("RgbaSurface::new failed");
    };
    let extreme_rects = [
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(i32::MAX, i32::MAX, u32::MAX, u32::MAX),
        Rect::new(0, 0, 0, 0),
        Rect::new(-100, -100, 50, 50),
    ];
    for rect in extreme_rects {
        for (px, py) in [(i32::MIN, i32::MAX), (0, 0), (8, 8), (i32::MAX, i32::MIN)] {
            let _ = rounded_rect_sdf_q8(px, py, rect, u16::MAX);
            let _ = evaluate_shadow_coverage(px, py, rect, u16::MAX, u16::MAX, u16::MAX, true);
            let _ = blend_fill_and_border_pixel(
                &mut surf,
                px,
                py,
                rect,
                u16::MAX,
                0x8011_2233,
                u16::MAX,
                0xFFFF_0000,
                255,
                true,
            );
        }
    }

    // 3. M3B Batch 2 widgets across hostile sizes, invisibles, secrets, duplicates, and sorting.
    let evil = "tok=sk-1234567890abcdef\u{202E}\u{200B}\u{E0041}";
    let dlg = DialogSheet::new(
        WidgetId(201),
        evil,
        evil,
        vec![ActionItem::new(202, "OK")],
        true,
    );
    let _ = dlg.sheet_rect(
        Rect::new(0, 0, u32::MAX, u32::MAX),
        SurfaceProfile::MobileTablet,
    );
    let _ = dlg.sheet_rect(Rect::new(0, 0, 0, 0), SurfaceProfile::Desktop);

    let mut meter = ProgressMeter::new(WidgetId(203), evil, u16::MAX);
    for i in 0..(MAX_SPARKLINE_SAMPLES + 10) {
        meter.push_sample((i as u16).saturating_mul(1_000).min(MAX_PROGRESS_BPS));
    }
    let mut trail = BreadcrumbTrail::new(
        WidgetId(204),
        evil,
        vec![
            BreadcrumbSegment::new(1, "dup"),
            BreadcrumbSegment::new(2, "\u{202E}\u{200B}"),
            BreadcrumbSegment::new(3, "dup"),
        ],
    );
    let _ = trail.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(204)),
    });
    let _ = trail.handle_event(&WidgetEvent::Key {
        key: WidgetKey::Right,
        modifiers: KeyModifiers::default(),
        now_ms: 1,
    });
    let accordion = AccordionGroup::new(
        WidgetId(205),
        evil,
        vec![AccordionSection::new(1, evil, evil, true)],
        false,
    );
    let mut table = DataTable::new(
        WidgetId(206),
        evil,
        vec![TableColumn::new(1, evil, 8)],
        vec![
            TableRow::new(1, vec!["Éclair".to_owned()]),
            TableRow::new(2, vec!["eclair".to_owned()]),
            TableRow::new(3, vec![evil.to_owned()]),
        ],
        16,
        64,
    );
    table.sort_by_column(0, SortOrder::Ascending);
    assert_eq!(table.display_order().len(), 3);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let mut wlist = SrxDisplayList::new();
    let mut wg = String::new();
    let mut ws = Vec::new();
    let mut wh = HitMap::new();
    {
        let mut ctx = PaintContext::new(&mut wlist, &mut wg, &mut ws, &mut wh, None, &render);
        assert!(meter.paint(&mut ctx, Rect::new(0, 0, 12, 48)).is_ok());
        assert!(trail.paint(&mut ctx, Rect::new(0, 50, 160, 24)).is_ok());
        assert!(accordion.paint(&mut ctx, Rect::new(0, 80, 120, 48)).is_ok());
        assert!(table.paint(&mut ctx, Rect::new(0, 130, 120, 64)).is_ok());
        assert!(dlg.paint(&mut ctx, Rect::new(0, 0, 160, 120)).is_ok());
    }
    assert!(!wg.contains("sk-1234567890abcdef"));
    assert!(!wg.contains('\u{202E}'));
    assert!(!wg.contains('\u{200B}'));
    assert!(!wg.contains("[]"));
}

#[test]
fn hostile_m3b_batch3_widgets_enforce_bounds_sanitization_and_seal() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        ChipGroup, ChipItem, ContextMenu, HitMap, LogEntry, LogLevel, LogStreamViewer, MAX_CHIPS,
        MAX_LOG_ENTRIES, MAX_MENU_ITEMS, MAX_SHORTCUT_ENTRIES, MenuItem, NumericStepper,
        PaintContext, RenderContext, ShortcutEntry, ShortcutHelpSheet, SurfaceMetrics,
        SurfaceProfile,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let stepper =
        NumericStepper::new(WidgetId(301), evil, i64::MAX, i64::MIN, 0, i64::MAX).with_unit(evil);
    let chips = ChipGroup::new(
        WidgetId(302),
        evil,
        (0..(MAX_CHIPS + 20))
            .map(|i| {
                ChipItem::new(
                    i as u64 + 1,
                    if i % 3 == 0 { "\u{202E}\u{200B}" } else { evil },
                )
                .with_removable(true)
            })
            .collect(),
        true,
    );
    assert_eq!(chips.chips().len(), MAX_CHIPS);

    let mut menu_items = Vec::with_capacity(MAX_MENU_ITEMS + 20);
    for i in 0..(MAX_MENU_ITEMS + 20) {
        if i % 5 == 0 {
            menu_items.push(MenuItem::separator(i as u64 + 1));
        } else {
            menu_items.push(MenuItem::action(i as u64 + 1, evil).with_shortcut("\u{202E}\u{200B}"));
        }
    }
    let menu = ContextMenu::new(WidgetId(303), evil, menu_items, i32::MAX, i32::MIN, true);
    assert_eq!(menu.items().len(), MAX_MENU_ITEMS);
    let metrics = SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark);
    let _ = menu.menu_rect(Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX), &metrics);
    let _ = menu.menu_rect(Rect::new(0, 0, 0, 0), &metrics);

    let mut logs = LogStreamViewer::new(WidgetId(304), evil, 16, 64);
    for i in 0..(MAX_LOG_ENTRIES + 50) {
        logs.push_entry(LogEntry::new(
            i as u64,
            i as u64,
            LogLevel::Warn,
            evil,
            evil,
        ));
    }
    assert_eq!(logs.entries().len(), MAX_LOG_ENTRIES);

    let sheet = ShortcutHelpSheet::new(
        WidgetId(305),
        evil,
        (0..(MAX_SHORTCUT_ENTRIES + 20))
            .map(|i| ShortcutEntry::new(i as u64 + 1, evil, evil, evil))
            .collect(),
        16,
        64,
        true,
    );

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(0, 0, 3, 3),
        Rect::new(0, 0, 12, 12),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(0, 0, u32::MAX, 24),
        Rect::new(0, 0, 200, 120),
    ];
    let mut wlist = SrxDisplayList::new();
    let mut wg = String::new();
    let mut ws = Vec::new();
    let mut wh = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    for rect in rects {
        let mut ctx = PaintContext::new(
            &mut wlist,
            &mut wg,
            &mut ws,
            &mut wh,
            Some(&mut aria),
            &render,
        );
        assert!(stepper.paint(&mut ctx, rect).is_ok());
        assert!(chips.paint(&mut ctx, rect).is_ok());
        assert!(menu.paint(&mut ctx, rect).is_ok());
        assert!(logs.paint(&mut ctx, rect).is_ok());
        assert!(sheet.paint(&mut ctx, rect).is_ok());
    }
    let snap = aria.finish();
    for forbidden in [
        "sk-1234567890abcdef",
        "\x1b",
        "\u{202E}",
        "\u{200B}",
        "\u{206A}",
        "()",
    ] {
        assert!(!wg.contains(forbidden), "glyph buf leaked {forbidden:?}");
        for node in &snap.nodes {
            assert!(
                !node.label.contains(forbidden)
                    && !node.value_text.contains(forbidden)
                    && !node.description.contains(forbidden),
                "ARIA node leaked {forbidden:?}"
            );
        }
    }

    // Band 2 safety seal suppresses ContextMenu and ShortcutHelpSheet fail-closed.
    let mut sealed = SrxDisplayList::new();
    sealed.begin_sealed_safety();
    let mut sg = String::new();
    let mut ss = Vec::new();
    let mut sh = HitMap::new();
    let mut saria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut sealed,
            &mut sg,
            &mut ss,
            &mut sh,
            Some(&mut saria),
            &render,
        );
        assert!(menu.paint(&mut ctx, Rect::new(0, 0, 200, 120)).is_ok());
        assert!(sheet.paint(&mut ctx, Rect::new(0, 0, 200, 120)).is_ok());
    }
    assert!(sealed.is_empty());
    assert!(saria.finish().nodes.is_empty());
}
