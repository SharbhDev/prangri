// Test cases, included so that test names do not change.

#[test]
fn macos_text_input_client_mirrors_adr_0006_spike() -> Result<(), Box<dyn std::error::Error>> {
    let mut mac = MacOsTextInputClient::new(true);
    mac.set_marked_text(
        "にほんご",
        NsRange {
            location: 4,
            length: 0,
        },
    )?;
    assert!(mac.has_marked_text());
    assert_eq!(
        mac.marked_range(),
        Some(NsRange {
            location: 0,
            length: 4,
        })
    );
    assert_eq!(mac.buffer_rev(), 0);

    // Split surrogate in marked text fails closed without mutating existing marked text.
    assert_eq!(
        mac.set_marked_text(
            "A🚀",
            NsRange {
                location: 2,
                length: 0,
            },
        ),
        Err(OsLeafError::SplitSurrogate(2))
    );
    assert_eq!(mac.preedit(), "にほんご");

    // Vim Normal mode rejects marked and inserted text.
    mac.set_ime_enabled(false);
    assert!(!mac.has_marked_text());
    mac.set_marked_text(
        "あ",
        NsRange {
            location: 1,
            length: 0,
        },
    )?;
    assert!(!mac.has_marked_text());
    assert!(!mac.insert_text("blocked"));
    assert_eq!(mac.buffer_rev(), 0);

    // Re-enable and commit CJK + emoji.
    mac.set_ime_enabled(true);
    assert!(mac.insert_text("日本語"));
    assert_eq!(mac.buffer_rev(), 1);
    assert_eq!(mac.committed().len(), 9);
    assert!(mac.insert_text("🚀"));
    assert_eq!(mac.buffer_rev(), 2);
    assert_eq!(mac.selected_range().location, 5);

    // Surrogate-guarded geometry and attributed substring lookup.
    assert_eq!(
        mac.first_rect_for_character_range(
            NsRange {
                location: 4,
                length: 1,
            },
            8,
            16,
        ),
        OsCaretRect::empty()
    );
    let good = mac.first_rect_for_character_range(
        NsRange {
            location: 0,
            length: 1,
        },
        8,
        16,
    );
    assert!(good.w > 0 && good.h > 0);
    assert_eq!(
        mac.attributed_substring_for_proposed_range(NsRange {
            location: 0,
            length: 3,
        }),
        Some("日本語")
    );
    assert_eq!(
        mac.attributed_substring_for_proposed_range(NsRange {
            location: 4,
            length: 1,
        }),
        None
    );

    // Event dispatch covers all variants.
    assert!(!mac.apply_event(&MacOsTextInputEvent::SetMarkedText {
        text: "あ".to_owned(),
        selected_range: NsRange {
            location: 1,
            length: 0,
        },
    })?);
    assert!(!mac.apply_event(&MacOsTextInputEvent::UnmarkText)?);
    assert!(!mac.has_marked_text());
    assert!(mac.apply_event(&MacOsTextInputEvent::InsertText {
        text: "!".to_owned(),
    })?);
    assert!(!mac.apply_event(&MacOsTextInputEvent::SetImeEnabled(false))?);
    assert!(!mac.is_ime_enabled());
    Ok(())
}

