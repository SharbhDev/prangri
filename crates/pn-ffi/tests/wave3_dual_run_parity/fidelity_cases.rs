// Test cases, included so that test names do not change.

#[test]
fn os_fidelity_probe_reports_match_wave3_shulni_and_rust_kernel()
-> Result<(), Box<dyn std::error::Error>> {
    use pn_core::{
        EffectiveBackdropPresentation, FidelityAdapterKind, FidelityBackdropMode,
        FidelityHostSnapshot, FidelityPolicyKernel, FidelityPowerSource, FidelityProbeHealthMap,
        FidelityProfile, FidelityRemoteKind, FidelityThermalLevel, RefreshRate, TierRange,
    };
    use pn_ffi::os_fidelity::{
        OsFidelityProbeInput, build_os_fidelity_probe_report, probe_live_os_fidelity,
    };

    let scenarios = [
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                gpu_adapter_name: Some("AMD Radeon RX 7900 XTX"),
                gpu_is_discrete: Some(true),
                refresh_hz: Some(240),
                on_ac_power: Some(true),
                thermal_temp_milli_c: Some(55_000),
                psi_some_avg10_bps: Some(100),
                reduced_motion: Some(false),
                ..OsFidelityProbeInput::default()
            },
            "full-240hz",
        ),
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                on_ac_power: Some(true),
                thermal_temp_milli_c: Some(55_000),
                psi_some_avg10_bps: Some(0),
                reduced_motion: Some(false),
                ..OsFidelityProbeInput::default()
            },
            "unprobed",
        ),
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                gpu_adapter_name: Some("llvmpipe"),
                refresh_hz: Some(60),
                on_ac_power: Some(true),
                thermal_temp_milli_c: Some(50_000),
                psi_some_avg10_bps: Some(0),
                reduced_motion: Some(false),
                ..OsFidelityProbeInput::default()
            },
            "software",
        ),
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                ssh_connection: true,
                ..OsFidelityProbeInput::default()
            },
            "ssh",
        ),
        build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                rdp_session: true,
                ..OsFidelityProbeInput::default()
            },
            "rdp",
        ),
        probe_live_os_fidelity(0, 0),
    ];

    for report in &scenarios {
        let pod = report.snapshot;
        let r_snap = FidelityHostSnapshot {
            surface_range: TierRange::new(
                FidelityProfile::from_u8(pod.min_tier).ok_or("bad min_tier")?,
                FidelityProfile::from_u8(pod.max_tier).ok_or("bad max_tier")?,
            ),
            refresh_rate: RefreshRate::from_millihertz(pod.refresh_mhz),
            adapter_kind: match pod.adapter_kind {
                0 => FidelityAdapterKind::HardwareDiscrete,
                1 => FidelityAdapterKind::HardwareIntegrated,
                2 => FidelityAdapterKind::Software,
                _ => FidelityAdapterKind::Headless,
            },
            power_source: match pod.power_source {
                0 => FidelityPowerSource::Ac,
                1 => FidelityPowerSource::Battery,
                2 => FidelityPowerSource::LowPowerBattery,
                _ => FidelityPowerSource::Unknown,
            },
            thermal_level: match pod.thermal_level {
                0 => FidelityThermalLevel::Nominal,
                1 => FidelityThermalLevel::Fair,
                2 => FidelityThermalLevel::Serious,
                _ => FidelityThermalLevel::Critical,
            },
            remote_kind: match pod.remote_kind {
                0 => FidelityRemoteKind::Local,
                1 => FidelityRemoteKind::Rdp,
                2 => FidelityRemoteKind::Vnc,
                3 => FidelityRemoteKind::Ssh,
                _ => FidelityRemoteKind::Headless,
            },
            probe_health: if pod.probe_ok != 0 {
                FidelityProbeHealthMap::all_ok()
            } else {
                FidelityProbeHealthMap::headless_unsupported()
            },
            backdrop_mode: match pod.backdrop_mode {
                0 => FidelityBackdropMode::Auto,
                1 => FidelityBackdropMode::Opaque,
                2 => FidelityBackdropMode::ScrimOnly,
                _ => FidelityBackdropMode::Vibrancy,
            },
            theme_index: pod.theme_index,
            reduced_motion: pod.reduced_motion != 0,
            reduced_transparency: pod.reduced_transparency != 0,
            high_contrast: pod.high_contrast != 0,
            true_black_oled: pod.true_black_oled != 0,
            memory_pressure: pod.memory_pressure != 0,
            software_fallback: pod.software_fallback != 0,
        };
        let r_st = FidelityPolicyKernel::new(r_snap, 0).state();
        let s_eng = sn_core::fidelity_engine_new(pod, 0);
        let s_st = sn_core::fidelity_state(&s_eng);
        assert_eq!(
            s_st.effective,
            r_st.effective.as_u8(),
            "{}: effective",
            report.source
        );
        assert_eq!(
            s_st.clamp_mask,
            r_st.clamp_mask.bits(),
            "{}: clamp_mask",
            report.source
        );
        let (r_opaque, r_scrim) = match r_st.backdrop {
            EffectiveBackdropPresentation::OpaqueOccluded => (1u8, 10_000u16),
            EffectiveBackdropPresentation::TranslucentWithScrim { scrim_min_bps } => {
                (0u8, scrim_min_bps.value())
            }
        };
        assert_eq!(
            s_st.backdrop_opaque, r_opaque,
            "{}: backdrop_opaque",
            report.source
        );
        assert_eq!(
            s_st.scrim_min_bps, r_scrim,
            "{}: scrim_min_bps",
            report.source
        );
    }

    // VRAM headroom threshold dual-run parity (None, budget=0, healthy, 80%, <1 GiB free, 90%, <512 MiB free, usage > budget).
    let gib = 1_024 * 1_024 * 1_024u64;
    let mib = 1_024 * 1_024u64;
    let vram_cases = [
        (None, Some(4 * gib)),
        (Some(0), Some(4 * gib)),
        (Some(10 * gib), None),
        (Some(10 * gib), Some(2 * gib)),
        (Some(10 * gib), Some(8 * gib)),
        (Some(2 * gib), Some(gib + 1)),
        (Some(10 * gib), Some(9 * gib)),
        (Some(2 * gib), Some(2 * gib - 256 * mib)),
        (Some(8 * gib), Some(9 * gib)),
    ];
    let base_snap = FidelityHostSnapshot {
        surface_range: TierRange::new(FidelityProfile::Flat, FidelityProfile::Optical),
        refresh_rate: RefreshRate::from_millihertz(120_000),
        adapter_kind: FidelityAdapterKind::HardwareDiscrete,
        power_source: FidelityPowerSource::Ac,
        thermal_level: FidelityThermalLevel::Nominal,
        remote_kind: FidelityRemoteKind::Local,
        probe_health: FidelityProbeHealthMap::all_ok(),
        backdrop_mode: FidelityBackdropMode::Auto,
        theme_index: 0,
        ..FidelityHostSnapshot::default()
    };
    let r_base = FidelityPolicyKernel::new(base_snap, 0).state();
    let s_base = sn_core::fidelity_state(&sn_core::fidelity_engine_new(
        pn_ffi::wave3::SrxFidelitySnapshotPod {
            min_tier: 2,
            max_tier: 5,
            refresh_mhz: 120_000,
            adapter_kind: 0,
            power_source: 0,
            thermal_level: 0,
            remote_kind: 0,
            probe_ok: 1,
            backdrop_mode: 0,
            theme_index: 0,
            reduced_motion: 0,
            reduced_transparency: 0,
            high_contrast: 0,
            true_black_oled: 0,
            memory_pressure: 0,
            software_fallback: 0,
        },
        0,
    ));
    for (budget, usage) in vram_cases {
        let pod = pn_ffi::wave3::SrxVramHeadroomPod {
            has_budget: u8::from(budget.is_some()),
            has_usage: u8::from(usage.is_some()),
            budget_bytes: budget.unwrap_or(0),
            usage_bytes: usage.unwrap_or(0),
        };
        let r_lvl = pn_core::classify_vram_pressure(budget, usage);
        let s_lvl = sn_core::fidelity_classify_vram_pressure(pod);
        assert_eq!(
            s_lvl,
            r_lvl.as_u8(),
            "vram level mismatch for ({budget:?}, {usage:?})"
        );
        let r_out = pn_core::apply_vram_pressure_to_control_state(r_base, budget, usage);
        let s_out = sn_core::fidelity_apply_vram_to_state(s_base, pod);
        assert_eq!(s_out.effective, r_out.effective.as_u8());
        assert_eq!(s_out.clamp_mask, r_out.clamp_mask.bits());
        let (r_op, r_sc) = match r_out.backdrop {
            EffectiveBackdropPresentation::OpaqueOccluded => (1u8, 10_000u16),
            EffectiveBackdropPresentation::TranslucentWithScrim { scrim_min_bps } => {
                (0u8, scrim_min_bps.value())
            }
        };
        assert_eq!(s_out.backdrop_opaque, r_op);
        assert_eq!(s_out.scrim_min_bps, r_sc);
    }
    Ok(())
}

