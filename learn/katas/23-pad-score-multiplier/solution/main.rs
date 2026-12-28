pub fn landing_score(base: u64, pad_mult: u64, fuel_left: u64) -> Option<u64> {
    if !(1..=4).contains(&pad_mult) {
        return None;
    }
    let pad_pts = base.checked_mul(pad_mult)?;
    let fuel_pts = fuel_left.checked_mul(5)?;
    pad_pts.checked_add(fuel_pts)
}

#[test]
fn computes_checked_lunar_landing_score() {
    assert_eq!(landing_score(300, 3, 20), Some(1_000));
    assert_eq!(landing_score(300, 0, 20), None);
    assert_eq!(landing_score(300, 5, 20), None);
    assert_eq!(landing_score(u64::MAX, 2, 0), None);
}
