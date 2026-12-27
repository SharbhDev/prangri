pub fn balanced_clips(ops: &[i8]) -> bool {
    let mut depth: u32 = 0;
    for &op in ops {
        if op > 0 {
            depth = match depth.checked_add(1) {
                Some(d) => d,
                None => return false,
            };
        } else if op < 0 {
            depth = match depth.checked_sub(1) {
                Some(d) => d,
                None => return false,
            };
        }
    }
    depth == 0
}

#[test]
fn rejects_cross_band_clip_pop_and_tracks_balance() {
    assert!(balanced_clips(&[1, 1, -1, -1]));
    assert!(!balanced_clips(&[-1]));
    assert!(!balanced_clips(&[1, -1, -1, 1]));
    assert!(!balanced_clips(&[1]));
}
