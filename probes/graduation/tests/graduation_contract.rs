//! Contract tests for `pn-tv-soak` and `pn-w1-w5-bench`.

use pn_graduation::tv_soak::{TvSoakConfig, run_tv_soak};
use pn_graduation::w1_w5::run_w1_w5_bench;

#[test]
fn tv_soak_and_w1_w5_graduation_harness_pass() -> Result<(), Box<dyn std::error::Error>> {
    let soak = run_tv_soak(TvSoakConfig {
        ticks: 180,
        simulated_hours: 72,
        ..TvSoakConfig::default()
    })?;
    let soak_json = soak.to_json();
    assert!(soak.passed, "tv soak failed: {soak_json}");
    assert_eq!(soak.scc_count, 1);
    assert_eq!(soak.unique_tiles_visited, soak.total_tiles);
    assert_eq!(soak.dead_end_events, 0);
    assert_eq!(soak.oled_violations, 0);
    assert_eq!(soak.overscan_violations, 0);
    assert!(soak_json.contains("\"mode\":\"accelerated-headless-tv\""));
    assert!(soak_json.contains("\"real_72h_kiosk_soak\":\"pending\""));

    let bench = run_w1_w5_bench(20)?;
    assert!(bench.all_passed);
    assert_eq!(bench.workloads.len(), 5);
    let bench_json = bench.to_json();
    assert!(bench_json.contains("\"mode\":\"cpu-headless-oracle\""));
    assert!(bench_json.contains("\"live_gpu_gpui_comparison\":\"pending\""));
    Ok(())
}
