use super::*;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn capped_read_and_atomic_write_handle_regular_and_symlink_paths() -> io::Result<()> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("pn-shell-cli-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let out = dir.join("preview.ppm");
    write_atomic_nofollow(&out, b"P6\n1 1\n255\n\x00\x00\x00")?;
    assert_eq!(
        read_regular_file_capped_nofollow(&out, 64)?,
        b"P6\n1 1\n255\n\x00\x00\x00"
    );
    assert!(read_regular_file_capped_nofollow(&out, 4).is_err());

    #[cfg(unix)]
    {
        let link = dir.join("link.ppm");
        std::os::unix::fs::symlink(&out, &link)?;
        assert!(read_regular_file_capped_nofollow(&link, 64).is_err());
        assert!(write_atomic_nofollow(&link, b"bad").is_err());

        let outside = dir.join("outside");
        fs::create_dir_all(&outside)?;
        let dir_link = dir.join("escape");
        std::os::unix::fs::symlink(&outside, &dir_link)?;
        let nested = dir_link.join("sub").join("out.ppm");
        assert!(write_atomic_nofollow(&nested, b"nope").is_err());
        assert!(!outside.join("sub").exists());
        let target_file = outside.join("real.ppm");
        fs::write(&target_file, b"ok")?;
        assert!(read_regular_file_capped_nofollow(&dir_link.join("real.ppm"), 64).is_err());
    }

    #[cfg(windows)]
    {
        let outside = dir.join("outside_win");
        fs::create_dir_all(&outside)?;
        let junction = dir.join("junction_escape");
        let status = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&junction)
            .arg(&outside)
            .status()?;
        assert!(status.success(), "mklink /J failed");
        let target_file = outside.join("real.ppm");
        fs::write(&target_file, b"ok")?;
        assert!(ensure_safe_dir_nofollow(&junction).is_err());
        assert!(read_regular_file_capped_nofollow(&junction.join("real.ppm"), 64).is_err());
        assert!(write_atomic_nofollow(&junction.join("out.ppm"), b"nope").is_err());
        let _ = fs::remove_dir(&junction);
    }

    assert!(write_atomic_nofollow(Path::new("."), b"nope").is_err());
    assert!(write_atomic_nofollow(Path::new(".."), b"nope").is_err());

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn cli_rejects_trailing_help_version_duplicate_flags_and_empty_paths() {
    let mk = |items: &[&str]| items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(run_cli_code(&mk(&["--help", "extra"])), 1);
    assert_eq!(run_cli_code(&mk(&["--version", "extra"])), 1);
    assert_eq!(run_cli_code(&mk(&["gates", "--json", "--json"])), 1);
    assert_eq!(run_cli_code(&mk(&["showcase", "--verify", "--verify"])), 1);
    assert_eq!(run_cli_code(&mk(&["showcase", "--dump-ppm", ""])), 1);
    assert_eq!(
        run_cli_code(&mk(&["showcase", "--dump-ppm", "a", "--dump-ppm", "b"])),
        1
    );
    assert_eq!(run_cli_code(&mk(&["showcase", "--unknown"])), 1);
    assert_eq!(run_cli_code(&mk(&["morph-probe", "--json", "--json"])), 1);
    assert_eq!(
        run_cli_code(&mk(&["bench-compositor", "--json", "--json"])),
        1
    );
    assert_eq!(run_cli_code(&mk(&["bench-compositor", "--bogus"])), 1);
    assert_eq!(run_cli_code(&mk(&["preview-ppm", "--out", ""])), 1);
    assert_eq!(
        run_cli_code(&mk(&["preview-ppm", "--out", "a.ppm", "--out", "b.ppm"])),
        1
    );
    assert_eq!(
        run_cli_code(&mk(&["dump-state", "--width", "640", "--width", "800"])),
        2
    );
    assert_eq!(run_cli_code(&mk(&["replay", "--events", ""])), 2);
    assert_eq!(
        run_cli_code(&mk(&["replay", "--events", "a.json", "--events", "b.json"])),
        2
    );
}

