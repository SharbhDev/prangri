// Test cases, included so that test names do not change.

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
