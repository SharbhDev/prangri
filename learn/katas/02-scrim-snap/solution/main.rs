pub fn snap_safety_scrim(alpha: u8) -> u8 {
    if alpha >= 224 { 255 } else { alpha }
}

#[test]
fn sealed_safety_snaps_high_scrim_to_opaque() {
    assert_eq!(snap_safety_scrim(128), 128);
    assert_eq!(snap_safety_scrim(223), 223);
    assert_eq!(snap_safety_scrim(224), 255);
    assert_eq!(snap_safety_scrim(250), 255);
}
