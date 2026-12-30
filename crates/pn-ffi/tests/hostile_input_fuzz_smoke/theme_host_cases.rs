// Test cases, included so that test names do not change.

#[test]
fn fuzz_smoke_m15_theme_pack_glyph_atlas_and_host_abi() {
    use core::ptr;

    use pn_core::theme::{PRANGRI_DARK, PRANGRI_LIGHT, PRANGRI_METRICS};
    use pn_core::theme_lut::{
        CvdKind, apca_lc_abs_q16, oklab_delta_e_q16, simulate_machado_oklab_q16,
    };
    use pn_core::theme_pack::{
        MAX_THEME_PACK_BYTES, THEME_PACK_HEADER_BYTES, ThemePackError, decode_theme_pack_v1,
        encode_theme_pack_v1,
    };
    use pn_core::{GlyphKey, GlyphMetrics};
    use pn_ffi::SRX_FFI_PANIC_STATUS;
    use pn_ffi::fault_ring::{
        FfiFaultKind, FfiFaultRing, LEAF_GLYPH, LEAF_PRESENT, MAX_FFI_LEAVES,
    };
    use pn_ffi::host_abi::{PnOsLeafVtableV1, invoke_host_callback, validate_vtable};
    use pn_render::glyph_atlas::{
        GLYPH_ATLAS_PAGE_DIM, GlyphAtlas, GlyphAtlasError, MAX_GLYPH_ATLAS_BYTES,
        MAX_GLYPH_ATLAS_PAGES,
    };

    // 1. ThemePackV1 roundtrip, explicit errors, and deterministic byte corruptions.
    let mut dark_buf = Vec::new();
    let Ok(dark_hdr) = encode_theme_pack_v1(&PRANGRI_DARK, &PRANGRI_METRICS, &mut dark_buf) else {
        panic!("PRANGRI_DARK must encode cleanly");
    };
    assert_eq!(dark_hdr.version, 1);
    assert!(decode_theme_pack_v1(&dark_buf).is_ok());

    let mut light_buf = Vec::new();
    let Ok(_) = encode_theme_pack_v1(&PRANGRI_LIGHT, &PRANGRI_METRICS, &mut light_buf) else {
        panic!("PRANGRI_LIGHT must encode cleanly");
    };
    assert!(decode_theme_pack_v1(&light_buf).is_ok());

    assert_eq!(
        decode_theme_pack_v1(&dark_buf[..THEME_PACK_HEADER_BYTES - 1]),
        Err(ThemePackError::TruncatedHeader)
    );
    let mut bad_magic = dark_buf.clone();
    bad_magic[0] ^= 0xFF;
    assert_eq!(
        decode_theme_pack_v1(&bad_magic),
        Err(ThemePackError::BadMagic)
    );

    let mut bad_ver = dark_buf.clone();
    bad_ver[4..6].copy_from_slice(&2u16.to_le_bytes());
    assert_eq!(
        decode_theme_pack_v1(&bad_ver),
        Err(ThemePackError::UnsupportedVersion(2))
    );

    let mut bad_flags = dark_buf.clone();
    bad_flags[6..8].copy_from_slice(&1u16.to_le_bytes());
    assert_eq!(
        decode_theme_pack_v1(&bad_flags),
        Err(ThemePackError::UnsupportedFlags(1))
    );

    let mut bad_sum = dark_buf.clone();
    let last_idx = bad_sum.len() - 1;
    bad_sum[last_idx] ^= 0x01;
    assert_eq!(
        decode_theme_pack_v1(&bad_sum),
        Err(ThemePackError::ChecksumMismatch)
    );

    let oversized = vec![0u8; MAX_THEME_PACK_BYTES + 1];
    assert!(matches!(
        decode_theme_pack_v1(&oversized),
        Err(ThemePackError::CapacityExceeded { .. })
    ));

    let mut state = 0xD15E_A5E5_u64;
    for _ in 0..ITERS_PER_BOUNDARY {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let mut mutated = dark_buf.clone();
        let idx = (state as usize) % mutated.len();
        mutated[idx] ^= ((state >> 32) as u8).max(1);
        let _ = decode_theme_pack_v1(&mutated);

        let rlen = ((state >> 48) as usize) % 256;
        let mut rand_buf = vec![0u8; rlen];
        for b in &mut rand_buf {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            *b = (state >> 56) as u8;
        }
        let _ = decode_theme_pack_v1(&rand_buf);
    }

    // 2. GlyphAtlas zero-page disable, oversized rejection, pinned page 0, and LRU cap.
    let mut disabled = GlyphAtlas::new(0);
    let key_bang = GlyphKey {
        codepoint: u32::from(b'!'),
        font_role: 0,
        px_size_q4: 16 * 16,
        scale_q8: 256,
    };
    let m_small = GlyphMetrics {
        width: 8,
        height: 16,
        bearing_x: 0,
        bearing_y: 16,
        advance_q8: 8 * 256,
    };
    assert_eq!(disabled.allocated_bytes(), 0);
    assert_eq!(
        disabled.insert(key_bang, m_small, &[0xFF; 128], true),
        Err(GlyphAtlasError::Disabled)
    );

    let mut atlas = GlyphAtlas::new(MAX_GLYPH_ATLAS_PAGES);
    let m_huge = GlyphMetrics {
        width: GLYPH_ATLAS_PAGE_DIM + 1,
        height: 8,
        bearing_x: 0,
        bearing_y: 8,
        advance_q8: 0,
    };
    assert!(matches!(
        atlas.insert(key_bang, m_huge, &[], false),
        Err(GlyphAtlasError::OversizedGlyph { .. })
    ));
    assert!(matches!(
        atlas.insert(key_bang, m_small, &[0u8; 4], true),
        Err(GlyphAtlasError::BitmapLenMismatch { .. })
    ));
    assert!(atlas.insert(key_bang, m_small, &[0xAA; 128], true).is_ok());

    let m_big = GlyphMetrics {
        width: 256,
        height: 256,
        bearing_x: 0,
        bearing_y: 256,
        advance_q8: 0,
    };
    let big_bitmap = vec![0x77u8; 256 * 256];
    for cp in 0x4E00u32..0x4E14u32 {
        atlas.advance_epoch();
        let key = GlyphKey {
            codepoint: cp,
            font_role: 1,
            px_size_q4: 24 * 16,
            scale_q8: 256,
        };
        let _ = atlas.insert(key, m_big, &big_bitmap, false);
        assert!(atlas.allocated_bytes() <= MAX_GLYPH_ATLAS_BYTES);
    }
    assert!(atlas.get(key_bang).is_some());

    // 3. FfiFaultRing sticky first-fault, clock regression, OOB fail-closed, and host_abi.
    assert_eq!(FfiFaultRing::ring_byte_size(), 2_048);
    let mut ring = FfiFaultRing::new();
    let _ = ring.record(LEAF_GLYPH, FfiFaultKind::HostError, 11, 22, 1_000);
    for i in 1..256u64 {
        let _ = ring.record(
            LEAF_PRESENT,
            FfiFaultKind::Timeout,
            i as u32,
            0,
            1_000 + i.wrapping_mul(10_000),
        );
    }
    assert_eq!(ring.total_faults(), 256);
    let Some(first) = ring.first_fault() else {
        panic!("first_fault must stay sticky across 256 wraparound records");
    };
    assert_eq!(first.seq, 1);
    assert_eq!(first.leaf_id, LEAF_GLYPH);
    assert!(ring.is_breaker_open(MAX_FFI_LEAVES as u32));

    let mut reg_ring = FfiFaultRing::new();
    assert!(!reg_ring.record(LEAF_GLYPH, FfiFaultKind::HostError, 1, 0, 5_000));
    assert!(!reg_ring.record(LEAF_GLYPH, FfiFaultKind::HostError, 2, 0, 6_000));
    assert!(!reg_ring.record(LEAF_GLYPH, FfiFaultKind::HostError, 3, 0, 1_000));
    assert!(!reg_ring.is_breaker_open(LEAF_GLYPH));

    let mut bad_ver = PnOsLeafVtableV1::empty(ptr::null_mut());
    bad_ver.abi_version = 42;
    assert_eq!(
        validate_vtable(&bad_ver, &mut reg_ring, 7_000),
        Err(FfiFaultKind::AbiMismatch)
    );
    let mut bad_size = PnOsLeafVtableV1::empty(ptr::null_mut());
    bad_size.struct_size = 4;
    assert_eq!(
        validate_vtable(&bad_size, &mut reg_ring, 7_001),
        Err(FfiFaultKind::AbiMismatch)
    );
    let panic_status = invoke_host_callback(&mut reg_ring, LEAF_PRESENT, 7_002, || {
        panic!("m15 synthetic host callback panic");
    });
    assert_eq!(panic_status, SRX_FFI_PANIC_STATUS);

    // 4. Q16.16 theme_lut corner and random RGB pairs never panic or overflow.
    let corners = [
        0xFF00_0000u32,
        0xFFFF_FFFF,
        0xFFFF_0000,
        0xFF00_FF00,
        0xFF00_00FF,
    ];
    for &a in &corners {
        for &b in &corners {
            let _ = apca_lc_abs_q16(a, b);
            for kind in [CvdKind::Protan, CvdKind::Deutan, CvdKind::Tritan] {
                let la = simulate_machado_oklab_q16(a, kind);
                let lb = simulate_machado_oklab_q16(b, kind);
                let _ = oklab_delta_e_q16(la, lb);
            }
        }
    }
    for _ in 0..ITERS_PER_BOUNDARY {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let fg = 0xFF00_0000 | ((state as u32) & 0x00FF_FFFF);
        let bg = 0xFF00_0000 | (((state >> 24) as u32) & 0x00FF_FFFF);
        let _ = apca_lc_abs_q16(fg, bg);
        let lf = simulate_machado_oklab_q16(fg, CvdKind::Deutan);
        let lb = simulate_machado_oklab_q16(bg, CvdKind::Deutan);
        let _ = oklab_delta_e_q16(lf, lb);
    }
}

