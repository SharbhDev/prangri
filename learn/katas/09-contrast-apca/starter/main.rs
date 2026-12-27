pub fn contrast_ok(ratio_x10: u16, is_large: bool) -> bool {
    let _ = is_large;
    ratio_x10 >= 30
}

#[test]
fn enforces_minimum_contrast_ratio_for_body_and_caption() {
    assert!(contrast_ok(45, false));
    assert!(!contrast_ok(44, false));
    assert!(contrast_ok(30, true));
    assert!(!contrast_ok(29, true));
}
