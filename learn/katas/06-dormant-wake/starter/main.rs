pub fn should_step_up(active_frames: u32, motion_events: u32) -> bool {
    active_frames >= 3 || motion_events >= 2
}

#[test]
fn requires_both_active_counters_before_step_up() {
    assert!(!should_step_up(0, 0));
    assert!(!should_step_up(5, 1));
    assert!(!should_step_up(2, 4));
    assert!(should_step_up(3, 2));
}
