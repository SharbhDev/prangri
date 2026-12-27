pub fn valid_cell_rect(x: u16, y: u16, w: u16, h: u16, cols: u16, rows: u16) -> bool {
    x + w <= cols && y + h <= rows
}

#[test]
fn rejects_zero_area_or_out_of_bounds_cell_rect() {
    assert!(valid_cell_rect(2, 1, 4, 3, 80, 24));
    assert!(!valid_cell_rect(2, 1, 0, 3, 80, 24));
    assert!(!valid_cell_rect(2, 1, 4, 0, 80, 24));
    assert!(!valid_cell_rect(78, 1, 4, 3, 80, 24));
    assert!(!valid_cell_rect(u16::MAX, 1, 2, 1, 80, 24));
}