#[test]
fn parse_expected_fnv1a_handles_prefixes_and_rejects_signed_or_malformed_hex() {
    assert_eq!(
        parse_expected_fnv1a("0x0123456789abcdef"),
        Some(0x0123_4567_89ab_cdef)
    );
    assert_eq!(parse_expected_fnv1a("  0XdeadBEEF  "), Some(0xdead_beef));
    assert_eq!(parse_expected_fnv1a("ff"), Some(0xff));
    assert_eq!(parse_expected_fnv1a("+1234"), None);
    assert_eq!(parse_expected_fnv1a("0x+1234"), None);
    assert_eq!(parse_expected_fnv1a("-1"), None);
    assert_eq!(parse_expected_fnv1a("0x"), None);
    assert_eq!(parse_expected_fnv1a(""), None);
    assert_eq!(parse_expected_fnv1a("10000000000000000"), None);
    assert_eq!(parse_expected_fnv1a("0x123g"), None);
}

#[test]
fn chrome_posture_flag_parses_and_rejects_duplicates_and_invalid_values() {
    let mk = |items: &[&str]| items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        run_cli_code(&mk(&["dump-state", "--chrome-posture", "quiet"])),
        0
    );
    assert_eq!(
        run_cli_code(&mk(&["dump-state", "--chrome-posture", "pinned"])),
        0
    );
    assert_eq!(
        run_cli_code(&mk(&["dump-state", "--chrome-posture", "bogus"])),
        2
    );
    assert_eq!(
        run_cli_code(&mk(&["dump-state", "--chrome-posture", "quiet\u{202E}"])),
        2
    );
    assert_eq!(
        run_cli_code(&mk(&[
            "dump-state",
            "--chrome-posture",
            "quiet",
            "--chrome-posture",
            "pinned"
        ])),
        2
    );
    assert_eq!(
        run_cli_code(&mk(&["preview-ppm", "--chrome-posture", "bogus"])),
        1
    );
}

#[test]
fn cli_enforces_arg_caps_strict_unsigned_ints_safe_paths_and_scrubbed_errors() {
    let mk = |items: &[&str]| items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();

    let too_many: Vec<String> = std::iter::once("dump-state".to_owned())
        .chain((0..MAX_CLI_ARGS).map(|_| "--cvd".to_owned()))
        .collect();
    assert_eq!(run_cli_code(&too_many), 2);

    let huge = "a".repeat(MAX_CLI_ARG_BYTES + 1);
    assert_eq!(run_cli_code(&["preview-ppm".to_owned(), huge.clone()]), 1);
    assert_eq!(run_cli_code(&["dump-state".to_owned(), huge]), 2);

    for bad_path in [
        "   ",
        " out.ppm",
        "out.ppm ",
        "out.ppm.",
        "out\0.ppm",
        "out\u{202E}.ppm",
        "out\u{3164}.ppm",
        "CON",
        "NUL.ppm",
        "COM1",
        "CONIN$.ppm",
        "bad*.ppm",
        "bad?.ppm",
        "bad|a.ppm",
        "sub/ads:stream.ppm",
    ] {
        assert_eq!(
            run_cli_code(&mk(&["preview-ppm", "--out", bad_path])),
            1,
            "expected preview-ppm path rejection for {bad_path:?}"
        );
        assert_eq!(
            run_cli_code(&mk(&["dump-state", "--out", bad_path])),
            2,
            "expected dump-state path rejection for {bad_path:?}"
        );
    }

    assert_eq!(run_cli_code(&mk(&["dump-state", "--width", "+640"])), 2);
    assert_eq!(run_cli_code(&mk(&["dump-state", "--height", "+360"])), 2);
    assert_eq!(
        run_cli_code(&mk(&["dump-state", "--max-bytes", "+1024"])),
        2
    );
    assert_eq!(run_cli_code(&mk(&["dump-state", "--max-ops", "+16"])), 2);
    assert_eq!(
        run_cli_code(&mk(&["preview-ppm", "--out", "a.ppm", "--width", "+640"])),
        1
    );
    assert_eq!(
        run_cli_code(&mk(&[
            "diff-ppm",
            "--left",
            "a.ppm",
            "--right",
            "b.ppm",
            "--tolerance",
            "+1"
        ])),
        1
    );
    assert_eq!(
        run_cli_code(&mk(&[
            "diff-ppm",
            "--left",
            "a.ppm",
            "--right",
            "b.ppm",
            "--max-ppm",
            "+10"
        ])),
        1
    );

    let scrubbed = sanitize_cli_err("bad ghp_cli_canary_1234567890 \x1b\u{202E}ok");
    assert!(
        !scrubbed.contains("cli_canary_1234567890"),
        "leaked secret: {scrubbed}"
    );
    assert!(
        !scrubbed
            .chars()
            .any(|c| c.is_control() || pn_core::is_unsafe_ui_char(c)),
        "leaked unsafe char: {scrubbed:?}"
    );
    assert!(sanitize_cli_err(&"z".repeat(1_024)).len() <= MAX_CLI_ERR_BYTES + 3);
}

