/// Pushes a patron backward by push_mm and clamps at exit_mm, returning (pos, cleared).
pub fn push_patron_back(pos_mm: i32, push_mm: i32, exit_mm: i32) -> (i32, bool) {
    let next = pos_mm.saturating_sub(push_mm.max(0)).max(exit_mm);
    (next, next <= exit_mm)
}

#[cfg(test)]
mod tests {
    use super::push_patron_back;

    #[test]
    fn clamps_patron_push_and_flags_exit_clear() {
        assert_eq!(push_patron_back(500, -100, 0), (500, false));
        assert_eq!(push_patron_back(500, 200, 0), (300, false));
        assert_eq!(push_patron_back(100, 250, 0), (0, true));
        assert_eq!(push_patron_back(0, 10, 0), (0, true));
        assert_eq!(push_patron_back(i32::MIN + 5, 100, i32::MIN), (i32::MIN, true));
    }
}

fn main() {}
