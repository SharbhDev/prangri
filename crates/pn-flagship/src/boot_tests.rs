use super::boot_terminal::{
    MAX_STDERR_SANITIZE_BYTES, REDACTED_TAG, is_unsafe_cli_char, sanitize_terminal_text,
    strip_terminal_escapes,
};
use super::*;

#[test]
fn parse_cli_args_rejects_duplicate_empty_flag_dir_reserved_and_invisible_paths() {
    assert_eq!(parse_cli_args(&[]), Ok(BootCommand::Stdout));
    assert_eq!(
        parse_cli_args(&["--out".to_owned(), "boot.js".to_owned()]),
        Ok(BootCommand::Out("boot.js".to_owned()))
    );
    assert_eq!(
        parse_cli_args(&["--out=target/boot.js".to_owned()]),
        Ok(BootCommand::Out("target/boot.js".to_owned()))
    );
    assert_eq!(
        parse_cli_args(&["--help".to_owned()]),
        Ok(BootCommand::Help)
    );
    assert_eq!(parse_cli_args(&["-h".to_owned()]), Ok(BootCommand::Help));
    assert_eq!(
        parse_cli_args(&["--version".to_owned()]),
        Ok(BootCommand::Version)
    );
    assert_eq!(parse_cli_args(&["-V".to_owned()]), Ok(BootCommand::Version));

    for bad in [
        vec!["--out".to_owned()],
        vec![
            "--out".to_owned(),
            "a.js".to_owned(),
            "--out".to_owned(),
            "b.js".to_owned(),
        ],
        vec!["--out=a.js".to_owned(), "--out=b.js".to_owned()],
        vec!["--out".to_owned(), "   ".to_owned()],
        vec!["--out".to_owned(), "--flag".to_owned()],
        vec!["--out".to_owned(), "dir/".to_owned()],
        vec!["--out".to_owned(), "dir\\".to_owned()],
        vec!["--out".to_owned(), "..".to_owned()],
        vec!["--out".to_owned(), ".".to_owned()],
        vec!["--out".to_owned(), "boot\u{E0061}.js".to_owned()],
        vec!["--out".to_owned(), "boot\u{FE0F}.js".to_owned()],
        vec!["--unknown".to_owned()],
    ] {
        assert!(
            parse_cli_args(&bad).is_err(),
            "expected parse_cli_args to reject {bad:?}"
        );
    }
}

