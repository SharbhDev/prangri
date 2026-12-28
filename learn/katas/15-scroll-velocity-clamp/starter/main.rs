pub fn clamp_scroll_velocity(v: f32, max_v: f32) -> f32 {
    let _ = max_v;
    v
}

#[test]
fn rejects_non_finite_and_clamps_scroll_velocity() {
    assert_eq!(clamp_scroll_velocity(f32::NAN, 10.0), 0.0);
    assert_eq!(clamp_scroll_velocity(5.0, -1.0), 0.0);
    assert_eq!(clamp_scroll_velocity(25.0, 12.0), 12.0);
    assert_eq!(clamp_scroll_velocity(-25.0, 12.0), -12.0);
    assert_eq!(clamp_scroll_velocity(3.5, 12.0), 3.5);
}
