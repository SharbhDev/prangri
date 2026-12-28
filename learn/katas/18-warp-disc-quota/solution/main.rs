pub fn use_warp_disc(mask: u8, bit: u8) -> Option<u8> {
    if bit < 2 && (mask & (1 << bit)) != 0 {
        Some(mask & !(1 << bit))
    } else {
        None
    }
}

#[test]
fn consumes_warp_disc_once() {
    assert_eq!(use_warp_disc(0b11, 0), Some(0b10));
    assert_eq!(use_warp_disc(0b10, 0), None);
    assert_eq!(use_warp_disc(0b10, 1), Some(0b00));
    assert_eq!(use_warp_disc(0b11, 2), None);
}
