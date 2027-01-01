/// Scores a slab drop crush bonus from crushed drones and cascade levels.
pub fn slab_crush_bonus(drones_crushed: u32, levels_dropped: u32) -> u32 {
    let _ = (drones_crushed, levels_dropped);
    0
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
