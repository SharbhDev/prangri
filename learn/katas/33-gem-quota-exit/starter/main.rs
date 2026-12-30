pub fn exit_unlock_progress(
    collected: u32,
    quota: u32,
    base_pts: u32,
    extra_pts: u32,
) -> (u32, bool, u32) {
    let _ = (collected, quota, base_pts, extra_pts);
    (0, false, 0)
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
