pub fn next_vy_cms(
    vy_cms: i32,
    flap: bool,
    gravity_cms: i32,
    max_up_cms: i32,
    max_down_cms: i32,
) -> Option<i32> {
    if gravity_cms < 0 || max_up_cms <= 0 || max_down_cms <= 0 {
        return None;
    }
    let raw = if flap {
        vy_cms.saturating_add(260)
    } else {
        vy_cms.saturating_sub(gravity_cms)
    };
    Some(raw.clamp(-max_down_cms, max_up_cms))
}

#[test]
fn clamps_flap_and_gravity_velocity_safely() {
    assert_eq!(next_vy_cms(0, false, -1, 600, 800), None);
    assert_eq!(next_vy_cms(0, false, 100, 0, 800), None);
    assert_eq!(next_vy_cms(0, false, 100, 600, 0), None);
    assert_eq!(next_vy_cms(100, true, 120, 600, 800), Some(360));
    assert_eq!(next_vy_cms(500, true, 120, 600, 800), Some(600));
    assert_eq!(next_vy_cms(-750, false, 120, 600, 800), Some(-800));
    assert_eq!(next_vy_cms(i32::MAX, true, 120, 600, 800), Some(600));
    assert_eq!(next_vy_cms(i32::MIN, false, 120, 600, 800), Some(-800));
}
