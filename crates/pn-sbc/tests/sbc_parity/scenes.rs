// Scene, theme audit, host, and CLI parity tests.

#[test]
fn scene_w2_four_pane_500_keystroke_isolation_and_sealed_badge() -> Result<(), BlitError> {
    let mut palette = C8Palette::new(0xFF0A_0B0Eu32);
    for idx in 1..32u32 {
        let color = 0xFF00_0000 | (idx * 7) << 16 | (idx * 5) << 8 | (idx * 3);
        let _ = palette.push(color);
    }

    for (caps, fg, bg) in [
        (
            PlaneCaps::new(true, true),
            PixelColor::Indexed(15),
            PixelColor::Indexed(0),
        ),
        (
            PlaneCaps::new(false, false),
            PixelColor::Rgb565(pack_rgb565(220, 224, 230)),
            PixelColor::Rgb565(pack_rgb565(10, 11, 14)),
        ),
    ] {
        let width = 800u32;
        let height = 240u32;
        let mut fb = SbcFramebuffer::new(width, height, caps)?;
        let mut scene = SbcScene::new(
            width,
            height,
            WorkspaceKind::IdeFull,
            RiskTier::Medium,
            false,
            fg,
            bg,
        )?;
        assert_eq!(scene.metrics().breakpoint, Breakpoint::Medium as u32);
        assert_eq!(scene.metrics().left_rail_open, 1);
        assert_eq!(scene.safety_badge().sealed, 1);
        assert!(scene.pane(PaneId::Rail).is_some());
        assert!(scene.pane(PaneId::Editor).is_some());
        assert!(scene.pane(PaneId::Diff).is_some());
        assert!(scene.pane(PaneId::Terminal).is_some());

        // Populate initial text in all four panes.
        if let Some(rail) = scene.pane_mut(PaneId::Rail) {
            rail.write_str(0, 0, "RAIL", fg, bg)?;
        }
        if let Some(diff) = scene.pane_mut(PaneId::Diff) {
            diff.write_str(0, 0, "DIFF", fg, bg)?;
        }
        if let Some(term) = scene.pane_mut(PaneId::Terminal) {
            term.write_str(0, 0, "TERM", fg, bg)?;
        }

        // Initial 2-frame double-buffer sync.
        for _ in 0..2 {
            let prev = fb.swap_state().front_slot;
            let back = fb.acquire_back()?;
            let (_, stats) = scene.render_dirty(&mut fb, back, &palette)?;
            assert!(stats.badge_repainted);
            assert_eq!(stats.idle_timers, 0);
            fb.present_back(back)?;
            fb.release_slot(prev)?;
        }

        let bpp = if fb.format() == SbcFormat::C8 { 1 } else { 2 };
        let stride = fb.spec().stride_bytes as usize;
        let rail_bounds = scene.pane(PaneId::Rail).map(|g| {
            (
                g.origin_x() as usize,
                g.origin_y() as usize,
                g.cols() as usize * 8,
                g.rows() as usize * 16,
            )
        });
        let diff_bounds = scene.pane(PaneId::Diff).map(|g| {
            (
                g.origin_x() as usize,
                g.origin_y() as usize,
                g.cols() as usize * 8,
                g.rows() as usize * 16,
            )
        });
        let term_bounds = scene.pane(PaneId::Terminal).map(|g| {
            (
                g.origin_x() as usize,
                g.origin_y() as usize,
                g.cols() as usize * 8,
                g.rows() as usize * 16,
            )
        });
        let snap = |buf: &[u8], bounds: Option<(usize, usize, usize, usize)>| -> Vec<u8> {
            let Some((ox, oy, w, h)) = bounds else {
                return Vec::new();
            };
            let mut out = Vec::with_capacity(w * h * bpp);
            for y in oy..oy + h {
                let s = y * stride + ox * bpp;
                out.extend_from_slice(&buf[s..s + w * bpp]);
            }
            out
        };
        let rail_before = snap(fb.front_bytes(), rail_bounds);
        let diff_before = snap(fb.front_bytes(), diff_bounds);
        let term_before = snap(fb.front_bytes(), term_bounds);

        // 500 keystrokes in Editor only: untouched panes never repaint.
        for k in 0u32..500 {
            if let Some(editor) = scene.pane_mut(PaneId::Editor) {
                let col = k % editor.cols();
                let row = (k / 13) % editor.rows();
                let base_ch = char::from(b'a' + (k % 26) as u8);
                let alt_ch = char::from(b'A' + (k % 26) as u8);
                let next_ch = if editor.cell(col, row).map(|c| c.ch) == Some(base_ch) {
                    alt_ch
                } else {
                    base_ch
                };
                assert!(editor.set_cell(col, row, Cell::new(next_ch, fg, bg))?);
            }
            let prev = fb.swap_state().front_slot;
            let back = fb.acquire_back()?;
            let (_, stats) = scene.render_dirty(&mut fb, back, &palette)?;
            assert_eq!(stats.panes_repainted, 1, "expected 1 pane at frame {k}");
            assert!(!stats.badge_repainted);
            assert_eq!(stats.idle_timers, 0);
            fb.present_back(back)?;
            fb.release_slot(prev)?;
        }

        assert_eq!(snap(fb.front_bytes(), rail_bounds), rail_before);
        assert_eq!(snap(fb.front_bytes(), diff_bounds), diff_before);
        assert_eq!(snap(fb.front_bytes(), term_bounds), term_before);
        assert_eq!(fb.swap_state().busy_write_rejects, 0);

        // Flush one idle sync frame so both swapchain slots carry keystroke 499.
        let prev = fb.swap_state().front_slot;
        let back = fb.acquire_back()?;
        let (_, sync_stats) = scene.render_dirty(&mut fb, back, &palette)?;
        assert_eq!(sync_stats.panes_repainted, 1);
        assert!(!sync_stats.badge_repainted);
        fb.present_back(back)?;
        fb.release_slot(prev)?;

        // Switching to cvd_safe badge triggers sealed header repaint with zero pane repaints.
        let normal_bg = scene.safety_badge().bg_lut_idx;
        scene.set_safety_badge(RiskTier::High, true);
        assert_eq!(scene.safety_badge().sealed, 1);
        assert_ne!(scene.safety_badge().bg_lut_idx, normal_bg);
        let back = fb.acquire_back()?;
        let (_, stats) = scene.render_dirty(&mut fb, back, &palette)?;
        assert!(stats.badge_repainted);
        assert_eq!(stats.panes_repainted, 0);
    }
    Ok(())
}

