//! Contract tests for `crates/pn-ffi --features desktop-host` (`ADR-0013`, `e-pn11`).

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use accesskit::{NodeId, Role};
use pn_core::{A11yRole, DisplayListError, DisplayOp, Rect, RenderBand, SrxDisplayList};
use pn_ffi::desktop_host::{
    DesktopHost, MAX_A11Y_LABEL_BYTES, MAX_A11Y_NODES, MAX_SHAPED_CACHE_ENTRIES,
    MAX_SHAPED_RUN_BYTES, ROOT_NODE_ID, map_a11y_role,
};
use pn_ffi::os_leaf::{Dpi1xGridHint, MIN_1X_STEM_PEAK};
use pn_ffi::rollback::{GuiBackend, RuntimeBackend, record_backend_provenance};
use pn_platform::{
    ClipboardPayload, HostCapabilities, QuarantineError, RecoveryOutcome, UiStateRecord,
    UiStateStore,
};

#[test]
fn cuj2_flap_breaker_and_sealed_band2_reject_cached_vector_tile() {
    let Ok(mut host) = DesktopHost::new(64, 64, 0xFF00_0000, "cuj2-test") else {
        panic!("host init failed");
    };
    let mut list = SrxDisplayList::new();
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(0, 0, 64, 64),
                color_argb: 0xFF20_3040,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_ok()
    );
    list.begin_sealed_safety();
    assert_eq!(
        list.push(
            RenderBand::Overlay,
            DisplayOp::CachedVectorTile {
                rect: Rect::new(4, 4, 16, 16),
                tile_hash: 42,
            },
        ),
        Err(DisplayListError::SealedSafetyViolation)
    );
    assert!(
        list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: Rect::new(8, 8, 24, 24),
                color_argb: 0xFFFF_0000,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_ok()
    );

    let mut target = vec![0u32; 64 * 64];
    let damage = [Rect::new(0, 0, 64, 64)];
    let Ok(stats) = host.submit_and_blit(&list, &damage, &mut target) else {
        panic!("submit_and_blit failed");
    };
    assert_eq!(stats.frames_submitted, 1);
    assert_eq!(target[0], 0x0020_3040);
    assert_eq!(target[8 * 64 + 8], 0x00FF_0000);

    let caps = HostCapabilities {
        has_display: true,
        has_tty: true,
        software_fallback_ok: true,
        is_windows: false,
    };
    assert_eq!(
        host.record_gpu_device_loss(1_000, caps),
        RecoveryOutcome::ContinueHardware
    );
    assert_eq!(
        host.record_gpu_device_loss(2_000, caps),
        RecoveryOutcome::ContinueHardware
    );
    assert!(matches!(
        host.record_gpu_device_loss(3_000, caps),
        RecoveryOutcome::SwitchSoftware(_)
    ));
    assert_eq!(host.recovery().wal_flushes(), 3);
}

#[test]
fn dormancy_counters_track_0hz_idle_and_wake() {
    let Ok(mut host) = DesktopHost::new(32, 32, 0xFF00_0000, "idle-test") else {
        panic!("host init failed");
    };
    assert_eq!(host.next_wait_deadline_us(100, false), None);
    assert_eq!(host.next_wait_deadline_us(500, false), None);
    assert_eq!(host.dormancy().noop_wakes, 1);
    assert_eq!(host.dormancy().dormant_duration_us, 400);
    assert_eq!(host.next_wait_deadline_us(1_000, true), Some(1_000));
    assert_eq!(host.dormancy().event_loop_wakes, 1);
    assert_eq!(host.dormancy().dormant_duration_us, 900);
}

#[test]
fn ver_surf_36_cjk_preedit_freezes_buffer_rev_and_1x_dpi_hint() {
    let Ok(mut host) = DesktopHost::new(32, 32, 0xFF00_0000, "ime-test") else {
        panic!("host init failed");
    };
    let rev_before = host.ime_wayland_mut().buffer_rev();
    host.ime_wayland_mut().set_preedit("日本");
    assert!(host.ime_wayland_mut().done(2));
    assert_eq!(host.ime_wayland_mut().buffer_rev(), rev_before);
    host.ime_wayland_mut().set_commit("日本語");
    assert!(host.ime_wayland_mut().done(3));
    assert_eq!(host.ime_wayland_mut().buffer_rev(), rev_before + 1);

    assert_eq!(Dpi1xGridHint::snap_baseline_1x(10.6), 11);
    assert_eq!(Dpi1xGridHint::snap_baseline_1x(14.4), 14);
    assert!(Dpi1xGridHint::validate_stem_peak(MIN_1X_STEM_PEAK));
    assert!(!Dpi1xGridHint::validate_stem_peak(MIN_1X_STEM_PEAK - 1));
}

