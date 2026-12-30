//! Release bundle headers, archives, and the dist command.

use super::*;

/// Every tracked C11 ABI header that release bundles ship, in
/// `.srx/abi-golden.yaml` order. Bundles install each one flat under
/// `include/prangri/<file name>`.
pub const SHIPPED_ABI_HEADERS: &[&str] = &[
    "wave2/layout/abi/layout.h",
    "wave2/platform/abi/platform.h",
    "wave2/render/abi/render.h",
    "wave2/runtime/abi/runtime.h",
    "wave2/sbc/abi/sbc.h",
    "wave2/seam/abi/seam.h",
    "wave2/slab/abi/slab.h",
    "wave2/text/abi/text.h",
    "wave2/web/abi/web.h",
    "wave2/widgets/abi/widgets.h",
    "wave3/pn_core/abi/pn_core.h",
    "wave3/pn_diff/abi/pn_diff.h",
    "wave3/pn_layout/abi/pn_layout.h",
    "wave3/pn_platform/abi/pn_platform.h",
    "wave3/pn_render/abi/pn_render.h",
    "wave3/pn_sbc/abi/pn_sbc.h",
    "wave3/pn_seam/abi/pn_seam.h",
    "wave3/pn_shell/abi/pn_shell.h",
    "wave3/pn_web/abi/pn_web.h",
    "wave3/pn_widgets/abi/pn_widgets.h",
];

pub(super) fn header_file_name(rel: &str) -> &str {
    rel.rsplit('/').next().unwrap_or(rel)
}

/// Copy every entry of [`SHIPPED_ABI_HEADERS`] into `include_dst`.
/// Fail closed when a header is missing or is not a regular file.
pub fn copy_abi_headers(repo_root: &Path, include_dst: &Path) -> Result<usize, String> {
    let missing: Vec<&str> = SHIPPED_ABI_HEADERS
        .iter()
        .copied()
        .filter(|rel| !is_real_file(&repo_root.join(rel)))
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "Missing shipped ABI header(s): {}.",
            missing.join(", ")
        ));
    }
    fs::create_dir_all(include_dst)
        .map_err(|e| format!("Cannot create {}: {e}", include_dst.display()))?;
    for rel in SHIPPED_ABI_HEADERS {
        let src = repo_root.join(rel);
        let dst = include_dst.join(header_file_name(rel));
        fs::copy(&src, &dst)
            .map_err(|e| format!("Cannot copy {} -> {}: {e}", src.display(), dst.display()))?;
    }
    Ok(SHIPPED_ABI_HEADERS.len())
}

/// Verify that `<bundle_root>/include/prangri/` holds exactly the
/// [`SHIPPED_ABI_HEADERS`] file names.
pub fn check_shipped_headers(bundle_root: &Path) -> Result<(), String> {
    let inc = bundle_root.join("include/prangri");
    let mut errors = Vec::new();
    for rel in SHIPPED_ABI_HEADERS {
        let name = header_file_name(rel);
        if !is_real_file(&inc.join(name)) {
            errors.push(format!("missing header 'include/prangri/{name}'"));
        }
    }
    if is_real_dir(&inc) {
        for entry in read_dir_bounded(&inc, MAX_DIR_ENTRIES)? {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !SHIPPED_ABI_HEADERS
                .iter()
                .any(|rel| header_file_name(rel) == name)
            {
                errors.push(format!("unexpected entry 'include/prangri/{name}'"));
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "Bundle header set mismatch: {}.",
            errors.join("; ")
        ))
    }
}

/// File name of the toolchain record inside each release bundle.
pub const TOOLCHAIN_RECORD_FILE: &str = "TOOLCHAIN.txt";

/// Toolchain record for one bundle: `cargo xtask toolchain record` plus the target triple.
pub fn bundle_toolchain_record(repo_root: &Path, triple: &str) -> Result<String, String> {
    validate_triple(triple)?;
    let mut text = crate::toolchain::record(repo_root)?;
    text.push_str(&format!("target_triple: \"{triple}\"\n"));
    Ok(text)
}

