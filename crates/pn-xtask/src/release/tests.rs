use super::*;

#[test]
fn sha256_matches_nist_abc() {
    assert_eq!(
        crate::sha256::sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn channel_and_manifests_and_verify_roundtrip() {
    assert_eq!(channel_for_version("0.1.0-alpha.1"), "alpha");
    assert_eq!(channel_for_version("0.1.0-beta.2"), "beta");
    assert_eq!(channel_for_version("0.1.0-rc.1"), "rc");
    assert_eq!(channel_for_version("0.1.0"), "stable");
    assert_eq!(resolve_release_tag("0.0.1", Some("v0.0.1-r1")), "v0.0.1-r1");
    assert_eq!(resolve_release_tag("0.0.1", Some("invalid")), "v0.0.1");
    assert_eq!(channel_for_release("0.0.1", "v0.0.1-r1"), "alpha");
    assert_eq!(channel_for_release("0.0.1", "v0.0.1"), "stable");

    let ver = "0.1.0-alpha.1";
    let dir = env::temp_dir().join(format!("pn-xtask-rel-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::create_dir_all(&dir);
    for name in [
        format!("prangri-v{ver}-aarch64-apple-darwin.tar.gz"),
        format!("prangri-v{ver}-x86_64-apple-darwin.tar.gz"),
        format!("prangri-v{ver}-aarch64-unknown-linux-gnu.tar.gz"),
        format!("prangri-v{ver}-x86_64-unknown-linux-gnu.tar.gz"),
        format!("prangri-v{ver}-x86_64-pc-windows-msvc.zip"),
        format!("prangri-v{ver}-aarch64-pc-windows-msvc.zip"),
    ] {
        let _ = fs::write(dir.join(&name), name.as_bytes());
    }

    let res = assemble_dir(ver, &dir);
    assert!(res.is_ok(), "assemble_dir failed: {res:?}");
    let brew = fs::read_to_string(dir.join("manifests/homebrew/prangri.rb")).unwrap_or_default();
    assert!(!brew.contains(PENDING));
    assert!(brew.contains("class Prangri < Formula"));
    assert!(brew.contains("\"bin/pn-gui\""));
    assert!(brew.contains("system bin/\"pn-gui\", \"--version\""));
    let brew_alpha =
        fs::read_to_string(dir.join("manifests/homebrew/prangri-alpha.rb")).unwrap_or_default();
    assert!(brew_alpha.contains("class PrangriAlpha < Formula"));
    let scoop = fs::read_to_string(dir.join("manifests/scoop/prangri.json")).unwrap_or_default();
    assert!(!scoop.contains(PENDING));
    assert!(scoop.contains("\"pn-gui.exe\""));
    assert!(dir.join("manifests/scoop/prangri-alpha.json").is_file());
    assert!(dir.join("channel-alpha.json").is_file());
    assert_eq!(verify_dir(&dir, None), Ok(8));

    let _ = fs::write(
        dir.join(format!("prangri-v{ver}-aarch64-apple-darwin.tar.gz")),
        b"bad",
    );
    assert!(verify_dir(&dir, None).is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn release_workflow_pins_shas_and_native_matrix() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map(PathBuf::from)
        .unwrap_or_default();
    let wf = fs::read_to_string(root.join(".github/workflows/release.yml")).unwrap_or_default();
    for needle in [
        "ubuntu-22.04-arm",
        "windows-11-arm",
        "x86_64-unknown-linux-musl",
        "aarch64-unknown-linux-musl",
        "SHARBH_RELEASE_SSH_KEY",
        "subject-checksums: dist/v${{ needs.plan.outputs.version }}/SHA256SUMS",
        "prangri-alpha.rb",
        "prangri-alpha.json",
        "libxkbcommon-dev",
        "libxkbcommon-x11-dev",
        "libwayland-dev",
        "3d3c42e5aac5ba805825da76410c181273ba90b1",
    ] {
        assert!(wf.contains(needle), "release.yml missing '{needle}'");
    }
}

#[test]
fn verify_dir_rejects_path_traversal_and_symlinks() {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let dir = env::temp_dir().join(format!(
        "pn-xtask-rel-sec-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    assert!(fs::create_dir_all(&dir).is_ok());

    let zero_sha = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    assert!(
        fs::write(
            dir.join("SHA256SUMS"),
            format!("{zero_sha}  ../escape.tar.gz\n"),
        )
        .is_ok()
    );
    let err = verify_dir(&dir, None).err().unwrap_or_default();
    assert!(err.contains("Unsafe artifact filename"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let real = dir.join("real.bin");
        assert!(fs::write(&real, b"").is_ok());
        assert!(symlink(&real, dir.join("link.bin")).is_ok());
        assert!(fs::write(dir.join("SHA256SUMS"), format!("{zero_sha}  link.bin\n")).is_ok());
        assert!(verify_dir(&dir, None).is_err());
    }
    let _ = fs::remove_dir_all(&dir);
}

fn synthetic_zip_bytes(entries: &[(&str, u16, u32)]) -> Vec<u8> {
    let mut cd = Vec::new();
    for (name, version_made_by, ext_attrs) in entries {
        let name_bytes = name.as_bytes();
        let name_len = u16::try_from(name_bytes.len()).unwrap_or(0);
        cd.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
        cd.extend_from_slice(&version_made_by.to_le_bytes());
        cd.extend_from_slice(&20u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u32.to_le_bytes());
        cd.extend_from_slice(&0u32.to_le_bytes());
        cd.extend_from_slice(&0u32.to_le_bytes());
        cd.extend_from_slice(&name_len.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes());
        cd.extend_from_slice(&ext_attrs.to_le_bytes());
        cd.extend_from_slice(&0u32.to_le_bytes());
        cd.extend_from_slice(name_bytes);
    }
    let cd_size = u32::try_from(cd.len()).unwrap_or(0);
    let entry_count = u16::try_from(entries.len()).unwrap_or(0);
    let mut out = cd;
    out.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&entry_count.to_le_bytes());
    out.extend_from_slice(&entry_count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

#[test]
fn archive_entry_validator_rejects_traversal_drives_and_controls() {
    for clean in ["bin/pn-gui", "srx-sbc.exe", "include/prangri/sbc.h"] {
        assert!(
            validate_archive_entry_path(clean).is_ok(),
            "expected clean path accepted: {clean}"
        );
    }
    for bad in [
        "",
        "../a",
        "a/../b",
        "/abs",
        "\\abs",
        "C:\\evil",
        "a\0b",
        "bad\u{202E}name",
    ] {
        assert!(
            validate_archive_entry_path(bad).is_err(),
            "expected unsafe path rejected: {bad:?}"
        );
    }
}

#[test]
fn zip_validator_accepts_clean_and_rejects_traversal_and_unix_symlinks() {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let dir = env::temp_dir().join(format!(
        "pn-xtask-zip-val-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    assert!(fs::create_dir_all(&dir).is_ok());

    let clean = dir.join("clean.zip");
    let clean_bytes = synthetic_zip_bytes(&[
        ("srx-sbc.exe", 0, 0),
        ("pn-gui.exe", 0, 0),
        ("include/prangri/sbc.h", 3u16 << 8, 0o100644u32 << 16),
    ]);
    assert!(fs::write(&clean, clean_bytes).is_ok());
    assert!(validate_zip_entries(&clean).is_ok());

    let traversal = dir.join("traversal.zip");
    let traversal_bytes = synthetic_zip_bytes(&[("../escape.exe", 0, 0)]);
    assert!(fs::write(&traversal, traversal_bytes).is_ok());
    assert!(validate_zip_entries(&traversal).is_err());

    let drive = dir.join("drive.zip");
    let drive_bytes = synthetic_zip_bytes(&[("C:\\evil.exe", 0, 0)]);
    assert!(fs::write(&drive, drive_bytes).is_ok());
    assert!(validate_zip_entries(&drive).is_err());

    let symlink_zip = dir.join("symlink.zip");
    let symlink_bytes = synthetic_zip_bytes(&[("bin/pn-gui", 3u16 << 8, 0o120777u32 << 16)]);
    assert!(fs::write(&symlink_zip, symlink_bytes).is_ok());
    assert!(validate_zip_entries(&symlink_zip).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn tar_and_smoke_enforce_symlink_rejection_and_musl_pn_gui_boundary() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let dir = env::temp_dir().join(format!(
        "pn-xtask-smoke-bnd-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);

    let sym_stage = dir.join("sym-stage");
    assert!(fs::create_dir_all(&sym_stage).is_ok());
    assert!(fs::write(sym_stage.join("target.txt"), b"ok").is_ok());
    assert!(symlink("target.txt", sym_stage.join("link.txt")).is_ok());
    let sym_tar = dir.join("sym.tar.gz");
    assert!(create_tar_gz(&sym_stage, &sym_tar).is_ok());
    assert!(validate_tar_entries(&sym_tar).is_err());

    let stage = dir.join("stage");
    assert!(fs::create_dir_all(stage.join("bin")).is_ok());
    assert!(fs::create_dir_all(stage.join("include/prangri")).is_ok());
    for rel in SHIPPED_ABI_HEADERS {
        let name = header_file_name(rel);
        assert!(fs::write(stage.join("include/prangri").join(name), b"/* h */\n").is_ok());
    }
    assert!(
        fs::write(
            stage.join(TOOLCHAIN_RECORD_FILE),
            "rust_pinned: \"1.101.0\"\nrustc: \"rustc 1.101.0\"\ncargo: \"cargo 1.101.0\"\ntarget_triple: \"x86_64-unknown-linux-musl\"\n",
        )
        .is_ok()
    );

    let write_stub = |path: &Path, body: &str| {
        assert!(fs::write(path, body).is_ok());
        let mut perms = fs::metadata(path).map(|m| m.permissions()).ok();
        if let Some(p) = perms.as_mut() {
            p.set_mode(0o755);
            assert!(fs::set_permissions(path, p.clone()).is_ok());
        }
    };
    write_stub(&stage.join("bin/srx-sbc"), "#!/bin/sh\nexit 0\n");
    write_stub(&stage.join("bin/srx-gui"), "#!/bin/sh\nexit 0\n");

    let musl_tar = dir.join("prangri-v0.0.1-x86_64-unknown-linux-musl.tar.gz");
    assert!(create_tar_gz(&stage, &musl_tar).is_ok());
    let musl_args = vec![
        "--archive".to_owned(),
        musl_tar.to_string_lossy().into_owned(),
    ];
    assert!(cmd_smoke(&musl_args).is_ok());

    let gnu_tar = dir.join("prangri-v0.0.1-x86_64-unknown-linux-gnu.tar.gz");
    assert!(create_tar_gz(&stage, &gnu_tar).is_ok());
    let gnu_args = vec![
        "--archive".to_owned(),
        gnu_tar.to_string_lossy().into_owned(),
    ];
    let missing_err = cmd_smoke(&gnu_args).err().unwrap_or_default();
    assert!(missing_err.contains("Smoke archive missing binary"));

    write_stub(
        &stage.join("bin/pn-gui"),
        "#!/bin/sh\nif [ \"$1\" = \"--headless-smoke\" ] && [ \"$2\" = \"--receipt\" ]; then\n  printf '{}' > \"$3\"\nfi\nexit 0\n",
    );
    assert!(create_tar_gz(&stage, &gnu_tar).is_ok());
    assert!(cmd_smoke(&gnu_args).is_ok());

    let link_archive = dir.join("link-archive.tar.gz");
    assert!(symlink(&gnu_tar, &link_archive).is_ok());
    let link_args = vec![
        "--archive".to_owned(),
        link_archive.to_string_lossy().into_owned(),
    ];
    assert!(cmd_smoke(&link_args).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn alpha_prerelease_tags_resolve_and_route_channel() {
    assert_eq!(channel_for_version("0.1.0-alpha.1"), "alpha");
    assert_eq!(resolve_release_tag("0.1.0-alpha.1", None), "v0.1.0-alpha.1");
    assert_eq!(
        resolve_release_tag("0.1.0-alpha.1", Some("v0.1.0-alpha.1-r2")),
        "v0.1.0-alpha.1-r2"
    );
    assert_eq!(
        resolve_release_tag("0.1.0-alpha.1", Some("bad tag")),
        "v0.1.0-alpha.1"
    );
    assert_eq!(
        channel_for_release("0.1.0-alpha.1", "v0.1.0-alpha.1"),
        "alpha"
    );
    assert_eq!(
        channel_for_release("0.1.0-alpha.1", "v0.1.0-alpha.1-r2"),
        "alpha"
    );
}

#[test]
fn publish_check_passes_for_live_repo() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .unwrap_or_else(|| Path::new("."));
    let res = check_publish_order(repo_root);
    assert!(res.is_ok(), "live publish-check failed: {:?}", res.err());
}

#[test]
fn publish_check_flags_missing_readme_wrong_order_version_drift_and_publish_flag() {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = env::temp_dir().join(format!("pn-pubcheck-{}-{stamp}", std::process::id()));
    assert!(fs::create_dir_all(&dir).is_ok());
    assert!(fs::write(dir.join("VERSION"), "0.1.0-alpha.1\n").is_ok());
    assert!(
        fs::write(
            dir.join("Cargo.toml"),
            "[workspace.package]\nversion = \"0.0.1\"\nlicense = \"Apache-2.0\"\nrepository = \"https://github.com/Tantrh/prangri\"\nhomepage = \"https://prangri.dev\"\n",
        )
        .is_ok()
    );
    for (idx, name) in PUBLISH_ORDER.iter().enumerate() {
        let cdir = dir.join("crates").join(name);
        assert!(fs::create_dir_all(&cdir).is_ok());
        if idx != 0 {
            assert!(fs::write(cdir.join("README.md"), "# crate\n").is_ok());
        }
        let body = if STANDALONE_PUBLISH_CRATES.contains(name) {
            format!(
                "[package]\nname = \"{name}\"\ndescription = \"x\"\nversion = \"0.1.0-alpha.1\"\nlicense = \"Apache-2.0\"\nrepository = \"https://github.com/Tantrh/prangri\"\nhomepage = \"https://prangri.dev\"\ndocumentation = \"https://docs.rs/{name}\"\nreadme = \"README.md\"\nkeywords = [\"prangri\"]\ncategories = [\"gui\"]\npublish = false\n"
            )
        } else if *name == "pn-core" {
            format!(
                "[package]\nname = \"{name}\"\ndescription = \"x\"\nversion.workspace = true\nlicense.workspace = true\nrepository.workspace = true\nhomepage.workspace = true\ndocumentation = \"https://docs.rs/{name}\"\nreadme = \"README.md\"\nkeywords = [\"prangri\"]\ncategories = [\"gui\"]\n\n[dependencies]\npn-layout = {{ path = \"../pn-layout\", version = \"0.0.1\" }}\n"
            )
        } else {
            format!(
                "[package]\nname = \"{name}\"\ndescription = \"x\"\nversion.workspace = true\nlicense.workspace = true\nrepository.workspace = true\nhomepage.workspace = true\ndocumentation = \"https://docs.rs/{name}\"\nreadme = \"README.md\"\nkeywords = [\"prangri\"]\ncategories = [\"gui\"]\n"
            )
        };
        assert!(fs::write(cdir.join("Cargo.toml"), body).is_ok());
    }
    let err = check_publish_order(&dir).err().unwrap_or_default();
    assert!(err.contains("version = \"0.1.0-alpha.1\""), "{err}");
    assert!(err.contains("crates/pn-core/README.md"), "{err}");
    assert!(err.contains("before its own slot"), "{err}");
    assert!(err.contains("must pin version"), "{err}");
    assert!(err.contains("must remove publish = false"), "{err}");
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn copy_exec_rejects_symlink_src_and_dst_and_sets_exec_mode() -> Result<(), String> {
    use std::os::unix::fs::{PermissionsExt as _, symlink};

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = env::temp_dir().join(format!("pn-rel-exec-{}-{stamp}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    ensure_safe_dir_nofollow(&dir)?;
    let src = dir.join("tool");
    let dst = dir.join("bin/tool");
    let outside = dir.join("outside");
    let src_link = dir.join("tool_link");
    let dst_link = dir.join("dst_link");
    fs::write(&src, b"#!/bin/sh\n").map_err(|e| e.to_string())?;
    fs::write(&outside, b"keep").map_err(|e| e.to_string())?;
    symlink(&src, &src_link).map_err(|e| e.to_string())?;
    symlink(&outside, &dst_link).map_err(|e| e.to_string())?;

    assert!(copy_exec(&src_link, &dst, false).is_err());
    assert!(copy_exec(&src, &dst_link, false).is_err());
    assert_eq!(fs::read(&outside).map_err(|e| e.to_string())?, b"keep");

    copy_exec(&src, &dst, false)?;
    assert_eq!(fs::read(&dst).map_err(|e| e.to_string())?, b"#!/bin/sh\n");
    let mode = fs::symlink_metadata(&dst)
        .map_err(|e| e.to_string())?
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o755);

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[cfg(unix)]
#[test]
fn prepare_archive_output_and_remove_stage_reject_symlinks_and_dirs() -> Result<(), String> {
    use std::os::unix::fs::symlink;

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = env::temp_dir().join(format!("pn-rel-arch-{}-{stamp}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    ensure_safe_dir_nofollow(&dir)?;
    let outside = dir.join("outside.zip");
    fs::write(&outside, b"keep").map_err(|e| e.to_string())?;

    let live_link = dir.join("live.zip");
    symlink(&outside, &live_link).map_err(|e| e.to_string())?;
    assert!(prepare_archive_output(&live_link, true).is_err());
    assert!(prepare_archive_output(&live_link, false).is_err());
    assert_eq!(fs::read(&outside).map_err(|e| e.to_string())?, b"keep");

    let dangling = dir.join("dangling.zip");
    symlink(dir.join("missing.zip"), &dangling).map_err(|e| e.to_string())?;
    assert!(prepare_archive_output(&dangling, true).is_err());

    let subdir = dir.join("subdir.zip");
    fs::create_dir(&subdir).map_err(|e| e.to_string())?;
    assert!(prepare_archive_output(&subdir, true).is_err());

    let reg = dir.join("ok.zip");
    fs::write(&reg, b"old").map_err(|e| e.to_string())?;
    prepare_archive_output(&reg, false)?;
    assert!(reg.exists());
    prepare_archive_output(&reg, true)?;
    assert!(!reg.exists());

    let stage_link = dir.join("stage_link");
    symlink(&subdir, &stage_link).map_err(|e| e.to_string())?;
    assert!(remove_regular_dir_if_exists(&stage_link).is_err());
    assert!(remove_regular_dir_if_exists(&reg).is_ok());
    assert!(subdir.exists());
    remove_regular_dir_if_exists(&subdir)?;
    assert!(!subdir.exists());

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[cfg(unix)]
#[test]
fn copy_abi_headers_rejects_symlink_destination() -> Result<(), String> {
    use std::os::unix::fs::symlink;

    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| "cannot locate repo root".to_owned())?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = env::temp_dir().join(format!("pn-rel-hdr-{}-{stamp}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    ensure_safe_dir_nofollow(&dir)?;
    let real_dst = dir.join("real");
    let link_dst = dir.join("link");
    fs::create_dir(&real_dst).map_err(|e| e.to_string())?;
    symlink(&real_dst, &link_dst).map_err(|e| e.to_string())?;
    assert!(copy_abi_headers(repo_root, &link_dst).is_err());
    assert!(copy_abi_headers(repo_root, &link_dst.join("nested")).is_err());
    assert!(!real_dst.join("nested").exists());
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
