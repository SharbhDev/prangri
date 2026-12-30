//! Tests for `cargo xtask version set` and `cargo xtask version check`.

use pn_xtask::release;
use pn_xtask::sha256::sha256_hex;
use pn_xtask::version::{self, FileKind};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_repo(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "pn-xtask-version-{tag}-{}-{nanos}-{seq}",
        std::process::id()
    ))
}

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        assert!(fs::create_dir_all(parent).is_ok());
    }
    assert!(fs::write(path, text).is_ok());
}

fn read(root: &Path, rel: &str) -> String {
    fs::read_to_string(root.join(rel)).unwrap_or_default()
}

#[test]
fn semver_accepts_release_and_prerelease_forms() {
    for ok in [
        "0.0.1",
        "0.1.0",
        "1.0.0",
        "10.20.30",
        "0.1.0-alpha.1",
        "0.1.0-alpha.0",
        "0.1.0-beta.2",
        "0.1.0-rc.10",
    ] {
        assert!(version::parse_semver(ok).is_ok(), "expected accept {ok}");
    }
    for bad in [
        "",
        "0.1",
        "0.1.0.0",
        "01.0.0",
        "0.01.0",
        "0.1.00",
        "v0.1.0",
        "0.1.0-alpha",
        "0.1.0-alpha.",
        "0.1.0-alpha.01",
        "0.1.0-gamma.1",
        "0.1.0-rc.1.2",
        "0.1.0+build.1",
        "0.1.0 ",
        "0.1.0\u{202E}",
        "a.b.c",
    ] {
        assert!(
            version::parse_semver(bad).is_err(),
            "expected reject {bad:?}"
        );
    }
}

#[test]
fn manifest_rewrite_updates_package_and_path_deps_only() {
    let src = "[workspace.package]\nversion = \"0.0.1\"\n\n[package]\nname = \"pn-x\"\nversion = \"0.0.1\"\n\n[dependencies]\npn-core = { path = \"../pn-core\", version = \"0.0.1\" }\nserde = { version = \"1.0.1\" }\n\n[target.'cfg(unix)'.dev-dependencies]\npn-sbc = { path = \"../pn-sbc\", version = \"0.0.1\", optional = true }\n\n[[bin]]\nname = \"b\"\nversion = \"9.9.9\"\n";
    let out = version::rewrite(FileKind::Manifest, src, "0.1.0-alpha.1");
    assert_eq!(
        out,
        "[workspace.package]\nversion = \"0.1.0-alpha.1\"\n\n[package]\nname = \"pn-x\"\nversion = \"0.1.0-alpha.1\"\n\n[dependencies]\npn-core = { path = \"../pn-core\", version = \"0.1.0-alpha.1\" }\nserde = { version = \"1.0.1\" }\n\n[target.'cfg(unix)'.dev-dependencies]\npn-sbc = { path = \"../pn-sbc\", version = \"0.1.0-alpha.1\", optional = true }\n\n[[bin]]\nname = \"b\"\nversion = \"9.9.9\"\n"
    );
    assert_eq!(version::values(FileKind::Manifest, src).len(), 4);
}

#[test]
fn manifest_rewrite_keeps_workspace_inherited_versions() {
    let src = "[package]\nname = \"pn-y\"\nversion.workspace = true\n";
    assert_eq!(version::rewrite(FileKind::Manifest, src, "0.2.0"), src);
    assert!(version::values(FileKind::Manifest, src).is_empty());
}

#[test]
fn lockfile_rewrite_updates_local_pn_packages_only() {
    let src = "version = 4\n\n[[package]]\nname = \"pn-core\"\nversion = \"0.0.1\"\n\n[[package]]\nname = \"pn-sbc\"\nversion = \"0.0.1\"\ndependencies = [\n \"pn-core\",\n]\n\n[[package]]\nname = \"pn-remote\"\nversion = \"0.0.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n\n[[package]]\nname = \"libc\"\nversion = \"0.2.1\"\n";
    let out = version::rewrite(FileKind::Lockfile, src, "0.1.0-beta.3");
    assert!(out.contains("name = \"pn-core\"\nversion = \"0.1.0-beta.3\""));
    assert!(out.contains("name = \"pn-sbc\"\nversion = \"0.1.0-beta.3\""));
    assert!(out.contains("name = \"pn-remote\"\nversion = \"0.0.1\""));
    assert!(out.contains("name = \"libc\"\nversion = \"0.2.1\""));
    assert!(out.starts_with("version = 4\n"));
}

