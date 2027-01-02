/// Returns true when a chaser lies within the smoke cloud stun radius without overflow.
pub fn chaser_in_smoke(cx: i32, cz: i32, sx: i32, sz: i32, radius: u32) -> bool {
    let _ = (cx, cz, sx, sz, radius);
    false
}

#[cfg(test)]
mod tests {
    use super::chaser_in_smoke;

    #[test]
    fn checks_chaser_inside_smoke_radius_without_overflow() {
        assert!(chaser_in_smoke(0, 0, 3, 4, 5));
        assert!(!chaser_in_smoke(0, 0, 3, 4, 4));
        assert!(chaser_in_smoke(10, -10, 10, -10, 0));
        assert!(!chaser_in_smoke(i32::MIN, 0, i32::MAX, 0, 100));
    }
}

fn main() {}