#[test]
fn os_leaf_bridge_enforces_three_os_parity_across_macos_wayland_and_windows()
-> Result<(), Box<dyn std::error::Error>> {
    let mut mac_bridge = OsLeafBridge::new(MacOsTextInputClient::new(true), 11, "editor", 1.0);
    let mut wl_bridge =
        OsLeafBridge::new(WaylandTi3ClientSession::new(7, true, 1)?, 11, "editor", 1.0);
    let mut win_bridge = OsLeafBridge::new(WindowsTsfComposition::new(true), 11, "editor", 1.0);

    // Identical CJK preedit ("にほん").
    mac_bridge.leaf_mut().set_marked_text(
        "にほん",
        NsRange {
            location: 3,
            length: 0,
        },
    )?;
    let mut pre_payload = encode_wl_str("にほん".as_bytes(), true);
    pre_payload.extend_from_slice(&0i32.to_le_bytes());
    pre_payload.extend_from_slice(&9i32.to_le_bytes());
    wl_bridge
        .leaf_mut()
        .ingest_wire_bytes(&encode_wl_frame(2, &pre_payload))?;
    wl_bridge
        .leaf_mut()
        .ingest_wire_bytes(&encode_wl_frame(5, &2u32.to_le_bytes()))?;
    let pre_u16: Vec<u16> = "にほん".encode_utf16().collect();
    assert!(win_bridge.leaf_mut().start_composition());
    win_bridge
        .leaf_mut()
        .update_composition_utf16(&pre_u16, pre_u16.len())?;

    assert_eq!(mac_bridge.leaf().preedit(), "にほん");
    assert_eq!(wl_bridge.leaf().preedit(), "にほん");
    assert_eq!(win_bridge.leaf().preedit(), "にほん");
    assert_eq!(mac_bridge.caret_rect(8, 16), wl_bridge.caret_rect(8, 16));
    assert_eq!(wl_bridge.caret_rect(8, 16), win_bridge.caret_rect(8, 16));

    // Vim Normal mode disable and re-enable invariant across all three backends.
    assert_vim_normal_invariant(mac_bridge.leaf_mut());
    assert_vim_normal_invariant(wl_bridge.leaf_mut());
    assert_vim_normal_invariant(win_bridge.leaf_mut());

    // Commit identical text ("A🚀日") across all three backends.
    assert!(mac_bridge.leaf_mut().insert_text("A🚀日"));
    wl_bridge.leaf_mut().ingest_wire_bytes(&encode_wl_frame(
        3,
        &encode_wl_str("A🚀日".as_bytes(), true),
    ))?;
    wl_bridge
        .leaf_mut()
        .ingest_wire_bytes(&encode_wl_frame(5, &3u32.to_le_bytes()))?;
    let commit_u16: Vec<u16> = "A🚀日".encode_utf16().collect();
    assert!(win_bridge.leaf_mut().start_composition());
    win_bridge
        .leaf_mut()
        .update_composition_utf16(&commit_u16, commit_u16.len())?;
    assert!(win_bridge.leaf_mut().commit_composition());

    assert_eq!(mac_bridge.leaf().committed(), "A🚀日");
    assert_eq!(wl_bridge.leaf().committed(), "A🚀日");
    assert_eq!(win_bridge.leaf().committed(), "A🚀日");
    assert_eq!(mac_bridge.leaf().preedit(), "");
    assert_eq!(wl_bridge.leaf().preedit(), "");
    assert_eq!(win_bridge.leaf().preedit(), "");
    assert_eq!(mac_bridge.leaf().buffer_rev(), 1);
    assert_eq!(wl_bridge.leaf().buffer_rev(), 1);
    assert_eq!(win_bridge.leaf().buffer_rev(), 1);
    assert_eq!(mac_bridge.caret_rect(8, 16), wl_bridge.caret_rect(8, 16));
    assert_eq!(wl_bridge.caret_rect(8, 16), win_bridge.caret_rect(8, 16));

    // 1x-DPI policy and AccessKit throttle parity across all three bridges.
    assert!(!mac_bridge.should_smooth_fonts());
    assert!(!wl_bridge.should_smooth_fonts());
    assert!(!win_bridge.should_smooth_fonts());
    assert_eq!(mac_bridge.snap_baseline(12.6), 13);
    assert_eq!(wl_bridge.snap_baseline(f32::NAN), 0);

    let m0 = mac_bridge.emit_a11y_snapshot(0, true);
    let w0 = wl_bridge.emit_a11y_snapshot(0, true);
    let t0 = win_bridge.emit_a11y_snapshot(0, true);
    assert_eq!(m0, w0);
    assert_eq!(w0, t0);
    assert!(m0.is_some());

    let m10 = mac_bridge.emit_a11y_snapshot(10, false);
    assert_eq!(m10, wl_bridge.emit_a11y_snapshot(10, false));
    assert_eq!(m10, win_bridge.emit_a11y_snapshot(10, false));
    assert!(m10.is_some());

    assert_eq!(mac_bridge.emit_a11y_snapshot(20, false), None);
    assert_eq!(wl_bridge.emit_a11y_snapshot(20, false), None);
    assert_eq!(win_bridge.emit_a11y_snapshot(20, false), None);

    let m77 = mac_bridge.emit_a11y_snapshot(77, false);
    assert_eq!(m77, wl_bridge.emit_a11y_snapshot(77, false));
    assert_eq!(m77, win_bridge.emit_a11y_snapshot(77, false));
    assert_eq!(m77.as_ref().map(|s| s.commit_seq), Some(3));
    Ok(())
}

