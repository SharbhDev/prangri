use super::{DEFAULT_ITERS, MAX_SOAK_ITERATIONS, parse_iters_from};

fn s(items: &[&str]) -> Vec<String> {
    items.iter().map(|v| (*v).to_owned()).collect()
}

#[test]
fn parses_valid_default_flag_and_help() {
    assert_eq!(parse_iters_from(&s(&[])), Ok(Some(DEFAULT_ITERS)));
    assert_eq!(parse_iters_from(&s(&["--iters", "42"])), Ok(Some(42)));
    assert_eq!(parse_iters_from(&s(&["--iters=99"])), Ok(Some(99)));
    assert_eq!(parse_iters_from(&s(&["--help"])), Ok(None));
    assert_eq!(parse_iters_from(&s(&["-h"])), Ok(None));
}

#[test]
fn rejects_duplicate_out_of_range_signed_and_trailing_help_args() {
    assert!(parse_iters_from(&s(&["--iters", "10", "--iters", "20"])).is_err());
    assert!(parse_iters_from(&s(&["--iters=10", "--iters=20"])).is_err());
    assert!(parse_iters_from(&s(&["--iters", "0"])).is_err());
    assert!(parse_iters_from(&s(&["--iters", "+10"])).is_err());
    assert!(parse_iters_from(&s(&["--iters="])).is_err());
    let over = (MAX_SOAK_ITERATIONS + 1).to_string();
    assert!(parse_iters_from(&s(&["--iters", &over])).is_err());
    assert!(parse_iters_from(&s(&["--help", "extra"])).is_err());
}

#[test]
fn sanitizes_control_and_bidi_characters_in_error_messages() {
    let err = match parse_iters_from(&s(&["\x1b[31m\u{202E}bad"])) {
        Err(e) => e,
        Ok(other) => panic!("expected error, got {other:?}"),
    };
    assert!(!err.contains('\x1b'));
    assert!(!err.contains('\u{202E}'));
    assert!(err.contains("\\u{001B}"));
    assert!(err.contains("\\u{202E}"));
}

#[test]
fn fidelity_probe_soak_iter_passes_zero_mismatches() {
    let live = super::probe_live_os_fidelity(0, 0);
    let (ops, mismatches) = super::run_fidelity_probe_soak_iter(live.snapshot, 0);
    assert!(ops >= 10, "expected >= 10 fidelity soak ops, got {ops}");
    assert_eq!(mismatches, 0, "expected zero fidelity soak mismatches");
}
