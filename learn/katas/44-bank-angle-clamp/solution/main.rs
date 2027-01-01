/// Clamps a light-disc bank angle in millidegrees to `[-max_mdeg, max_mdeg]`.
pub fn clamp_bank_angle_mdeg(angle_mdeg: i32, max_mdeg: i32) -> Option<i32> {
    if max_mdeg <= 0 {
        return None;
    }
    Some(angle_mdeg.clamp(-max_mdeg, max_mdeg))
}

#[cfg(test)]
mod tests {
    use super::clamp_bank_angle_mdeg;

    #[test]
    fn clamps_disc_bank_angle_fail_closed() {
        assert_eq!(clamp_bank_angle_mdeg(100, 0), None);
        assert_eq!(clamp_bank_angle_mdeg(100, -15), None);
        assert_eq!(clamp_bank_angle_mdeg(120, 450), Some(120));
        assert_eq!(clamp_bank_angle_mdeg(900, 450), Some(450));
        assert_eq!(clamp_bank_angle_mdeg(i32::MIN, 450), Some(-450));
    }
}

fn main() {}
