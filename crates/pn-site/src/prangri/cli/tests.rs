use super::*;

#[test]
fn validate_origin_and_base_path_block_injection() {
    assert!(validate_origin("https://prangri.dev").is_ok());
    assert!(validate_origin("https://tantrh.github.io").is_ok());
    assert!(validate_origin("https://prangri.dev:443").is_ok());
    assert!(validate_origin("http://[::1]:8080").is_ok());
    for bad in [
        "",
        "javascript:alert(1)",
        "https://",
        "https://prangri.dev/evil\n",
        "https://prangri.dev\u{202E}",
        "https://user@prangri.dev",
        "https://prangri.dev\\x",
        "https://prangri.dev/path",
        "https://prangri.dev:0",
        "https://prangri.dev:+80",
        "https://prangri.dev:99999",
        "https://-prangri.dev",
        "https://prangri..dev",
        "https://prangri.dev<script>",
        "https://[:::]",
        "https://prangri.dev\u{3164}",
        "https://prangri.dev\u{E0061}",
    ] {
        assert!(validate_origin(bad).is_err(), "origin must reject: {bad:?}");
    }

    assert!(validate_base_path("/").is_ok());
    assert!(validate_base_path("/prangri").is_ok());
    for bad in [
        "",
        "no-leading-slash",
        "//evil.example",
        "/../escape",
        "/prangri\\x",
        "/prangri\u{202E}",
        "/a?b",
        "/a#b",
    ] {
        assert!(
            validate_base_path(bad).is_err(),
            "base_path must reject: {bad:?}"
        );
    }
}

#[test]
fn parse_args_rejects_control_bidi_and_malformed_inputs() {
    assert!(validate_cli_path("--repo", Path::new("repo")).is_ok());
    assert!(validate_cli_path("--repo", Path::new("")).is_err());
    assert!(validate_cli_path("--repo", Path::new("repo\u{202E}x")).is_err());
    assert!(validate_cli_path("--repo", Path::new("repo\u{0085}x")).is_err());

    let bad_build = vec![
        "build".to_owned(),
        "--out".to_owned(),
        "dist".to_owned(),
        "--origin".to_owned(),
        "javascript:alert(1)".to_owned(),
    ];
    assert!(parse_args(&bad_build).is_err());

    let bad_check = vec![
        "check".to_owned(),
        "--base-path".to_owned(),
        "//evil.example".to_owned(),
    ];
    assert!(parse_args(&bad_check).is_err());

    let bad_deploy = vec![
        "deploy".to_owned(),
        "--dir".to_owned(),
        "dist".to_owned(),
        "--project".to_owned(),
        "   ".to_owned(),
    ];
    assert!(parse_args(&bad_deploy).is_err());

    for bad_args in [
        vec!["--help".to_owned(), "--extra".to_owned()],
        vec!["--version".to_owned(), "extra".to_owned()],
        vec![
            "build".to_owned(),
            "--help".to_owned(),
            "--extra".to_owned(),
        ],
        vec![
            "check".to_owned(),
            "--help".to_owned(),
            "--extra".to_owned(),
        ],
        vec![
            "deploy".to_owned(),
            "--help".to_owned(),
            "--dry-run".to_owned(),
        ],
        vec![
            "build".to_owned(),
            "--out".to_owned(),
            "dist".to_owned(),
            "--out".to_owned(),
            "dist2".to_owned(),
        ],
        vec![
            "build".to_owned(),
            "--out".to_owned(),
            "dist".to_owned(),
            "--fonts-dir".to_owned(),
            "   ".to_owned(),
        ],
        vec![
            "check".to_owned(),
            "--fonts-dir".to_owned(),
            "fonts\u{3164}x".to_owned(),
        ],
        vec![
            "deploy".to_owned(),
            "--dir".to_owned(),
            "dist".to_owned(),
            "--project".to_owned(),
            "prangri".to_owned(),
            "--dry-run".to_owned(),
            "--dry-run".to_owned(),
        ],
    ] {
        assert!(
            parse_args(&bad_args).is_err(),
            "expected CLI reject for {bad_args:?}"
        );
    }
}

