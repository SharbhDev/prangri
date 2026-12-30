pub fn score_crush_chain(crushed: u32, wall_bonus: bool) -> u32 {
    let mut total = 0u32;
    for k in 0..crushed.min(8) {
        total = total.saturating_add(400u32.saturating_mul(1u32 << k.min(4)));
    }
    if wall_bonus {
        total = total.saturating_add(100);
    }
    total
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
