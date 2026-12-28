pub fn close_modal_focus(modal_open: bool, active_id: u32, prior_id: u32) -> u32 {
    let _ = (modal_open, prior_id);
    active_id
}

#[test]
fn escapes_modal_focus_trap_and_restores_prior_focus() {
    assert_eq!(close_modal_focus(true, 42, 7), 7);
    assert_eq!(close_modal_focus(true, 42, 0), 0);
    assert_eq!(close_modal_focus(false, 9, 3), 9);
}
