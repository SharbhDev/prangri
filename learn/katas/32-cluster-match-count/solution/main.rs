pub fn cluster_matches_three(
    grid: &[Option<u8>],
    cols: usize,
    rows: usize,
    start: (usize, usize),
) -> (usize, bool) {
    if cols == 0 || rows == 0 || cols.checked_mul(rows) != Some(grid.len()) {
        return (0, false);
    }
    let (sx, sy) = start;
    if sx >= cols || sy >= rows {
        return (0, false);
    }
    let Some(target) = grid[sy * cols + sx] else {
        return (0, false);
    };
    let mut seen = vec![false; grid.len()];
    let mut stack = vec![(sx, sy)];
    seen[sy * cols + sx] = true;
    let mut count = 0usize;
    while let Some((x, y)) = stack.pop() {
        count += 1;
        for (nx, ny) in [
            (x.wrapping_sub(1), y),
            (x + 1, y),
            (x, y.wrapping_sub(1)),
            (x, y + 1),
        ] {
            if nx < cols && ny < rows {
                let idx = ny * cols + nx;
                if !seen[idx] && grid[idx] == Some(target) {
                    seen[idx] = true;
                    stack.push((nx, ny));
                }
            }
        }
    }
    (count, count >= 3)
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
