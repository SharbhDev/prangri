pub fn damp_and_clamp(vx: f32, vz: f32, drag: f32, max_speed: f32) -> (f32, f32) {
    if !vx.is_finite() || !vz.is_finite() || !drag.is_finite() || !max_speed.is_finite() {
        return (0.0, 0.0);
    }
    let dx = vx * drag.clamp(0.0, 1.0);
    let dz = vz * drag.clamp(0.0, 1.0);
    let spd = dx.hypot(dz);
    if max_speed <= 0.0 {
        return (0.0, 0.0);
    }
    if spd > max_speed {
        let k = max_speed / spd;
        (dx * k, dz * k)
    } else {
        (dx, dz)
    }
}

#[test]
fn damps_and_clamps_non_finite_or_fast_velocity() {
    let (vx, vz) = damp_and_clamp(10.0, 0.0, 0.9, 5.0);
    assert!((vx - 5.0).abs() < 1e-4 && vz.abs() < 1e-4);
    assert_eq!(damp_and_clamp(f32::NAN, 3.0, 0.9, 5.0), (0.0, 0.0));
}
