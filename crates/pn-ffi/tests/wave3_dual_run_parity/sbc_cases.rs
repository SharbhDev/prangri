// Test cases, included so that test names do not change.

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
