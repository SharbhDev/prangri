use super::{DEFAULT_ITERS, MAX_SOAK_ARGS, MAX_SOAK_ITERATIONS, cli_guard, parse_iters_from};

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
    let too_many: Vec<String> = (0..=MAX_SOAK_ARGS).map(|_| "--bad".to_owned()).collect();
    assert!(parse_iters_from(&too_many).is_err());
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

    let secret_err = match parse_iters_from(&s(&["--iters", "Bearer secret123 ghp_abc123456"])) {
        Err(e) => e,
        Ok(other) => panic!("expected error, got {other:?}"),
    };
    assert!(!secret_err.contains("secret123"));
    assert!(!secret_err.contains("ghp_abc123456"));
    assert!(secret_err.contains(cli_guard::REDACTED_TAG));
}

#[test]
fn cli_guard_strips_ansi_split_secrets_and_enforces_os_limits() {
    let cleaned = cli_guard::sanitize_terminal_text("err \x1b[31m\u{202E}ghp_\x1b[31msecret999");
    assert!(!cleaned.contains('\x1b'));
    assert!(!cleaned.contains("[31m"));
    assert!(!cleaned.contains('\u{202E}'));
    assert!(!cleaned.contains("secret999"));
    assert!(cleaned.contains(cli_guard::REDACTED_TAG));

    for (sample, leak) in [
        (
            "Authorization: -----BEGIN PRIVATE KEY-----\nMIIE_kv_pem\n-----END PRIVATE KEY-----",
            "MIIE_kv_pem",
        ),
        (
            "password=-----BEGIN PRIVATE KEY-----\nMIIE_pw_pem\n-----END PRIVATE KEY-----",
            "MIIE_pw_pem",
        ),
        ("https://user\x1b[31m:pw@host.test/a", "pw@"),
        ("https:\x1b[31m//user:splitpw@host.test/a", "splitpw"),
    ] {
        let out = cli_guard::sanitize_terminal_text(sample);
        assert!(
            !out.contains(leak)
                && !out.contains("PRIVATE KEY")
                && !out.contains('\x1b')
                && out.contains(cli_guard::REDACTED_TAG),
            "leaked {leak:?} in {out:?} for {sample:?}"
        );
    }

    let oversized = std::ffi::OsString::from("x".repeat(cli_guard::MAX_CLI_ARG_BYTES + 1));
    assert!(
        cli_guard::collect_cli_args_os([oversized], MAX_SOAK_ARGS, cli_guard::MAX_CLI_ARG_BYTES)
            .is_err()
    );
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let invalid = std::ffi::OsString::from_vec(vec![0xFF]);
        assert!(
            cli_guard::collect_cli_args_os([invalid], MAX_SOAK_ARGS, cli_guard::MAX_CLI_ARG_BYTES)
                .is_err()
        );
    }
}

#[test]
fn fidelity_probe_soak_iter_passes_zero_mismatches() {
    let live = super::probe_live_os_fidelity(0, 0);
    let (ops, mismatches) = super::run_fidelity_probe_soak_iter(live.snapshot, 0);
    assert!(ops >= 10, "expected >= 10 fidelity soak ops, got {ops}");
    assert_eq!(mismatches, 0, "expected zero fidelity soak mismatches");
}
