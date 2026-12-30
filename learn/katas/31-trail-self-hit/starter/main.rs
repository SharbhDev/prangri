pub fn trail_hits_self(trail: &[(usize, usize)], next: (usize, usize)) -> bool {
    let _ = (trail, next);
    todo!("return true if next already appears in trail")
}

#[cfg(test)]
mod tests {
    use super::trail_hits_self;

    #[test]
    fn detects_trail_self_intersection() {
        let trail = [(2, 2), (2, 3), (3, 3)];
        assert!(trail_hits_self(&trail, (2, 3)));
        assert!(!trail_hits_self(&trail, (4, 3)));
        assert!(!trail_hits_self(&[], (2, 2)));
    }
}
