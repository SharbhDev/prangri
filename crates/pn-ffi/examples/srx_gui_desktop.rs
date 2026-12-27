//! Opt-in `srx-gui-desktop` spike binary (`crates/pn-ffi --features desktop-host`).

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use pn_core::{A11yRole, DisplayListError, DisplayOp, Rect, RenderBand, SrxDisplayList};
use pn_ffi::desktop_host::DesktopHost;
use pn_platform::{HostCapabilities, RecoveryOutcome};

fn run_headless_smoke() -> Result<(), String> {
    let width = 320u32;
    let height = 200u32;
    let mut host = DesktopHost::new(width, height, 0xFF12_151C, "smoke-session")
        .map_err(|err| err.to_string())?;

    let mut list = SrxDisplayList::new();
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(0, 0, width, height),
            color_argb: 0xFF1A_1F2B,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    )
    .map_err(|err| err.to_string())?;
    list.begin_sealed_safety();
    let sealed_rejected = matches!(
        list.push(
            RenderBand::Overlay,
            DisplayOp::CachedVectorTile {
                rect: Rect::new(0, 0, 16, 16),
                tile_hash: 1,
            },
        ),
        Err(DisplayListError::SealedSafetyViolation)
    );

    let mut target = vec![0u32; (width as usize) * (height as usize)];
    let damage = [Rect::new(0, 0, width, height)];
    let stats = host
        .submit_and_blit(&list, &damage, &mut target)
        .map_err(|err| err.to_string())?;

    let caps = HostCapabilities {
        has_display: true,
        has_tty: true,
        software_fallback_ok: true,
        is_windows: cfg!(target_os = "windows"),
    };
    let _ = host.record_gpu_device_loss(1_000, caps);
    let _ = host.record_gpu_device_loss(2_000, caps);
    let outcome = host.record_gpu_device_loss(3_000, caps);
    let sw_fallback_ok = matches!(outcome, RecoveryOutcome::SwitchSoftware(_));

    let sleep_deadline = host.next_wait_deadline_us(100, false);
    let _ = host.next_wait_deadline_us(90_000_100, false);
    let dormancy = host.dormancy();

    let metrics_a = host.shape_text_run("Hello 日本語", 14.0);
    let metrics_b = host.shape_text_run("Hello 日本語", 14.0);
    let tree = host.build_accesskit_tree(
        "Prangri Smoke",
        true,
        &[
            (2, A11yRole::TextInput, "Editor"),
            (3, A11yRole::ModalDialog, "Safety"),
        ],
    );

    println!(
        "{{\"gui_backend\":\"{}\",\"core_backend\":\"{}\",\"frames\":{},\"sealed_tile_rejected\":{},\"sw_fallback_ok\":{},\"idle_deadline_none\":{},\"dormant_us\":{},\"shaped_run_id\":{},\"shaped_hits\":{},\"a11y_nodes\":{}}}",
        host.gui_backend().as_str(),
        host.core_backend().as_str(),
        stats.frames_submitted,
        sealed_rejected,
        sw_fallback_ok,
        sleep_deadline.is_none(),
        dormancy.dormant_duration_us,
        metrics_a.run_id,
        host.shaper().hits(),
        tree.nodes.len()
    );
    if !sealed_rejected || !sw_fallback_ok || sleep_deadline.is_some() || metrics_a != metrics_b {
        return Err("headless desktop-host smoke invariant failed".to_owned());
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--headless-smoke") {
        if let Err(err) = run_headless_smoke() {
            eprintln!("srx-gui-desktop smoke failed: {err}");
            std::process::exit(1);
        }
        return;
    }
    let host = match DesktopHost::new(800, 600, 0xFF12_151C, "desktop-live") {
        Ok(h) => h,
        Err(err) => {
            eprintln!("srx-gui-desktop init failed: {err}");
            std::process::exit(1);
        }
    };
    if let Err(err) = host.run_window_loop("Prangri Desktop Host Spike") {
        eprintln!("srx-gui-desktop window error: {err}");
        std::process::exit(1);
    }
}
