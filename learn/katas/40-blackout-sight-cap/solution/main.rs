/// Compute a guard's detection range under normal or blackout power.
/// Returns `base_range / 4` when `blackout_active` is `true`, else `base_range`.
pub fn guard_sight_range(base_range: u32, blackout_active: bool) -> u32 {
    if blackout_active {
        base_range / 4
    } else {
        base_range
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_guard_detection_range_under_blackout() {
        assert_eq!(guard_sight_range(16, false), 16);
        assert_eq!(guard_sight_range(16, true), 4);
        assert_eq!(guard_sight_range(7, true), 1);
        assert_eq!(guard_sight_range(3, true), 0);
        assert_eq!(guard_sight_range(0, true), 0);
    }
}
