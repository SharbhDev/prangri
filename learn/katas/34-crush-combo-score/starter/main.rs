pub fn score_crush_chain(crushed: u32, wall_bonus: bool) -> u32 {
    let _ = (crushed, wall_bonus);
    0
}

#[cfg(test)]
mod tests {
    use super::score_crush_chain;

    #[test]
    fn scores_ice_block_crush_chain_with_wall_bonus() {
        assert_eq!(score_crush_chain(0, false), 0);
        assert_eq!(score_crush_chain(0, true), 100);
        assert_eq!(score_crush_chain(1, false), 400);
        assert_eq!(score_crush_chain(2, false), 1200);
        assert_eq!(score_crush_chain(3, true), 2900);
    }
}