#[test]
fn hostile_m3b_batch4_widgets_enforce_bounds_and_sanitization() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        AlertBanner, HitMap, MAX_INSPECTOR_ROWS, MAX_RADIO_OPTIONS, PaginationBar, PaintContext,
        PropertyEntry, PropertyInspector, RadioGroup, RadioOption, RadioOrientation, RangeSlider,
        RenderContext, SurfaceProfile, ToastSeverity,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let slider = RangeSlider::range(
        WidgetId(401),
        evil,
        i64::MAX,
        i64::MIN,
        0,
        i64::MAX,
        i64::MIN,
    )
    .with_unit(evil);
    let radios = RadioGroup::new(
        WidgetId(402),
        evil,
        (0..(MAX_RADIO_OPTIONS + 12))
            .map(|i| RadioOption::new(i as u64 + 1, if i % 2 == 0 { "\u{202E}" } else { evil }))
            .collect(),
        RadioOrientation::Horizontal,
    );
    assert_eq!(radios.options().len(), MAX_RADIO_OPTIONS);
    let pager = PaginationBar::new(WidgetId(403), evil, u32::MAX, u32::MAX);
    let insp = PropertyInspector::new(
        WidgetId(404),
        evil,
        (0..(MAX_INSPECTOR_ROWS + 20))
            .map(|i| PropertyEntry::new(i as u64 + 1, evil, evil, evil))
            .collect(),
        16,
        64,
    );
    assert_eq!(insp.entries().len(), MAX_INSPECTOR_ROWS);
    let banner = AlertBanner::new(WidgetId(405), ToastSeverity::Fail, evil, evil)
        .with_action_label("\u{202E}\u{200B}")
        .with_dismissible(true);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(0, 0, 3, 3),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(0, 0, u32::MAX, 24),
        Rect::new(0, 0, 260, 80),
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
        assert!(slider.paint(&mut ctx, rect).is_ok());
        assert!(radios.paint(&mut ctx, rect).is_ok());
        assert!(pager.paint(&mut ctx, rect).is_ok());
        assert!(insp.paint(&mut ctx, rect).is_ok());
        assert!(banner.paint(&mut ctx, rect).is_ok());
    }
    let snap = aria.finish();
    for forbidden in [
        "sk-1234567890abcdef",
        "\x1b",
        "\u{202E}",
        "\u{200B}",
        "\u{206A}",
        "[]",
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
}