#[test]
fn pn_layout_text_exhaustive_unicode_and_wrap_dual_run_parity() {
    for cp in 0u32..=0x10_FFFF {
        let Some(ch) = char::from_u32(cp) else {
            continue;
        };
        assert_eq!(
            sn_layout::display_cell_width(cp),
            display_cell_width(ch),
            "display_cell_width mismatch at U+{cp:04X}"
        );
    }

    let samples = [
        "漢\u{0301}a",
        "😀\u{FE0F}b",
        "शर्भ",
        "สวัสดี",
        "ខ្មែរ",
        "a\u{00AD}b",
        "a\u{1100}b",
        "a\u{20000}b",
        "a\u{F0000}b",
        "a\u{3164}b",
        "a\u{FFA0}b",
        "a\u{0600}b",
        "a\u{06DD}b",
        "a\u{070F}b",
        "a\u{0890}b",
        "a\u{08E2}b",
        "a\u{180B}b",
        "a\u{FFF9}b",
        "a\u{1BCA0}b",
        "a\u{1D173}b",
    ];
    for sample in samples {
        let mut s_line = sn_layout::line_new();
        for &b in sample.as_bytes() {
            assert!(sn_layout::line_push_byte(&mut s_line, b));
        }
        let expected_path = match classify_line(sample) {
            LineRenderPath::MonospaceGlyphGrid => 0u32,
            LineRenderPath::ShapedComplex => 1u32,
        };
        assert_eq!(
            sn_layout::classify_line(&s_line),
            expected_path,
            "classify_line mismatch for {sample:?}"
        );
        for max_cols in [1u32, 2, 3, 4] {
            let r_spans = wrap_line_cells(sample, max_cols);
            let s_spans = sn_layout::wrap_line_cells(&s_line, max_cols);
            assert_eq!(
                s_spans.count as usize,
                r_spans.len(),
                "wrap span count mismatch for {sample:?} max_cols={max_cols}"
            );
            for (i, &(rs, re)) in r_spans.iter().enumerate() {
                assert_eq!(s_spans.starts.data[i] as usize, rs);
                assert_eq!(s_spans.ends.data[i] as usize, re);
            }
        }
    }
}