#[test]
fn markdown_rewrite_updates_header_and_semver_pointer_only() {
    let src = "---\ndesc: x\n---\n# Title\n\n* **Author:** A\n* **Version:** `0.0.1`\n* **Status:** Active\n\n* Follow SemVer from `VERSION` (`0.0.1`).\n\nTool **Version:** `3.4.5` in body.\n";
    let out = version::rewrite(FileKind::Markdown, src, "0.1.0-rc.1");
    assert!(out.contains("* **Version:** `0.1.0-rc.1`"));
    assert!(out.contains("SemVer from `VERSION` (`0.1.0-rc.1`)"));
    assert!(out.contains("Tool **Version:** `3.4.5` in body."));
}

#[test]
fn metadata_rewrite_updates_named_top_level_keys() {
    let yaml = "schema_version: 1\npn_version: \"0.0.1\"\nother: \"0.0.1\"\n";
    let out = version::rewrite(FileKind::YamlKey("pn_version"), yaml, "0.2.0");
    assert_eq!(
        out,
        "schema_version: 1\npn_version: \"0.2.0\"\nother: \"0.0.1\"\n"
    );

    let toml = "schema_version = 1\nversion = \"0.0.1\"\n\n[t]\nversion = \"0.0.1\"\n";
    let out = version::rewrite(FileKind::TomlTopKey("version"), toml, "0.2.0");
    assert_eq!(
        out,
        "schema_version = 1\nversion = \"0.2.0\"\n\n[t]\nversion = \"0.0.1\"\n"
    );
}

fn seed_fixture(root: &Path) {
    write(root, "VERSION", "0.0.1\n");
    write(
        root,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/pn-sbc\"]\n\n[workspace.package]\nversion = \"0.0.1\"\n",
    );
    write(
        root,
        "Cargo.lock",
        "version = 4\n\n[[package]]\nname = \"pn-sbc\"\nversion = \"0.0.1\"\n",
    );
    write(
        root,
        "crates/pn-sbc/Cargo.toml",
        "[package]\nname = \"pn-sbc\"\nversion.workspace = true\ncategories = [\"gui\"]\npublish = false\n",
    );
    write(
        root,
        "crates/pn-ffi/Cargo.toml",
        "[package]\nname = \"pn-ffi\"\nversion = \"0.0.1\"\n\n[dependencies]\npn-sbc = { path = \"../pn-sbc\", version = \"0.0.1\" }\n",
    );
    write(
        root,
        "crates/pn-ffi/Cargo.lock",
        "version = 4\n\n[[package]]\nname = \"pn-ffi\"\nversion = \"0.0.1\"\n\n[[package]]\nname = \"pn-sbc\"\nversion = \"0.0.1\"\n",
    );
    write(
        root,
        "probes/web/Cargo.toml",
        "[package]\nname = \"pn-web-wasm\"\nversion = \"0.0.1\"\n",
    );
    write(
        root,
        "design/a.md",
        "# A\n\n* **Author:** X\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n",
    );
    write(
        root,
        ".srx/abi-golden.yaml",
        "schema_version: 1\npn_version: \"0.0.1\"\n",
    );
    write(
        root,
        ".srx/reference-facts.yaml",
        "schema: 1\nversion: \"0.0.1\"\n",
    );
    write(
        root,
        ".srx/ste-glossary.toml",
        "schema_version = 1\nversion = \"0.0.1\"\n",
    );
}