#[test]
fn write_atomic_nofollow_rejects_empty_directory_and_reserved_paths() -> io::Result<()> {
    assert!(write_atomic_nofollow(Path::new(""), b"x").is_err());
    assert!(write_atomic_nofollow(Path::new("."), b"x").is_err());
    assert!(write_atomic_nofollow(Path::new(".."), b"x").is_err());
    for reserved in [
        "CON",
        "nul.js",
        "sub/PRN.txt",
        "COM1",
        "sub/lpt9.js",
        "boot.js:stream",
        "boot.js.",
        "boot.js ",
    ] {
        assert!(
            validate_out_path_arg(reserved).is_err(),
            "expected validate_out_path_arg to reject {reserved:?}"
        );
        assert!(
            write_atomic_nofollow(Path::new(reserved), b"x").is_err(),
            "expected write_atomic_nofollow to reject {reserved:?}"
        );
    }
    assert!(validate_out_path_arg("dist/con_boot.js").is_ok());

    let dir = std::env::temp_dir().join(format!("pn-flagship-dir-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    assert!(write_atomic_nofollow(&dir, b"x").is_err());
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[cfg(unix)]
#[test]
fn write_atomic_nofollow_rejects_symlink_ancestor_before_mkdir() -> io::Result<()> {
    let base = std::env::temp_dir().join(format!("pn-flagship-cli-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let real = base.join("real");
    let link = base.join("link");
    fs::create_dir_all(&real)?;
    std::os::unix::fs::symlink(&real, &link)?;

    let nested = link.join("sub").join("boot.js");
    assert!(write_atomic_nofollow(&nested, b"console.log(1);").is_err());
    assert!(!real.join("sub").exists());

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[cfg(unix)]
#[test]
fn write_atomic_nofollow_rejects_existing_dir_under_symlink_ancestor() -> io::Result<()> {
    use std::os::unix::fs::symlink;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base =
        std::env::temp_dir().join(format!("pn-flagship-exanc-{}-{nanos}", std::process::id()));
    let outside = base.join("outside");
    let existing_sub = outside.join("existing_sub");
    let link = base.join("link");
    fs::create_dir_all(&existing_sub)?;
    symlink(&outside, &link)?;

    let existing_target = link.join("existing_sub").join("boot.js");
    assert!(write_atomic_nofollow(&existing_target, b"escape").is_err());
    assert!(!existing_sub.join("boot.js").exists());

    let nested_target = link.join("existing_sub").join("new_sub").join("boot.js");
    assert!(write_atomic_nofollow(&nested_target, b"escape").is_err());
    assert!(!existing_sub.join("new_sub").exists());

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn cli_enforces_bounds_non_utf8_and_sanitizes_escape_split_stderr() {
    let too_many: Vec<std::ffi::OsString> = (0..=MAX_CLI_ARGS)
        .map(|i| std::ffi::OsString::from(format!("arg{i}")))
        .collect();
    assert!(collect_cli_args(too_many).is_err());

    let oversized = "a".repeat(MAX_CLI_ARG_BYTES + 1);
    assert!(collect_cli_args([std::ffi::OsString::from(&oversized)]).is_err());
    assert!(validate_out_path_arg(&oversized).is_err());
    assert!(is_unsafe_cli_char('\u{E0100}'));
    assert!(validate_out_path_arg("out\u{E0100}.js").is_err());

    #[cfg(unix)]
    {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt as _;
        let non_utf8 = vec![OsString::from_vec(vec![0xFF, 0xFE])];
        assert!(collect_cli_args(non_utf8).is_err());
    }

    let raw = "a\x1b[31m\x1b]0;t\x07\u{009B}2J\u{009D}0;c1\u{009C}\r\n\t\u{202E}SRX-PQC-\x1b[31mSK1:s1 SRX-PQC-\u{009B}31mSK1:s2 SRX-PQC-\rSK1:s3 Bea\rrer tok_jwt -----BEGIN PRIVATE KEY-----\nMIIE\n-----END PRIVATE KEY-----";
    let clean = sanitize_terminal_text(raw);
    assert!(clean.contains('\n'));
    assert!(clean.contains('\t'));
    assert!(clean.contains(REDACTED_TAG));
    for forbidden in [
        "\x1b", "\u{009B}", "\u{009D}", "\u{009C}", "\r", "\u{202E}", "s1", "s2", "s3", "tok_jwt",
        "MIIE",
    ] {
        assert!(
            !clean.contains(forbidden),
            "leaked {forbidden:?} in {clean:?}"
        );
    }

    let long_utf8 = "é".repeat(MAX_STDERR_SANITIZE_BYTES);
    let trunc = sanitize_terminal_text(&long_utf8);
    assert!(trunc.ends_with(" ... [truncated]"));
    assert!(trunc.len() <= MAX_STDERR_SANITIZE_BYTES + " ... [truncated]".len());
}

#[test]
fn sanitize_terminal_text_handles_malformed_csi_nf_bare_esc_and_chained_bearer() {
    assert_eq!(
        strip_terminal_escapes("\x1b(B\x1b#8\x1b%G\x1b\n\x1b ok\x1b\x1b[31m!"),
        "\n ok!"
    );
    assert_eq!(
        sanitize_terminal_text("\x1b[31\nsk_live_csi_newline"),
        "\n[REDACTED:K-INV-12]"
    );
    assert_eq!(
        sanitize_terminal_text("\u{009B}31 sk_live_c1_space"),
        " [REDACTED:K-INV-12]"
    );
    assert_eq!(
        sanitize_terminal_text("SRX-PQC-\x1b(BSK1:nf_secret"),
        "[REDACTED:K-INV-12]"
    );
    assert_eq!(
        sanitize_terminal_text("\x1b\nsk_live_bare_esc"),
        "\n[REDACTED:K-INV-12]"
    );
    assert_eq!(
        sanitize_terminal_text("auth_bearer Bearer secret_jwt"),
        "auth_bearer [REDACTED:K-INV-12]"
    );
    assert_eq!(
        sanitize_terminal_text("hdr=Bearer tok_eq"),
        "hdr=[REDACTED:K-INV-12]"
    );
    for (sample, leak) in [
        ("Bearer  tok_two_spaces", "tok_two_spaces"),
        ("Bearer\ttok_tab", "tok_tab"),
        ("bearer \t tok_mixed", "tok_mixed"),
        ("Authorization: Bearer Bearer real_secret", "real_secret"),
        (
            "Authorization: Bearer -----BEGIN PRIVATE KEY-----\nMIIE\n-----END PRIVATE KEY-----",
            "MIIE",
        ),
    ] {
        let out = sanitize_terminal_text(sample);
        assert!(
            !out.contains(leak) && out.contains(REDACTED_TAG),
            "leaked {leak:?} in {out:?}"
        );
    }
    for (raw, leak) in [
        ("gh\x1bp_topsecret123", "topsecret123"),
        ("SRX-SEC\x1bRET:srxleak001", "srxleak001"),
        ("gh\x1b[p_barecsi456", "barecsi456"),
        ("gh\u{009B}p_c1split789", "c1split789"),
        ("sk\x1b[-ant-secret789", "secret789"),
        ("sk\x1b[-proj-secret789", "secret789"),
        ("SRX\x1b[-SECRET:topsecret", "topsecret"),
        ("SRX-SECRET\x1b[:topsecret", "topsecret"),
        (
            "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_secret_body\n-----END PRIVATE KEY-----",
            "MIIE_secret_body",
        ),
        ("sk\u{009B}-ant-secret789", "secret789"),
        ("ghp_abc\x1b[31;1mdef999", "def999"),
        ("err: gh\x1bp_m40one \x1b[31;ghp_m40two", "m40one"),
        ("err: gh\x1bp_m40one \x1b[31;ghp_m40two", "m40two"),
        ("err: gh\x1b[p_m40bare \x1b[31;ghp_m40tail", "m40bare"),
        ("err: sk\x1b[-ant-m40ant \x1b[31;ghp_m40tail2", "m40ant"),
        ("err: SRX-SECRET\x1b[:m40col \x1b[31;ghp_m40tail3", "m40col"),
        (
            "err: ghp_abc\x1b[31;1mm40semi \x1b[31;ghp_m40tail4",
            "m40semi",
        ),
        (
            "err: ht\x1b[31mtps://alice:m40urlpw@host.test/a \x1b[31;ghp_m40tail5",
            "m40urlpw",
        ),
    ] {
        let out = sanitize_terminal_text(raw);
        assert!(
            !out.contains(leak)
                && !out.contains("PRIVATE KEY")
                && !out.contains('\x1b')
                && out.contains(REDACTED_TAG),
            "leaked canary for {raw:?}: {out:?}"
        );
    }
    assert_eq!(
        sanitize_terminal_text("\x1b[31merr: ghp_plain111 and gh\x1bp_split222\x1b[0m"),
        "err: [REDACTED:K-INV-12] and [REDACTED:K-INV-12]"
    );
    assert_eq!(
        sanitize_terminal_text("\x1b[H\x1b[2J\x1b[31mhello\x1b[0m"),
        "hello"
    );
}

#[test]
fn sanitize_terminal_text_and_out_path_block_kv_pem_url_userinfo_and_reserved_paths() {
    for (sample, leak) in [
        ("password=hunter2", "hunter2"),
        ("token=xyz_tok", "xyz_tok"),
        ("api_key: abc_key", "abc_key"),
        ("secret=topsecret", "topsecret"),
        ("Authorization: raw_secret", "raw_secret"),
        ("pass\x1b[31mword=hunter_ansi", "hunter_ansi"),
        (
            "Authorization: -----BEGIN PRIVATE KEY-----\nMIIE_kv_pem\n-----END PRIVATE KEY-----",
            "MIIE_kv_pem",
        ),
        (
            "password=-----BEGIN PRIVATE KEY-----\nMIIE_pw_pem\n-----END PRIVATE KEY-----",
            "MIIE_pw_pem",
        ),
        ("https://user:pw@host.test/a", "user:pw"),
        ("https://user\x1b[31m:pw@host.test/a", "pw@"),
        ("https:\x1b[31m//user:splitpw@host.test/a", "splitpw"),
    ] {
        let out = sanitize_terminal_text(sample);
        assert!(
            !out.contains(leak)
                && !out.contains("PRIVATE KEY")
                && !out.contains('\x1b')
                && out.contains(REDACTED_TAG),
            "leaked {leak:?} in {out:?} for {sample:?}"
        );
    }

    for bad in [
        "CONIN$",
        "CONOUT$",
        "COM0",
        "LPT0.js",
        " out.js",
        "out*.js",
        "out?.js",
        "out|a.js",
        "out\"a.js",
        "out<a.js",
        "out>a.js",
    ] {
        assert!(
            validate_out_path_arg(bad).is_err(),
            "expected reserved/illegal path rejection for {bad:?}"
        );
    }
}