#[test]
fn pn_core_text_fold_exhaustive_bmp_and_supplementary_parity() {
    assert_eq!(sn_core::text_fold_verify(), 1);
    let mut checked = 0u32;
    for code in 0u32..=0xFFFFu32 {
        let Some(ch) = char::from_u32(code) else {
            continue;
        };
        let (r_buf, r_len) = pn_core::fold_char(ch);
        let s_out = sn_core::text_fold_scalar(code);
        assert_eq!(s_out.len, r_len, "len mismatch at U+{code:04X}");
        let expected = [
            if r_len > 0 { r_buf[0] as u32 } else { 0 },
            if r_len > 1 { r_buf[1] as u32 } else { 0 },
            if r_len > 2 { r_buf[2] as u32 } else { 0 },
        ];
        assert_eq!(
            [s_out.c0, s_out.c1, s_out.c2],
            expected,
            "scalars mismatch at U+{code:04X}"
        );
        assert_eq!(
            sn_core::text_fold_is_combining(code),
            r_len == 0,
            "combining mismatch at U+{code:04X}"
        );
        checked += 1;
    }
    assert_eq!(checked, 63_488);
    for code in [0x10000u32, 0x1F600u32, 0x10FFFFu32] {
        let Some(ch) = char::from_u32(code) else {
            panic!("invalid supplementary test scalar U+{code:X}");
        };
        let (r_buf, r_len) = pn_core::fold_char(ch);
        let s_out = sn_core::text_fold_scalar(code);
        assert_eq!(s_out.len, r_len, "len mismatch at U+{code:X}");
        assert_eq!(s_out.c0, r_buf[0] as u32, "c0 mismatch at U+{code:X}");
    }
}

