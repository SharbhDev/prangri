pub fn landing_score(base: u64, pad_mult: u64, fuel_left: u64) -> Option<u64> {
    let _ = (base, pad_mult, fuel_left);
    None
}

#[test]
fn computes_checked_lunar_landing_score() {
    assert_eq!(landing_score(300, 3, 20), Some(1_000));
    assert_eq!(landing_score(300, 0, 20), None);
    assert_eq!(landing_score(300, 5, 20), None);
    assert_eq!(landing_score(u64::MAX, 2, 0), None);
}
