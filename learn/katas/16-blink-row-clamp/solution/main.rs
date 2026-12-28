pub fn blink_target_row(row: usize, step: usize, max_row: usize) -> Option<usize> {
    if step == 0 || row > max_row {
        return None;
    }
    row.checked_add(step).map(|r| r.min(max_row))
}

#[test]
fn clamps_phase_blink_row_fail_closed() {
    assert_eq!(blink_target_row(3, 2, 13), Some(5));
    assert_eq!(blink_target_row(12, 2, 13), Some(13));
    assert_eq!(blink_target_row(5, 0, 13), None);
    assert_eq!(blink_target_row(14, 2, 13), None);
    assert_eq!(blink_target_row(usize::MAX, 1, 13), None);
}