#[test]
fn scene_compact_breakpoint_collapses_rail_and_folds_breadcrumb() -> Result<(), BlitError> {
    let fg = PixelColor::Indexed(15);
    let bg = PixelColor::Indexed(0);
    let scene = SbcScene::new(
        320,
        160,
        WorkspaceKind::ThreadFirst,
        RiskTier::Low,
        false,
        fg,
        bg,
    )?;
    assert_eq!(scene.metrics().breakpoint, Breakpoint::Compact as u32);
    assert_eq!(scene.metrics().left_rail_open, 0);
    assert_eq!(scene.metrics().fold_breadcrumb, 1);
    assert!(scene.pane(PaneId::Rail).is_none());
    assert!(scene.pane(PaneId::Diff).is_none());
    assert!(scene.pane(PaneId::Editor).is_some());
    assert!(scene.pane(PaneId::Terminal).is_some());
    Ok(())
}

#[test]
fn g13_24_theme_48_state_quantized_rgb565_and_c8_audit() {
    assert_eq!(ALL_THEMES.len(), THEME_COUNT);
    assert_eq!(THEME_COUNT, 24);

    let report = audit_all_quantized_themes();
    assert_eq!(report.states_checked, 48);
    assert!(report.all_under_256_slots);
    assert!(
        report.all_aa_passed,
        "min_fg={} min_cap={}",
        report.min_fg_canvas_ratio, report.min_capsule_ratio
    );
    assert!(report.hc_aaa_passed);
    assert!(report.min_fg_canvas_ratio >= 4.5);
    assert!(report.min_capsule_ratio >= 4.5);
    assert!(report.passed);

    for id in ALL_THEMES {
        let palette = build_theme_palette(id);
        assert!(palette.len() <= MAX_PALETTE_ENTRIES);
        assert_eq!(
            palette.get(BG_CANVAS_SLOT),
            Some(theme_swatches(id).bg_canvas)
        );
        assert!(!id.slug().is_empty());

        for tier in [
            RiskTier::Low,
            RiskTier::Medium,
            RiskTier::High,
            RiskTier::Blocked,
        ] {
            let base = sbc_safety_badge(tier as u32, false);
            let cvd = sbc_safety_badge(tier as u32, true);
            assert_eq!(base.sealed, 1);
            assert_eq!(cvd.sealed, 1);
            assert_ne!(palette.get(base.bg_lut_idx), palette.get(cvd.bg_lut_idx));
        }
    }

    assert!(SbcThemeId::HcDark.is_high_contrast());
    assert!(SbcThemeId::HcLight.is_high_contrast());
    assert!(SbcThemeId::PrangriDark.is_dark());
    assert!(!SbcThemeId::PrangriLight.is_dark());
}