#[test]
fn hostile_m3b_batch5_widgets_enforce_bounds_sanitization_and_seal() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        ActionItem, Combobox, HitMap, KpiStatCard, MAX_COMBOBOX_OPTIONS, MAX_SEGMENTS,
        MAX_STAT_SAMPLES, MAX_TEXT_AREA_LINES, PaintContext, RenderContext, SegmentItem,
        SegmentedControl, SurfaceProfile, TextArea, ToastSeverity, TooltipPopover,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let many_lines: String = (0..(MAX_TEXT_AREA_LINES + 10))
        .map(|_| format!("{evil}\n"))
        .collect();
    let area = TextArea::new(WidgetId(501), evil, evil, 16, 64).with_text(&many_lines);
    assert!(area.line_count() <= MAX_TEXT_AREA_LINES);

    let mut combo = Combobox::new(
        WidgetId(502),
        evil,
        evil,
        (0..(MAX_COMBOBOX_OPTIONS + 20))
            .map(|i| ActionItem::new(i as u64 + 1, evil))
            .collect(),
    );
    combo.open();

    let seg = SegmentedControl::new(
        WidgetId(503),
        evil,
        (0..(MAX_SEGMENTS + 8))
            .map(|i| SegmentItem::new(i as u64 + 1, evil))
            .collect(),
    );
    assert_eq!(seg.items().len(), MAX_SEGMENTS);

    let tip = TooltipPopover::new(WidgetId(504), evil, evil, i32::MAX, i32::MIN, true);
    let mut card = KpiStatCard::new(WidgetId(505), evil, evil, ToastSeverity::Warn)
        .with_unit(evil)
        .with_delta_bps(i32::MAX);
    for i in 0..(MAX_STAT_SAMPLES + 10) {
        card.push_sample((i as u16).saturating_mul(1_000));
    }

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(0, 0, 3, 3),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(0, 0, u32::MAX, 24),
        Rect::new(0, 0, 260, 96),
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
        assert!(area.paint(&mut ctx, rect).is_ok());
        assert!(combo.paint(&mut ctx, rect).is_ok());
        assert!(seg.paint(&mut ctx, rect).is_ok());
        assert!(tip.paint(&mut ctx, rect).is_ok());
        assert!(card.paint(&mut ctx, rect).is_ok());
    }
    let snap = aria.finish();
    for forbidden in [
        "sk-1234567890abcdef",
        "\x1b",
        "\u{202E}",
        "\u{200B}",
        "\u{206A}",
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

    // Safety seal suppresses TooltipPopover and Combobox dropdown options.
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
        assert!(tip.paint(&mut ctx, Rect::new(0, 0, 200, 100)).is_ok());
        assert!(combo.paint(&mut ctx, Rect::new(0, 0, 200, 100)).is_ok());
    }
    assert!(
        !saria
            .finish()
            .nodes
            .iter()
            .any(|n| n.id == 504 || n.role == pn_core::A11yRole::Option)
    );
}

