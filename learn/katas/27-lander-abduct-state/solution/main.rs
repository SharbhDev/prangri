pub fn can_abduct(lander_alt_m: i32, colonist_free: bool, carrying: bool) -> bool {
    colonist_free && !carrying && (0..=15).contains(&lander_alt_m)
}

#[test]
fn guards_lander_abduction_state_envelope() {
    assert!(can_abduct(0, true, false));
    assert!(can_abduct(10, true, false));
    assert!(can_abduct(15, true, false));
    assert!(!can_abduct(-1, true, false));
    assert!(!can_abduct(16, true, false));
    assert!(!can_abduct(5, true, true));
    assert!(!can_abduct(5, false, false));
}
