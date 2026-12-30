/// Score a cleared canyon bridge: `500` base points plus `5` per remaining fuel percent
/// (clamped to `100`) plus `80` per depot destroyed (`saturating_add`/`saturating_mul`).
/// Return `0` if `bridge_cleared` is false.
pub fn score_canyon_bridge(bridge_cleared: bool, fuel_pct: u32, depots_hit: u32) -> u32 {
    if !bridge_cleared {
        return 0;
    }
    let fuel_bonus = fuel_pct.min(100).saturating_mul(5);
    let depot_bonus = depots_hit.saturating_mul(80);
    500u32.saturating_add(fuel_bonus).saturating_add(depot_bonus)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_bridge_clear_with_fuel_and_depot_bonus() {
        assert_eq!(score_canyon_bridge(false, 100, 3), 0);
        assert_eq!(score_canyon_bridge(true, 0, 0), 500);
        assert_eq!(score_canyon_bridge(true, 60, 2), 960);
        assert_eq!(score_canyon_bridge(true, 150, 1), 1_080);
        assert_eq!(score_canyon_bridge(true, 100, u32::MAX), u32::MAX);
    }
}
