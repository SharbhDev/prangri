//! Tests for `cargo xtask toolchain check|record` (reproducible toolchain pins).

use pn_xtask::toolchain;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_default()
}

#[test]
fn pinned_rust_requires_exact_version() {
    let ok = "[toolchain]\nchannel = \"1.101.0\"\ncomponents = [\"rustfmt\"]\n";
    assert_eq!(toolchain::pinned_rust(ok), Ok("1.101.0".to_owned()));
    for bad in [
        "[toolchain]\nchannel = \"stable\"\n",
        "[toolchain]\nchannel = \"nightly-2026-12-01\"\n",
        "[toolchain]\nchannel = \"1.101\"\n",
        "[toolchain]\nchannel = \"01.101.0\"\n",
        "[toolchain]\n",
    ] {
        assert!(toolchain::pinned_rust(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn workflow_steps_must_pin_the_same_toolchain() {
    let good = "jobs:\n  a:\n    steps:\n      - name: Install\n        uses: dtolnay/rust-toolchain@abc # stable\n        with:\n          toolchain: 1.101.0\n          components: clippy\n      - name: Miri\n        uses: dtolnay/rust-toolchain@abc # nightly\n        with:\n          toolchain: nightly\n          components: miri\n";
    assert!(toolchain::workflow_drift("ci.yml", good, "1.101.0").is_empty());

    let missing = "    steps:\n      - name: Install\n        uses: dtolnay/rust-toolchain@abc # stable\n\n      - name: Next\n        run: cargo test\n";
    let errs = toolchain::workflow_drift("ci.yml", missing, "1.101.0");
    assert_eq!(errs.len(), 1, "{errs:?}");
    assert!(errs[0].contains("ci.yml:3"), "{errs:?}");

    let other_with = "      - uses: dtolnay/rust-toolchain@abc\n        with:\n          targets: wasm32-unknown-unknown\n      - run: x\n        with:\n          toolchain: 1.101.0\n";
    assert_eq!(
        toolchain::workflow_drift("w.yml", other_with, "1.101.0").len(),
        1
    );

    let wrong =
        "      - uses: dtolnay/rust-toolchain@abc\n        with:\n          toolchain: stable\n";
    let errs = toolchain::workflow_drift("w.yml", wrong, "1.101.0");
    assert!(errs.iter().any(|e| e.contains("stable")), "{errs:?}");
}

#[test]
fn c11_manifest_entries_must_be_digest_pinned_or_explicit_host_dev() {
    let good = "schema_version: 1\ntargets:\n  - target: \"aarch64-apple-darwin\"\n    cc: \"clang\"\n    version_min: \"17.0\"\n    pin: \"host-dev\"\n  - target: \"x86_64-unknown-linux-gnu\"\n    cc: \"clang\"\n    version_min: \"19.0\"\n    sha256: \"0000000000000000000000000000000000000000000000000000000000000000\"\n";
    let targets = toolchain::parse_c11_targets(good);
    assert_eq!(targets.len(), 2);
    assert_eq!(targets[0].target, "aarch64-apple-darwin");
    assert_eq!(targets[0].cc, "clang");
    assert_eq!(targets[0].version_min, "17.0");
    assert!(toolchain::c11_pin_errors(&targets).is_empty());

    let bad = "targets:\n  - target: \"a\"\n    cc: \"clang\"\n    version_min: \"17.0\"\n    sha256: \"unpinned-host-dev\"\n  - target: \"b\"\n    cc: \"gcc\"\n    version_min: \"14.0\"\n";
    let errs = toolchain::c11_pin_errors(&toolchain::parse_c11_targets(bad));
    assert_eq!(errs.len(), 2, "{errs:?}");
}

#[test]
fn compiler_version_parsing_and_minimum_comparison() {
    assert_eq!(
        toolchain::cc_version("Apple clang version 17.0.0 (clang-1700.3.19.1)"),
        Some("17.0.0".to_owned())
    );
    assert_eq!(
        toolchain::cc_version("Ubuntu clang version 18.1.3 (1ubuntu1)"),
        Some("18.1.3".to_owned())
    );
    assert_eq!(
        toolchain::cc_version("gcc (Ubuntu 14.2.0-4ubuntu2) 14.2.0"),
        Some("14.2.0".to_owned())
    );
    assert_eq!(toolchain::cc_version("no digits here"), None);
    assert!(toolchain::version_at_least("17.0.0", "17.0"));
    assert!(toolchain::version_at_least("19.1.7", "19.0"));
    assert!(!toolchain::version_at_least("18.1.3", "19.0"));
    assert!(toolchain::version_at_least("19.40", "19.40"));
}

#[test]
fn msrv_must_not_exceed_pinned_toolchain() {
    assert!(toolchain::version_at_least("1.101.0", "1.92.0"));
    assert!(!toolchain::version_at_least("1.91.1", "1.92.0"));
}

#[test]
fn real_repository_toolchain_pins_are_consistent() {
    assert_eq!(toolchain::check(&repo_root()), Ok(()));
}

#[test]
fn record_names_pinned_rust_and_every_c11_compiler() {
    let text = toolchain::record(&repo_root()).unwrap_or_default();
    assert!(text.contains("rust_pinned: \"1.101.0\""), "{text}");
    assert!(text.contains("rustc: \""), "{text}");
    assert!(text.contains("cargo: \""), "{text}");
    for cc in ["clang", "gcc", "cl"] {
        assert!(text.contains(&format!("  - cc: \"{cc}\"")), "{text}");
    }
    assert!(text.contains("c11_pin_policy: \"host-dev\""), "{text}");
}

#[test]
fn release_bundle_toolchain_record_names_target_and_is_checked_by_smoke() {
    use pn_xtask::release;
    use std::fs;
    let text =
        release::bundle_toolchain_record(&repo_root(), "aarch64-apple-darwin").unwrap_or_default();
    assert!(
        text.contains("target_triple: \"aarch64-apple-darwin\""),
        "{text}"
    );
    assert!(text.contains("rust_pinned: \"1.101.0\""), "{text}");

    let dir = std::env::temp_dir().join(format!("pn-xtask-tcrec-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    assert!(fs::create_dir_all(&dir).is_ok());
    assert!(release::check_bundle_toolchain_record(&dir).is_err());
    assert!(fs::write(dir.join(release::TOOLCHAIN_RECORD_FILE), "junk\n").is_ok());
    assert!(release::check_bundle_toolchain_record(&dir).is_err());
    assert!(fs::write(dir.join(release::TOOLCHAIN_RECORD_FILE), &text).is_ok());
    assert_eq!(release::check_bundle_toolchain_record(&dir), Ok(()));
    let _ = fs::remove_dir_all(&dir);
}