#[test]
fn hostile_m3b_batch6_widgets_enforce_bounds_and_sanitization() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_layout::FlexDirection;
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        EmptyStateCard, HitMap, MAX_PANEL_LINES, MAX_TAB_PANELS, MAX_WIZARD_STEPS, PaintContext,
        RenderContext, SearchFilterBar, SplitDivider, StepperWizard, SurfaceProfile,
        TabPanelContainer, TabPanelPage, ToastSeverity, WizardStep,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let div = SplitDivider::new(WidgetId(601), evil, FlexDirection::Row, u16::MAX, u32::MAX);
    assert_eq!(div.ratio_bp(), 9_500);

    let pages: Vec<TabPanelPage> = (0..(MAX_TAB_PANELS + 4))
        .map(|i| {
            TabPanelPage::new(
                i as u64 + 1,
                evil,
                (0..(MAX_PANEL_LINES + 8))
                    .map(|_| evil.to_owned())
                    .collect(),
            )
        })
        .collect();
    let mut tabs = TabPanelContainer::new(WidgetId(602), evil, pages);
    assert_eq!(tabs.pages().len(), MAX_TAB_PANELS);
    assert_eq!(
        tabs.active_page().map(|p| p.lines.len()),
        Some(MAX_PANEL_LINES)
    );

    let steps: Vec<WizardStep> = (0..(MAX_WIZARD_STEPS + 4))
        .map(|i| WizardStep::new(i as u64 + 1, evil, evil))
        .collect();
    let wiz = StepperWizard::new(WidgetId(603), evil, steps);
    assert_eq!(wiz.steps().len(), MAX_WIZARD_STEPS);

    let search = SearchFilterBar::new(WidgetId(604), evil, evil)
        .with_query(evil)
        .with_matches(u32::MAX, 5);
    assert_eq!(search.match_index(), 5);

    let empty =
        EmptyStateCard::new(WidgetId(605), ToastSeverity::Fail, evil, evil).with_action(evil);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 0);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(0, 0, 3, 3),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(0, 0, u32::MAX, 24),
        Rect::new(0, 0, 260, 96),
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
        assert!(div.paint(&mut ctx, rect).is_ok());
        assert!(tabs.paint(&mut ctx, rect).is_ok());
        assert!(wiz.paint(&mut ctx, rect).is_ok());
        assert!(search.paint(&mut ctx, rect).is_ok());
        assert!(empty.paint(&mut ctx, rect).is_ok());
    }
    let snap = aria.finish();
    for forbidden in [
        "sk-1234567890abcdef",
        "\x1b",
        "\u{202E}",
        "\u{200B}",
        "\u{206A}",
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
}

