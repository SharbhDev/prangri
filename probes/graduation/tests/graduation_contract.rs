//! Contract tests for `pn-tv-soak` and `pn-w1-w5-bench`.

use pn_graduation::tv_soak::{MAX_SOAK_TICKS, TvSoakConfig, run_tv_soak};
use pn_graduation::w1_w5::{
    GraduationBenchReport, MAX_BENCH_ITERS, WorkloadBench, run_w1_w5_bench,
};

#[test]
fn tv_soak_and_w1_w5_graduation_harness_pass() -> Result<(), Box<dyn std::error::Error>> {
    let soak = run_tv_soak(TvSoakConfig {
        ticks: 180,
        simulated_hours: 72,
        ..TvSoakConfig::default()
    })?;
    let soak_json = soak.to_json();
    assert!(soak.passed, "tv soak failed: {soak_json}");
    assert_eq!(soak.scc_count, 1);
    assert_eq!(soak.unique_tiles_visited, soak.total_tiles);
    assert_eq!(soak.dead_end_events, 0);
    assert_eq!(soak.oled_violations, 0);
    assert_eq!(soak.overscan_violations, 0);
    assert!(soak_json.contains("\"mode\":\"accelerated-headless-tv\""));
    assert!(soak_json.contains("\"real_72h_kiosk_soak\":\"pending\""));

    let bench = run_w1_w5_bench(20)?;
    let bench_json = bench.to_json();
    assert!(bench.all_passed, "{bench_json}");
    assert_eq!(bench.workloads.len(), 5);
    assert!(bench_json.contains("\"mode\":\"cpu-headless-oracle\""));
    assert!(bench_json.contains("\"live_gpu_gpui_comparison\":\"pending\""));
    Ok(())
}

