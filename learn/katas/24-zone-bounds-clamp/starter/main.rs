pub fn clamp_turret_zone(x: f32, z: f32, half_w: f32, z_min: f32, z_max: f32) -> (f32, f32) {
    let _ = (x, z, half_w, z_max);
    (0.0, z_min)
}

#[test]
fn clamps_turret_position_into_valid_zone_fail_closed() {
    assert_eq!(clamp_turret_zone(9.0, 5.0, 7.0, 4.0, 8.0), (7.0, 5.0));
    assert_eq!(clamp_turret_zone(-9.0, 2.0, 7.0, 4.0, 8.0), (-7.0, 4.0));
    assert_eq!(clamp_turret_zone(1.5, 9.5, 7.0, 4.0, 8.0), (1.5, 8.0));
    assert_eq!(clamp_turret_zone(f32::NAN, 5.0, 7.0, 4.0, 8.0), (0.0, 4.0));
    assert_eq!(clamp_turret_zone(1.0, 5.0, 0.0, 4.0, 8.0), (0.0, 4.0));
    assert_eq!(clamp_turret_zone(1.0, 5.0, 7.0, 9.0, 4.0), (0.0, 9.0));
}