/// Verify that a bundle carries a toolchain record with the required keys.
pub fn check_bundle_toolchain_record(bundle_root: &Path) -> Result<(), String> {
    let path = bundle_root.join(TOOLCHAIN_RECORD_FILE);
    let text = read_regular_utf8_capped(&path, MAX_RELEASE_META_BYTES)
        .map_err(|e| format!("missing or unreadable {TOOLCHAIN_RECORD_FILE}: {e}"))?;
    let missing: Vec<&str> = [
        "rust_pinned: \"",
        "rustc: \"",
        "cargo: \"",
        "target_triple: \"",
    ]
    .into_iter()
    .filter(|key| !text.lines().any(|l| l.starts_with(key)))
    .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{TOOLCHAIN_RECORD_FILE} lacks key(s): {}.",
            missing.join(", ")
        ))
    }
}

pub(super) fn create_tar_gz(stage: &Path, out_file: &Path) -> Result<(), String> {
    let abs_out = resolve_abs(out_file)?;
    let abs_stage = resolve_abs(stage)?;
    let mut cmd = Command::new("tar");
    cmd.arg("-czf")
        .arg(&abs_out)
        .arg("-C")
        .arg(&abs_stage)
        .arg(".");
    run_cmd(cmd, "tar")
}

pub(super) fn create_zip(stage: &Path, out_file: &Path) -> Result<(), String> {
    let abs_out = resolve_abs(out_file)?;
    let abs_stage = resolve_abs(stage)?;
    if abs_out.exists() {
        let _ = fs::remove_file(&abs_out);
    }
    if cfg!(windows) {
        let src_glob = abs_stage.join("*");
        let mut cmd = Command::new("pwsh");
        cmd.env("SRX_ZIP_SRC", &src_glob)
            .env("SRX_ZIP_DST", &abs_out)
            .args([
                "-NoProfile",
                "-Command",
                "Compress-Archive -Path $env:SRX_ZIP_SRC -DestinationPath $env:SRX_ZIP_DST -Force",
            ]);
        run_cmd(cmd, "pwsh Compress-Archive")
    } else {
        let mut cmd = Command::new("zip");
        cmd.current_dir(&abs_stage)
            .arg("-rq")
            .arg(&abs_out)
            .arg(".");
        run_cmd(cmd, "zip")
    }
}