#[test]
fn g13_apca_lc_perceptual_contrast_across_all_48_quantized_states() {
    let bow = apca_lc((0, 0, 0), (255, 255, 255));
    assert!((105.9..=106.2).contains(&bow), "unexpected BoW Lc: {bow}");
    let wob = apca_lc((255, 255, 255), (0, 0, 0));
    assert!((-108.0..=-107.7).contains(&wob), "unexpected WoB Lc: {wob}");
    assert_eq!(apca_lc((128, 128, 128), (128, 128, 128)), 0.0);

    for id in ALL_THEMES {
        let sw = theme_swatches(id);
        let lc = quantized_apca_lc(sw.fg_primary, sw.bg_canvas);
        if id.is_dark() {
            assert!(
                lc <= -APCA_LC_CODE_MIN,
                "{id:?} dark polarity APCA Lc failed: {lc:.2}"
            );
        } else {
            assert!(
                lc >= APCA_LC_CODE_MIN,
                "{id:?} light polarity APCA Lc failed: {lc:.2}"
            );
        }
    }

    let report = audit_all_quantized_themes_apca();
    assert_eq!(report.states_checked, 48);
    assert!(
        report.all_code_passed,
        "min_fg={} min_rec={} min_cap={}",
        report.min_fg_canvas_lc, report.min_fg_recessed_lc, report.min_capsule_lc
    );
    assert!(report.all_hc_passed, "min_hc={}", report.min_hc_lc);
    assert!(report.passed);
    assert!(report.min_fg_canvas_lc >= APCA_LC_CODE_MIN);
    assert!(report.min_fg_recessed_lc >= APCA_LC_CODE_MIN);
    assert!(report.min_capsule_lc >= APCA_LC_CODE_MIN);
    assert!(report.min_hc_lc >= APCA_LC_HC_MIN);
}

#[test]
fn headless_display_1000_frame_ping_pong_and_w1_to_w4_workloads() -> Result<(), BlitError> {
    let report = run_sbc_workloads()?;
    assert!(report.all_passed, "expected SBC W1-W4 pass: {report:?}");
    assert_eq!(report.w1_idle_timers, 0);
    assert_eq!(report.w2_keystrokes, 500);
    assert_eq!(report.w2_editor_repaints, 500);
    assert_eq!(report.w2_untouched_pane_repaints, 0);
    assert_eq!(report.w3_pty_lines, 10_000);
    assert!(report.w4_frames_presented >= 1_000);
    assert_eq!(report.w4_morph_cycles, 50);
    assert_eq!(report.w4_busy_write_rejects, 0);
    assert!(report.theme_audit.passed);

    let mut display = HeadlessDisplay::new(320, 240, PlaneCaps::new(false, false))?;
    assert_eq!(display.format(), SbcFormat::Rgb565);
    assert_eq!(display.spec().width, 320);
    let palette = build_theme_palette(SbcThemeId::SharbhDark);
    let mut scene = SbcScene::new(
        320,
        240,
        WorkspaceKind::IdeFull,
        RiskTier::High,
        true,
        PixelColor::Rgb565(pack_rgb565(240, 240, 240)),
        PixelColor::Rgb565(pack_rgb565(12, 16, 24)),
    )?;
    let (damage, stats) = display.render_and_present(&mut scene, &palette)?;
    assert!(!damage.is_empty());
    assert_eq!(stats.idle_timers, 0);
    assert_eq!(display.presented_frames(), 1);
    assert_eq!(display.swap_state().busy_write_rejects, 0);
    Ok(())
}

