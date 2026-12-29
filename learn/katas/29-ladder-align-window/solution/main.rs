//! Kata 29: Check Ladder Entry Alignment (solution).

/// Return `true` only when all inputs are finite, `half_snap > 0.0`,
/// `top_y > bottom_y`, `|player_x - ladder_x| <= half_snap`, and `player_y` is inside `[bottom_y, top_y]`.
pub fn can_enter_ladder(
    player_x: f32,
    player_y: f32,
    ladder_x: f32,
    bottom_y: f32,
    top_y: f32,
    half_snap: f32,
) -> bool {
    if ![player_x, player_y, ladder_x, bottom_y, top_y, half_snap]
        .iter()
        .all(|v| v.is_finite())
        || half_snap <= 0.0
        || top_y <= bottom_y
    {
        return false;
    }
    (player_x - ladder_x).abs() <= half_snap && player_y >= bottom_y && player_y <= top_y
}

#[test]
fn checks_ladder_entry_alignment() {
    assert!(can_enter_ladder(2.3, 1.0, 2.0, 0.0, 3.0, 0.5));
    assert!(!can_enter_ladder(2.8, 1.0, 2.0, 0.0, 3.0, 0.5));
    assert!(!can_enter_ladder(2.0, 3.5, 2.0, 0.0, 3.0, 0.5));
    assert!(!can_enter_ladder(f32::NAN, 1.0, 2.0, 0.0, 3.0, 0.5));
    assert!(!can_enter_ladder(2.0, 1.0, 2.0, 3.0, 0.0, 0.5));
}
