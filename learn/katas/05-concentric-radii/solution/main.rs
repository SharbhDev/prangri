pub fn inner_radius(outer: u16, pad: u16, min_floor: u16) -> u16 {
    if outer == 0 {
        0
    } else {
        outer.saturating_sub(pad).max(min_floor)
    }
}

#[test]
fn computes_concentric_inner_radius_with_floor() {
    assert_eq!(inner_radius(16, 4, 6), 12);
    assert_eq!(inner_radius(10, 8, 6), 6);
    assert_eq!(inner_radius(0, 4, 6), 0);
}
