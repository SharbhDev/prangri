pub fn tick_fuses(fuses_ms: &mut [u32], dt_ms: u32, active_cap: usize) -> (usize, bool) {
    let _ = (fuses_ms, dt_ms, active_cap);
    (0, true)
}

#[test]
fn ticks_fuses_saturating_and_checks_quota() {
    let mut f = [500, 100, 0];
    assert_eq!(tick_fuses(&mut f, 200, 2), (1, true));
    assert_eq!(f, [300, 0, 0]);
    let mut g = [100, 200];
    assert_eq!(tick_fuses(&mut g, 50, 2), (0, false));
}
