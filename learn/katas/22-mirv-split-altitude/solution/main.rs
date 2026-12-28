pub fn should_mirv_split(alt_m: i32, split_min_m: i32, active: usize, cap: usize) -> bool {
    alt_m > 0 && alt_m <= split_min_m && active.checked_add(2).is_some_and(|n| n <= cap)
}

#[test]
fn splits_mirv_only_within_altitude_and_cap() {
    assert!(should_mirv_split(400, 500, 4, 6));
    assert!(!should_mirv_split(600, 500, 4, 6));
    assert!(!should_mirv_split(0, 500, 0, 6));
    assert!(!should_mirv_split(300, 500, 5, 6));
}
