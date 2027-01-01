/// Scores a slab drop crush bonus from crushed drones and cascade levels.
pub fn slab_crush_bonus(drones_crushed: u32, levels_dropped: u32) -> u32 {
    if drones_crushed == 0 || levels_dropped == 0 {
        return 0;
    }
    drones_crushed
        .saturating_mul(250)
        .saturating_mul(levels_dropped)
}

#[cfg(test)]
mod tests {
    use super::slab_crush_bonus;

    #[test]
    fn scores_slab_crush_and_multi_level_cascade_safely() {
        assert_eq!(slab_crush_bonus(0, 3), 0);
        assert_eq!(slab_crush_bonus(2, 0), 0);
        assert_eq!(slab_crush_bonus(2, 3), 1500);
        assert_eq!(slab_crush_bonus(u32::MAX, u32::MAX), u32::MAX);
    }
}

fn main() {}