#[test]
fn pn_widgets_action_list_dual_run_matches_rust_oracle() {
    use pn_core::{KeyModifiers, WidgetEvent, WidgetId, WidgetKey};
    use pn_widgets::{ActionItem, ActionList, ActionListOrientation};

    assert_eq!(sn_widgets::action_list_verify(), 1);

    let items: Vec<(&str, Option<&str>, bool)> = vec![
        ("Disabled", None, true),
        ("Café", None, false),
        ("Skip", Some("hidden"), true),
        ("Straße", None, false),
        ("Menu", Some("open ﬁle"), false),
        ("İstanbul", None, false),
        ("Alpha", Some("café note"), false),
    ];

    let rust_items: Vec<ActionItem> = items
        .iter()
        .enumerate()
        .map(|(i, &(label, detail, disabled))| {
            let mut item = ActionItem::new(i as u64, label).with_disabled(disabled);
            if let Some(d) = detail {
                item = item.with_detail(d);
            }
            item
        })
        .collect();
    let mut r_list = ActionList::new(
        WidgetId(7),
        "Actions",
        rust_items,
        ActionListOrientation::Vertical,
    );
    r_list.set_focused(true);

    let mut s_list = sn_widgets::action_list_new();
    for &(label, detail, disabled) in &items {
        let idx = sn_widgets::action_list_push_item(&mut s_list, disabled);
        assert_ne!(idx, u32::MAX);
        for &b in label.as_bytes() {
            assert!(sn_widgets::action_list_append_label_byte(
                &mut s_list,
                idx,
                b
            ));
        }
        if let Some(d) = detail {
            for &b in d.as_bytes() {
                assert!(sn_widgets::action_list_append_detail_byte(
                    &mut s_list,
                    idx,
                    b
                ));
            }
        }
    }

    assert_eq!(Some(s_list.focus_idx as usize), r_list.active_index());
    let down = WidgetEvent::Key {
        key: WidgetKey::Down,
        modifiers: KeyModifiers::default(),
        now_ms: 0,
    };
    let up = WidgetEvent::Key {
        key: WidgetKey::Up,
        modifiers: KeyModifiers::default(),
        now_ms: 0,
    };
    for _ in 0..8 {
        let _ = r_list.handle_event(&down);
        let s_idx = sn_widgets::action_list_move_next(&mut s_list);
        assert_eq!(Some(s_idx as usize), r_list.active_index());
    }
    for _ in 0..8 {
        let _ = r_list.handle_event(&up);
        let s_idx = sn_widgets::action_list_move_prev(&mut s_list);
        assert_eq!(Some(s_idx as usize), r_list.active_index());
    }

    let queries = [
        "", "\u{0301}", "cafe", "CAFE", "straße", "STRASSE", "file", "istanbul", "note", "alpha",
        "hidden", "nomatch",
    ];
    let mut r_out = Vec::new();
    for q in queries {
        let q_bytes = q.as_bytes();
        assert!(q_bytes.len() <= 16);
        let mut s_q = SrxArrU8_16 { data: [0; 16] };
        s_q.data[..q_bytes.len()].copy_from_slice(q_bytes);
        r_list.matching_indices(q, &mut r_out);
        let s_out = sn_widgets::action_list_filter(&s_list, s_q, q_bytes.len() as u32);
        let s_indices: Vec<usize> = s_out.indices.data[..s_out.count as usize]
            .iter()
            .map(|&i| i as usize)
            .collect();
        assert_eq!(s_indices, r_out, "filter parity mismatch for query {q:?}");
    }
}