#[test]
fn shaper_caches_ascii_and_cjk_runs_by_content() {
    let Ok(mut host) = DesktopHost::new(32, 32, 0xFF00_0000, "shape-test") else {
        panic!("host init failed");
    };
    let first = host.shape_text_run("Prangri 日本語", 14.0);
    let second = host.shape_text_run("Prangri 日本語", 14.0);
    assert_eq!(first, second);
    assert_eq!(host.shaper().hits(), 1);
    assert_eq!(host.shaper().misses(), 1);
    let other = host.shape_text_run("Prangri 日本語", 18.0);
    assert_ne!(other.run_id, first.run_id);
    assert_eq!(host.shaper().misses(), 2);
}

#[test]
fn accesskit_maps_all_nine_roles_scrubs_secrets_and_inerts_under_safety_modal() {
    let Ok(host) = DesktopHost::new(32, 32, 0xFF00_0000, "a11y-test") else {
        panic!("host init failed");
    };
    assert_eq!(map_a11y_role(A11yRole::Window), Role::Window);
    assert_eq!(map_a11y_role(A11yRole::Pane), Role::Pane);
    assert_eq!(map_a11y_role(A11yRole::Region), Role::Region);
    assert_eq!(map_a11y_role(A11yRole::TextInput), Role::TextInput);
    assert_eq!(map_a11y_role(A11yRole::Terminal), Role::Terminal);
    assert_eq!(map_a11y_role(A11yRole::Button), Role::Button);
    assert_eq!(map_a11y_role(A11yRole::ListBox), Role::ListBox);
    assert_eq!(map_a11y_role(A11yRole::Option), Role::ListBoxOption);
    assert_eq!(map_a11y_role(A11yRole::TabList), Role::TabList);
    assert_eq!(map_a11y_role(A11yRole::Tab), Role::Tab);
    assert_eq!(map_a11y_role(A11yRole::TabPanel), Role::TabPanel);
    assert_eq!(map_a11y_role(A11yRole::Splitter), Role::Splitter);
    assert_eq!(map_a11y_role(A11yRole::Status), Role::Status);
    assert_eq!(map_a11y_role(A11yRole::SafetyBanner), Role::Alert);
    assert_eq!(map_a11y_role(A11yRole::ModalDialog), Role::Dialog);
    assert_eq!(map_a11y_role(A11yRole::Tile), Role::ListItem);
    assert_eq!(map_a11y_role(A11yRole::Slider), Role::Slider);

    let nodes = [
        (2, A11yRole::TextInput, "Bearer sk-secret123456"),
        (3, A11yRole::Button, "Run"),
        (4, A11yRole::SafetyBanner, "Airgap active"),
        (5, A11yRole::ModalDialog, "Confirm export"),
    ];
    let update = host.build_accesskit_tree("Prangri", true, &nodes);
    assert_eq!(update.nodes.len(), 5);
    assert_eq!(update.nodes[0].0, NodeId(ROOT_NODE_ID));
    let editor = &update.nodes[1].1;
    assert!(editor.is_disabled());
    assert!(editor.is_hidden());
    assert!(
        editor
            .label()
            .is_some_and(|l| l.contains("[REDACTED:secret]"))
    );
    assert!(!update.nodes[3].1.is_disabled());
    assert!(!update.nodes[4].1.is_disabled());
}

#[test]
fn clipboard_quarantine_ui_state_bak_and_gui_backend_provenance() {
    let Ok(host) = DesktopHost::new(32, 32, 0xFF00_0000, "sec-test") else {
        panic!("host init failed");
    };
    let svg = ClipboardPayload::Image {
        mime: "image/svg+xml".to_owned(),
        bytes: b"<svg/>".to_vec(),
    };
    assert_eq!(
        host.ingest_clipboard(svg),
        Err(QuarantineError::BlockedMime)
    );

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("pn-ffi-dh-{nanos}"));
    assert!(fs::create_dir_all(&dir).is_ok());
    let path = dir.join("ui-state.v1.json");
    assert!(UiStateStore::save_atomic(&path, &UiStateRecord::default()).is_ok());
    assert!(fs::write(&path, b"{corrupt").is_ok());
    let Ok((_, rotated)) = UiStateStore::load_or_rotate(&path) else {
        panic!("load_or_rotate failed");
    };
    assert!(rotated);
    assert!(dir.join("ui-state.v1.json.bak").is_file());
    let _ = fs::remove_dir_all(&dir);

    let mut sink = pn_core::RingTelemetrySink::new(pn_core::DEFAULT_RING_MAX_BYTES);
    record_backend_provenance(
        &mut sink,
        GuiBackend::Prangri,
        RuntimeBackend::RustOracle,
        7,
    );
    assert!(
        sink.pinned_startup()
            .is_some_and(|ev| ev.is_startup && ev.note.contains("gui_backend=prangri"))
    );
}

