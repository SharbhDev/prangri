pub fn bounce_kill_bonus(base: u32, bounces: u8, max_bounces: u8, per_bounce: u32) -> u32 {
    if bounces == 0 || bounces > max_bounces {
        return 0;
    }
    base.saturating_add(u32::from(bounces).saturating_mul(per_bounce))
}

#[test]
fn computes_bounded_bounce_bonus() {
    assert_eq!(bounce_kill_bonus(150, 2, 3, 60), 270);
    assert_eq!(bounce_kill_bonus(150, 0, 3, 60), 0);
    assert_eq!(bounce_kill_bonus(150, 4, 3, 60), 0);
    assert_eq!(bounce_kill_bonus(u32::MAX, 1, 3, 10), u32::MAX);
}
