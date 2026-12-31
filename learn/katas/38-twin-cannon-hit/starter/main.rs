/// Check whether the lunar rover's forward and upward plasma shots hit their targets.
/// Returns `(fwd_hit, up_hit)`; returns `(false, false)` when `tol < 0`.
pub fn twin_shot_hits(fwd_dx: i32, up_dy: i32, boulder_dx: i32, ufo_dy: i32, tol: i32) -> (bool, bool) {
    let _ = (fwd_dx, up_dy, boulder_dx, ufo_dy, tol);
    (false, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_forward_and_upward_plasma_hits() {
        assert_eq!(twin_shot_hits(10, 5, 11, 8, 1), (true, false));
        assert_eq!(twin_shot_hits(10, 5, 14, 5, 1), (false, true));
        assert_eq!(twin_shot_hits(10, 5, 10, 6, 1), (true, true));
        assert_eq!(twin_shot_hits(10, 5, 10, 5, -1), (false, false));
        assert_eq!(twin_shot_hits(i32::MIN, 0, i32::MAX, 0, 5), (false, true));
    }
}
