use super::*;
use std::env;

#[test]
fn abi_sync_check_and_hardened_io_caps() {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let dir = env::temp_dir().join(format!(
        "pn-xtask-abi-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    assert!(fs::create_dir_all(dir.join("wave2/demo/abi")).is_ok());
    assert!(fs::write(dir.join("VERSION"), "0.1.0\n").is_ok());
    assert!(
        fs::write(
            dir.join("wave2/demo/abi/demo.h"),
            "#define SRX_ABI_VERSION 1u\nint sn_demo(void);\n",
        )
        .is_ok()
    );

    assert!(sync(&dir).is_ok());
    assert!(check(&dir).is_ok());

    let hdr = dir.join("wave2/demo/abi/demo.h");
    assert!(read_regular_utf8_capped(&hdr, 8).is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let golden = dir.join(GOLDEN_REL);
        let real = dir.join("real-golden.yaml");
        assert!(fs::rename(&golden, &real).is_ok());
        assert!(symlink(&real, &golden).is_ok());
        assert!(check(&dir).is_err());
        assert!(sync(&dir).is_err());
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn json_escape_and_sbom_flags_and_symlink_ancestor_guards() {
    assert_eq!(
        json_escape("a\x00\x08\x0c\n\r\t\x1b\x7f\u{2028}\u{2029}\"\\"),
        r#"a\u0000\b\f\n\r\t\u001b\u007f\u2028\u2029\"\\"#
    );

    let root = Path::new(".");
    assert!(sbom(root, &["--check".to_owned(), "--check".to_owned()]).is_err());
    assert!(
        sbom(
            root,
            &[
                "--out".to_owned(),
                "a.json".to_owned(),
                "--out".to_owned(),
                "b.json".to_owned()
            ]
        )
        .is_err()
    );
    assert!(sbom(root, &["--out".to_owned(), String::new()]).is_err());
    assert!(sbom(root, &["--out".to_owned(), "bad\0.json".to_owned()]).is_err());
    assert!(sbom(root, &["--out".to_owned(), "bad\u{202E}.json".to_owned()]).is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let base = env::temp_dir().join(format!(
            "pn-xtask-abi-sym-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&base);
        let real = base.join("real");
        let link = base.join("link");
        assert!(fs::create_dir_all(&real).is_ok());
        assert!(symlink(&real, &link).is_ok());
        assert!(write_atomic_nofollow(&link.join("nested/out.json"), b"{}").is_err());
        assert!(!real.join("nested").exists());
        let _ = fs::remove_dir_all(&base);
    }
}

#[test]
fn prangri_lockfile_has_zero_external_crates() {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let dir = env::temp_dir().join(format!(
        "pn-xtask-lock-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    assert!(fs::create_dir_all(dir.join("crates/pn-core")).is_ok());
    assert!(fs::write(dir.join("VERSION"), "0.0.1\n").is_ok());
    assert!(fs::write(dir.join("LICENSE"), "Apache-2.0\n").is_ok());
    assert!(
        fs::write(
            dir.join("crates/pn-core/Cargo.toml"),
            "[package]\nname = \"pn-core\"\nversion = \"0.0.1\"\nlicense = \"Apache-2.0\"\n",
        )
        .is_ok()
    );

    let clean_lock = "version = 4\n\n[[package]]\nname = \"pn-core\"\nversion = \"0.0.1\"\n";
    assert!(fs::write(dir.join("Cargo.lock"), clean_lock).is_ok());
    assert!(sbom(&dir, &["--check".to_owned()]).is_ok());

    let crates_io_lock = concat!(
        "version = 4\n\n",
        "[[package]]\nname = \"pn-core\"\nversion = \"0.0.1\"\n\n",
        "[[package]]\nname = \"serde\"\nversion = \"1.0.217\"\n",
        "source = \"registry+https://github.com/rust-lang/crates.io-index\"\n",
        "checksum = \"deadbeef\"\n",
    );
    assert!(fs::write(dir.join("Cargo.lock"), crates_io_lock).is_ok());
    assert!(sbom(&dir, &["--check".to_owned()]).is_err());

    let rogue_lock = concat!(
        "version = 4\n\n",
        "[[package]]\nname = \"pn-core\"\nversion = \"0.0.1\"\n\n",
        "[[package]]\nname = \"rogue-crate\"\nversion = \"0.0.1\"\n",
    );
    assert!(fs::write(dir.join("Cargo.lock"), rogue_lock).is_ok());
    assert!(sbom(&dir, &["--check".to_owned()]).is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let real_lock = dir.join("real-Cargo.lock");
        assert!(fs::write(&real_lock, clean_lock).is_ok());
        assert!(fs::remove_file(dir.join("Cargo.lock")).is_ok());
        assert!(symlink(&real_lock, dir.join("Cargo.lock")).is_ok());
        assert!(sbom(&dir, &["--check".to_owned()]).is_err());
    }

    let _ = fs::remove_dir_all(&dir);
}
