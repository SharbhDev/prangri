use super::*;

#[test]
// Smaller scenes would change the golden hashes, so Miri cannot run a reduced form.
#[cfg_attr(
    miri,
    ignore = "renders every catalog scene; exceeds the 6-hour Miri job limit"
)]
fn showcase_covers_catalog_dormancy_and_golden_hashes() -> Result<(), String> {
    let report = run_showcase(true)?;
    assert!(report.tier1_passed, "tier1 failed: {}", report.to_json());
    assert!(
        report.tier2_dormancy_passed,
        "two-tick 0 Hz dormancy failed"
    );
    assert_eq!(report.tier2_catalog_covered, report.tier2_catalog_total);
    assert_eq!(report.presets.len(), 3);
    for scene in &report.scenes {
        let ppm = scene
            .ppm_bytes
            .as_ref()
            .ok_or_else(|| format!("missing ppm for {}", scene.id))?;
        assert!(ppm.starts_with(b"P6\n320 180\n255\n"));
    }
    assert!(report.all_passed, "{}", report.to_json());
    let json = report.to_json();
    assert!(!json.contains('\n'));
    assert!(json.contains("\"all_passed\":true"));
    assert!(json.contains("\"presets\":["));
    Ok(())
}
