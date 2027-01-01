//! Unit tests for `srx-gui-shadow` CLI bounds and `K-INV-12` scrubbing.

use super::*;

#[test]
fn collect_args_enforces_count_and_size_bounds() {
    let ok = collect_args([OsString::from("gates"), OsString::from("--json")]);
    assert!(ok.is_ok());

    let too_many: Vec<OsString> = (0..=MAX_CLI_ARGS)
        .map(|i| OsString::from(format!("arg-{i}")))
        .collect();
    assert!(collect_args(too_many).is_err());

    let oversized = [OsString::from("x".repeat(cli_guard::MAX_CLI_ARG_BYTES + 1))];
    assert!(collect_args(oversized).is_err());
}

#[cfg(unix)]
#[test]
fn collect_args_rejects_non_utf8() {
    use std::os::unix::ffi::OsStringExt as _;
    assert!(collect_args([OsString::from_vec(vec![0xFF, 0xFE])]).is_err());
}

#[test]
fn clean_token_scrubs_ansi_kv_pem_and_url_userinfo() {
    let cases = [
        ("\x1b[31mghp_\x1b[31msecret999", "secret999"),
        ("token=-----BEGIN PRIVATE KEY-----xyz", "PRIVATE KEY"),
        ("https://alice:pw99@host/path", "pw99"),
    ];
    for (raw, leak) in cases {
        let cleaned = clean_token(raw);
        assert!(
            cleaned.contains(cli_guard::REDACTED_TAG)
                && !cleaned.contains(leak)
                && !cleaned.contains('\x1b'),
            "leak remained in: {cleaned}"
        );
    }
}

#[test]
fn numeric_flag_parsers_validate_values() {
    let args = vec!["--width".to_owned(), "1280".to_owned()];
    let mut idx = 0usize;
    assert_eq!(parse_next_u32(&args, &mut idx, "--width"), Ok(1280));
    assert!(parse_next_u32(&args, &mut idx, "--width").is_err());

    let usize_args = vec!["--max-bytes".to_owned(), "4096".to_owned()];
    let mut usize_idx = 0usize;
    assert_eq!(
        parse_next_usize(&usize_args, &mut usize_idx, "--max-bytes"),
        Ok(4096)
    );
    let bad = vec!["--max-bytes".to_owned(), "bad".to_owned()];
    let mut bad_idx = 0usize;
    assert!(parse_next_usize(&bad, &mut bad_idx, "--max-bytes").is_err());

    let u8_args = vec!["--backdrop".to_owned(), "3".to_owned()];
    let mut u8_idx = 0usize;
    assert_eq!(
        morph::parse_next_u8(&u8_args, &mut u8_idx, "--backdrop", 3),
        Ok(3)
    );
    let u8_oob = vec!["--backdrop".to_owned(), "4".to_owned()];
    let mut u8_oob_idx = 0usize;
    assert!(morph::parse_next_u8(&u8_oob, &mut u8_oob_idx, "--backdrop", 3).is_err());
    let u8_bad = vec!["--backdrop".to_owned(), "bad".to_owned()];
    let mut u8_bad_idx = 0usize;
    assert!(morph::parse_next_u8(&u8_bad, &mut u8_bad_idx, "--backdrop", 3).is_err());
}
