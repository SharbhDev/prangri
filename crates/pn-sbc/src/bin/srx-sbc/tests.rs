use super::*;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn write_atomic_nofollow_writes_ppm_and_rejects_symlink() -> io::Result<()> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("pn-sbc-cli-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let out = dir.join("frame.ppm");
    write_atomic_nofollow(&out, b"P6\n1 1\n255\n\x00\x00\x00")?;
    assert!(out.is_file());

    #[cfg(unix)]
    {
        let victim = dir.join("victim.ppm");
        fs::write(&victim, "keep")?;
        let link = dir.join("link.ppm");
        std::os::unix::fs::symlink(&victim, &link)?;
        assert!(write_atomic_nofollow(&link, b"bad").is_err());
        assert_eq!(fs::read_to_string(&victim)?, "keep");

        let real_dir = dir.join("real_dir");
        fs::create_dir_all(&real_dir)?;
        let evil_link = dir.join("evil_link");
        std::os::unix::fs::symlink(&real_dir, &evil_link)?;
        let through_link = evil_link.join("nested").join("frame.ppm");
        assert!(write_atomic_nofollow(&through_link, b"bad").is_err());
        assert!(!real_dir.join("nested").exists());
    }

    assert!(write_atomic_nofollow(Path::new(""), b"bad").is_err());

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn sanitize_cli_token_strips_controls_bidi_invisibles_and_bounds_length() {
    let dirty = "ok\x1b\x7f\u{009B}\u{202E}\u{0600}\u{1BCA0}\u{E0041}end";
    assert_eq!(sanitize_cli_token(dirty), "okend");
    assert_eq!(
        sanitize_cli_token("ok\x1b[31m\x1b]0;spoof\x07\x1b(Bred"),
        "okred"
    );

    let huge = "x".repeat(8_192);
    let bounded = sanitize_cli_token(&huge);
    assert!(bounded.len() <= MAX_CLI_TOKEN_CHARS + 3);
    assert!(bounded.ends_with("..."));

    for (raw, leak) in [
        ("Bearer sbctok123", "sbctok123"),
        ("ghp_sbcsecret456", "sbcsecret456"),
        ("SRX-SECRET:sbcsrx789", "sbcsrx789"),
        ("password=sbcpw001", "sbcpw001"),
        ("https://alice:sbcurlpw@host.test/a", "sbcurlpw"),
        (
            "-----BEGIN PRIVATE KEY-----\nMIIE_sbcpem\n-----END PRIVATE KEY-----",
            "MIIE_sbcpem",
        ),
        ("err: gh\x1bp_one \x1b[31;ghp_two", "one"),
        ("err: gh\x1bp_one \x1b[31;ghp_two", "two"),
        ("err: ghp_abc\x1b[31;1mdef \x1b[31;ghp_tail", "def"),
        ("err: ghp_abc\x1b[31;1mdef \x1b[31;ghp_tail", "tail"),
    ] {
        let out = sanitize_cli_token(raw);
        assert!(
            !out.contains(leak)
                && !out.contains("PRIVATE KEY")
                && !out.contains('\x1b')
                && out.contains(sanitize::REDACTED_TAG),
            "leaked {leak:?} in {out:?} for {raw:?}"
        );
    }
}

#[test]
fn validate_out_path_rejects_whitespace_controls_bidi_and_windows_reserved_names() {
    assert!(validate_out_path("frame.ppm").is_ok());
    assert!(validate_out_path("/tmp/dir/frame.ppm").is_ok());
    for bad in [
        "",
        "   ",
        "frame\x00.ppm",
        "frame\u{202E}.ppm",
        "CON",
        "dir/NUL.ppm",
        "dir/CONIN$.ppm",
        "dir/COM0.ppm",
        "dir/LPT0.ppm",
        "dir/CON .ppm",
    ] {
        assert!(
            validate_out_path(bad).is_err(),
            "expected --out rejection for {bad:?}"
        );
    }
}
