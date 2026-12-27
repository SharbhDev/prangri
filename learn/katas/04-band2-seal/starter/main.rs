pub fn is_valid_surface(band: u8, blur_px: u8, fg_alpha: u8) -> bool {
    let _ = (band, blur_px, fg_alpha);
    true
}

#[test]
fn rejects_blur_and_translucent_band2_safety_capsule() {
    assert!(is_valid_surface(2, 0, 255));
    assert!(!is_valid_surface(2, 4, 255));
    assert!(!is_valid_surface(2, 0, 220));
    assert!(is_valid_surface(1, 8, 180));
}
