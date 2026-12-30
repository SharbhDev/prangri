//! Integration tests for the packaged `pn-gui` CLI (`ADR-0016`, `PN-ASSURE-03`, `K-INV-12`).

#![forbid(unsafe_code)]

use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const PN_GUI_BIN: &str = env!("CARGO_BIN_EXE_pn-gui");

fn temp_dir(tag: &str) -> std::path::PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    std::env::temp_dir().join(format!(
        "pn-gui-cli-{tag}-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ))
}

#[test]
fn pn_gui_version_and_help_exit_zero() {
    let ver = Command::new(PN_GUI_BIN).arg("--version").output();
    assert!(ver.is_ok());
    if let Ok(out) = ver {
        assert!(out.status.success());
        let stdout = String::from_utf8_lossy(&out.stdout);
        let want = concat!("pn-gui ", env!("CARGO_PKG_VERSION"));
        assert!(stdout.contains(want), "stdout={stdout:?}");
    }

    for flag in ["--help", "-h"] {
        let help = Command::new(PN_GUI_BIN).arg(flag).output();
        assert!(help.is_ok());
        if let Ok(out) = help {
            assert!(out.status.success(), "flag {flag} failed");
            let stdout = String::from_utf8_lossy(&out.stdout);
            assert!(stdout.contains("Usage: pn-gui"), "stdout={stdout:?}");
        }
    }
}

#[test]
fn pn_gui_headless_smoke_writes_valid_receipt() {
    let dir = temp_dir("smoke");
    let _ = fs::remove_dir_all(&dir);
    assert!(fs::create_dir_all(&dir).is_ok());
    let receipt = dir.join("receipt.json");

    let run = Command::new(PN_GUI_BIN)
        .args(["--headless-smoke", "--receipt"])
        .arg(&receipt)
        .output();
    assert!(run.is_ok());
    if let Ok(out) = run {
        assert!(out.status.success());
        let body = fs::read_to_string(&receipt).unwrap_or_default();
        assert!(body.contains("\"schema\": \"pn.first-hour.v1\""));
        assert!(body.contains("\"artifact\": \"pn-gui\""));
        assert!(body.contains("\"status\": \"fail\""));
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pn_gui_cli_scrubs_secrets_and_unsafe_chars_and_rejects_bad_args() {
    let hostile = "--bad=Bearer sk_live_supersecret1234567890\x1b[31m\u{202E}";
    let run = Command::new(PN_GUI_BIN).arg(hostile).output();
    assert!(run.is_ok());
    if let Ok(out) = run {
        assert!(!out.status.success());
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            !stderr.contains("sk_live_supersecret1234567890"),
            "secret leaked: {stderr:?}"
        );
        assert!(!stderr.contains('\x1b'), "ANSI ESC leaked: {stderr:?}");
        assert!(!stderr.contains('\u{202E}'), "BiDi char leaked: {stderr:?}");
    }

    for args in [
        ["--auto-close-ms", "600001"],
        ["--receipt", ""],
        ["--receipt", "--flag"],
    ] {
        let bad = Command::new(PN_GUI_BIN).args(args).output();
        assert!(bad.is_ok());
        if let Ok(out) = bad {
            assert!(!out.status.success(), "expected failure for {args:?}");
        }
    }
}

#[cfg(unix)]
#[test]
fn pn_gui_headless_smoke_rejects_symlink_receipt() {
    use std::os::unix::fs::symlink;
    let dir = temp_dir("symlink");
    let _ = fs::remove_dir_all(&dir);
    assert!(fs::create_dir_all(&dir).is_ok());
    let target = dir.join("target.json");
    let link = dir.join("link.json");
    assert!(fs::write(&target, b"preserve").is_ok());
    assert!(symlink(&target, &link).is_ok());

    let run = Command::new(PN_GUI_BIN)
        .args(["--headless-smoke", "--receipt"])
        .arg(&link)
        .output();
    assert!(run.is_ok());
    if let Ok(out) = run {
        assert!(!out.status.success());
    }
    assert_eq!(fs::read(&target).ok(), Some(b"preserve".to_vec()));
    let _ = fs::remove_dir_all(&dir);
}