#[test]
fn cli_bounds_reserved_paths_strict_origin_and_stderr_sanitization() -> Result<(), String> {
    let too_many: Vec<String> = (0..=MAX_CLI_ARGS).map(|i| format!("arg{i}")).collect();
    assert!(parse_args(&too_many).is_err());

    let huge = "p".repeat(MAX_CLI_ARG_BYTES + 1);
    assert!(parse_args(std::slice::from_ref(&huge)).is_err());
    assert!(parse_args(&["build".to_owned(), "--out".to_owned(), huge]).is_err());

    for bad_path in [
        "CON",
        "dist/NUL.html",
        "dist/COM1/index.html",
        "lpt9.txt",
        "CONIN$",
        "CONOUT$",
        "dist ",
        "dist.",
        "dist\u{FE00}",
        "dist\u{E0100}",
    ] {
        assert!(
            validate_cli_path("--out", Path::new(bad_path)).is_err(),
            "expected reserved/invisible path rejection: {bad_path:?}"
        );
    }
    assert!(validate_cli_path("--repo", Path::new(".")).is_ok());
    assert!(validate_cli_path("--repo", Path::new("../repo")).is_ok());

    for bad_origin in [
        "https://a.-b.dev",
        "https://a-.b.dev",
        "https://prangri.dev:080",
        "https://prangri.dev\u{FE00}",
    ] {
        assert!(
            validate_origin(bad_origin).is_err(),
            "expected origin rejection: {bad_origin:?}"
        );
    }
    let origin_err = validate_origin("https://prangri.dev\x1b[31m\u{202E}")
        .err()
        .ok_or_else(|| "expected origin error".to_owned())?
        .to_string();
    assert!(!origin_err.contains('\x1b'));
    assert!(!origin_err.contains('\u{202E}'));

    let base_err = validate_base_path("/prangri\x1b[31m\u{202E}")
        .err()
        .ok_or_else(|| "expected base_path error".to_owned())?
        .to_string();
    assert!(!base_err.contains('\x1b'));
    assert!(!base_err.contains('\u{202E}'));

    let dirty = "x\x1b[31m\x1b]0;t\x07\u{009B}2J\rline\n\t\u{202E}SRX-PQC-\x1b[31mSK1:sec1 Bearer  cf_tok -----begin private key-----\nMIIE\n-----end private key-----";
    let clean = sanitize_terminal_text(dirty);
    assert!(!clean.contains('\x1b'));
    assert!(!clean.contains('\r'));
    assert!(!clean.contains('\u{202E}'));
    assert!(!clean.contains("sec1"));
    assert!(!clean.contains("cf_tok"));
    assert!(!clean.contains("MIIE"));
    assert!(clean.contains("[REDACTED:K-INV-12]"));

    let long_utf8 = "é".repeat(MAX_STDERR_SANITIZE_BYTES);
    let trunc = sanitize_terminal_text(&long_utf8);
    assert!(trunc.ends_with(" ... [truncated]"));
    assert!(trunc.len() <= MAX_STDERR_SANITIZE_BYTES + " ... [truncated]".len());

    #[cfg(unix)]
    {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt as _;

        let non_utf8 = OsString::from_vec(vec![0xFF, 0xFE]);
        assert!(validate_cli_path("--dir", Path::new(&non_utf8)).is_err());
    }
    Ok(())
}

#[test]
fn sanitize_terminal_text_blocks_esc_csi_split_and_inner_csi_k_inv_12_bypasses() {
    let cases = [
        (
            "bare ESC split ghp",
            "err: gh\x1bp_topsecret123",
            "topsecret123",
        ),
        (
            "bare CSI split ghp",
            "err: gh\x1b[p_barecsi456",
            "barecsi456",
        ),
        (
            "C1 CSI split ghp",
            "err: gh\u{009B}p_c1split789",
            "c1split789",
        ),
        (
            "bare ESC split SRX",
            "err: SRX-SEC\x1bRET:srxleak001",
            "srxleak001",
        ),
        (
            "inner semicolon CSI inside secret",
            "err: ghp_abc\x1b[31;1mdef999",
            "def999",
        ),
        (
            "inner semicolon CSI inside Bearer",
            "err: Bearer \x1b[31;1mtok_xyz888",
            "tok_xyz888",
        ),
        (
            "unterminated CSI prefix before secret",
            "err: \x1b[31;ghp_csi_tail777",
            "csi_tail777",
        ),
    ];
    for (label, raw, secret_tail) in cases {
        let clean = sanitize_terminal_text(raw);
        assert!(
            !clean.contains(secret_tail),
            "{label}: leaked secret tail in {clean:?}"
        );
        assert!(
            !clean.contains('\x1b'),
            "{label}: leaked raw ESC in {clean:?}"
        );
        assert!(
            clean.contains("[REDACTED:K-INV-12]"),
            "{label}: missing redaction tag in {clean:?}"
        );
    }

    let mixed = "\x1b[31merr: ghp_plain111 and gh\x1bp_split222\x1b[0m";
    let clean_mixed = sanitize_terminal_text(mixed);
    assert_eq!(
        clean_mixed,
        "err: [REDACTED:K-INV-12] and [REDACTED:K-INV-12]"
    );

    assert_eq!(
        sanitize_terminal_text("plain \x1b(Btext\x1b[31m ok\x1b[0m"),
        "plain text ok"
    );
}

