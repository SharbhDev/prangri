//! Contract tests for the headless `G14` and `G13` SBC probe harnesses.

#![forbid(unsafe_code)]

use pn_sbc_probe::g13::{G13SoakConfig, MAX_G13_SOAK_FRAMES, run_g13_soak};
use pn_sbc_probe::g14::{G14BenchConfig, MAX_G14_FLOOD_FRAMES, run_g14_bench};
use pn_sbc_probe::write_report_json;

#[test]
fn g14_bench_passes_and_emits_expected_json() -> Result<(), String> {
    let report = run_g14_bench(G14BenchConfig {
        width: 640,
        height: 480,
        flood_frames: 60,
        idle_secs: 0,
        pace_30hz: false,
        require_linux_rss: false,
        require_physical_pi: false,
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
fn g14_bench_require_linux_rss_gates_pass_status() -> Result<(), String> {
    let report = run_g14_bench(G14BenchConfig {
        width: 640,
        height: 480,
        flood_frames: 30,
        idle_secs: 0,
        pace_30hz: false,
        require_linux_rss: true,
        require_physical_pi: false,
    })?;
    let expected = report.rss_source == "proc-self-status"
        && report.idle_rss_bytes > 0
        && report.within_32mib_cap;
    assert_eq!(report.passed, expected);
    Ok(())
}

#[test]
fn write_report_json_writes_and_rejects_symlinks() -> Result<(), String> {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir =
        std::env::temp_dir().join(format!("pn-sbc-probe-test-{}-{nanos}", std::process::id()));
    let out = dir.join("nested").join("report.json");
    assert!(write_report_json(std::path::Path::new(""), "{}").is_err());
    write_report_json(&out, "{\"passed\":true}")?;
    let content = fs::read_to_string(&out).map_err(|e| format!("read failed: {e}"))?;
    assert_eq!(content, "{\"passed\":true}\n");

    #[cfg(unix)]
    {
        let victim = dir.join("victim.json");
        fs::write(&victim, "keep").map_err(|e| format!("write victim failed: {e}"))?;
        let link = dir.join("link.json");
        std::os::unix::fs::symlink(&victim, &link).map_err(|e| format!("symlink failed: {e}"))?;
        assert!(write_report_json(&link, "{\"bad\":true}").is_err());
        let kept = fs::read_to_string(&victim).map_err(|e| format!("read victim failed: {e}"))?;
        assert_eq!(kept, "keep");

        let real_dir = dir.join("real-dir");
        fs::create_dir_all(&real_dir).map_err(|e| format!("mkdir real_dir failed: {e}"))?;
        let link_dir = dir.join("link-dir");
        std::os::unix::fs::symlink(&real_dir, &link_dir)
            .map_err(|e| format!("symlink dir failed: {e}"))?;
        let via_link_dir = link_dir.join("nested").join("report.json");
        assert!(write_report_json(&via_link_dir, "{\"bad\":true}").is_err());
        assert!(!real_dir.join("nested").exists());
    }

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn g14_bench_rejects_invalid_configs() -> Result<(), String> {
    assert!(
        run_g14_bench(G14BenchConfig {
            width: 640,
            height: 480,
            flood_frames: 0,
            idle_secs: 0,
            pace_30hz: false,
            require_linux_rss: false,
            require_physical_pi: false,
        })
        .is_err()
    );
    assert!(
        run_g14_bench(G14BenchConfig {
            width: 640,
            height: 480,
            flood_frames: MAX_G14_FLOOD_FRAMES + 1,
            idle_secs: 0,
            pace_30hz: false,
            require_linux_rss: false,
            require_physical_pi: false,
        })
        .is_err()
    );
    assert!(
        run_g14_bench(G14BenchConfig {
            width: 3840,
            height: 2160,
            flood_frames: 10,
            idle_secs: 0,
            pace_30hz: false,
            require_linux_rss: false,
            require_physical_pi: false,
        })
        .is_err()
    );
    let physical = run_g14_bench(G14BenchConfig {
        width: 640,
        height: 480,
        flood_frames: 8,
        idle_secs: 0,
        pace_30hz: false,
        require_linux_rss: false,
        require_physical_pi: true,
    })?;
    assert!(!physical.passed);
    assert_eq!(physical.physical_pi_zero_2w, "pending");
    Ok(())
}

#[test]
fn g13_soak_passes_c8_and_rgb565_with_48_state_audits() -> Result<(), String> {
    let report = run_g13_soak(G13SoakConfig {
        width: 640,
        height: 480,
        frames: 100,
        require_kms: false,
    })?;
    assert!(report.passed);
    assert_eq!(report.c8_frames, 100);
    assert_eq!(report.rgb565_frames, 100);
    assert_eq!(report.c8_busy_write_rejects, 0);
    assert_eq!(report.rgb565_busy_write_rejects, 0);
    assert_eq!(report.wcag_states_checked, 48);
    assert_eq!(report.apca_states_checked, 48);
    assert!(report.wcag_passed);
    assert!(report.apca_passed);
    let json = report.to_json();
    assert!(json.contains("\"mode\":\"sbc-g13\""));
    assert!(json.contains("\"wcag_states_checked\":48"));
    assert!(json.contains("\"apca_states_checked\":48"));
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
            require_kms: false,
        })
        .is_err()
    );
    assert!(
        run_g13_soak(G13SoakConfig {
            width: 640,
            height: 480,
            frames: MAX_G13_SOAK_FRAMES + 1,
            require_kms: false,
        })
        .is_err()
    );
    assert!(
        run_g13_soak(G13SoakConfig {
            width: 3840,
            height: 2160,
            frames: 10,
            require_kms: false,
        })
        .is_err()
    );
}
