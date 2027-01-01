/// Returns true when a torpedo at `(tx, ty)` hits an enemy at `(ex, ey)`
/// within horizontal radius `rx` and vertical depth band `ry`.
/// Negative radii always return `false`.
pub fn torpedo_hits(tx: i32, ty: i32, ex: i32, ey: i32, rx: i32, ry: i32) -> bool {
    let _ = (tx, ty, ex, ey, rx, ry);
    // TODO: Return false if rx < 0 or ry < 0, otherwise compare abs_diff to unsigned radii.
    false
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::torpedo_hits;

    #[test]
    fn checks_torpedo_hit_within_depth_band() {
        assert!(torpedo_hits(10, 20, 12, 19, 3, 2));
        assert!(torpedo_hits(10, 20, 13, 22, 3, 2));
        assert!(!torpedo_hits(10, 20, 14, 20, 3, 2));
        assert!(!torpedo_hits(10, 20, 10, 23, 3, 2));
        assert!(!torpedo_hits(10, 20, 10, 20, -1, 2));
        assert!(!torpedo_hits(10, 20, 10, 20, 3, -1));
    }
}