#[test]
fn g14_misery_floor_budget_fail_closed() {
    let target = G14BudgetSample {
        width: 1280,
        height: 720,
        idle_rss_bytes: TARGET_SBC_PROBE_RSS_BYTES,
        dormant_cpu_millipct: TARGET_SBC_DORMANT_CPU_MILLIPCT,
        idle_timers: 0,
        busy_write_rejects: 0,
    };
    let ok = evaluate_g14_budget(&target);
    assert!(ok.passed);
    assert!(ok.within_probe_rss_target);
    assert!(ok.within_dormant_cpu_target);
    assert!(ok.within_1080p_cap);
    assert!(!ok.stop_loss_triggered);

    let stop_loss_edge = G14BudgetSample {
        idle_rss_bytes: MAX_SBC_IDLE_RSS_BYTES,
        dormant_cpu_millipct: MAX_SBC_STOP_LOSS_CPU_MILLIPCT,
        ..target
    };
    let edge = evaluate_g14_budget(&stop_loss_edge);
    assert!(edge.passed);
    assert!(!edge.within_probe_rss_target);
    assert!(!edge.within_dormant_cpu_target);
    assert!(!edge.stop_loss_triggered);

    let bad_rss = G14BudgetSample {
        idle_rss_bytes: MAX_SBC_IDLE_RSS_BYTES + 1,
        ..target
    };
    assert!(!evaluate_g14_budget(&bad_rss).passed);
    assert!(evaluate_g14_budget(&bad_rss).stop_loss_triggered);

    let bad_cpu = G14BudgetSample {
        dormant_cpu_millipct: MAX_SBC_STOP_LOSS_CPU_MILLIPCT + 1,
        ..target
    };
    assert!(!evaluate_g14_budget(&bad_cpu).passed);
    assert!(evaluate_g14_budget(&bad_cpu).stop_loss_triggered);

    let bad_timer = G14BudgetSample {
        idle_timers: 1,
        ..target
    };
    assert!(!evaluate_g14_budget(&bad_timer).passed);

    let bad_swap = G14BudgetSample {
        busy_write_rejects: 1,
        ..target
    };
    assert!(!evaluate_g14_budget(&bad_swap).passed);

    let bad_dim = G14BudgetSample {
        width: 3840,
        height: 2160,
        ..target
    };
    assert!(!evaluate_g14_budget(&bad_dim).passed);
    assert!(!evaluate_g14_budget(&bad_dim).within_1080p_cap);
}

#[test]
fn input_sanitize_rejects_bracketed_paste_osc_csi_and_oversized_payloads() {
    assert_eq!(
        sanitize_paste_bytes(b"hello\r\nworld\rline\t3"),
        Ok("hello\nworld\nline\t3".to_owned())
    );
    assert_eq!(
        sanitize_paste_bytes(b"bad\x1b[200~inject"),
        Err(InputError::BracketedPasteEscape)
    );
    assert_eq!(
        sanitize_paste_bytes(b"bad\x1b[201~inject"),
        Err(InputError::BracketedPasteEscape)
    );
    assert_eq!(
        sanitize_paste_bytes(b"bad\x1b]52;c;evil\x07"),
        Err(InputError::ControlInjection)
    );
    assert_eq!(
        sanitize_paste_bytes(b"bad\x1b[31mred"),
        Err(InputError::ControlInjection)
    );
    assert_eq!(
        sanitize_paste_bytes(b"bad\x7fdel"),
        Err(InputError::ControlInjection)
    );
    assert_eq!(
        sanitize_paste_bytes(b"bad\x00nul"),
        Err(InputError::ControlInjection)
    );
    assert_eq!(
        sanitize_paste_bytes(&[0xFF, 0xFE]),
        Err(InputError::InvalidUtf8)
    );
    let oversized = vec![b'a'; MAX_INPUT_BYTES + 1];
    assert_eq!(
        sanitize_paste_bytes(&oversized),
        Err(InputError::OversizedPayload {
            len: MAX_INPUT_BYTES + 1,
            max: MAX_INPUT_BYTES,
        })
    );
}

#[test]
fn ansi_key_decoder_and_focus_ring_scc_reachability_across_breakpoints() -> Result<(), BlitError> {
    let stream =
        b"a\x1b[A\x1b[B\x1b[C\x1b[D\x1b[H\x1b[F\x1b[5~\x1b[6~\x1b[Z\r\n\t\x7f\x03\x1b[999~Z\x1b";
    let keys = decode_ansi_keys(stream);
    assert_eq!(
        keys,
        vec![
            KeyEvent::Char('a'),
            KeyEvent::Up,
            KeyEvent::Down,
            KeyEvent::Right,
            KeyEvent::Left,
            KeyEvent::Home,
            KeyEvent::End,
            KeyEvent::PageUp,
            KeyEvent::PageDown,
            KeyEvent::BackTab,
            KeyEvent::Enter,
            KeyEvent::Tab,
            KeyEvent::Backspace,
            KeyEvent::Ctrl(b'c'),
            KeyEvent::Char('Z'),
            KeyEvent::Escape,
        ]
    );
    // Truncated escape sequence fails closed without panicking.
    assert!(decode_ansi_keys(b"\x1b[").is_empty());

    for (w, h, expected_len) in [(320, 160, 2), (640, 240, 2), (800, 240, 4), (1280, 720, 4)] {
        let scene = SbcScene::new(
            w,
            h,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
            PixelColor::Indexed(15),
            PixelColor::Indexed(0),
        )?;
        let ring = FocusRing::from_scene(&scene);
        assert_eq!(ring.panes().len(), expected_len);
        assert!(ring.verify_strongly_connected());
    }
    Ok(())
}

