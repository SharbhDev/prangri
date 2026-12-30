pub fn cluster_matches_three(
    grid: &[Option<u8>],
    cols: usize,
    rows: usize,
    start: (usize, usize),
) -> (usize, bool) {
    let _ = (grid, cols, rows, start);
    todo!("count 4-way connected same-color cluster and return (count, count >= 3)")
}

#[cfg(test)]
mod tests {
    use super::cluster_matches_three;

    #[test]
    fn counts_same_color_cluster_and_flags_match() {
        let grid = [
            Some(1), Some(1), Some(2),
            Some(1), Some(2), Some(2),
            None,    None,    Some(3),
        ];
        assert_eq!(cluster_matches_three(&grid, 3, 3, (0, 0)), (3, true));
        assert_eq!(cluster_matches_three(&grid, 3, 3, (2, 0)), (3, true));
        assert_eq!(cluster_matches_three(&grid, 3, 3, (2, 2)), (1, false));
        assert_eq!(cluster_matches_three(&grid, 3, 3, (0, 2)), (0, false));
        assert_eq!(cluster_matches_three(&grid, 3, 3, (3, 0)), (0, false));
        assert_eq!(cluster_matches_three(&grid, 2, 2, (0, 0)), (0, false));
    }
}
