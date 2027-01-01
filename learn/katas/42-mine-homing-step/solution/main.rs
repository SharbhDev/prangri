/// Steps a homing mine coordinate toward `target_pos` by at most `max_step`.
/// Returns `mine_pos` unchanged when `max_step <= 0`.
pub fn step_mine_axis(mine_pos: i32, target_pos: i32, max_step: i32) -> i32 {
    if max_step <= 0 {
        return mine_pos;
    }
    let step = i64::from(max_step);
    let delta = (i64::from(target_pos) - i64::from(mine_pos)).clamp(-step, step);
    (i64::from(mine_pos) + delta) as i32
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::step_mine_axis;

    #[test]
    fn steps_homing_mine_toward_target_within_max_step() {
        assert_eq!(step_mine_axis(10, 20, 0), 10);
        assert_eq!(step_mine_axis(10, 20, -3), 10);
        assert_eq!(step_mine_axis(10, 20, 4), 14);
        assert_eq!(step_mine_axis(10, 12, 5), 12);
        assert_eq!(step_mine_axis(10, -10, 6), 4);
        assert_eq!(step_mine_axis(i32::MIN, i32::MAX, 5), i32::MIN + 5);
    }
}
