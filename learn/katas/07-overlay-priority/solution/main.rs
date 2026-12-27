pub fn pop_overlay(stack: &mut Vec<(&'static str, bool)>) -> Option<&'static str> {
    if stack.last().is_some_and(|&(_, protected)| protected) {
        return None;
    }
    stack.pop().map(|(name, _)| name)
}

#[test]
fn blocks_pop_of_protected_safety_modal() {
    let mut s = vec![("palette", false), ("safety", true)];
    assert_eq!(pop_overlay(&mut s), None);
    assert_eq!(s.len(), 2);

    let mut s2 = vec![("safety", true), ("toast", false)];
    assert_eq!(pop_overlay(&mut s2), Some("toast"));
    assert_eq!(pop_overlay(&mut s2), None);
}
