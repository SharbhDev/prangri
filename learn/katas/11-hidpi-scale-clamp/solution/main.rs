pub fn safe_hidpi_scale(scale: f32) -> f32 {
    if !scale.is_finite() || scale <= 0.0 {
        1.0
    } else {
        scale.clamp(1.0, 4.0)
    }
}

#[test]
fn clamps_hidpi_scale_factor_to_safe_bounds() {
    assert_eq!(safe_hidpi_scale(2.0), 2.0);
    assert_eq!(safe_hidpi_scale(f32::NAN), 1.0);
    assert_eq!(safe_hidpi_scale(-1.0), 1.0);
    assert_eq!(safe_hidpi_scale(9.0), 4.0);
}