pub(super) fn cmd_dist(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let version = crate::read_version(repo_root)?;
    validate_version(&version)?;
    let mut triples: Vec<String> = Vec::new();
    let mut profile = "dist".to_owned();
    let mut out_dir = repo_root.join("dist").join(format!("v{version}"));
    let mut dry_run = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--triple" => {
                let raw = next_val(args, &mut i, "--triple")?;
                validate_triple(raw)?;
                triples.push(raw.to_owned());
            }
            "--profile" => {
                let raw = next_val(args, &mut i, "--profile")?;
                if !matches!(raw, "dist" | "release") {
                    return Err(format!("Invalid --profile '{raw}'. Use dist or release."));
                }
                profile = raw.to_owned();
            }
            "--out" => {
                let raw = next_val(args, &mut i, "--out")?;
                out_dir = resolve_abs(Path::new(raw))?;
            }
            "--dry-run" => dry_run = true,
            other => return Err(format!("Unknown release dist argument '{other}'.")),
        }
        i += 1;
    }

    if triples.is_empty() {
        triples.push(host_triple());
    }
    if dry_run {
        println!(
            "[prangri dist v{version}] dry-run profile={profile} out={} triples={}",
            out_dir.display(),
            triples.join(", ")
        );
        return Ok(());
    }

    fs::create_dir_all(&out_dir)
        .map_err(|e| format!("Cannot create {}: {e}", out_dir.display()))?;
    let host = host_triple();

    for triple in &triples {
        let is_musl = triple.contains("-linux-musl");
        let is_win = triple.contains("windows");
        let use_zig = is_musl || (triple.contains("-linux-gnu") && triple != &host);

        let mut cmd = Command::new("cargo");
        cmd.current_dir(repo_root);
        if use_zig {
            cmd.arg("zigbuild");
        } else {
            cmd.arg("build");
        }
        if profile == "release" {
            cmd.arg("--release");
        } else {
            cmd.args(["--profile", &profile]);
        }
        cmd.args(["--target", triple]);
        for bin in RELEASE_BINS {
            cmd.args(["--bin", bin]);
        }
        run_cmd(
            cmd,
            if use_zig {
                "cargo zigbuild"
            } else {
                "cargo build"
            },
        )?;

        if !is_musl {
            let mut desktop_cmd = Command::new("cargo");
            desktop_cmd.current_dir(repo_root);
            if use_zig {
                desktop_cmd.arg("zigbuild");
            } else {
                desktop_cmd.arg("build");
            }
            desktop_cmd.args(["--manifest-path", "crates/pn-desktop/Cargo.toml"]);
            if profile == "release" {
                desktop_cmd.arg("--release");
            } else {
                desktop_cmd.args(["--profile", &profile]);
            }
            desktop_cmd.args(["--target", triple, "--bin", DESKTOP_RELEASE_BIN]);
            run_cmd(
                desktop_cmd,
                if use_zig {
                    "cargo zigbuild pn-gui"
                } else {
                    "cargo build pn-gui"
                },
            )?;
        }

        let bin_dir = cargo_target_dir(repo_root.join("target"))
            .join(triple)
            .join(&profile);
        let stage = out_dir.join(format!("stage-{triple}"));
        if stage.exists() {
            let _ = fs::remove_dir_all(&stage);
        }
        fs::create_dir_all(&stage)
            .map_err(|e| format!("Cannot create {}: {e}", stage.display()))?;

        for bin in RELEASE_BINS {
            let name = if is_win {
                format!("{bin}.exe")
            } else {
                (*bin).to_owned()
            };
            let dst = if is_win {
                stage.join(&name)
            } else {
                stage.join("bin").join(&name)
            };
            copy_exec(&bin_dir.join(&name), &dst, is_win)?;
        }

        if !is_musl {
            let desktop_bin_dir = cargo_target_dir(repo_root.join("crates/pn-desktop/target"))
                .join(triple)
                .join(&profile);
            let name = if is_win {
                format!("{DESKTOP_RELEASE_BIN}.exe")
            } else {
                DESKTOP_RELEASE_BIN.to_owned()
            };
            let dst = if is_win {
                stage.join(&name)
            } else {
                stage.join("bin").join(&name)
            };
            copy_exec(&desktop_bin_dir.join(&name), &dst, is_win)?;
        }

        let _ = copy_abi_headers(repo_root, &stage.join("include/prangri"))?;
        for doc in ["LICENSE", "NOTICE", "README.md"] {
            let p = repo_root.join(doc);
            if p.is_file() {
                fs::copy(&p, stage.join(doc)).map_err(|e| format!("Cannot copy {doc}: {e}"))?;
            }
        }
        fs::write(
            stage.join(TOOLCHAIN_RECORD_FILE),
            bundle_toolchain_record(repo_root, triple)?,
        )
        .map_err(|e| format!("Cannot write {TOOLCHAIN_RECORD_FILE}: {e}"))?;

        let archive_path = if is_win {
            let path = out_dir.join(format!("prangri-v{version}-{triple}.zip"));
            create_zip(&stage, &path)?;
            path
        } else {
            let path = out_dir.join(format!("prangri-v{version}-{triple}.tar.gz"));
            create_tar_gz(&stage, &path)?;
            path
        };
        let _ = fs::remove_dir_all(&stage);
        println!("OK: built {}", archive_path.display());
    }
    Ok(())
}
