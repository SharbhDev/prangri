/// Returns true when fighter altitude `ship_alt` aligns with `target_alt` within `band`.
/// Negative bands always return `false`.
pub fn matches_target_altitude(ship_alt: i32, target_alt: i32, band: i32) -> bool {
    let _ = (ship_alt, target_alt, band);
    // TODO: Return false if band < 0, otherwise compare abs_diff against band.unsigned_abs().
    false
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::matches_target_altitude;

    #[test]
    fn checks_fighter_altitude_alignment_with_fortress_target() {
        assert!(matches_target_altitude(30, 32, 4));
        assert!(matches_target_altitude(30, 34, 4));
        assert!(!matches_target_altitude(30, 35, 4));
        assert!(!matches_target_altitude(30, 30, -1));
        assert!(matches_target_altitude(-10, -10, 0));
    }
}