fn pod_to_host_snapshot(
    pod: &pn_ffi::wave3::SrxFidelitySnapshotPod,
) -> Result<pn_core::FidelityHostSnapshot, &'static str> {
    use pn_core::{
        FidelityAdapterKind, FidelityBackdropMode, FidelityHostSnapshot, FidelityPowerSource,
        FidelityProbeHealthMap, FidelityProfile, FidelityRemoteKind, FidelityThermalLevel,
        RefreshRate, TierRange,
    };

    let min_tier = FidelityProfile::from_u8(pod.min_tier).ok_or("bad min_tier")?;
    let max_tier = FidelityProfile::from_u8(pod.max_tier).ok_or("bad max_tier")?;
    let adapter_kind = match pod.adapter_kind {
        0 => FidelityAdapterKind::HardwareDiscrete,
        1 => FidelityAdapterKind::HardwareIntegrated,
        2 => FidelityAdapterKind::Software,
        3 => FidelityAdapterKind::Headless,
        _ => return Err("bad adapter_kind"),
    };
    let power_source = match pod.power_source {
        0 => FidelityPowerSource::Ac,
        1 => FidelityPowerSource::Battery,
        2 => FidelityPowerSource::LowPowerBattery,
        _ => FidelityPowerSource::Unknown,
    };
    let thermal_level = match pod.thermal_level {
        0 => FidelityThermalLevel::Nominal,
        1 => FidelityThermalLevel::Fair,
        2 => FidelityThermalLevel::Serious,
        _ => FidelityThermalLevel::Critical,
    };
    let remote_kind = match pod.remote_kind {
        0 => FidelityRemoteKind::Local,
        1 => FidelityRemoteKind::Rdp,
        2 => FidelityRemoteKind::Vnc,
        3 => FidelityRemoteKind::Ssh,
        _ => FidelityRemoteKind::Headless,
    };
    let backdrop_mode = match pod.backdrop_mode {
        0 => FidelityBackdropMode::Auto,
        1 => FidelityBackdropMode::Opaque,
        2 => FidelityBackdropMode::ScrimOnly,
        _ => FidelityBackdropMode::Vibrancy,
    };

    Ok(FidelityHostSnapshot {
        surface_range: TierRange::new(min_tier, max_tier),
        refresh_rate: RefreshRate::from_millihertz(pod.refresh_mhz),
        adapter_kind,
        power_source,
        thermal_level,
        remote_kind,
        probe_health: if pod.probe_ok != 0 {
            FidelityProbeHealthMap::all_ok()
        } else {
            FidelityProbeHealthMap::headless_unsupported()
        },
        backdrop_mode,
        theme_index: pod.theme_index,
        reduced_motion: pod.reduced_motion != 0,
        reduced_transparency: pod.reduced_transparency != 0,
        high_contrast: pod.high_contrast != 0,
        true_black_oled: pod.true_black_oled != 0,
        memory_pressure: pod.memory_pressure != 0,
        software_fallback: pod.software_fallback != 0,
    })
}

