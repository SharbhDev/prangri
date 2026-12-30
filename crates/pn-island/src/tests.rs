use super::*;

#[test]
fn all_44_theme_cvd_states_render_multicolor_frames() {
    let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
    for fmt in [0u32, 1u32] {
        for idx in 0..THEME_COUNT {
            for cvd in [0u32, 1u32] {
                assert_eq!(engine.render_frame(idx as u32, cvd, fmt, 2, 0), 1);
                assert_eq!(
                    engine.rgba_len(),
                    (DEFAULT_WIDTH * DEFAULT_HEIGHT * 4) as usize
                );
                let first = &engine.rgba[0..4];
                assert!(
                    engine
                        .rgba
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .any(|p| p.as_slice() != first),
                    "blank frame for theme={idx} cvd={cvd} fmt={fmt}"
                );
                let status = std::str::from_utf8(&engine.status).unwrap_or("");
                assert!(status.contains("0 Hz idle"), "missing 0 Hz idle: {status}");
            }
        }
    }
}

#[test]
fn heatmap_detects_cvd_bank_differences() {
    let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(engine.render_frame(18, 0, 0, 2, 1), 1);
    let status = std::str::from_utf8(&engine.status).unwrap_or("");
    assert!(
        status.contains("Heatmap diff:"),
        "missing heatmap label: {status}"
    );
    assert!(
        engine
            .rgba
            .as_chunks::<4>()
            .0
            .contains(&[0xED, 0x9C, 0x0A, 0xFF]),
        "expected flame-gold diff pixels in heatmap mode"
    );
}

#[test]
fn boot_js_is_event_driven_and_safe() {
    let js = boot::STUDIO_BOOT_JS;
    assert!(js.len() <= 8_192, "boot.js exceeds 8 KiB raw: {}", js.len());
    assert!(!js.contains("requestAnimationFrame"));
    assert!(!js.contains("setInterval"));
    assert!(!js.contains("innerHTML"));
    assert!(!js.contains("eval("));
}

