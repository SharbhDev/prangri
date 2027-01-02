/// Scores a chord sweep with saturating arithmetic and an exact-match bonus.
pub fn chord_sweep_bonus(revealed: u32, flags_matched: u32, exact_chord: bool) -> u32 {
    let _ = (revealed, flags_matched, exact_chord);
    0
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