#[test]
fn strangler_seam_host_tickless_0hz_idle_theme_swap_and_ppm_golden_digest()
-> Result<(), SbcHostError> {
    for caps in [PlaneCaps::new(true, true), PlaneCaps::new(false, false)] {
        let width = 320u32;
        let height = 160u32;
        let mut host_a = SbcHost::new(
            width,
            height,
            caps,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )?;
        let mut host_b = SbcHost::new(
            width,
            height,
            caps,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )?;
        let vm = SbcViewModel::sample_ide(SbcThemeId::PrangriDark, false);
        assert!(host_a.apply_view_model(&vm)?);
        assert!(host_b.apply_view_model(&vm)?);

        assert_eq!(host_a.flush_to_idle()?, 2);
        assert_eq!(host_b.flush_to_idle()?, 2);
        assert_eq!(host_a.pending_sync_frames(), 0);
        // Strictly 0 Hz tickless idle once both ping-pong slots are synchronized.
        assert!(host_a.render_if_dirty()?.is_none());

        let ppm_a = host_a.encode_front_ppm();
        let header = format!("P6\n{width} {height}\n255\n");
        assert!(ppm_a.starts_with(header.as_bytes()));
        assert_eq!(ppm_a.len(), header.len() + (width * height * 3) as usize);

        let digest_a = host_a.front_fnv1a64();
        let digest_b = host_b.front_fnv1a64();
        assert_eq!(digest_a, digest_b);

        // Hostile paste fails closed without modifying pending sync state.
        assert!(matches!(
            host_a.dispatch(SbcIntent::Paste(b"\x1b[201~evil".to_vec())),
            Err(SbcHostError::Input(InputError::BracketedPasteEscape))
        ));
        assert_eq!(host_a.pending_sync_frames(), 0);

        // Theme swap and risk-tier swap mutate the deterministic frame digest.
        assert!(host_a.dispatch(SbcIntent::SetTheme(SbcThemeId::SharbhLight))?);
        assert_eq!(host_a.flush_to_idle()?, 2);
        let digest_light = host_a.front_fnv1a64();
        assert_ne!(digest_light, digest_a);

        assert!(host_a.dispatch(SbcIntent::SetRiskTier(RiskTier::Blocked))?);
        assert_eq!(host_a.flush_to_idle()?, 2);
        let digest_blocked = host_a.front_fnv1a64();
        assert_ne!(digest_blocked, digest_light);

        // Morph and resize keep the host valid and tickless after flush.
        assert!(host_a.dispatch(SbcIntent::MorphWorkspace(WorkspaceKind::ThreadFirst))?);
        assert_eq!(host_a.flush_to_idle()?, 2);
        assert!(host_a.dispatch(SbcIntent::Resize {
            width: 640,
            height: 240,
        })?);
        assert_eq!(host_a.flush_to_idle()?, 2);
        assert!(host_a.render_if_dirty()?.is_none());
    }

    assert_eq!(
        SbcThemeId::from_slug("prangri-dark"),
        Some(SbcThemeId::PrangriDark)
    );
    assert_eq!(SbcThemeId::from_slug("nonexistent"), None);
    Ok(())
}