#[test]
fn missing_surf_hash_defaults_to_sbc() {
    let engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(engine.surface_idx(), 0);
    assert_eq!(engine.cmd_len(), 0);
    assert!(boot::STUDIO_BOOT_JS.contains(r#"hp.get("surf")||"0""#));
}

#[test]
fn out_of_range_surface_idx_clamps_to_sbc() {
    let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(engine.set_surface(1), 1);
    assert_eq!(engine.surface_idx(), 1);
    assert_eq!(engine.set_surface(2), 1);
    assert_eq!(engine.surface_idx(), 2);
    assert_eq!(engine.set_surface(3), 1);
    assert_eq!(engine.surface_idx(), 0);
    assert_eq!(engine.set_surface(u8::MAX), 1);
    assert_eq!(engine.surface_idx(), 0);
    assert_eq!(engine.render_frame(18, 0, 0, 2, 0), 1);
    assert_eq!(engine.cmd_len(), 0);
}

#[test]
fn studio_cmd_stream_respects_64k_cap() {
    let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
    for surface in [1u8, 2u8] {
        assert_eq!(engine.set_surface(surface), 1);
        for view_mode in 0..=4 {
            assert_eq!(engine.render_frame(18, 0, 0, 2, view_mode), 1);
            let len = engine.cmd_len();
            assert!(len > pn_web::WIRE_HEADER_BYTES);
            assert!(len <= pn_web::MAX_STUDIO_CMD_BYTES);
            assert!(pn_web::validate_wire_v1(&engine.cmd_buf).is_ok());
        }
    }
}

#[test]
fn bidi_control_sanitization_mode_quarantines_hostile_input() {
    let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(engine.render_frame(18, 0, 0, 3, 2), 1);
    let status = std::str::from_utf8(&engine.status).unwrap_or("");
    assert!(
        status.contains("BiDi/C0 Quarantined"),
        "missing quarantine status: {status}"
    );
    assert!(status.contains("0 Hz idle"), "missing 0 Hz idle: {status}");
    let first = &engine.rgba[0..4];
    assert!(
        engine
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p.as_slice() != first)
    );
}

#[test]
fn overlay_band2_hit_test_and_fidelity_tiers_work() {
    let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(engine.set_probe(90, 120), 1);
    assert_eq!(engine.render_frame(18, 0, 0, 2, 3), 1);
    let s1 = std::str::from_utf8(&engine.status).unwrap_or("");
    assert!(s1.contains("ScrimBlockedSafetyModal"), "bad status: {s1}");
    assert!(s1.contains("WebViewOccluded:true"), "bad status: {s1}");

    assert_eq!(engine.set_probe(320, 164), 1);
    assert_eq!(engine.render_frame(18, 0, 0, 2, 3), 1);
    let s2 = std::str::from_utf8(&engine.status).unwrap_or("");
    assert!(s2.contains("CardClicked"), "bad status: {s2}");

    assert_eq!(engine.set_probe(520, 110), 1);
    assert_eq!(engine.render_frame(18, 0, 0, 2, 3), 1);
    let s3 = std::str::from_utf8(&engine.status).unwrap_or("");
    assert!(s3.contains("ScrimBlockedSafetyModal"), "bad status: {s3}");

    let expected = [
        (0u32, "F0 (Plain)", "shadows:false", "vibrancy:false"),
        (1u32, "F1 (Solid)", "shadows:false", "vibrancy:false"),
        (2u32, "F2 (Flat)", "shadows:false", "vibrancy:false"),
        (3u32, "F3 (Balanced)", "shadows:true", "vibrancy:false"),
        (4u32, "F4 (Layered)", "shadows:true", "vibrancy:true"),
        (5u32, "F5 (Optical)", "shadows:true", "vibrancy:true"),
    ];
    for (tier, lbl, sh, vb) in expected {
        assert_eq!(engine.set_probe(0xFFFF, tier), 1);
        assert_eq!(engine.render_frame(18, 0, 0, 2, 4), 1);
        let sf = std::str::from_utf8(&engine.status).unwrap_or("");
        assert!(sf.contains(lbl), "tier {tier}: {sf}");
        assert!(sf.contains(sh), "tier {tier}: {sf}");
        assert!(sf.contains(vb), "tier {tier}: {sf}");
    }
    assert_eq!(engine.set_probe(0xFFFF, 99), 1);
    assert_eq!(engine.render_frame(18, 0, 0, 2, 4), 1);
    let sf = std::str::from_utf8(&engine.status).unwrap_or("");
    assert!(sf.contains("F5 (Optical)"), "tier 99 clamp: {sf}");
}

#[test]
fn render_frame_fails_closed_on_out_of_range_parameters() {
    let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(engine.render_frame(THEME_COUNT as u32, 0, 0, 0, 0), 0);
    assert_eq!(engine.render_frame(0, 2, 0, 0, 0), 0);
    assert_eq!(engine.render_frame(0, 0, 2, 0, 0), 0);
    assert_eq!(engine.render_frame(0, 0, 0, 4, 0), 0);
    assert_eq!(engine.render_frame(0, 0, 0, 0, 5), 0);
    let status = std::str::from_utf8(&engine.status).unwrap_or("");
    assert!(status.contains("ERROR"));
}

#[test]
fn render_frame_updates_status_when_framebuffer_render_fails() {
    let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(engine.render_frame(0, 0, 0, 0, 0), 1);
    let ok_status = std::str::from_utf8(&engine.status).unwrap_or("").to_owned();
    assert!(!ok_status.contains("ERROR"));

    engine.width = 0;
    for view_mode in 0..=4 {
        engine.status = b"stale ok status".to_vec();
        assert_eq!(engine.render_frame(0, 0, 0, 0, view_mode), 0);
        let err_status = std::str::from_utf8(&engine.status).unwrap_or("");
        assert_eq!(
            err_status, "ERROR (framebuffer render failed) · 0 Hz idle",
            "view_mode={view_mode} left stale status: {err_status}"
        );
    }
}

#[test]
fn paint_overlay_and_stroke_rect_guard_oob_and_overflow() {
    let mut buf = vec![0x40u8; 8 * 8 * 4];
    let baseline = buf.clone();
    stroke_rect_rgba(&mut buf, 8, 8, (0, 0, 8, 8), 0, [0xFF; 4]);
    stroke_rect_rgba(&mut buf, 8, 8, (8, 0, 4, 4), 1, [0xFF; 4]);
    stroke_rect_rgba(&mut buf, 0, 8, (0, 0, 4, 4), 1, [0xFF; 4]);
    stroke_rect_rgba(
        &mut buf,
        u32::MAX,
        u32::MAX,
        (u32::MAX, u32::MAX, 4, 4),
        1,
        [0xFF; 4],
    );
    assert_eq!(buf, baseline);

    // Out-of-bounds crosshair coordinates must not wrap into adjacent rows.
    let mut small = vec![0x20u8; 8 * 8 * 4];
    paint_overlay_scene(&mut small, 8, 8, 8, 2, OverlayClickOutcome::PassThrough);
    assert!(
        small
            .as_chunks::<4>()
            .0
            .iter()
            .all(|px| *px == [0x10, 0x10, 0x10, 0x20]),
        "OOB crosshair painted unexpected pixel"
    );

    assert_eq!(rgba_pixel_offset(0, u32::MAX, u32::MAX), None);
}