#[test]
fn desktop_host_resize_syncs_dimensions_and_fails_closed_past_4k() {
    let Ok(mut host) = DesktopHost::new(32, 32, 0xFF10_2030, "resize-test") else {
        panic!("host init failed");
    };
    assert_eq!(host.dimensions(), (32, 32));
    assert!(host.resize(32, 32).is_ok());

    assert!(host.resize(96, 48).is_ok());
    assert_eq!(host.dimensions(), (96, 48));
    let mut big = vec![0u32; 96 * 48];
    let mut list = SrxDisplayList::new();
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(0, 0, 96, 48),
                color_argb: 0xFFAA_BBCC,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_ok()
    );
    assert!(
        host.submit_and_blit(&list, &[Rect::new(0, 0, 96, 48)], &mut big)
            .is_ok()
    );
    assert_eq!(big[47 * 96 + 95], 0x00AA_BBCC);

    assert!(host.resize(16, 16).is_ok());
    assert_eq!(host.dimensions(), (16, 16));
    let mut small = vec![0u32; 16 * 16];
    let mut small_list = SrxDisplayList::new();
    assert!(
        small_list
            .push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: Rect::new(0, 0, 16, 16),
                    color_argb: 0xFF11_2233,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )
            .is_ok()
    );
    assert!(
        host.submit_and_blit(&small_list, &[Rect::new(0, 0, 16, 16)], &mut small)
            .is_ok()
    );
    assert_eq!(small[0], 0x0011_2233);

    assert!(host.resize(0, 16).is_err());
    assert!(host.resize(3_841, 16).is_err());
    assert_eq!(host.dimensions(), (16, 16));
}

#[test]
fn accesskit_deduplicates_bounds_and_strips_hostile_controls() {
    let Ok(host) = DesktopHost::new(32, 32, 0xFF00_0000, "a11y-harden") else {
        panic!("host init failed");
    };
    let long_utf8 = "é".repeat(MAX_A11Y_LABEL_BYTES);
    let nodes = [
        (0, A11yRole::Button, "skip zero"),
        (ROOT_NODE_ID, A11yRole::Button, "skip root"),
        (2, A11yRole::Button, "ok\u{202E}bid\x1B[31m\u{E0041}\nline"),
        (2, A11yRole::Button, "duplicate"),
        (3, A11yRole::TextInput, "Bearer s\u{200B}k-secret123456"),
        (4, A11yRole::Pane, long_utf8.as_str()),
    ];
    let update = host.build_accesskit_tree("Root\u{202E}!", false, &nodes);
    assert_eq!(update.nodes.len(), 4);
    assert_eq!(update.nodes[0].1.label(), Some("Root!"));
    assert_eq!(update.nodes[1].1.label(), Some("okbid line"));
    assert!(
        update.nodes[2]
            .1
            .label()
            .is_some_and(|l| l.contains("[REDACTED:secret]"))
    );
    let capped_len = update.nodes[3].1.label().map_or(usize::MAX, str::len);
    assert!(capped_len <= MAX_A11Y_LABEL_BYTES);
    assert_eq!(capped_len % 2, 0);

    let many: Vec<(u64, A11yRole, &str)> = (10..u64::try_from(MAX_A11Y_NODES + 42).unwrap_or(0))
        .map(|id| (id, A11yRole::Tile, "item"))
        .collect();
    let bounded = host.build_accesskit_tree("Many", false, &many);
    assert_eq!(bounded.nodes.len(), MAX_A11Y_NODES + 1);
}

