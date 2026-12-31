use super::*;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "pn-site-ingest-{tag}-{}-{nanos}-{seq}",
        std::process::id()
    ))
}

#[test]
fn read_regular_utf8_capped_enforces_limit() {
    let dir = unique_temp_dir("cap");
    let _ = fs::create_dir_all(&dir);
    let doc = dir.join("doc.md");
    let _ = fs::write(&doc, "# Hello\n");
    assert!(read_regular_utf8_capped(&doc, 64).is_ok());
    assert!(read_regular_utf8_capped(&doc, 3).is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn parse_narrative_yaml_accepts_valid_and_rejects_missing_key() {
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
    let parsed = parse_narrative_yaml(valid);
    assert!(matches!(
        parsed,
        Ok(ref n)
            if n.canonical_url == "https://prangri.dev"
                && n.maturity_label == "Pre-GA"
                && n.trinity_prangri == "P"
    ));
    let missing = valid.replace("  prangri: \"P\"\n", "");
    assert!(parse_narrative_yaml(&missing).is_err());
}

#[cfg(unix)]
#[test]
fn read_regular_utf8_capped_rejects_symlinks() {
    use std::os::unix::fs::symlink;

    let dir = unique_temp_dir("sym");
    let _ = fs::create_dir_all(&dir);
    let outside = dir.join("outside.md");
    let _ = fs::write(&outside, "# Secret\n");
    let link = dir.join("link.md");
    let _ = symlink(&outside, &link);
    assert!(read_regular_utf8_capped(&link, 64).is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn ingest_repo_rejects_symlink_root() {
    use std::os::unix::fs::symlink;

    let dir = unique_temp_dir("root-sym");
    let real_root = dir.join("real");
    let link_root = dir.join("link");
    let _ = fs::create_dir_all(&real_root);
    let _ = symlink(&real_root, &link_root);
    let err = ingest_repo(&link_root).err();
    assert!(
        matches!(err, Some(SiteError::SecurityViolation(_))),
        "expected SecurityViolation for symlinked repo root, got {err:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}
