//! FFI boundary and assurance liveness wiring checks.

use super::*;

pub(super) const PORTABLE_RUNTIME_CRATES: &[&str] = &[
    "pn-core",
    "pn-sbc",
    "pn-seam",
    "pn-render",
    "pn-layout",
    "pn-widgets",
    "pn-web",
    "pn-diff",
    "pn-platform",
    "pn-shell",
];

/// Verifies `PN-ASSURE-04` keeps zero `unsafe` in runtime crates and zero default deps in `pn-ffi`.
pub fn check_assurance_ffi_boundary(repo_root: &Path) -> Result<(), String> {
    let mut errors = Vec::new();

    for name in PORTABLE_RUNTIME_CRATES {
        let lib_rs = repo_root.join("crates").join(name).join("src/lib.rs");
        match read_regular_utf8_capped(&lib_rs, MAX_GATE_FILE_BYTES) {
            Ok(text) => {
                if !text.contains("#![forbid(unsafe_code)]") {
                    errors.push(format!(
                        "PN-ASSURE-04: crates/{name}/src/lib.rs must declare #![forbid(unsafe_code)]."
                    ));
                }
            }
            Err(e) => errors.push(format!(
                "PN-ASSURE-04: failed reading crates/{name}/src/lib.rs: {e}"
            )),
        }
        let src_dir = repo_root.join("crates").join(name).join("src");
        if is_real_dir(&src_dir) {
            let mut visited = 0usize;
            walk_allow_unsafe_rs(repo_root, &src_dir, 0, &mut visited, &mut errors);
        }
    }

    let ffi_lib = repo_root.join("crates/pn-ffi/src/lib.rs");
    match read_regular_utf8_capped(&ffi_lib, MAX_GATE_FILE_BYTES) {
        Ok(text) if text.contains("#![deny(unsafe_code)]") => {}
        Ok(_) => errors.push(
            "PN-ASSURE-04: crates/pn-ffi/src/lib.rs must declare #![deny(unsafe_code)].".to_owned(),
        ),
        Err(e) => errors.push(format!(
            "PN-ASSURE-04: failed reading crates/pn-ffi/src/lib.rs: {e}"
        )),
    }

    let host_abi = repo_root.join("crates/pn-ffi/src/host_abi.rs");
    match read_regular_utf8_capped(&host_abi, MAX_GATE_FILE_BYTES) {
        Ok(text) => {
            for needle in [
                "MAX_HOST_SURFACE_WIDTH_PX",
                "MAX_HOST_DISPLAY_OPS",
                "MAX_HOST_GLYPH_ATLAS_BYTES",
                "MAX_FFI_DISPLAY_OPS",
                "MAX_FFI_SURFACE_DIM_PX",
                "MAX_FFI_GLYPH_ATLAS_BYTES",
                "validate_display_list_cap",
                "validate_surface_dims_rgba",
                "validate_glyph_atlas_upload_r8",
            ] {
                if !text.contains(needle) {
                    errors.push(format!(
                        "PN-ASSURE-04: crates/pn-ffi/src/host_abi.rs missing {needle}."
                    ));
                }
            }
        }
        Err(e) => errors.push(format!(
            "PN-ASSURE-04: failed reading crates/pn-ffi/src/host_abi.rs: {e}"
        )),
    }

    let ffi_manifest = repo_root.join("crates/pn-ffi/Cargo.toml");
    match read_regular_utf8_capped(&ffi_manifest, MAX_GATE_FILE_BYTES) {
        Ok(text) => {
            if !text.contains("default = []") {
                errors.push(
                    "PN-ASSURE-04: crates/pn-ffi/Cargo.toml must keep default = [].".to_owned(),
                );
            }
            let mut in_deps = false;
            for raw_line in text.lines() {
                let line = raw_line.trim();
                if line.starts_with('[') {
                    in_deps = line == "[dependencies]";
                    continue;
                }
                if !in_deps || line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if !line.contains("optional = true") {
                    errors.push(format!(
                        "PN-ASSURE-04: non-optional default dependency in crates/pn-ffi/Cargo.toml: {line}"
                    ));
                }
            }
        }
        Err(e) => errors.push(format!(
            "PN-ASSURE-04: failed reading crates/pn-ffi/Cargo.toml: {e}"
        )),
    }

    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    Ok(())
}

pub(super) fn walk_allow_unsafe_rs(
    repo_root: &Path,
    dir: &Path,
    depth: usize,
    visited: &mut usize,
    errors: &mut Vec<String>,
) {
    if depth > MAX_WALK_DEPTH || *visited >= MAX_GATE_SCAN_ENTRIES {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths = Vec::new();
    for entry in entries.flatten() {
        if *visited >= MAX_GATE_SCAN_ENTRIES {
            break;
        }
        *visited += 1;
        paths.push(entry.path());
    }
    paths.sort();

    for path in paths {
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if crate::is_symlink_or_reparse(&meta) {
            continue;
        }
        if meta.is_dir() {
            walk_allow_unsafe_rs(repo_root, &path, depth + 1, visited, errors);
            continue;
        }
        if !meta.is_file() || path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let Ok(text) = read_regular_utf8_capped(&path, MAX_GATE_FILE_BYTES) else {
            continue;
        };
        if text.contains("allow(unsafe_code)") {
            let rel = path.strip_prefix(repo_root).unwrap_or(&path).display();
            errors.push(format!(
                "PN-ASSURE-04: prohibited allow(unsafe_code) in {rel}."
            ));
        }
    }
}

/// Verifies `PN-ASSURE-05` liveness fixtures remain wired into `pn-shell` (`V-INV-04`).
pub fn check_assurance_liveness_wiring(repo_root: &Path) -> Result<(), String> {
    let liveness_path = repo_root.join("crates/pn-shell/src/assurance_liveness.rs");
    if !is_real_file(&liveness_path) {
        return Err(
            "DetectorInert: PN-ASSURE-05 assurance liveness module missing at crates/pn-shell/src/assurance_liveness.rs."
                .to_owned(),
        );
    }
    let liveness_src = read_regular_utf8_capped(&liveness_path, MAX_GATE_FILE_BYTES)
        .map_err(|e| format!("DetectorInert: failed reading assurance_liveness.rs: {e}"))?;
    if !liveness_src.contains("DetectorInert")
        || !liveness_src.contains("run_assurance_liveness_suite")
    {
        return Err(
            "DetectorInert: PN-ASSURE-05 assurance_liveness.rs lacks DetectorInert or run_assurance_liveness_suite."
                .to_owned(),
        );
    }
    let gates_path = repo_root.join("crates/pn-shell/src/gates/platform.rs");
    let gates_src = read_regular_utf8_capped(&gates_path, MAX_GATE_FILE_BYTES).map_err(|e| {
        format!("DetectorInert: failed reading crates/pn-shell/src/gates/platform.rs: {e}")
    })?;
    if !gates_src.contains("run_assurance_liveness_suite") {
        return Err(
            "DetectorInert: crates/pn-shell/src/gates/platform.rs does not call run_assurance_liveness_suite."
                .to_owned(),
        );
    }
    Ok(())
}