#[test]
fn srx_sbc_cli_subcommands_exit_zero_and_emit_valid_ppm() -> Result<(), std::io::Error> {
    let bin = env!("CARGO_BIN_EXE_srx-sbc");

    let audit = Command::new(bin)
        .args(["audit-themes", "--json"])
        .output()?;
    assert!(audit.status.success(), "audit-themes failed: {audit:?}");
    let audit_out = String::from_utf8_lossy(&audit.stdout);
    assert!(audit_out.contains("\"states_checked\":48"));
    assert!(audit_out.contains("\"passed\":true"));

    let wl = Command::new(bin).args(["workloads", "--json"]).output()?;
    assert!(wl.status.success(), "workloads failed: {wl:?}");
    let wl_out = String::from_utf8_lossy(&wl.stdout);
    assert!(wl_out.contains("\"w2_editor_repaints\":500"));
    assert!(wl_out.contains("\"all_passed\":true"));

    let g14 = Command::new(bin)
        .args([
            "g14-check",
            "--width",
            "1280",
            "--height",
            "720",
            "--rss-bytes",
            "20971520",
            "--cpu-millipct",
            "250",
            "--json",
        ])
        .output()?;
    assert!(g14.status.success(), "g14-check failed: {g14:?}");
    let g14_out = String::from_utf8_lossy(&g14.stdout);
    assert!(g14_out.contains("\"passed\":true"));

    let out_path = std::env::temp_dir().join(format!(
        "srx_sbc_cli_test_{}_{}.ppm",
        std::process::id(),
        320
    ));
    let out_str = out_path.to_string_lossy().into_owned();
    let render = Command::new(bin)
        .args([
            "render-ppm",
            "--out",
            &out_str,
            "--width",
            "320",
            "--height",
            "160",
            "--theme",
            "prangri-dark",
        ])
        .output()?;
    assert!(render.status.success(), "render-ppm failed: {render:?}");
    let render_out = String::from_utf8_lossy(&render.stdout);
    assert!(render_out.contains("OK ppm="));
    assert!(render_out.contains("fnv1a64=0x"));

    let bytes = fs::read(&out_path)?;
    let _ = fs::remove_file(&out_path);
    let expected_header = b"P6\n320 160\n255\n";
    assert!(bytes.starts_with(expected_header));
    assert_eq!(bytes.len(), expected_header.len() + 320 * 160 * 3);
    Ok(())
}

#[test]
fn srx_sbc_cli_rejects_duplicates_trailing_help_hostile_tokens_and_symlink_ancestors()
-> std::io::Result<()> {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_srx-sbc");
    for argv in [
        vec!["--help", "--extra"],
        vec!["--version", "--extra"],
        vec!["audit-themes", "--json", "--json"],
        vec!["workloads", "--json", "--json"],
        vec!["render-ppm", "--out", ""],
        vec!["render-ppm", "--out", "   "],
        vec!["render-ppm", "--out", "CON.ppm"],
        vec!["render-ppm", "--out", "a.ppm", "--width", "+320"],
        vec!["render-ppm", "--out", "a.ppm", "--out", "b.ppm"],
    ] {
        let out = Command::new(bin).args(&argv).output()?;
        assert!(
            !out.status.success(),
            "expected non-zero exit for args {argv:?}"
        );
    }

    let hostile = format!("bad\x1b[31m\u{202E}\u{0600}\u{E0041}{}", "x".repeat(8_192));
    for argv in [
        vec![hostile.clone()],
        vec![
            "render-ppm".to_owned(),
            "--out".to_owned(),
            "out.ppm".to_owned(),
            "--theme".to_owned(),
            hostile,
        ],
    ] {
        let out = Command::new(bin).args(&argv).output()?;
        assert!(
            !out.status.success(),
            "expected non-zero exit for hostile argv"
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.len() < 256,
            "unbounded stderr ({} bytes): {stderr}",
            stderr.len()
        );
        for forbidden in ['\x1b', '\u{202E}', '\u{0600}', '\u{E0041}'] {
            assert!(
                !stderr.contains(forbidden),
                "forbidden U+{:04X} leaked into stderr: {stderr:?}",
                forbidden as u32
            );
        }
    }

    #[cfg(unix)]
    {
        use std::fs;
        use std::time::{SystemTime, UNIX_EPOCH};

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("pn-sbc-m27-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir)?;
        let real_dir = dir.join("real_dir");
        fs::create_dir_all(&real_dir)?;
        let evil_link = dir.join("evil_link");
        std::os::unix::fs::symlink(&real_dir, &evil_link)?;
        let through_link = evil_link.join("nested").join("frame.ppm");
        let out = Command::new(bin)
            .args([
                "render-ppm",
                "--out",
                &through_link.to_string_lossy(),
                "--width",
                "64",
                "--height",
                "64",
            ])
            .output()?;
        assert!(
            !out.status.success(),
            "expected symlink-ancestor write rejected"
        );
        assert!(
            !real_dir.join("nested").exists(),
            "symlink target must not gain nested directory"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    Ok(())
}
