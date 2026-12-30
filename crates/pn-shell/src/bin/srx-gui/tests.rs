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
