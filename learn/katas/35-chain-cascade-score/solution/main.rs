/// Compute the Vial Purge cascade score for clearing `cleared` total cells
/// (of which `viruses` are viruses) at cascade step `chain` (1-indexed).
/// Base points: `(cleared * 100 + viruses * 200) * chain`.
/// Return `0` if `cleared == 0` or `chain == 0`, saturating on overflow.
pub fn score_vial_chain(cleared: u32, viruses: u32, chain: u32) -> u32 {
    if cleared == 0 || chain == 0 {
        return 0;
    }
    let cell_pts = cleared.saturating_mul(100);
    let virus_pts = viruses.min(cleared).saturating_mul(200);
    cell_pts.saturating_add(virus_pts).saturating_mul(chain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_vial_cascade_chain_multiplier() {
        assert_eq!(score_vial_chain(0, 0, 1), 0);
        assert_eq!(score_vial_chain(4, 1, 0), 0);
        assert_eq!(score_vial_chain(4, 1, 1), 600);
        assert_eq!(score_vial_chain(5, 2, 3), 2_700);
        assert_eq!(score_vial_chain(u32::MAX, 1, 2), u32::MAX);
    }
}
