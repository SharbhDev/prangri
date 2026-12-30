// Test cases, included so that test names do not change.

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