#[test]
fn fuzz_smoke_theme_pack_glyph_atlas_host_abi_and_optical_toml() {
    use core::ptr;
    use pn_core::theme::{PRANGRI_DARK, PRANGRI_METRICS};
    use pn_core::theme_pack::{
        THEME_PACK_HEADER_BYTES, ThemePackError, decode_theme_pack_v1, encode_theme_pack_v1,
        parse_theme_pack_header_v1,
    };
    use pn_core::{GlyphKey, GlyphMetrics};
    use pn_ffi::fault_ring::{FfiFaultKind, FfiFaultRing, LEAF_GLYPH};
    use pn_ffi::host_abi::{OsLeafBridgeV1, PnOsLeafVtableV1, validate_vtable};
    use pn_render::glyph_atlas::{
        GlyphAtlas, GlyphAtlasError, MAX_GLYPH_ATLAS_ENTRIES, MAX_GLYPH_ATLAS_PAGES,
    };
    use pn_shell::workbench::OpticalFrontierSheet;
    use pn_web::security::{OpticalQrFrameCollector, decode_optical_frontier_qr_frame};

    // 1. ThemePackV1 round-trip, header rejections, and deterministic byte corruptions.
    let mut pack = Vec::new();
    let Ok(_hdr) = encode_theme_pack_v1(&PRANGRI_DARK, &PRANGRI_METRICS, &mut pack) else {
        panic!("encode_theme_pack_v1 failed");
    };
    assert!(parse_theme_pack_header_v1(&pack).is_ok());
    assert!(decode_theme_pack_v1(&pack).is_ok());

    let mut bad_flags = pack.clone();
    bad_flags[6..8].copy_from_slice(&1u16.to_le_bytes());
    assert_eq!(
        parse_theme_pack_header_v1(&bad_flags),
        Err(ThemePackError::UnsupportedFlags(1))
    );
    let mut bad_ck = pack.clone();
    bad_ck[THEME_PACK_HEADER_BYTES] ^= 0x55;
    assert_eq!(
        decode_theme_pack_v1(&bad_ck),
        Err(ThemePackError::ChecksumMismatch)
    );
    let mut state = 0xD00D_CAFE_u64;
    for _ in 0..ITERS_PER_BOUNDARY {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let idx = (state as usize) % pack.len();
        let mut mutated = pack.clone();
        mutated[idx] ^= ((state >> 32) as u8).max(1);
        let _ = decode_theme_pack_v1(&mutated);
    }

    // 2. GlyphAtlas entry cap under zero-area flood and safety sigil pinning.
    let mut atlas = GlyphAtlas::new(MAX_GLYPH_ATLAS_PAGES);
    let key = |cp: u32| GlyphKey {
        codepoint: cp,
        font_role: 0,
        px_size_q4: 14 * 16,
        scale_q8: 256,
    };
    let gm = |w: u16, h: u16| GlyphMetrics {
        width: w,
        height: h,
        bearing_x: 0,
        bearing_y: 0,
        advance_q8: w.saturating_mul(256),
    };
    let small = vec![0xFFu8; 8 * 8];
    for ch in "[LOWHIGHBLKD]".chars() {
        assert!(
            atlas
                .insert(key(ch as u32), gm(8, 8), &small, false)
                .is_ok()
        );
    }
    assert_eq!(
        atlas.insert(key(0x9000), gm(1_024, 16), &[], false),
        Err(GlyphAtlasError::OversizedGlyph {
            width: 1_024,
            height: 16
        })
    );
    assert_eq!(
        atlas.insert(key(0x9001), gm(4, 4), &[0u8; 3], false),
        Err(GlyphAtlasError::BitmapLenMismatch {
            expected: 16,
            actual: 3
        })
    );
    for i in 0..(MAX_GLYPH_ATLAS_ENTRIES as u32 + 32) {
        let _ = atlas.insert(key(0x40_000 + i), gm(0, 0), &[], false);
        assert!(atlas.entry_count() <= MAX_GLYPH_ATLAS_ENTRIES);
    }
    for ch in "[LOWHIGHBLKD]".chars() {
        assert!(atlas.get(key(ch as u32)).is_some());
    }

    // 3. Safe host ABI validation and FfiFaultRing breaker tripping (zero unsafe).
    let mut ring = FfiFaultRing::new();
    let mut bad_vt = PnOsLeafVtableV1::empty(ptr::null_mut());
    bad_vt.abi_version = 42;
    assert_eq!(
        validate_vtable(&bad_vt, &mut ring, 1),
        Err(FfiFaultKind::AbiMismatch)
    );
    for t in [10u64, 20, 30] {
        let _ = ring.record(LEAF_GLYPH, FfiFaultKind::BufferTooSmall, 64, 16, t);
    }
    assert!(ring.is_breaker_open(LEAF_GLYPH));
    let good_vt = PnOsLeafVtableV1::empty(ptr::null_mut());
    assert!(OsLeafBridgeV1::new(good_vt, 50).is_ok());

    // 4. Base45 optical QR decoder + strict SyncFrontier waterline TOML parser.
    for bad_qr in [
        "SRX-FRONTIER-V1:1/1:ZZZ",
        "SRX-FRONTIER-V1:1/1:A",
        "SRX-FRONTIER-V1:0/1:BB8",
        "SRX-FRONTIER-V1:2/1:BB8",
        "SRX-FRONTIER-V1:1/9:BB8",
    ] {
        assert!(decode_optical_frontier_qr_frame(bad_qr).is_err());
    }
    let mut collector = OpticalQrFrameCollector::new();
    assert!(collector.take_reassembled_bytes().is_err());

    let head = "0123456789abcdef0123456789abcdef01234567";
    let blake = "ab".repeat(32);
    let base = format!(
        "version = 1\nworkspace_id = \"ws-fuzz\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1700000000\n"
    );
    assert!(OpticalFrontierSheet::from_waterline_toml(base.as_bytes(), 1, true, true).is_err());
    let plus = base.replacen("version = 1", "version = +1", 1);
    let bidi = format!("{base}# \u{202E}x\n");
    for bad in [plus.as_bytes(), bidi.as_bytes(), b"\x00", b"\xff\xfe"] {
        assert!(OpticalFrontierSheet::from_waterline_toml(bad, 1, false, true).is_err());
    }
}
