/// Apply cannon damage to a hostage bunker door.
/// Subtracts `damage` from `hp` using saturating math and returns
/// `(next_hp, cracked_open)`, where `cracked_open` is `true` only when
/// `hp > 0` and `next_hp == 0`.
pub fn apply_bunker_hit(hp: u32, damage: u32) -> (u32, bool) {
    let next_hp = hp.saturating_sub(damage);
    (next_hp, hp > 0 && next_hp == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_cannon_hit_to_bunker_hp() {
        assert_eq!(apply_bunker_hit(3, 1), (2, false));
        assert_eq!(apply_bunker_hit(2, 2), (0, true));
        assert_eq!(apply_bunker_hit(1, 5), (0, true));
        assert_eq!(apply_bunker_hit(0, 1), (0, false));
        assert_eq!(apply_bunker_hit(2, 0), (2, false));
    }
}