#[test]
fn os_fidelity_parsers_and_software_denylist_cover_valid_and_invalid_inputs() {
    use pn_ffi::os_leaf::{
        is_software_or_vdd_adapter, parse_linux_drm_mode_hz, parse_linux_psi_some_avg10_bps,
        parse_linux_thermal_milli_c, parse_macos_bool_default, parse_macos_pmset_power,
        parse_macos_pmset_thermal,
    };

    for bad in [
        "llvmpipe (LLVM 18.1.8)",
        "Mesa Lavapipe",
        "lvp",
        "softpipe",
        "Google SwiftShader",
        "Microsoft Basic Render Driver",
        "WARP",
        "Parsec Virtual Display",
        "IddSampleDriver",
    ] {
        assert!(
            is_software_or_vdd_adapter(bad),
            "expected denylist hit for {bad}"
        );
    }
    assert!(!is_software_or_vdd_adapter("Apple M3 Max"));
    assert!(!is_software_or_vdd_adapter("AMD Radeon RX 7900 XTX"));

    assert_eq!(
        parse_linux_psi_some_avg10_bps("some avg10=25.50 avg60=10.00 avg300=1.00 total=9\n"),
        Some(2_550)
    );
    assert_eq!(
        parse_linux_psi_some_avg10_bps("some avg10=120.99 avg60=0.00\n"),
        Some(10_000)
    );
    assert_eq!(
        parse_linux_psi_some_avg10_bps("some avg10=7.5 avg60=0.00\n"),
        Some(750)
    );
    assert_eq!(parse_linux_psi_some_avg10_bps("full avg10=5.00\n"), None);
    assert_eq!(parse_linux_psi_some_avg10_bps("some avg10=abc\n"), None);

    assert_eq!(parse_linux_thermal_milli_c("72500\n"), Some(72_500));
    assert_eq!(parse_linux_thermal_milli_c("-10000"), Some(-10_000));
    assert_eq!(parse_linux_thermal_milli_c("250000"), None);
    assert_eq!(parse_linux_thermal_milli_c("nan"), None);

    assert_eq!(
        parse_linux_drm_mode_hz("1920x1080p60\n2560x1440p144\n3840x2160@240\n"),
        Some(240)
    );
    assert_eq!(parse_linux_drm_mode_hz("1920x1080\nbad-mode\n"), None);
    assert_eq!(parse_linux_drm_mode_hz("3840x2160@9999\n"), None);

    assert_eq!(
        parse_macos_pmset_power("Now drawing from 'AC Power'\n"),
        Some(true)
    );
    assert_eq!(
        parse_macos_pmset_power("Now drawing from 'Battery Power'\n"),
        Some(false)
    );
    assert_eq!(parse_macos_pmset_power("Unknown state"), None);

    assert_eq!(
        parse_macos_pmset_thermal("CPU_Speed_Limit = 100\n"),
        Some(0)
    );
    assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 80\n"), Some(1));
    assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 60\n"), Some(2));
    assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 35\n"), Some(3));
    assert_eq!(parse_macos_pmset_thermal("no limit reported"), None);

    assert_eq!(parse_macos_bool_default("1\n"), Some(true));
    assert_eq!(parse_macos_bool_default("YES"), Some(true));
    assert_eq!(parse_macos_bool_default("0\n"), Some(false));
    assert_eq!(parse_macos_bool_default("no"), Some(false));
    assert_eq!(parse_macos_bool_default("maybe"), None);
}

