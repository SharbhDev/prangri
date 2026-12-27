pub fn select_tier(base_tier: u8, oscillations: u8, max_osc: u8) -> u8 {
    if oscillations > max_osc {
        base_tier.saturating_sub(2)
    } else {
        base_tier
    }
}

#[test]
fn latches_degraded_tier_after_oscillation_limit() {
    assert_eq!(select_tier(4, 1, 3), 4);
    assert_eq!(select_tier(4, 3, 3), 4);
    assert_eq!(select_tier(4, 4, 3), 2);
    assert_eq!(select_tier(1, 5, 3), 0);
}
