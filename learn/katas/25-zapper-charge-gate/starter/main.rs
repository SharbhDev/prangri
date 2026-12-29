pub fn trigger_zapper(charges: u8, active_enemies: usize) -> (u8, usize) {
    let _ = active_enemies;
    (charges, 0)
}

#[test]
fn gates_zapper_on_charge_and_active_targets() {
    assert_eq!(trigger_zapper(2, 7), (1, 7));
    assert_eq!(trigger_zapper(1, 1), (0, 1));
    assert_eq!(trigger_zapper(0, 5), (0, 0));
    assert_eq!(trigger_zapper(2, 0), (2, 0));
}