#[test]
fn os_fidelity_reports_feed_pn_core_kernel_and_fail_closed()
-> Result<(), Box<dyn std::error::Error>> {
    use pn_core::{
        EffectiveBackdropPresentation, FidelityClampMask, FidelityPolicyKernel, FidelityProfile,
    };
    use pn_ffi::os_leaf::{
        OsFidelityProbeInput, OsProbeHealth, build_os_fidelity_probe_report, probe_live_os_fidelity,
    };

    // 1. All-live 240 Hz discrete AC desktop -> F5 Optical, opaque Auto backdrop.
    let full_report = build_os_fidelity_probe_report(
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
        "test-full-240hz",
    );
    assert_eq!(full_report.snapshot.probe_ok, 1);
    assert!(full_report.health.is_all_live());
    let full_kernel = FidelityPolicyKernel::new(pod_to_host_snapshot(&full_report.snapshot)?, 0);
    assert_eq!(full_kernel.state().effective, FidelityProfile::Optical);
    assert_eq!(
        full_kernel.state().backdrop,
        EffectiveBackdropPresentation::OpaqueOccluded
    );

    // 2. Missing GPU or display probe -> probe_ok == 0 -> fail closed <= Balanced (F3).
    let unprobed = build_os_fidelity_probe_report(
        &OsFidelityProbeInput {
            on_ac_power: Some(true),
            thermal_temp_milli_c: Some(55_000),
            psi_some_avg10_bps: Some(0),
            reduced_motion: Some(false),
            ..OsFidelityProbeInput::default()
        },
        "test-unprobed",
    );
    assert_eq!(unprobed.snapshot.probe_ok, 0);
    assert_eq!(unprobed.health.gpu, OsProbeHealth::Unsupported);
    assert_eq!(unprobed.health.display, OsProbeHealth::Unsupported);
    let unprobed_kernel = FidelityPolicyKernel::new(pod_to_host_snapshot(&unprobed.snapshot)?, 0);
    assert!((unprobed_kernel.state().effective as u8) <= (FidelityProfile::Balanced as u8));
    assert!(
        unprobed_kernel
            .state()
            .clamp_mask
            .contains(FidelityClampMask::PROBE_UNSUPPORTED)
    );

    // 3. Software adapter -> adapter_kind 2, software_fallback 1, SOFTWARE_BACKEND clamp.
    for sw_name in ["llvmpipe", "Microsoft Basic Render Driver"] {
        let sw = build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                gpu_adapter_name: Some(sw_name),
                refresh_hz: Some(60),
                on_ac_power: Some(true),
                thermal_temp_milli_c: Some(50_000),
                psi_some_avg10_bps: Some(0),
                reduced_motion: Some(false),
                ..OsFidelityProbeInput::default()
            },
            "test-sw",
        );
        assert_eq!(sw.snapshot.adapter_kind, 2);
        assert_eq!(sw.snapshot.software_fallback, 1);
        let sw_kernel = FidelityPolicyKernel::new(pod_to_host_snapshot(&sw.snapshot)?, 0);
        assert!((sw_kernel.state().effective as u8) <= (FidelityProfile::Solid as u8));
        assert!(
            sw_kernel
                .state()
                .clamp_mask
                .contains(FidelityClampMask::SOFTWARE_BACKEND)
        );
    }

    // 4. SSH / TERM=dumb -> remote_kind 3, F0 Plain.
    let ssh = build_os_fidelity_probe_report(
        &OsFidelityProbeInput {
            ssh_connection: true,
            ..OsFidelityProbeInput::default()
        },
        "test-ssh",
    );
    assert_eq!(ssh.snapshot.remote_kind, 3);
    let ssh_kernel = FidelityPolicyKernel::new(pod_to_host_snapshot(&ssh.snapshot)?, 0);
    assert_eq!(ssh_kernel.state().effective, FidelityProfile::Plain);

    // 5. RDP and VNC -> remote_kind 1/2, F2 Flat.
    for (rdp, vnc, expected_remote) in [(true, false, 1u8), (false, true, 2u8)] {
        let rem = build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                rdp_session: rdp,
                vnc_session: vnc,
                ..OsFidelityProbeInput::default()
            },
            "test-remote",
        );
        assert_eq!(rem.snapshot.remote_kind, expected_remote);
        let rem_kernel = FidelityPolicyKernel::new(pod_to_host_snapshot(&rem.snapshot)?, 0);
        assert_eq!(rem_kernel.state().effective, FidelityProfile::Flat);
    }

    // 6. JSON escaping and schema fields.
    let json = full_report.to_json();
    for needle in [
        "\"source\":\"test-full-240hz\"",
        "\"min_tier\":2",
        "\"max_tier\":5",
        "\"refresh_mhz\":240000",
        "\"probe_ok\":1",
        "\"health\":{\"display\":\"live\",\"gpu\":\"live\",\"memory\":\"live\",\"power\":\"live\",\"thermal\":\"live\",\"remote\":\"live\",\"accessibility\":\"live\"}",
    ] {
        assert!(json.contains(needle), "missing {needle} in {json}");
    }
    assert!(!json.chars().any(char::is_control));

    // Live host probe runs cleanly without panicking and feeds FidelityPolicyKernel.
    let live = probe_live_os_fidelity(0, 0);
    let live_json = live.to_json();
    assert!(live_json.contains("\"health\":{"));
    assert!(!live_json.chars().any(char::is_control));
    let live_kernel = FidelityPolicyKernel::new(pod_to_host_snapshot(&live.snapshot)?, 0);
    assert!((live_kernel.state().effective as u8) <= (FidelityProfile::Optical as u8));
    Ok(())
}

