/// Determine whether the vault exit is open and whether the stage is cleared.
/// Returns `(next_exit_open, stage_cleared)`.
pub fn gold_escape_ready(gold_remaining: usize, exit_open: bool, player_row: usize) -> (bool, bool) {
    let next_exit_open = exit_open || gold_remaining == 0;
    let stage_cleared = next_exit_open && player_row == 0;
    (next_exit_open, stage_cleared)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_gold_quota_and_top_row_escape() {
        assert_eq!(gold_escape_ready(3, false, 0), (false, false));
        assert_eq!(gold_escape_ready(0, false, 4), (true, false));
        assert_eq!(gold_escape_ready(0, false, 0), (true, true));
        assert_eq!(gold_escape_ready(2, true, 0), (true, true));
        assert_eq!(gold_escape_ready(2, true, 5), (true, false));
    }
}
