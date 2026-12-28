pub fn damp_and_clamp(vx: f32, vz: f32, drag: f32, max_speed: f32) -> (f32, f32) {
    let _ = (drag, max_speed);
    (vx, vz)
}

#[test]
fn damps_and_clamps_non_finite_or_fast_velocity() {
    let (vx, vz) = damp_and_clamp(10.0, 0.0, 0.9, 5.0);
    assert!((vx - 5.0).abs() < 1e-4 && vz.abs() < 1e-4);
    assert_eq!(damp_and_clamp(f32::NAN, 3.0, 0.9, 5.0), (0.0, 0.0));
}
