//! Contract tests for the headless `G14` and `G13` SBC probe harnesses.

#![forbid(unsafe_code)]

use pn_sbc_probe::g13::{G13SoakConfig, MAX_G13_SOAK_FRAMES, run_g13_soak};
use pn_sbc_probe::g14::{G14BenchConfig, MAX_G14_FLOOD_FRAMES, run_g14_bench};

#[test]
fn g14_bench_passes_and_emits_expected_json() -> Result<(), String> {
    let report = run_g14_bench(G14BenchConfig {
        width: 640,
        height: 480,
        flood_frames: 60,
    })?;
    assert!(report.passed);
    assert_eq!(report.w1_idle_timers, 0);
    assert_eq!(report.w2_untouched_pane_repaints, 0);
    assert_eq!(report.busy_write_rejects, 0);
    assert!(report.w4_frames_presented >= 1_000);
    let json = report.to_json();
    assert!(json.contains("\"mode\":\"headless-sbc-g14\""));
    assert!(json.contains("\"idle_timers\":0"));
    assert!(json.contains("\"busy_write_rejects\":0"));
    assert!(json.contains("\"passed\":true"));
    assert!(json.contains("\"physical_pi_zero_2w\":\"pending\""));
    Ok(())
}

#[test]
fn g14_bench_rejects_invalid_configs() {
    assert!(
        run_g14_bench(G14BenchConfig {
            width: 640,
            height: 480,
            flood_frames: 0,
        })
        .is_err()
    );
    assert!(
        run_g14_bench(G14BenchConfig {
            width: 640,
            height: 480,
            flood_frames: MAX_G14_FLOOD_FRAMES + 1,
        })
        .is_err()
    );
    assert!(
        run_g14_bench(G14BenchConfig {
            width: 3840,
            height: 2160,
            flood_frames: 10,
        })
        .is_err()
    );
}

#[test]
fn g13_soak_passes_c8_and_rgb565_with_44_state_audits() -> Result<(), String> {
    let report = run_g13_soak(G13SoakConfig {
        width: 640,
        height: 480,
        frames: 100,
    })?;
    assert!(report.passed);
    assert_eq!(report.c8_frames, 100);
    assert_eq!(report.rgb565_frames, 100);
    assert_eq!(report.c8_busy_write_rejects, 0);
    assert_eq!(report.rgb565_busy_write_rejects, 0);
    assert_eq!(report.wcag_states_checked, 44);
    assert_eq!(report.apca_states_checked, 44);
    assert!(report.wcag_passed);
    assert!(report.apca_passed);
    let json = report.to_json();
    assert!(json.contains("\"mode\":\"headless-sbc-g13\""));
    assert!(json.contains("\"wcag_states_checked\":44"));
    assert!(json.contains("\"apca_states_checked\":44"));
    assert!(json.contains("\"passed\":true"));
    assert!(json.contains("\"physical_kms_drm\":\"pending\""));
    Ok(())
}

#[test]
fn g13_soak_rejects_invalid_configs() {
    assert!(
        run_g13_soak(G13SoakConfig {
            width: 640,
            height: 480,
            frames: 0,
        })
        .is_err()
    );
    assert!(
        run_g13_soak(G13SoakConfig {
            width: 640,
            height: 480,
            frames: MAX_G13_SOAK_FRAMES + 1,
        })
        .is_err()
    );
    assert!(
        run_g13_soak(G13SoakConfig {
            width: 3840,
            height: 2160,
            frames: 10,
        })
        .is_err()
    );
}
