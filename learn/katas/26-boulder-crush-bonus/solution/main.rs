pub fn boulder_crush_bonus(crushed: u32) -> u32 {
    match crushed {
        0 => 0,
        1 => 1_000,
        2 => 2_500,
        3 => 4_000,
        _ => 6_000,
    }
}

#[test]
fn computes_escalating_boulder_crush_bonus() {
    assert_eq!(boulder_crush_bonus(0), 0);
    assert_eq!(boulder_crush_bonus(1), 1_000);
    assert_eq!(boulder_crush_bonus(2), 2_500);
    assert_eq!(boulder_crush_bonus(3), 4_000);
    assert_eq!(boulder_crush_bonus(4), 6_000);
    assert_eq!(boulder_crush_bonus(9), 6_000);
}