#[test]
fn graduation_harnesses_fail_closed_and_escape_json_controls() {
    assert!(run_w1_w5_bench(0).is_err());
    assert!(run_w1_w5_bench(MAX_BENCH_ITERS + 1).is_err());

    assert!(
        run_tv_soak(TvSoakConfig {
            ticks: 0,
            ..TvSoakConfig::default()
        })
        .is_err()
    );
    assert!(
        run_tv_soak(TvSoakConfig {
            ticks: MAX_SOAK_TICKS + 1,
            ..TvSoakConfig::default()
        })
        .is_err()
    );
    assert!(
        run_tv_soak(TvSoakConfig {
            viewport_w: 0,
            ..TvSoakConfig::default()
        })
        .is_err()
    );
    assert!(
        run_tv_soak(TvSoakConfig {
            viewport_h: 0,
            ..TvSoakConfig::default()
        })
        .is_err()
    );

    let report = GraduationBenchReport {
        all_passed: true,
        budget_us: 8_333,
        workloads: vec![WorkloadBench {
            id: "W1-dormant-0hz",
            iterations: 1,
            p50_us: 0,
            p99_us: 0,
            max_us: 0,
            passed: true,
            detail: "a\x00b\x08c\x0Cd\ne\x1Bf\"\\".to_owned(),
        }],
    };
    let json = report.to_json();
    assert!(!json.chars().any(|c| (c as u32) < 0x20));
    assert!(json.contains(r#"a\u0000b\bc\fd\ne\u001bf\"\\"#));
}

#[test]
fn graduation_clis_support_help_and_scrub_hostile_stderr() {
    use std::process::Command;

    const TV_BIN: &str = env!("CARGO_BIN_EXE_pn-tv-soak");
    const BENCH_BIN: &str = env!("CARGO_BIN_EXE_pn-w1-w5-bench");
    const HOSTILE: &str = "--bad=Bearer sk_live_supersecret1234567890\x1b[31m\u{202E}";

    for (bin, usage) in [
        (TV_BIN, "Usage: pn-tv-soak"),
        (BENCH_BIN, "Usage: pn-w1-w5-bench"),
    ] {
        for flag in ["--help", "-h"] {
            let out = Command::new(bin).arg(flag).output();
            assert!(out.is_ok());
            if let Ok(res) = out {
                assert!(res.status.success(), "{bin} {flag} failed");
                let stdout = String::from_utf8_lossy(&res.stdout);
                assert!(stdout.contains(usage), "stdout={stdout:?}");
            }
        }
        let bad = Command::new(bin).arg(HOSTILE).output();
        assert!(bad.is_ok());
        if let Ok(res) = bad {
            assert!(!res.status.success(), "{bin} accepted hostile flag");
            let stderr = String::from_utf8_lossy(&res.stderr);
            assert!(!stderr.contains("sk_live_supersecret1234567890"));
            assert!(!stderr.contains('\x1b'));
            assert!(!stderr.contains('\u{202E}'));
        }
    }
}

#[test]
fn graduation_clis_enforce_arg_bounds_strict_ints_and_ansi_k_inv_12_scrubbing() {
    use std::process::Command;

    const TV_BIN: &str = env!("CARGO_BIN_EXE_pn-tv-soak");
    const BENCH_BIN: &str = env!("CARGO_BIN_EXE_pn-w1-w5-bench");

    for bin in [TV_BIN, BENCH_BIN] {
        for (sample, canary) in [
            ("--bad=ghp_\x1b[31msecret_csi_canary", "secret_csi_canary"),
            ("--bad=sk\x1b[-ant-secret789", "secret789"),
            ("--bad=SRX-SECRET\x1b[:colon_canary", "colon_canary"),
            ("--bad=Bea\u{200B}rer tok_inv_canary", "tok_inv_canary"),
            ("--bad=\x1b]0;SRX-SECRET:osc_canary\x07", "osc_canary"),
            ("--bad=ghp_abc\x1b[31;1mdef_semi_canary", "def_semi_canary"),
            (
                "--bad=\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_secret_body\n-----END PRIVATE KEY-----",
                "MIIE_secret_body",
            ),
        ] {
            let out = Command::new(bin).arg(sample).output();
            assert!(out.is_ok());
            if let Ok(res) = out {
                assert!(!res.status.success(), "{bin} accepted {sample:?}");
                let stderr = String::from_utf8_lossy(&res.stderr);
                assert!(
                    !stderr.contains(canary),
                    "{bin} leaked {canary}: {stderr:?}"
                );
                assert!(!stderr.contains('\x1b'), "{bin} leaked ESC: {stderr:?}");
                assert!(!stderr.contains("1m"), "{bin} leaked CSI tail: {stderr:?}");
                assert!(
                    !stderr.contains("PRIVATE KEY"),
                    "{bin} leaked PEM header: {stderr:?}"
                );
                assert!(
                    !stderr
                        .trim_end_matches('\n')
                        .chars()
                        .any(pn_core::is_unsafe_ui_char),
                    "{bin} leaked unsafe char: {stderr:?}"
                );
                assert!(
                    stderr.contains("[REDACTED:secret]"),
                    "{bin} missing redaction marker: {stderr:?}"
                );
            }
        }

        let too_many: Vec<String> = (0..33).map(|_| "--help".to_owned()).collect();
        let out_many = Command::new(bin).args(&too_many).output();
        assert!(out_many.is_ok());
        if let Ok(res) = out_many {
            assert!(!res.status.success(), "{bin} accepted 33 args");
        }

        let huge = "a".repeat(4_097);
        let out_huge = Command::new(bin).arg(&huge).output();
        assert!(out_huge.is_ok());
        if let Ok(res) = out_huge {
            assert!(!res.status.success(), "{bin} accepted 4097-byte arg");
        }

        #[cfg(unix)]
        {
            use std::ffi::OsString;
            use std::os::unix::ffi::OsStringExt as _;

            let bad_utf8 = OsString::from_vec(vec![0xFF, b'x']);
            let out_utf8 = Command::new(bin).arg(&bad_utf8).output();
            assert!(out_utf8.is_ok());
            if let Ok(res) = out_utf8 {
                assert!(!res.status.success(), "{bin} accepted non-UTF-8 arg");
                let stderr = String::from_utf8_lossy(&res.stderr);
                assert!(
                    !stderr.contains("panicked at"),
                    "{bin} panicked: {stderr:?}"
                );
                assert!(
                    stderr.contains("UTF-8"),
                    "{bin} missing UTF-8 error: {stderr:?}"
                );
            }
        }
    }

    for args in [
        &["--help", "--ticks", "10"][..],
        &["--ticks", "10", "--ticks", "20"][..],
        &["--hours", "1", "--hours", "2"][..],
        &["--ticks", "+10"][..],
        &["--hours", "+1"][..],
    ] {
        let out = Command::new(TV_BIN).args(args).output();
        assert!(out.is_ok());
        if let Ok(res) = out {
            assert!(!res.status.success(), "pn-tv-soak accepted {args:?}");
        }
    }

    for args in [
        &["--help", "--iters", "10"][..],
        &["--iters", "10", "--iters", "20"][..],
        &["--iters", "+10"][..],
    ] {
        let out = Command::new(BENCH_BIN).args(args).output();
        assert!(out.is_ok());
        if let Ok(res) = out {
            assert!(!res.status.success(), "pn-w1-w5-bench accepted {args:?}");
        }
    }
}
