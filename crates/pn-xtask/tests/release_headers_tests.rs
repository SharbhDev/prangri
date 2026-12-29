//! Tests that every release surface ships the same C11 ABI header set.

use pn_xtask::release::{self, SHIPPED_ABI_HEADERS};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_default()
}

fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "pn-xtask-hdr-{tag}-{}-{nanos}-{seq}",
        std::process::id()
    ))
}

fn file_name(rel: &str) -> &str {
    rel.rsplit('/').next().unwrap_or(rel)
}

#[test]
fn shipped_set_is_all_twenty_golden_headers() {
    let golden = fs::read_to_string(repo_root().join(".srx/abi-golden.yaml")).unwrap_or_default();
    let paths: Vec<&str> = golden
        .lines()
        .filter_map(|l| l.trim().strip_prefix("- path: \""))
        .filter_map(|l| l.strip_suffix('"'))
        .collect();
    assert_eq!(paths.len(), 20);
    assert_eq!(SHIPPED_ABI_HEADERS, paths.as_slice());
    let names: BTreeSet<&str> = SHIPPED_ABI_HEADERS.iter().map(|p| file_name(p)).collect();
    assert_eq!(names.len(), SHIPPED_ABI_HEADERS.len(), "flat names collide");
    for rel in SHIPPED_ABI_HEADERS {
        assert!(repo_root().join(rel).is_file(), "missing {rel}");
    }
}

fn seed_headers(root: &Path, skip: Option<&str>) {
    for rel in SHIPPED_ABI_HEADERS {
        if Some(*rel) == skip {
            continue;
        }
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            assert!(fs::create_dir_all(parent).is_ok());
        }
        assert!(fs::write(p, format!("/* {rel} */\n")).is_ok());
    }
}

#[test]
fn copy_ships_every_header_flat_and_fails_closed_on_missing() {
    let root = temp_dir("copy");
    seed_headers(&root, None);
    let dst = root.join("stage/include/prangri");
    assert_eq!(release::copy_abi_headers(&root, &dst), Ok(20));
    assert_eq!(release::check_shipped_headers(&root.join("stage")), Ok(()));
    let _ = fs::remove_dir_all(&root);

    let root = temp_dir("missing");
    seed_headers(&root, Some("wave3/pn_shell/abi/pn_shell.h"));
    let err = release::copy_abi_headers(&root, &root.join("stage/include/prangri"))
        .err()
        .unwrap_or_default();
    assert!(err.contains("wave3/pn_shell/abi/pn_shell.h"), "{err}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn smoke_header_check_rejects_missing_and_unexpected_headers() {
    let root = temp_dir("smoke");
    let inc = root.join("include/prangri");
    assert!(fs::create_dir_all(&inc).is_ok());
    for rel in SHIPPED_ABI_HEADERS {
        assert!(fs::write(inc.join(file_name(rel)), b"/* h */\n").is_ok());
    }
    assert_eq!(release::check_shipped_headers(&root), Ok(()));

    assert!(fs::remove_file(inc.join("pn_widgets.h")).is_ok());
    let err = release::check_shipped_headers(&root)
        .err()
        .unwrap_or_default();
    assert!(err.contains("pn_widgets.h"), "{err}");

    assert!(fs::write(inc.join("pn_widgets.h"), b"/* h */\n").is_ok());
    assert!(fs::write(inc.join("rogue.h"), b"/* h */\n").is_ok());
    let err = release::check_shipped_headers(&root)
        .err()
        .unwrap_or_default();
    assert!(err.contains("rogue.h"), "{err}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn homebrew_formula_installs_and_asserts_the_full_header_set() {
    let formula = release::render_homebrew_formula("Prangri", "0.0.1", &BTreeMap::new());
    assert!(formula.contains("(include/\"prangri\").install Dir[\"include/prangri/*.h\"]"));
    assert!(
        formula.contains("assert_equal 20, Dir[include/\"prangri/*.h\"].length"),
        "{formula}"
    );
    assert!(formula.contains("assert_predicate include/\"prangri/pn_shell.h\", :exist?"));
}

#[test]
fn scripts_readme_documents_the_full_header_set() {
    let readme = fs::read_to_string(repo_root().join("scripts/README.md")).unwrap_or_default();
    assert!(readme.contains("`wave3/*/abi/*.h`"), "scripts/README.md");
    assert!(readme.contains("20"), "scripts/README.md");
    assert!(readme.contains("include/prangri/"), "scripts/README.md");
}
