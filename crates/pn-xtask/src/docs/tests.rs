use super::{
    README_INV_END, README_INV_START, check_narrative_manifest, check_sovereignty_guards,
    read_dir_bounded, read_regular_utf8_capped, replace_sync_block, write_atomic_nofollow,
};
use std::env;
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

#[test]
fn sync_block_replaces_content_and_detects_drift() -> Result<(), String> {
    let input = format!("head\n{README_INV_START}\nstale\n{README_INV_END}\ntail\n");
    let updated = replace_sync_block(&input, README_INV_START, README_INV_END, "fresh")?;
    assert_eq!(
        updated,
        format!("head\n{README_INV_START}\nfresh\n{README_INV_END}\ntail\n")
    );
    assert_ne!(updated, input);

    let idempotent = replace_sync_block(&updated, README_INV_START, README_INV_END, "fresh")?;
    assert_eq!(idempotent, updated);

    assert!(replace_sync_block("no markers", README_INV_START, README_INV_END, "x").is_err());
    Ok(())
}

#[test]
fn hardened_io_enforces_caps_and_bounds() {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let dir = env::temp_dir().join(format!(
        "pn-xtask-docs-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    assert!(fs::create_dir_all(&dir).is_ok());
    let file = dir.join("doc.md");
    assert!(write_atomic_nofollow(&file, b"hello world").is_ok());
    assert_eq!(
        read_regular_utf8_capped(&file, 64).as_deref(),
        Ok("hello world")
    );
    assert!(read_regular_utf8_capped(&file, 4).is_err());

    let extra = dir.join("b.md");
    assert!(write_atomic_nofollow(&extra, b"ok").is_ok());
    assert!(read_dir_bounded(&dir, "tmp/", 1).is_err());
    assert_eq!(read_dir_bounded(&dir, "tmp/", 4).map(|v| v.len()), Ok(2));

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let link = dir.join("link.md");
        assert!(symlink(&file, &link).is_ok());
        assert!(read_regular_utf8_capped(&link, 64).is_err());
        assert!(write_atomic_nofollow(&link, b"nope").is_err());
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn sovereignty_guards_reject_retired_key_bare_codeowners_and_mit_manifests() {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let dir = env::temp_dir().join(format!(
        "pn-xtask-sov-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    assert!(fs::create_dir_all(dir.join(".srx")).is_ok());
    assert!(fs::create_dir_all(dir.join(".github")).is_ok());
    assert!(fs::create_dir_all(dir.join("crates/pn-demo")).is_ok());
    assert!(fs::create_dir_all(dir.join("fuzz")).is_ok());
    assert!(
        fs::write(
            dir.join(".srx/allowed_signers"),
            "sarvex@sharbh namespaces=\"file,git\" ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIFT4YLf2P+HKJipB0rJGdey15CWgiO5mDYHEycHkpEXP\n"
        )
        .is_ok()
    );
    assert!(fs::write(dir.join(".github/CODEOWNERS"), "* @sarvex\n").is_ok());
    assert!(
        fs::write(
            dir.join("crates/pn-demo/Cargo.toml"),
            "[package]\nname = \"pn-demo\"\nlicense = \"MIT\"\n"
        )
        .is_ok()
    );
    assert!(
        fs::write(
            dir.join("fuzz/Cargo.toml"),
            "[package]\nname = \"pn-fuzz\"\nlicense = \"MIT\"\n"
        )
        .is_ok()
    );
    let mut errs = Vec::new();
    check_sovereignty_guards(&dir, &mut errs);
    assert!(errs.iter().any(|e| e.contains("retired CI signing key")));
    assert!(errs.iter().any(|e| e.contains("CODEOWNERS missing")));
    assert!(errs.iter().any(|e| e.contains("crates/pn-demo/Cargo.toml")));
    assert!(errs.iter().any(|e| e.contains("fuzz/Cargo.toml")));

    assert!(
        fs::write(
            dir.join(".srx/allowed_signers"),
            "sarvex@sharbh namespaces=\"file,git\" ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIGcKMrbhsbiPIB+ldrxoVjnPuZPPqbSfPUMksLO7VSTk\n"
        )
        .is_ok()
    );
    assert!(
        fs::write(
            dir.join(".github/CODEOWNERS"),
            "/LICENSE @sarvex\n/NOTICE @sarvex\n/DCO @sarvex\n/TRADEMARKS.md @sarvex\n/REUSE.toml @sarvex\n/Cargo.lock @sarvex\n/deny.toml @sarvex\n/.srx/allowed_signers @sarvex\n/.srx/ratchet.toml @sarvex\n/.github/workflows/ @sarvex\n* @sarvex\n"
        )
        .is_ok()
    );
    assert!(
        fs::write(
            dir.join("crates/pn-demo/Cargo.toml"),
            "[package]\nname = \"pn-demo\"\nlicense.workspace = true\n"
        )
        .is_ok()
    );
    assert!(
        fs::write(
            dir.join("fuzz/Cargo.toml"),
            "[package]\nname = \"pn-fuzz\"\nlicense = \"Apache-2.0\"\n"
        )
        .is_ok()
    );
    let mut errs = Vec::new();
    check_sovereignty_guards(&dir, &mut errs);
    assert!(errs.is_empty(), "expected clean guards, got {errs:?}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn narrative_manifest_check_passes_valid_and_rejects_drift() {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let dir = env::temp_dir().join(format!(
        "pn-xtask-nar-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    assert!(fs::create_dir_all(dir.join("brand")).is_ok());
    let valid = r#"schema_version: 1
owner: "brand/narrative.yaml"
standard: "ASD-STE100 Issue 9"
site:
  canonical_url: "https://prangri.dev"
  title: "Prangri"
  meta_description: "Meta."
  github_description: "GH."
positioning:
  headline: "Render."
  tagline: "Tag."
  subhead: "Sub."
maturity:
  stage: "pre_ga"
  label: "Pre-GA"
trinity:
  sharbh: "S"
  shulni: "L"
  prangri: "P"
"#;
    assert!(fs::write(dir.join("brand/narrative.yaml"), valid).is_ok());
    let mut errs = Vec::new();
    check_narrative_manifest(&dir, &mut errs);
    assert!(errs.is_empty(), "expected clean narrative, got {errs:?}");

    let bad = valid
        .replace("schema_version: 1", "schema_version: 2")
        .replace("  prangri: \"P\"\n", "");
    assert!(fs::write(dir.join("brand/narrative.yaml"), bad).is_ok());
    let mut errs = Vec::new();
    check_narrative_manifest(&dir, &mut errs);
    assert!(errs.iter().any(|e| e.contains("schema_version")));
    assert!(errs.iter().any(|e| e.contains("trinity.prangri")));

    let _ = fs::remove_dir_all(&dir);
}