#[test]
fn os_leaf_hardening_guards_wire_ids_enums_bounds_and_clock_regression() {
    // 1. Wayland decoder rejects object_id == 0.
    let mut zero_id_frame = Vec::with_capacity(12);
    zero_id_frame.extend_from_slice(&0u32.to_le_bytes());
    zero_id_frame.extend_from_slice(&(((12u32) << 16) | 5u32).to_le_bytes());
    zero_id_frame.extend_from_slice(&1u32.to_le_bytes());
    assert_eq!(
        decode_wayland_ti3_frame(&zero_id_frame),
        Err(OsLeafError::InvalidObjectId)
    );

    // 2. Wayland SetContentType enforces hint bitmask and purpose bounds.
    assert!(
        encode_wayland_ti3_request(
            1,
            &WaylandTi3WireRequest::SetContentType {
                hint: 0x03FF,
                purpose: 13,
            },
        )
        .is_ok()
    );
    assert_eq!(
        encode_wayland_ti3_request(
            1,
            &WaylandTi3WireRequest::SetContentType {
                hint: 0x0400,
                purpose: 0,
            },
        ),
        Err(OsLeafError::InvalidEnumValue(0x0400))
    );
    assert_eq!(
        encode_wayland_ti3_request(
            1,
            &WaylandTi3WireRequest::SetContentType {
                hint: 0,
                purpose: 14,
            },
        ),
        Err(OsLeafError::InvalidEnumValue(14))
    );

    // 3. Socket path rejects root-only XDG_RUNTIME_DIR and BiDi/invisible chars.
    assert_eq!(
        resolve_wayland_socket_path(Some("/"), Some("wayland-0")),
        Err(OsLeafError::InvalidSocketPath)
    );
    assert_eq!(
        resolve_wayland_socket_path(Some("///"), Some("wayland-0")),
        Err(OsLeafError::InvalidSocketPath)
    );
    for bad_disp in ["wl\u{202E}0", "wl\u{200B}0", "wl\u{E0041}0"] {
        assert_eq!(
            resolve_wayland_socket_path(Some("/run/user/1000"), Some(bad_disp)),
            Err(OsLeafError::InvalidSocketPath)
        );
    }

    // 4. Windows TSF and macOS IME bound composition strings fail-closed.
    let mut tsf = WindowsTsfComposition::new(true);
    let _ = tsf.update_composition_utf16(&[u16::from(b'a')], 1);
    let oversized_u16 = vec![u16::from(b'x'); MAX_WIRE_STRING_BYTES + 1];
    assert_eq!(
        tsf.update_composition_utf16(&oversized_u16, 0),
        Err(OsLeafError::StringTooLong(MAX_WIRE_STRING_BYTES + 1))
    );
    assert_eq!(tsf.preedit(), "a");

    let mut mac = MacOsTextInputClient::new(true);
    assert!(
        mac.set_marked_text(
            "ok",
            NsRange {
                location: 2,
                length: 0,
            },
        )
        .is_ok()
    );
    let oversized_utf8 = "x".repeat(MAX_WIRE_STRING_BYTES + 1);
    assert_eq!(
        mac.set_marked_text(
            oversized_utf8,
            NsRange {
                location: 0,
                length: 0,
            },
        ),
        Err(OsLeafError::StringTooLong(MAX_WIRE_STRING_BYTES + 1))
    );
    assert_eq!(mac.preedit(), "ok");

    // 5. snap_baseline_1x handles non-finite and extreme finite floats safely.
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(f32::NAN), 0);
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(f32::INFINITY), 0);
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(f32::NEG_INFINITY), 0);
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(1e20), i32::MAX);
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(-1e20), i32::MIN);

    // 6. EditableA11yThrottle sanitizes/caps labels, fails closed when empty, and re-anchors clock.
    let mut empty_after_strip = EditableA11yThrottle::new(1, "\x1b\u{202E}\u{E0041}");
    assert!(!empty_after_strip.push_interactive_input(0));

    let long_label = "é".repeat(MAX_A11Y_LABEL_BYTES);
    let mut throttle = EditableA11yThrottle::new(7, format!("ed\x1b\u{202E}\n{long_label}"));
    let s0 = throttle.build_snapshot(1_000, false, "ok", 2, false);
    assert!(s0.as_ref().is_some_and(|s| {
        s.label.starts_with("ed ")
            && !s.label.contains('\x1b')
            && !s.label.contains('\u{202E}')
            && s.label.len() <= MAX_A11Y_LABEL_BYTES
    }));
    // Backward clock jump must re-anchor rather than stalling forever.
    assert!(throttle.push_stream_update(100));
    assert!(!throttle.push_stream_update(120));
    assert!(throttle.push_stream_update(100 + MIN_STREAM_INTERVAL_MS));
}

