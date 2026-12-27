pub fn clamp_scroll_offset(offset: u64, content_h: u64, viewport_h: u64) -> u64 {
    let max_offset = content_h.saturating_sub(viewport_h);
    offset.min(max_offset)
}

#[test]
fn clamps_scroll_offset_without_overflow() {
    assert_eq!(clamp_scroll_offset(500, 1000, 200), 500);
    assert_eq!(clamp_scroll_offset(9999, 1000, 200), 800);
    assert_eq!(clamp_scroll_offset(50, 100, 400), 0);
}
