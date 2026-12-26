//! Contract tests for `crates/pn-ffi --features desktop-host` (`ADR-0013`, `e-pn11`).

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use accesskit::{NodeId, Role};
use pn_core::{A11yRole, DisplayListError, DisplayOp, Rect, RenderBand, SrxDisplayList};
use pn_ffi::desktop_host::{DesktopHost, ROOT_NODE_ID, map_a11y_role};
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
    assert_eq!(map_a11y_role(A11yRole::TextInput), Role::TextInput);
    assert_eq!(map_a11y_role(A11yRole::Terminal), Role::Terminal);
    assert_eq!(map_a11y_role(A11yRole::Button), Role::Button);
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
