/// Scores sealed conduit segments plus overflow and cross-pipe bonuses once quota is met.
pub fn conduit_flow_bonus(segments: u32, quota: u32, crosses: u32) -> u32 {
    if quota == 0 || segments < quota {
        return 0;
    }
    segments
        .saturating_mul(100)
        .saturating_add((segments - quota).saturating_mul(150))
        .saturating_add(crosses.saturating_mul(250))
}

#[cfg(test)]
mod tests {
    use super::conduit_flow_bonus;

    #[test]
    fn scores_conduit_quota_overflow_and_crosses() {
        assert_eq!(conduit_flow_bonus(10, 0, 2), 0);
        assert_eq!(conduit_flow_bonus(9, 10, 2), 0);
        assert_eq!(conduit_flow_bonus(10, 10, 1), 1250);
        assert_eq!(conduit_flow_bonus(12, 10, 2), 2000);
        assert_eq!(conduit_flow_bonus(u32::MAX, 10, 5), u32::MAX);
    }
}

fn main() {}
