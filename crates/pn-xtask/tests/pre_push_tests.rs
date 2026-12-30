//! Tests for `cargo xtask hook pre-push` coverage and the POSIX trampoline.

use pn_xtask::hook::{
    self, PRE_PUSH_RELEASE_TESTS, PRE_PUSH_TEST_SKIP, PrePushStep, STANDALONE_MANIFESTS,
};

#[test]
fn every_test_skip_cites_an_issue_and_a_standalone_manifest() {
    for (manifest, issue) in PRE_PUSH_TEST_SKIP {
        assert!(STANDALONE_MANIFESTS.contains(manifest), "{manifest}");
        assert!(
            issue.starts_with("https://github.com/Tantrh/prangri/issues/"),
            "{issue}"
        );
    }
}
use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_default()
}

fn has(steps: &[PrePushStep], args: &[&str]) -> bool {
    steps
        .iter()
        .any(|s| s.args.iter().map(String::as_str).eq(args.iter().copied()))
}

#[test]
fn pre_push_runs_workspace_clippy_and_tests() {
    let steps = hook::pre_push_steps(&repo_root());
    assert!(has(
        &steps,
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings"
        ]
    ));
    assert!(has(&steps, &["test", "--workspace"]));
}

#[test]
fn pre_push_runs_clippy_and_tests_for_every_standalone_manifest() {
    let root = repo_root();
    let steps = hook::pre_push_steps(&root);
    for rel in STANDALONE_MANIFESTS {
        assert!(root.join(rel).is_file(), "missing manifest {rel}");
        assert!(
            has(
                &steps,
                &[
                    "clippy",
                    "--manifest-path",
                    rel,
                    "--all-targets",
                    "--",
                    "-D",
                    "warnings"
                ]
            ),
            "no clippy step for {rel}"
        );
        let skipped = PRE_PUSH_TEST_SKIP.iter().any(|(m, _)| m == rel);
        if *rel == "fuzz/Cargo.toml" || skipped {
            assert!(
                !steps
                    .iter()
                    .any(|s| s.args[0] == "test" && s.args.iter().any(|a| a == rel)),
                "unexpected test step for {rel}"
            );
        } else if PRE_PUSH_RELEASE_TESTS.contains(rel) {
            assert!(
                has(&steps, &["test", "--release", "--manifest-path", rel]),
                "no release test step for {rel}"
            );
        } else {
            assert!(
                has(&steps, &["test", "--manifest-path", rel]),
                "no test step for {rel}"
            );
        }
    }
}

#[test]
fn pre_push_runs_graduation_release_tests() {
    let steps = hook::pre_push_steps(&repo_root());
    assert!(has(
        &steps,
        &[
            "test",
            "--release",
            "--manifest-path",
            "probes/graduation/Cargo.toml"
        ]
    ));
}

#[test]
fn pre_push_ends_with_pn_site_check() {
    let steps = hook::pre_push_steps(&repo_root());
    let last: Vec<&str> = steps
        .last()
        .map(|s| s.args.iter().map(String::as_str).collect())
        .unwrap_or_default();
    assert_eq!(
        last,
        [
            "run",
            "--release",
            "--manifest-path",
            "crates/pn-site/Cargo.toml",
            "--",
            "check",
            "--repo",
            "."
        ]
    );
}

#[test]
fn every_non_member_manifest_is_standalone_covered() {
    let root = repo_root();
    let workspace = fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
    let mut manifests = Vec::new();
    for dir in ["crates", "probes", "examples"] {
        let Ok(entries) = fs::read_dir(root.join(dir)) else {
            continue;
        };
        for entry in entries.flatten() {
            let rel = format!("{dir}/{}", entry.file_name().to_string_lossy());
            if root.join(&rel).join("Cargo.toml").is_file() {
                manifests.push(rel);
            }
        }
    }
    manifests.push("fuzz".to_owned());
    let members = workspace
        .split_once("members = [")
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(m, _)| m.to_owned())
        .unwrap_or_default();
    for rel in manifests {
        let member = members.contains(&format!("\"{rel}\""));
        let listed = STANDALONE_MANIFESTS.contains(&format!("{rel}/Cargo.toml").as_str());
        assert!(
            member || listed,
            "{rel}/Cargo.toml is neither a workspace member nor in STANDALONE_MANIFESTS"
        );
        assert!(!(member && listed), "{rel} is both member and standalone");
    }
}

#[test]
fn pre_push_hook_is_a_posix_trampoline() {
    let text = fs::read_to_string(repo_root().join(".githooks/pre-push")).unwrap_or_default();
    assert!(text.starts_with("#!/bin/sh\n"), "{text}");
    assert!(
        text.contains("exec cargo xtask hook pre-push \"$@\""),
        "{text}"
    );
    assert!(!text.contains("cargo clippy"), "{text}");
    assert!(!text.contains("cargo test"), "{text}");
}