#[test]
fn collect_bounded_args_caps_count_length_and_rejects_non_utf8() {
    let ok = collect_bounded_args([OsString::from("dump-state"), OsString::from("--cvd")]);
    assert_eq!(ok, Ok(vec!["dump-state".to_owned(), "--cvd".to_owned()]));

    let yielded = std::cell::Cell::new(0usize);
    let too_many_general = (0..(MAX_CLI_ARGS + 16))
        .inspect(|_| yielded.set(yielded.get() + 1))
        .map(|i| {
            if i == 0 {
                OsString::from("gates")
            } else {
                OsString::from("--json")
            }
        });
    let err = collect_bounded_args(too_many_general).err();
    assert_eq!(err.as_ref().map(|(code, _)| *code), Some(1));
    assert_eq!(yielded.get(), MAX_CLI_ARGS + 1);

    for cmd in ["dump-state", "replay"] {
        let too_many = std::iter::once(OsString::from(cmd))
            .chain((0..MAX_CLI_ARGS).map(|_| OsString::from("--cvd")));
        let err = collect_bounded_args(too_many).err();
        assert_eq!(err.as_ref().map(|(code, _)| *code), Some(2));
    }

    let huge = OsString::from("a".repeat(MAX_CLI_ARG_BYTES + 1));
    assert_eq!(
        collect_bounded_args([OsString::from("gates"), huge.clone()])
            .err()
            .map(|(code, _)| code),
        Some(1)
    );
    assert_eq!(
        collect_bounded_args([OsString::from("replay"), huge])
            .err()
            .map(|(code, _)| code),
        Some(2)
    );

    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt as _;
        let bad_utf8 = OsString::from_vec(vec![0xFF, b'a']);
        assert_eq!(
            collect_bounded_args([bad_utf8.clone()])
                .err()
                .map(|(code, _)| code),
            Some(1)
        );
        assert_eq!(
            collect_bounded_args([OsString::from("dump-state"), bad_utf8])
                .err()
                .map(|(code, _)| code),
            Some(2)
        );
    }
}

#[test]
fn sanitize_cli_err_strips_ansi_and_closes_k_inv_12_bypasses() {
    assert_eq!(sanitize_cli_err("err \x1b[31mred\x1b[0m"), "err red");

    for (sample, canary) in [
        ("err ghp_\x1b[31msecret_csi_canary", "secret_csi_canary"),
        ("err sk\x1b[-ant-secret789", "secret789"),
        ("err SRX-SECRET\x1b[:colon_canary", "colon_canary"),
        ("err Bea\u{200B}rer tok_inv_canary", "tok_inv_canary"),
        ("err \x1b]0;SRX-SECRET:osc_canary\x07", "osc_canary"),
        ("err ghp_abc\x1b[31;1mdef_semi_canary", "def_semi_canary"),
        ("err \x1b[31;ghp_csi_tail_canary", "csi_tail_canary"),
        (
            "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_secret_body\n-----END PRIVATE KEY-----",
            "MIIE_secret_body",
        ),
    ] {
        let clean = sanitize_cli_err(sample);
        assert!(!clean.contains(canary), "leaked {canary} in {clean:?}");
        assert!(!clean.contains('\x1b'), "leaked ESC in {clean:?}");
        assert!(!clean.contains("1m"), "leaked CSI tail in {clean:?}");
        assert!(
            !clean.contains("PRIVATE KEY"),
            "leaked PEM header in {clean:?}"
        );
        assert!(
            !clean.chars().any(pn_core::is_unsafe_ui_char),
            "leaked unsafe UI char in {clean:?}"
        );
        assert!(
            clean.contains("[REDACTED:secret]"),
            "missing redaction marker in {clean:?}"
        );
    }

    assert!(sanitize_cli_err(&"x".repeat(64 * 1024)).len() <= MAX_CLI_ERR_BYTES);
}
