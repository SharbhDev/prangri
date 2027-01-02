use super::{
    PreCommitPlan, STANDALONE_MANIFESTS, check_reuse_coverage, parse_reuse_patterns,
    reuse_pattern_matches, select_pre_commit_checks, validate_dco_message,
};
use std::path::PathBuf;

#[test]
fn reuse_toml_covers_all_tracked_files() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_default();
    assert_eq!(check_reuse_coverage(&root), Ok(()));
}

#[test]
fn reuse_parser_rejects_bare_catchall_and_matches_globs() {
    let bad = "[[annotations]]\npath = [\"**\"]\n";
    assert!(parse_reuse_patterns(bad).is_err());

    let ok = "[[annotations]]\n# path = [\"ignored\"]\npath = [\n  \"Cargo.toml\",\n  \"examples/**\", # comment\n  \"top/*\"\n]\n";
    assert_eq!(
        parse_reuse_patterns(ok),
        Ok(vec![
            "Cargo.toml".to_owned(),
            "examples/**".to_owned(),
            "top/*".to_owned(),
        ])
    );

    assert!(reuse_pattern_matches("Cargo.toml", "Cargo.toml"));
    assert!(!reuse_pattern_matches("Cargo.toml", "crates/Cargo.toml"));
    assert!(reuse_pattern_matches("examples/**", "examples/README.md"));
    assert!(reuse_pattern_matches(
        "examples/**",
        "examples/rust/src/lib.rs"
    ));
    assert!(!reuse_pattern_matches("examples/**", "examples2/a.rs"));
    assert!(reuse_pattern_matches("top/*", "top/a.rs"));
    assert!(!reuse_pattern_matches("top/*", "top/sub/a.rs"));
}

#[test]
fn standalone_fmt_manifests_exist_in_repo() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_default();
    for rel in STANDALONE_MANIFESTS {
        assert!(
            root.join(rel).is_file(),
            "missing standalone manifest {rel}"
        );
    }
}

#[test]
fn dco_accepts_valid_and_noreply_trailers() {
    assert!(validate_dco_message("feat: x\n\nSigned-off-by: Dev <dev@example.com>\n").is_ok());
    assert!(
        validate_dco_message(
            "fix: y\n\nSigned-off-by: Dev <123+dev@users.noreply.github.com>\n# comment\n"
        )
        .is_ok()
    );
}

#[test]
fn dco_rejects_missing_or_commented_trailer() {
    assert!(validate_dco_message("feat: x\n").is_err());
    assert!(validate_dco_message("feat: x\n# Signed-off-by: Dev <dev@example.com>\n").is_err());
    assert!(validate_dco_message("feat: x\n\nSigned-off-by: <dev@example.com>\n").is_err());
    assert!(validate_dco_message("feat: x\n\nSigned-off-by: Dev <invalid>\n").is_err());
    for bad in [
        "feat: x\n\nSigned-off-by: Dev <@>\n",
        "feat: x\n\nSigned-off-by: Dev <a@>\n",
        "feat: x\n\nSigned-off-by: Dev <@example.com>\n",
        "feat: x\n\nSigned-off-by: Dev <a@b@example.com>\n",
        "feat: x\n\nSigned-off-by: Dev <a@example..com>\n",
        "feat: x\n\nSigned-off-by: Dev <a@localhost>\n",
        "feat: x\n\nSigned-off-by: Dev\u{200B} <dev@example.com>\n",
        "feat: x\n\nSigned-off-by: Dev\u{E0001} <dev@example.com>\n",
    ] {
        assert!(
            validate_dco_message(bad).is_err(),
            "expected DCO rejection for {bad:?}"
        );
    }
}

#[test]
fn commit_msg_enforces_size_cap_and_rejects_symlinks() {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("pn-xtask-hook-{}-{nanos}", std::process::id()));
    let _ = fs::create_dir_all(&dir);
    let msg = dir.join("COMMIT_EDITMSG");
    let _ = fs::write(&msg, "feat: ok\n\nSigned-off-by: Dev <dev@example.com>\n");
    assert!(super::commit_msg(&dir, &["COMMIT_EDITMSG".to_owned()]).is_ok());
    assert!(
        super::commit_msg(&dir, &["COMMIT_EDITMSG".to_owned(), "EXTRA_ARG".to_owned()]).is_err()
    );
    assert!(super::commit_msg(&dir, &["bad\0msg".to_owned()]).is_err());

    let big = dir.join("BIG_MSG");
    let _ = fs::write(&big, vec![b'a'; (super::MAX_COMMIT_MSG_BYTES as usize) + 1]);
    assert!(super::commit_msg(&dir, &["BIG_MSG".to_owned()]).is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let link = dir.join("LINK_MSG");
        let _ = symlink(&msg, &link);
        assert!(super::commit_msg(&dir, &["LINK_MSG".to_owned()]).is_err());
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn path_scoped_pre_commit_selects_expected_checks() {
    assert_eq!(select_pre_commit_checks(&[]), PreCommitPlan::all());

    for evidence_path in [
        ".srx/evidence/G14-HW-PI-ZERO.json",
        "DEFERRED.md",
        "crates/pn-xtask/src/evidence.rs",
    ] {
        assert!(select_pre_commit_checks(&[evidence_path.to_owned()]).gates);
    }

    let doc_only = select_pre_commit_checks(&["learn/quickstart.md".to_owned()]);
    assert!(doc_only.docs);
    assert!(!doc_only.fmt);
    assert!(!doc_only.abi);
    assert!(!doc_only.agents);

    let door_only = select_pre_commit_checks(&[".agents/doors/start.md".to_owned()]);
    assert!(door_only.agents);
    assert!(door_only.docs);
    assert!(!door_only.fmt);
    assert!(!door_only.abi);

    let abi_change = select_pre_commit_checks(&["wave3/pn_core/abi/pn_core.h".to_owned()]);
    assert!(abi_change.abi);
    assert!(!abi_change.fmt);
    assert!(!abi_change.agents);

    let rust_change = select_pre_commit_checks(&["crates/pn-layout/src/lib.rs".to_owned()]);
    assert!(rust_change.fmt);
    assert!(!rust_change.docs);
    assert!(!rust_change.abi);

    let facts_change = select_pre_commit_checks(&[".srx/reference-facts.yaml".to_owned()]);
    assert!(facts_change.docs);
    assert!(!facts_change.fmt);
    assert!(!facts_change.abi);
}

#[cfg(unix)]
#[test]
fn chmod_hook_nofollow_rejects_symlink_and_chmods_regular_file() -> Result<(), String> {
    use super::chmod_hook_nofollow;
    use std::os::unix::fs::{PermissionsExt as _, symlink};
    use std::{env, fs};

    let dir = env::temp_dir().join(format!("pn-hook-chmod-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    crate::fsio::ensure_safe_dir_nofollow(&dir)?;

    assert!(chmod_hook_nofollow(&dir.join("missing")).is_ok());

    let target = dir.join("target");
    fs::write(&target, b"#!/bin/sh\n").map_err(|e| e.to_string())?;
    fs::set_permissions(&target, fs::Permissions::from_mode(0o644)).map_err(|e| e.to_string())?;
    let link = dir.join("pre-commit");
    symlink(&target, &link).map_err(|e| e.to_string())?;

    assert!(chmod_hook_nofollow(&link).is_err());
    let target_mode = fs::symlink_metadata(&target)
        .map_err(|e| e.to_string())?
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(target_mode, 0o644);

    chmod_hook_nofollow(&target)?;
    let updated_mode = fs::symlink_metadata(&target)
        .map_err(|e| e.to_string())?
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(updated_mode, 0o755);

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