#[test]
fn os_fidelity_vram_pod_layout_and_parsers_contract() {
    use core::mem::{offset_of, size_of};
    use pn_ffi::os_leaf::{
        OsFidelityProbeInput, OsProbeHealth, build_os_fidelity_probe_report, parse_linux_sysfs_u64,
        parse_macos_ioreg_vram,
    };
    use pn_ffi::wave3::SrxVramHeadroomPod;

    assert_eq!(size_of::<SrxVramHeadroomPod>(), 24);
    assert_eq!(offset_of!(SrxVramHeadroomPod, has_budget), 0);
    assert_eq!(offset_of!(SrxVramHeadroomPod, has_usage), 1);
    assert_eq!(offset_of!(SrxVramHeadroomPod, budget_bytes), 8);
    assert_eq!(offset_of!(SrxVramHeadroomPod, usage_bytes), 16);

    assert_eq!(parse_linux_sysfs_u64("8589934592\n"), Some(8_589_934_592));
    assert_eq!(parse_linux_sysfs_u64("bad"), None);

    let ioreg = r#""PerformanceStatistics" = {"In use system memory (driver)"=0,"In use system memory"=4096}"#;
    assert_eq!(
        parse_macos_ioreg_vram(ioreg, Some(16_384)),
        Some((12_288, 4_096))
    );

    let r = build_os_fidelity_probe_report(
        &OsFidelityProbeInput {
            vram_budget_bytes: Some(12_288),
            vram_usage_bytes: Some(4_096),
            ..OsFidelityProbeInput::default()
        },
        "contract-vram",
    );
    assert_eq!(r.vram_health, OsProbeHealth::Live);
    assert_eq!(r.vram_pressure_level, 2); // < 512 MiB free triggers Critical
}