#[test]
fn set_then_check_round_trips_on_fixture_repo() {
    let root = temp_repo("roundtrip");
    seed_fixture(&root);
    assert_eq!(version::check(&root), Ok(()));

    for next in ["0.1.0-alpha.1", "0.1.0-beta.1", "0.1.0-rc.2", "0.1.0"] {
        assert_eq!(version::set(&root, next, false), Ok(()));
        assert_eq!(read(&root, "VERSION"), format!("{next}\n"));
        assert_eq!(version::check(&root), Ok(()), "check after set {next}");
        assert!(read(&root, "Cargo.toml").contains(&format!("version = \"{next}\"")));
        assert!(read(&root, "crates/pn-ffi/Cargo.toml").contains(&format!(
            "pn-sbc = {{ path = \"../pn-sbc\", version = \"{next}\" }}"
        )));
        assert!(
            read(&root, "crates/pn-ffi/Cargo.lock")
                .contains(&format!("name = \"pn-sbc\"\nversion = \"{next}\""))
        );
        assert!(read(&root, "design/a.md").contains(&format!("**Version:** `{next}`")));
        assert!(read(&root, ".srx/abi-golden.yaml").contains(&format!("pn_version: \"{next}\"")));
        assert!(read(&root, "probes/web/Cargo.toml").contains(&format!("version = \"{next}\"")));
    }
    assert!(
        read(&root, "crates/pn-sbc/Cargo.toml").contains("version.workspace = true"),
        "inherited version must stay inherited"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn dry_run_writes_nothing() {
    let root = temp_repo("dry");
    seed_fixture(&root);
    assert_eq!(version::set(&root, "0.1.0-alpha.1", true), Ok(()));
    assert_eq!(read(&root, "VERSION"), "0.0.1\n");
    assert!(read(&root, "design/a.md").contains("`0.0.1`"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn set_rejects_invalid_semver_without_writing() {
    let root = temp_repo("bad");
    seed_fixture(&root);
    assert!(version::set(&root, "0.1.0-gamma.1", false).is_err());
    assert_eq!(read(&root, "VERSION"), "0.0.1\n");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn check_reports_each_drifted_site() {
    let root = temp_repo("drift");
    seed_fixture(&root);
    write(
        &root,
        "crates/pn-ffi/Cargo.toml",
        "[package]\nname = \"pn-ffi\"\nversion = \"0.0.1\"\n\n[dependencies]\npn-sbc = { path = \"../pn-sbc\", version = \"0.0.2\" }\n",
    );
    write(
        &root,
        "design/a.md",
        "# A\n\n* **Author:** X\n* **Version:** `0.0.9`\n* **Status:** Active\n",
    );
    write(&root, ".srx/ste-glossary.toml", "version = \"1.0.0\"\n");
    let err = version::check(&root).err().unwrap_or_default();
    assert!(err.contains("crates/pn-ffi/Cargo.toml:6"), "{err}");
    assert!(err.contains("0.0.2"), "{err}");
    assert!(err.contains("design/a.md:4"), "{err}");
    assert!(err.contains(".srx/ste-glossary.toml:1"), "{err}");
    assert!(!err.contains("Cargo.lock"), "{err}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn run_parses_subcommands() {
    let root = temp_repo("run");
    seed_fixture(&root);
    let a = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(version::run(&root, &a(&["check"])), Ok(()));
    assert_eq!(
        version::run(&root, &a(&["set", "0.1.0-alpha.2", "--dry-run"])),
        Ok(())
    );
    assert_eq!(read(&root, "VERSION"), "0.0.1\n");
    assert!(version::run(&root, &a(&["set"])).is_err());
    assert!(version::run(&root, &a(&["check", "extra"])).is_err());
    assert!(version::run(&root, &a(&["bump"])).is_err());
    assert!(version::run(&root, &a(&[])).is_err());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn real_repository_has_zero_version_drift() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_default();
    assert_eq!(version::check(&root), Ok(()));
}

fn seed_sn(root: &Path, toml: &str, locked: &str) {
    write(root, "wave3/pn_x/sn.toml", toml);
    write(
        root,
        "wave3/pn_x/sn.lock",
        &format!(
            "schema_version = 1\npackage_name = \"pn_x\"\npackage_version = \"0.0.1\"\nmanifest_sha256 = \"{locked}\"\n\n[[module]]\nname = \"pn_x\"\nsha256 = \"aa\"\n"
        ),
    );
}

const SN_TOML: &str = "[package]\nname = \"pn_x\"\nversion = \"0.0.1\"\nentry = \"src/lib.sn\"\n";

#[test]
fn set_bumps_and_relocks_shulni_packages() {
    let root = temp_repo("sn");
    seed_fixture(&root);
    seed_sn(&root, SN_TOML, &sha256_hex(SN_TOML.as_bytes()));
    assert_eq!(version::check(&root), Ok(()));

    assert_eq!(version::set(&root, "0.1.0-alpha.1", false), Ok(()));
    let toml = read(&root, "wave3/pn_x/sn.toml");
    let lock = read(&root, "wave3/pn_x/sn.lock");
    assert!(toml.contains("version = \"0.1.0-alpha.1\""), "{toml}");
    assert!(
        lock.contains("package_version = \"0.1.0-alpha.1\""),
        "{lock}"
    );
    let want = format!("manifest_sha256 = \"{}\"", sha256_hex(toml.as_bytes()));
    assert!(lock.contains(&want), "{lock}");
    assert!(lock.contains("sha256 = \"aa\""), "{lock}");
    assert_eq!(version::check(&root), Ok(()));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn stale_shulni_lock_fails_check_and_blocks_set() {
    let root = temp_repo("snstale");
    seed_fixture(&root);
    seed_sn(&root, SN_TOML, &"0".repeat(64));
    let err = version::check(&root).err().unwrap_or_default();
    assert!(err.contains("wave3/pn_x/sn.lock"), "{err}");
    assert!(err.contains("manifest_sha256"), "{err}");

    assert!(version::set(&root, "0.1.0-alpha.1", false).is_err());
    assert_eq!(read(&root, "VERSION"), "0.0.1\n");
    assert_eq!(read(&root, "wave3/pn_x/sn.toml"), SN_TOML);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn set_rewrites_brand_copy_version_tokens() {
    let root = temp_repo("brand");
    seed_fixture(&root);
    write(
        &root,
        "brand/narrative.yaml",
        "site:\n  meta_description: \"Apache-2.0. v0.0.1.\"\n  github_description: \"v0.0.1 holds tests. Again v0.0.1.\"\n  note: \"Target v1.0.0\"\npositioning:\n  tagline: \"Kit. v0.0.1.\"\n",
    );
    write(
        &root,
        "brand/VOICE.md",
        "# V\n\n* **Version:** `0.0.1`\n\n| `bio_x` | `160` | `A` | `Apache-2.0. v0.0.1.` |\n* **Current status:** `v0.0.1` runs.\n* **Prerelease space:** measures at `v0.1.0-alpha.10`.\n",
    );
    assert_eq!(version::check(&root), Ok(()));
    assert_eq!(version::set(&root, "0.1.0-alpha.1", false), Ok(()));
    let yaml = read(&root, "brand/narrative.yaml");
    assert!(yaml.contains("Apache-2.0. v0.1.0-alpha.1."), "{yaml}");
    assert!(
        yaml.contains("v0.1.0-alpha.1 holds tests. Again v0.1.0-alpha.1."),
        "{yaml}"
    );
    assert!(yaml.contains("Kit. v0.1.0-alpha.1."), "{yaml}");
    assert!(yaml.contains("Target v1.0.0"), "{yaml}");
    let voice = read(&root, "brand/VOICE.md");
    assert!(voice.contains("**Version:** `0.1.0-alpha.1`"), "{voice}");
    assert!(voice.contains("`Apache-2.0. v0.1.0-alpha.1.` |"), "{voice}");
    assert!(voice.contains("`v0.1.0-alpha.1` runs."), "{voice}");
    assert!(voice.contains("at `v0.1.0-alpha.10`."), "{voice}");
    assert_eq!(version::check(&root), Ok(()));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn set_lifts_and_restores_publish_guard() {
    let root = temp_repo("guard");
    seed_fixture(&root);
    let guarded = read(&root, "crates/pn-sbc/Cargo.toml");

    assert_eq!(version::set(&root, "0.1.0-alpha.1", false), Ok(()));
    let open = read(&root, "crates/pn-sbc/Cargo.toml");
    assert!(!open.contains("publish"), "{open}");
    assert_eq!(version::check(&root), Ok(()));

    write(&root, "crates/pn-sbc/Cargo.toml", &guarded);
    let err = version::check(&root).err().unwrap_or_default();
    assert!(err.contains("crates/pn-sbc/Cargo.toml"), "{err}");
    assert!(err.contains("publish = false"), "{err}");
    write(&root, "crates/pn-sbc/Cargo.toml", &open);

    assert_eq!(version::set(&root, "0.0.1", false), Ok(()));
    assert_eq!(read(&root, "crates/pn-sbc/Cargo.toml"), guarded);
    let _ = fs::remove_dir_all(&root);
}

fn copy_version_sites(src: &Path, dst: &Path, rel: &str, copied: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(src.join(rel)) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let child = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            if !matches!(name.as_str(), "target" | ".git" | "dist") {
                copy_version_sites(src, dst, &child, copied);
            }
        } else if kind.is_file()
            && (name.ends_with(".md")
                || name.ends_with(".mdc")
                || matches!(
                    name.as_str(),
                    "Cargo.toml" | "Cargo.lock" | "sn.toml" | "sn.lock" | "VERSION"
                )
                || child == "brand/narrative.yaml"
                || child.starts_with(".srx/"))
            && let Ok(text) = fs::read_to_string(src.join(&child))
        {
            write(dst, &child, &text);
            copied.push(child);
        }
    }
}

#[test]
fn real_repository_bump_is_publishable_and_reversible() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_default();
    let current = fs::read_to_string(repo.join("VERSION")).unwrap_or_default();
    let root = temp_repo("real");
    let mut copied = Vec::new();
    copy_version_sites(&repo, &root, "", &mut copied);

    let next = "0.99.0-alpha.1";
    assert_eq!(version::set(&root, next, false), Ok(()));
    assert_eq!(version::check(&root), Ok(()));
    assert_eq!(release::check_publish_order(&root), Ok(next.to_owned()));
    assert!(read(&root, "brand/narrative.yaml").contains(&format!("v{next}")));

    assert_eq!(version::set(&root, current.trim(), false), Ok(()));
    for rel in &copied {
        assert_eq!(read(&root, rel), read(&repo, rel), "round trip: {rel}");
    }
    let _ = fs::remove_dir_all(&root);
}
