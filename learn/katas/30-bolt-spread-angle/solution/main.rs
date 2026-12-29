//! Kata 30: Compute Symmetric Bolt Spread Angles (solution).

/// Return `None` when `count == 0`, `count > 5`, or `step_mrad < 0`.
/// Otherwise return `count` symmetric milliradian offsets centered around `0`.
pub fn spread_fan_offsets_mrad(count: usize, step_mrad: i32) -> Option<Vec<i32>> {
    if count == 0 || count > 5 || step_mrad < 0 {
        return None;
    }
    let span = i64::from(step_mrad) * ((count - 1) as i64);
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let num = (2 * i as i64) * i64::from(step_mrad) - span;
        out.push(i32::try_from(num / 2).ok()?);
    }
    Some(out)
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