#[test]
fn shaper_bounds_oversized_runs_and_handles_non_finite_sizes() {
    let Ok(mut host) = DesktopHost::new(32, 32, 0xFF00_0000, "shape-harden") else {
        panic!("host init failed");
    };
    let prefix = "é".repeat(MAX_SHAPED_RUN_BYTES / 2);
    let oversized = format!("{prefix}TAIL_BEYOND_CAP");
    let first = host.shape_text_run(&oversized, 14.0);
    let second = host.shape_text_run(&prefix, 14.0);
    assert_eq!(first, second);
    assert_eq!(host.shaper().hits(), 1);
    assert_eq!(host.shaper().misses(), 1);

    let nan_m = host.shape_text_run("NaN", f32::NAN);
    let inf_m = host.shape_text_run("Inf", f32::INFINITY);
    let neg_m = host.shape_text_run("Neg", -10.0);
    let huge_m = host.shape_text_run("Huge", 9_999.0);
    assert_eq!(nan_m.run_id, host.shape_text_run("NaN", 14.0).run_id);
    assert_eq!(inf_m.run_id, host.shape_text_run("Inf", 14.0).run_id);
    assert_eq!(neg_m.run_id, host.shape_text_run("Neg", 6.0).run_id);
    assert_eq!(huge_m.run_id, host.shape_text_run("Huge", 128.0).run_id);

    for idx in 0..(MAX_SHAPED_CACHE_ENTRIES + 8) {
        let label = format!("entry-{idx}");
        let _ = host.shape_text_run(&label, 12.0);
    }
    assert!(host.shaper().len() <= MAX_SHAPED_CACHE_ENTRIES);
}

#[test]
fn m24_first_hour_receipt_and_window_title_hardening_via_desktop_host() {
    use pn_desktop::{FirstHourArtifact, FirstHourErrorClass, FirstHourInput, FirstHourReceipt};
    use pn_ffi::desktop_host::window;

    let dirty = "0.1\u{202E}\u{061C}\u{200B}\u{FE00}\u{FFF9}\u{E0041}-ghp_secret12345678";
    let receipt = FirstHourReceipt::fail(
        dirty,
        FirstHourArtifact::PnKit,
        FirstHourInput::None,
        None,
        FirstHourErrorClass::WindowInit,
        dirty,
    );
    let json = receipt.to_json();
    assert!(!json.contains("ghp_secret12345678"));
    assert_eq!(json.matches("[REDACTED:secret]").count(), 2);
    for forbidden in [
        '\u{202E}',
        '\u{061C}',
        '\u{200B}',
        '\u{FE00}',
        '\u{FFF9}',
        '\u{E0041}',
    ] {
        assert!(!json.contains(forbidden));
    }

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("pn-ffi-m24-{}-{nanos}", std::process::id()));
    assert!(fs::create_dir_all(&dir).is_ok());
    let out_path = dir.join("receipt.json");
    assert!(receipt.write_to_path(&out_path).is_ok());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let sym_target = dir.join("sym.json");
        assert!(symlink(&out_path, &sym_target).is_ok());
        assert!(receipt.write_to_path(&sym_target).is_err());

        let sub_dir = dir.join("sub");
        assert!(fs::create_dir_all(&sub_dir).is_ok());
        let sym_dir = dir.join("symdir");
        assert!(symlink(&sub_dir, &sym_dir).is_ok());
        assert!(receipt.write_to_path(&sym_dir.join("r.json")).is_err());
    }
    let _ = fs::remove_dir_all(&dir);

    let title = window::sanitize_window_title(&format!(
        "Prangri\u{202E}\u{200B}\x1b ghp_secret12345678 {}",
        "🦀".repeat(80)
    ));
    assert!(!title.contains("ghp_secret12345678"));
    assert!(title.contains("[REDACTED:secret]"));
    assert!(title.len() <= window::MAX_WINDOW_TITLE_BYTES);
}

#[test]
fn m35_window_title_blocks_ansi_csi_split_secrets() {
    use pn_core::is_unsafe_ui_char;
    use pn_ffi::desktop_host::window;

    let mut hostile = concat!(
        "sk-\x1b[31mm35desksec123456 ",
        "Bea\x1b[31mrer m35desktok ",
        "SRX-PQC-\x1b[31mSK1:m35deskcanary ",
        "\u{009B}2J ",
    )
    .to_owned();
    hostile.push_str(&"x".repeat(128 * 1024));

    let title = window::sanitize_window_title(&hostile);
    assert!(title.len() <= window::MAX_WINDOW_TITLE_BYTES);
    assert!(!title.chars().any(is_unsafe_ui_char));
    for forbidden in [
        "[31m",
        "2J",
        "m35desksec123456",
        "m35desktok",
        "m35deskcanary",
    ] {
        assert!(
            !title.contains(forbidden),
            "leaked {forbidden:?} in desktop window title: {title:?}"
        );
    }
}
