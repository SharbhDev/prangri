//! Kata 30: Compute Symmetric Bolt Spread Angles (starter).

/// Return `None` when `count == 0`, `count > 5`, or `step_mrad < 0`.
/// Otherwise return `count` symmetric milliradian offsets centered around `0`.
pub fn spread_fan_offsets_mrad(count: usize, step_mrad: i32) -> Option<Vec<i32>> {
    let _ = (count, step_mrad);
    todo!("validate count in 1..=5 and step_mrad >= 0, then compute centered offsets")
}

#[test]
fn computes_spread_fan_offsets_mrad() {
    assert_eq!(spread_fan_offsets_mrad(1, 100), Some(vec![0]));
    assert_eq!(spread_fan_offsets_mrad(3, 200), Some(vec![-200, 0, 200]));
    assert_eq!(
        spread_fan_offsets_mrad(4, 100),
        Some(vec![-150, -50, 50, 150])
    );
    assert_eq!(spread_fan_offsets_mrad(0, 100), None);
    assert_eq!(spread_fan_offsets_mrad(6, 100), None);
    assert_eq!(spread_fan_offsets_mrad(3, -10), None);
}
