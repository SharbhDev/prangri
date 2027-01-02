/// Scores a chord sweep with saturating arithmetic and an exact-match bonus.
pub fn chord_sweep_bonus(revealed: u32, flags_matched: u32, exact_chord: bool) -> u32 {
    let bonus = if exact_chord && revealed > 0 { 250 } else { 0 };
    revealed
        .saturating_mul(50)
        .saturating_add(flags_matched.saturating_mul(100))
        .saturating_add(bonus)
}

#[cfg(test)]
mod tests {
    use super::chord_sweep_bonus;

    #[test]
    fn scores_chord_sweep_with_exact_match_bonus() {
        assert_eq!(chord_sweep_bonus(0, 0, false), 0);
        assert_eq!(chord_sweep_bonus(0, 3, true), 300);
        assert_eq!(chord_sweep_bonus(4, 2, true), 650);
        assert_eq!(chord_sweep_bonus(4, 2, false), 400);
        assert_eq!(chord_sweep_bonus(u32::MAX, 10, true), u32::MAX);
    }
}

fn main() {}
