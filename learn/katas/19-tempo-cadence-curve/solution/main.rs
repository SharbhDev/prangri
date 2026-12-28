pub fn step_interval_ms(alive: u32, total: u32, min_ms: u32, max_ms: u32) -> u32 {
    if total == 0 || alive == 0 {
        return min_ms;
    }
    let span = max_ms.saturating_sub(min_ms);
    let clamped = alive.min(total);
    min_ms.saturating_add(span.saturating_mul(clamped) / total)
}

#[test]
fn scales_march_cadence_with_survivors() {
    assert_eq!(step_interval_ms(40, 40, 90, 450), 450);
    assert_eq!(step_interval_ms(0, 40, 90, 450), 90);
    assert_eq!(step_interval_ms(20, 40, 90, 450), 270);
    assert_eq!(step_interval_ms(5, 0, 90, 450), 90);
}