#[test]
fn sanitize_terminal_text_blocks_csi_hyphen_colon_and_pem_bypasses() {
    for (label, raw, leak) in [
        ("CSI hyphen sk-ant", "sk\x1b[-ant-secret789", "secret789"),
        ("CSI hyphen sk-proj", "sk\x1b[-proj-secret789", "secret789"),
        (
            "CSI hyphen SRX-SECRET",
            "SRX\x1b[-SECRET:topsecret",
            "topsecret",
        ),
        (
            "CSI colon SRX-SECRET",
            "SRX-SECRET\x1b[:topsecret",
            "topsecret",
        ),
        (
            "CSI before PEM header",
            "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_secret_body\n-----END PRIVATE KEY-----",
            "MIIE_secret_body",
        ),
        ("C1 CSI bare ghp", "gh\u{009B}p_secret123", "secret123"),
        (
            "C1 CSI hyphen sk-ant",
            "sk\u{009B}-ant-secret789",
            "secret789",
        ),
        (
            "raw_soft bare ESC split + CSI tail",
            "err: gh\x1bp_m40one \x1b[31;ghp_m40two",
            "m40one",
        ),
        (
            "raw_soft CSI tail",
            "err: gh\x1bp_m40one \x1b[31;ghp_m40two",
            "m40two",
        ),
        (
            "raw_soft bare CSI + CSI tail",
            "err: gh\x1b[p_m40bare \x1b[31;ghp_m40tail",
            "m40bare",
        ),
        (
            "raw_soft CSI hyphen + CSI tail",
            "err: sk\x1b[-ant-m40ant \x1b[31;ghp_m40tail2",
            "m40ant",
        ),
        (
            "raw_soft CSI colon + CSI tail",
            "err: SRX-SECRET\x1b[:m40col \x1b[31;ghp_m40tail3",
            "m40col",
        ),
        (
            "raw_soft inner semicolon CSI + CSI tail",
            "err: ghp_abc\x1b[31;1mm40semi \x1b[31;ghp_m40tail4",
            "m40semi",
        ),
        (
            "raw_std ANSI-split URL + CSI tail",
            "err: ht\x1b[31mtps://alice:m40urlpw@host.test/a \x1b[31;ghp_m40tail5",
            "m40urlpw",
        ),
    ] {
        let clean = sanitize_terminal_text(raw);
        assert!(!clean.contains(leak), "{label}: leaked secret in {clean:?}");
        assert!(!clean.contains("PRIVATE KEY"), "{label}: leaked PEM header");
        assert!(!clean.contains('\x1b'), "{label}: leaked raw ESC");
        assert!(
            clean.contains("[REDACTED:K-INV-12]"),
            "{label}: missing redaction tag in {clean:?}"
        );
    }

    assert_eq!(
        sanitize_terminal_text("\x1b[H\x1b[2J\x1b[31mhello\x1b[0m"),
        "hello"
    );
    assert_eq!(sanitize_terminal_text("\x1b[?25lready\x1b[?25h"), "ready");
}

#[test]
fn sanitize_terminal_text_and_validate_cli_path_block_kv_pem_url_and_reserved_paths() {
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
                && out.contains("[REDACTED:K-INV-12]"),
            "leaked {leak:?} in {out:?} for {sample:?}"
        );
    }

    for bad in [
        "COM0",
        "LPT0.html",
        "CON .html",
        " out",
        "out:ads",
        "out*.html",
        "out?.html",
        "out|a",
        "out\"a",
        "out<a",
        "out>a",
    ] {
        assert!(
            validate_cli_path("--out", Path::new(bad)).is_err(),
            "expected reserved/illegal path rejection for {bad:?}"
        );
    }
}