#[test]
fn pn_core_a11y_guard_exhaustive_dual_run_parity() {
    use pn_core::{A11yCoalescer, LocalEditGuard};
    use pn_ffi::wave3::SrxLocalEditGuardPod;

    assert_eq!(sn_core::a11y_guard_verify(), 1);
    let mut checked = 0usize;
    for flags in 0u8..32u8 {
        let is_focused = (flags & 1) != 0;
        let is_enabled = (flags & 2) != 0;
        let is_readonly = (flags & 4) != 0;
        let safety_modal_active = (flags & 8) != 0;
        let ime_preedit_active = (flags & 16) != 0;
        for rev_match in [false, true] {
            let (expected_rev, current_rev) = if rev_match { (7, 7) } else { (6, 7) };
            for gen_match in [false, true] {
                let (expected_gen, current_gen) = if gen_match { (2, 2) } else { (1, 2) };
                for utf8_bytes in [0usize, 1, 1_023, 1_024, 4_096] {
                    let r_guard = LocalEditGuard {
                        expected_rev,
                        current_rev,
                        expected_gen,
                        current_gen,
                        is_focused,
                        is_enabled,
                        is_readonly,
                        safety_modal_active,
                        ime_preedit_active,
                        utf8_bytes,
                    };
                    let s_guard = SrxLocalEditGuardPod {
                        expected_rev,
                        current_rev,
                        expected_gen,
                        current_gen,
                        utf8_bytes: utf8_bytes as u32,
                        is_focused: u8::from(is_focused),
                        is_enabled: u8::from(is_enabled),
                        is_readonly: u8::from(is_readonly),
                        safety_modal_active: u8::from(safety_modal_active),
                        ime_preedit_active: u8::from(ime_preedit_active),
                    };
                    assert_eq!(
                        sn_core::validate_local_edit(&s_guard),
                        A11yCoalescer::validate_local_edit(r_guard),
                        "validate_local_edit mismatch flags={flags} rev={rev_match} gen={gen_match} len={utf8_bytes}"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 640);
}

#[test]
fn pn_widgets_focus_modality_exhaustive_dual_run_parity() {
    use pn_widgets::{FocusModality, focus_ring_visible};

    assert_eq!(sn_widgets::focus_verify(), 1);
    let profiles = [
        (SurfaceProfile::Desktop, 0u8),
        (SurfaceProfile::WebCanvas, 1u8),
        (SurfaceProfile::WebAria, 2u8),
        (SurfaceProfile::MobileTablet, 3u8),
        (SurfaceProfile::Tv10Foot, 4u8),
        (SurfaceProfile::Sbc512MiB, 5u8),
    ];
    let modalities = [
        (FocusModality::Pointer, 0u8),
        (FocusModality::Keyboard, 1u8),
        (FocusModality::Programmatic, 2u8),
    ];
    let triggers = [
        (None, 255u8),
        (Some(FocusModality::Pointer), 0u8),
        (Some(FocusModality::Keyboard), 1u8),
        (Some(FocusModality::Programmatic), 2u8),
    ];
    let mut checked = 0usize;
    for (profile, p_code) in profiles {
        for theme in ALL_THEMES {
            let hc = theme.is_high_contrast();
            for (modality, m_code) in modalities {
                for is_editable in [false, true] {
                    for (trigger, t_code) in triggers {
                        assert_eq!(
                            sn_widgets::focus_ring_visible(p_code, hc, m_code, is_editable, t_code),
                            focus_ring_visible(profile, theme, modality, is_editable, trigger),
                            "focus_ring_visible mismatch profile={profile:?} theme={theme:?} modality={modality:?} editable={is_editable} trigger={trigger:?}"
                        );
                        checked += 1;
                    }
                }
            }
        }
    }
    assert_eq!(checked, 3_456);
}

#[test]
fn pn_diff_fg_iou_dual_run_matches_rust_oracle() -> Result<(), Box<dyn std::error::Error>> {
    use pn_diff::diff_surfaces_with_bg;

    assert_eq!(sn_diff::fg_iou_verify(), 1);
    let bg = 0xFF10_2030u32;
    let hdr = 0xFF20_3040u32;
    let fg = 0xFFFF_D166u32;
    let near_bg = 0xFF12_2030u32; // delta = 2 from bg

    let run_case = |left: &RgbaSurface,
                    right: &RgbaSurface,
                    max_delta: u8,
                    max_ratio_ppm: u32,
                    min_iou_ppm: u32|
     -> Result<pn_diff::PixelDiffReport, Box<dyn std::error::Error>> {
        let cfg = PixelDiffConfig {
            max_channel_delta: max_delta,
            max_diff_ratio_ppm: max_ratio_ppm,
        };
        let r_rep = diff_surfaces_with_bg(left, right, cfg, bg)?;
        let mut s_acc = sn_diff::fg_iou_init(bg, max_delta);
        for (lp, rp) in left
            .pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .zip(right.pixels().as_chunks::<4>().0.iter())
        {
            sn_diff::fg_iou_step(
                &mut s_acc, lp[0], lp[1], lp[2], lp[3], rp[0], rp[1], rp[2], rp[3],
            );
        }
        let s_rep = sn_diff::fg_iou_finish(&s_acc);
        assert_eq!(s_rep.fg_left_pixels, r_rep.fg_left_pixels);
        assert_eq!(s_rep.fg_right_pixels, r_rep.fg_right_pixels);
        assert_eq!(s_rep.fg_iou_ppm, r_rep.fg_iou_ppm);
        assert_eq!(
            sn_diff::fg_iou_passed(&s_rep, min_iou_ppm),
            r_rep.passed_with_min_fg_iou(min_iou_ppm)
        );
        Ok(r_rep)
    };

    // Case 1: Identical frames with header bar at (0, 0).
    let mut with_hdr = RgbaSurface::new(16, 16)?;
    with_hdr.clear(bg);
    with_hdr.fill_rect_opaque(Rect::new(0, 0, 16, 2), hdr);
    with_hdr.fill_rect_opaque(Rect::new(4, 4, 4, 4), fg);
    let rep_id = run_case(&with_hdr, &with_hdr, 0, 0, 1_000_000)?;
    assert_eq!(rep_id.fg_iou_ppm, 1_000_000);

    // Case 2: Both blank.
    let mut blank = RgbaSurface::new(16, 16)?;
    blank.clear(bg);
    let rep_both = run_case(&blank, &blank, 0, 0, 1_000_000)?;
    assert_eq!(rep_both.fg_left_pixels, 0);
    assert_eq!(rep_both.fg_right_pixels, 0);
    assert_eq!(rep_both.fg_iou_ppm, 1_000_000);

    // Case 3: Blank vs foreground.
    let rep_blank = run_case(&with_hdr, &blank, 0, 1_000_000, 1)?;
    assert_eq!(rep_blank.fg_right_pixels, 0);
    assert_eq!(rep_blank.fg_iou_ppm, 0);

    // Case 4: Sparse shifted foreground (pixel diff passes, IoU == 0).
    let mut left_s = RgbaSurface::new(16, 16)?;
    left_s.clear(bg);
    left_s.fill_rect_opaque(Rect::new(2, 2, 2, 2), fg);
    let mut right_s = RgbaSurface::new(16, 16)?;
    right_s.clear(bg);
    right_s.fill_rect_opaque(Rect::new(10, 10, 2, 2), fg);
    let rep_shift = run_case(&left_s, &right_s, 0, 50_000, 1)?;
    assert!(rep_shift.passed);
    assert_eq!(rep_shift.fg_iou_ppm, 0);

    // Case 5: 1/3 overlap (333_333 ppm).
    let mut left_p = RgbaSurface::new(4, 1)?;
    left_p.clear(bg);
    left_p.fill_rect_opaque(Rect::new(0, 0, 2, 1), fg);
    let mut right_p = RgbaSurface::new(4, 1)?;
    right_p.clear(bg);
    right_p.fill_rect_opaque(Rect::new(1, 0, 2, 1), fg);
    let rep_part = run_case(&left_p, &right_p, 0, 1_000_000, 333_333)?;
    assert_eq!(rep_part.fg_iou_ppm, 333_333);

    // Case 6: Non-zero max_channel_delta tolerance (delta = 2 ignored).
    let mut noisy = RgbaSurface::new(4, 4)?;
    noisy.clear(near_bg);
    noisy.fill_rect_opaque(Rect::new(1, 1, 2, 2), fg);
    let mut clean = RgbaSurface::new(4, 4)?;
    clean.clear(bg);
    clean.fill_rect_opaque(Rect::new(1, 1, 2, 2), fg);
    let rep_tol = run_case(&noisy, &clean, 2, 0, 1_000_000)?;
    assert_eq!(rep_tol.fg_left_pixels, 4);
    assert_eq!(rep_tol.fg_right_pixels, 4);
    assert_eq!(rep_tol.fg_iou_ppm, 1_000_000);
    Ok(())
}
