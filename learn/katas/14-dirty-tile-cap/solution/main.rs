pub fn add_dirty_tiles(dirty_count: u32, added: u32, max_tiles: u32) -> Option<u32> {
    let next = dirty_count.checked_add(added)?;
    if next <= max_tiles { Some(next) } else { None }
}

#[test]
fn caps_dirty_tile_count_and_triggers_full_redraw() {
    assert_eq!(add_dirty_tiles(2, 3, 8), Some(5));
    assert_eq!(add_dirty_tiles(6, 3, 8), None);
    assert_eq!(add_dirty_tiles(u32::MAX, 1, u32::MAX), None);
    assert_eq!(add_dirty_tiles(0, 0, 0), Some(0));
}
