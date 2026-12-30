pub fn exit_unlock_progress(
    collected: u32,
    quota: u32,
    base_pts: u32,
    extra_pts: u32,
) -> (u32, bool, u32) {
    let remaining = quota.saturating_sub(collected);
    let unlocked = collected >= quota;
    let base_count = collected.min(quota);
    let extra_count = collected.saturating_sub(quota);
    let score = base_count
        .saturating_mul(base_pts)
        .saturating_add(extra_count.saturating_mul(extra_pts));
    (remaining, unlocked, score)
}

#[cfg(test)]
mod tests {
    use super::exit_unlock_progress;

    #[test]
    fn computes_quota_remaining_and_unlock() {
        assert_eq!(exit_unlock_progress(3, 8, 100, 150), (5, false, 300));
        assert_eq!(exit_unlock_progress(8, 8, 100, 150), (0, true, 800));
        assert_eq!(exit_unlock_progress(11, 8, 100, 150), (0, true, 1250));
        assert_eq!(exit_unlock_progress(2, 0, 100, 150), (0, true, 300));
    }
}
