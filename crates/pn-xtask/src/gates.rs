//! Validates `.srx/gates.yaml` against `crates/pn-shell/src/gates/` and local evidence paths.

use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::Path;

mod assurance;
mod publish;
mod registry;

#[cfg(test)]
use assurance::PORTABLE_RUNTIME_CRATES;
use assurance::walk_allow_unsafe_rs;
pub use assurance::{check_assurance_ffi_boundary, check_assurance_liveness_wiring};
#[cfg(test)]
use publish::UNPUBLISHED_CRATES;
pub use publish::{
    check_crate_publish_workflows, check_desktop_preview_boundary, check_unpublished_boundary,
    crate_publish_workflow_errors,
};
pub use registry::{check_release_registry_disclosure, release_registry_errors};

const EXPECTED_LIVE_GATES: usize = 23;
const EXPECTED_ROADMAP_GATES: usize = 8;
const VALID_STATUSES: &[&str] = &["planned", "scaffold", "harness_ready", "pass", "blocked"];
const MAX_GATE_FILE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_GATE_SCAN_ENTRIES: usize = 16_384;

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0100
    }
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
    ))]
    {
        0x2_0000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0004
    }
    #[cfg(target_os = "linux")]
    {
        0x0800
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_dir())
}

fn is_real_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_file())
}

fn read_regular_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, String> {
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(format!(
            "path '{}' must be a regular non-symlink file",
            path.display()
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = opts.open(path).map_err(|e| e.to_string())?;
    let fmeta = file.metadata().map_err(|e| e.to_string())?;
    if !fmeta.file_type().is_file() {
        return Err(format!("path '{}' is not a regular file", path.display()));
    }
    if fmeta.len() > max_bytes {
        return Err(format!(
            "file '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() as u64 > max_bytes {
        return Err(format!(
            "file '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    String::from_utf8(buf).map_err(|e| format!("invalid UTF-8: {e}"))
}

#[derive(Debug, Default)]
pub struct GateReport {
    pub live_ids: Vec<String>,
    pub roadmap_ids: Vec<String>,
    pub bad_statuses: Vec<String>,
    pub missing_evidence: Vec<String>,
}

pub fn check(repo_root: &Path) -> Result<(), String> {
    let gates_raw =
        read_regular_utf8_capped(&repo_root.join(".srx/gates.yaml"), MAX_GATE_FILE_BYTES)
            .map_err(|e| format!("Failed reading .srx/gates.yaml: {e}"))?;
    // Hardware gates with a valid Measured record can move from roadmap to live.
    let promoted = crate::evidence::check_repo(repo_root, &gates_raw)?;
    let live = EXPECTED_LIVE_GATES + promoted.len();
    let roadmap = EXPECTED_ROADMAP_GATES - promoted.len();
    let report = inspect_gates(&gates_raw, repo_root);
    if report.live_ids.len() != live || report.roadmap_ids.len() != roadmap {
        return Err(format!(
            ".srx/gates.yaml expected {live} live + {roadmap} roadmap gates, got {} + {}.",
            report.live_ids.len(),
            report.roadmap_ids.len()
        ));
    }
    if !report.bad_statuses.is_empty() {
        return Err(format!(
            ".srx/gates.yaml has invalid status value(s): {}",
            report.bad_statuses.join(", ")
        ));
    }
    if !report.missing_evidence.is_empty() {
        return Err(format!(
            ".srx/gates.yaml references missing local evidence path(s): {}",
            report.missing_evidence.join(", ")
        ));
    }

    let shell_gates_path = repo_root.join("crates/pn-shell/src/gates/mod.rs");
    let shell_gates = read_regular_utf8_capped(&shell_gates_path, MAX_GATE_FILE_BYTES)
        .map_err(|e| format!("Failed reading crates/pn-shell/src/gates/mod.rs: {e}"))?;
    let mut missing_in_code = Vec::new();
    for id in &report.live_ids {
        // A promoted hardware gate has a record, not a CPU gate in pn-shell.
        if promoted.contains(&id.as_str()) {
            continue;
        }
        let needle = format!("\"{id}\"");
        if !shell_gates.contains(&needle) {
            missing_in_code.push(id.clone());
        }
    }
    if !missing_in_code.is_empty() {
        return Err(format!(
            "Live gate ID(s) in .srx/gates.yaml missing from crates/pn-shell/src/gates/mod.rs: {}",
            missing_in_code.join(", ")
        ));
    }

    check_zero_entitlement_boundary(repo_root)?;
    check_assurance_ffi_boundary(repo_root)?;
    check_assurance_liveness_wiring(repo_root)?;
    check_desktop_preview_boundary(repo_root)?;
    check_unpublished_boundary(repo_root)?;
    check_crate_publish_workflows(repo_root)?;
    check_release_registry_disclosure(repo_root)?;

    println!(
        "OK: gates check passed ({} live + {} roadmap gates, all evidence paths valid, zero-entitlement boundary, PN-ASSURE-04 FFI boundary, PN-ASSURE-05 liveness wiring, ADR-0016 desktop preview, unpublished-crate, and crate publish workflow boundaries).",
        report.live_ids.len(),
        report.roadmap_ids.len()
    );
    Ok(())
}

const MAX_WALK_DEPTH: usize = 64;

const PROHIBITED_ENTITLEMENT_TOKENS: &[&str] = &[
    "sharbh-enterprise",
    "check_entitlement",
    "license_expiry",
    "license_key_expired",
    "LicenseEnforcer",
    "MeterUsage",
    "RegisterUsage",
];

pub fn check_zero_entitlement_boundary(repo_root: &Path) -> Result<(), String> {
    let mut errors = Vec::new();
    let root_manifest = repo_root.join("Cargo.toml");
    if is_real_file(&root_manifest)
        && let Ok(text) = read_regular_utf8_capped(&root_manifest, MAX_GATE_FILE_BYTES)
        && text.contains("sharbh-enterprise")
    {
        errors.push("Prohibited reference to 'sharbh-enterprise' in Cargo.toml.".to_owned());
    }

    let crates_dir = repo_root.join("crates");
    if is_real_dir(&crates_dir) {
        for manifest in read_crate_manifests(&crates_dir) {
            if let Ok(text) = read_regular_utf8_capped(&manifest, MAX_GATE_FILE_BYTES)
                && text.contains("sharbh-enterprise")
            {
                let rel = manifest
                    .strip_prefix(repo_root)
                    .unwrap_or(&manifest)
                    .display();
                errors.push(format!(
                    "Prohibited reference to 'sharbh-enterprise' in {rel}."
                ));
            }
        }
        let mut visited = 0usize;
        walk_zero_entitlement_rs(repo_root, &crates_dir, 0, &mut visited, &mut errors);
    }

    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    Ok(())
}

fn read_crate_manifests(crates_dir: &Path) -> Vec<std::path::PathBuf> {
    let mut manifests = Vec::new();
    let Ok(entries) = fs::read_dir(crates_dir) else {
        return manifests;
    };
    for entry in entries.take(MAX_GATE_SCAN_ENTRIES).flatten() {
        let path = entry.path();
        if is_real_dir(&path) {
            let manifest = path.join("Cargo.toml");
            if is_real_file(&manifest) {
                manifests.push(manifest);
            }
        }
    }
    manifests.sort();
    manifests
}

fn walk_zero_entitlement_rs(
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

    let self_validator = repo_root.join("crates/pn-xtask/src/gates.rs");
    let crates_dir = repo_root.join("crates");

    for path in paths {
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            if path.file_name().and_then(|n| n.to_str()) == Some("target") {
                continue;
            }
            walk_zero_entitlement_rs(repo_root, &path, depth + 1, visited, errors);
            continue;
        }
        if !meta.is_file() || path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        if path == self_validator {
            continue;
        }
        let Ok(rel) = path.strip_prefix(&crates_dir) else {
            continue;
        };
        if !rel.components().any(|c| c.as_os_str() == "src") {
            continue;
        }
        let Ok(text) = read_regular_utf8_capped(&path, MAX_GATE_FILE_BYTES) else {
            continue;
        };
        for token in PROHIBITED_ENTITLEMENT_TOKENS {
            if text.contains(token) {
                let display = path.strip_prefix(repo_root).unwrap_or(&path).display();
                errors.push(format!(
                    "Prohibited commercial entitlement token '{token}' in {display}."
                ));
            }
        }
    }
}

pub fn inspect_gates(raw: &str, repo_root: &Path) -> GateReport {
    let mut section = "";
    let mut report = GateReport::default();

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed == "live_gates:" {
            section = "live";
            continue;
        }
        if trimmed == "roadmap_gates:" {
            section = "roadmap";
            continue;
        }
        if let Some(val) = trimmed.strip_prefix("- id:") {
            let id = val.trim().trim_matches('"').trim_matches('\'').to_owned();
            if section == "live" {
                report.live_ids.push(id);
            } else if section == "roadmap" {
                report.roadmap_ids.push(id);
            }
        } else if let Some(val) = trimmed.strip_prefix("status:") {
            let st = val.trim().trim_matches('"').trim_matches('\'');
            if !VALID_STATUSES.contains(&st) {
                report.bad_statuses.push(st.to_owned());
            }
        } else if let Some(val) = trimmed.strip_prefix("evidence:") {
            let ev = val.trim().trim_matches('"').trim_matches('\'');
            if !ev.starts_with("http://") && !ev.starts_with("https://") {
                let rel = ev.split(" (").next().unwrap_or(ev).trim();
                if !rel.is_empty() && !repo_root.join(rel).exists() {
                    report.missing_evidence.push(rel.to_owned());
                }
            }
        }
    }
    report
}

#[cfg(test)]
mod zero_entitlement_tests {
    use super::check_zero_entitlement_boundary;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn enforces_zero_entitlement_boundary() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!(
            "pn-ze-test-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        ));
        let clean_src = dir.join("crates/pn-clean/src");
        let self_src = dir.join("crates/pn-xtask/src");
        fs::create_dir_all(&clean_src)?;
        fs::create_dir_all(&self_src)?;
        fs::write(dir.join("Cargo.toml"), "[workspace]\nmembers = []\n")?;
        fs::write(
            dir.join("crates/pn-clean/Cargo.toml"),
            "[package]\nname = \"pn-clean\"\n",
        )?;
        fs::write(clean_src.join("lib.rs"), "pub fn ok() -> bool { true }\n")?;
        fs::write(
            self_src.join("gates.rs"),
            "const X: &str = \"sharbh-enterprise check_entitlement MeterUsage\";\n",
        )?;

        assert!(check_zero_entitlement_boundary(&dir).is_ok());

        let foo_src = dir.join("crates/pn-foo/src");
        fs::create_dir_all(&foo_src)?;
        fs::write(
            dir.join("crates/pn-foo/Cargo.toml"),
            "[dependencies]\nsharbh-enterprise = \"0.1\"\n",
        )?;
        fs::write(
            foo_src.join("lib.rs"),
            "pub fn check_entitlement() {}\npub struct MeterUsage;\n",
        )?;

        let err = match check_zero_entitlement_boundary(&dir) {
            Ok(()) => return Err("expected zero-entitlement check to fail".into()),
            Err(e) => e,
        };
        assert_eq!(err.lines().count(), 3, "unexpected errors:\n{err}");

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn read_regular_utf8_capped_enforces_limit_and_rejects_symlinks()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!(
            "pn-gates-cap-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        ));
        fs::create_dir_all(&dir)?;
        let f = dir.join("gates.yaml");
        fs::write(&f, "live_gates: []\n")?;
        assert!(super::read_regular_utf8_capped(&f, 64).is_ok());
        assert!(super::read_regular_utf8_capped(&f, 4).is_err());

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let link = dir.join("link.yaml");
            symlink(&f, &link)?;
            assert!(super::read_regular_utf8_capped(&link, 64).is_err());
        }

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn assurance_liveness_wiring_passes_repo_and_flags_missing_fixture()
    -> Result<(), Box<dyn std::error::Error>> {
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(std::path::Path::parent)
            .ok_or("missing repo root")?;
        assert!(super::check_assurance_liveness_wiring(repo_root).is_ok());

        let dir = std::env::temp_dir().join(format!(
            "pn-assure-05-wire-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        ));
        let src = dir.join("crates/pn-shell/src");
        fs::create_dir_all(&src)?;
        let err = match super::check_assurance_liveness_wiring(&dir) {
            Ok(()) => return Err("expected DetectorInert error".into()),
            Err(e) => e,
        };
        assert!(err.contains("DetectorInert"), "unexpected error: {err}");
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn assurance_ffi_boundary_passes_repo_and_flags_violations()
    -> Result<(), Box<dyn std::error::Error>> {
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(std::path::Path::parent)
            .ok_or("missing repo root")?;
        assert!(super::check_assurance_ffi_boundary(repo_root).is_ok());

        let dir = std::env::temp_dir().join(format!(
            "pn-assure-04-ffi-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        ));
        for name in super::PORTABLE_RUNTIME_CRATES {
            let src = dir.join("crates").join(name).join("src");
            fs::create_dir_all(&src)?;
            let body = if *name == "pn-core" {
                "pub fn missing_forbid() {}\n"
            } else {
                "#![forbid(unsafe_code)]\n"
            };
            fs::write(src.join("lib.rs"), body)?;
        }
        let ffi_src = dir.join("crates/pn-ffi/src");
        fs::create_dir_all(&ffi_src)?;
        fs::write(ffi_src.join("lib.rs"), "#![deny(unsafe_code)]\n")?;
        fs::write(
            ffi_src.join("host_abi.rs"),
            "pub const MAX_HOST_SURFACE_WIDTH_PX: u32 = 3840;\n\
             pub const MAX_HOST_DISPLAY_OPS: usize = 65536;\n\
             pub const MAX_HOST_GLYPH_ATLAS_BYTES: usize = 1048576;\n\
             pub const MAX_FFI_DISPLAY_OPS: usize = 65536;\n\
             pub const MAX_FFI_SURFACE_DIM_PX: u32 = 16384;\n\
             pub const MAX_FFI_GLYPH_ATLAS_BYTES: usize = 16777216;\n\
             pub fn validate_display_list_cap() {}\n\
             pub fn validate_surface_dims_rgba() {}\n\
             pub fn validate_glyph_atlas_upload_r8() {}\n",
        )?;
        fs::write(
            dir.join("crates/pn-ffi/Cargo.toml"),
            "[features]\ndefault = []\n\n[dependencies]\nfoo = \"0.1\"\n",
        )?;

        let err = match super::check_assurance_ffi_boundary(&dir) {
            Ok(()) => return Err("expected PN-ASSURE-04 boundary check to fail".into()),
            Err(e) => e,
        };
        assert!(err.contains("pn-core/src/lib.rs"), "unexpected:\n{err}");
        assert!(
            err.contains("non-optional default dependency"),
            "unexpected:\n{err}"
        );
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn unpublished_boundary_passes_repo_and_flags_violations()
    -> Result<(), Box<dyn std::error::Error>> {
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(std::path::Path::parent)
            .ok_or("missing repo root")?;
        if let Err(e) = super::check_unpublished_boundary(repo_root) {
            return Err(e.into());
        }

        let dir = std::env::temp_dir().join(format!(
            "pn-unpublished-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        ));
        for name in super::UNPUBLISHED_CRATES {
            fs::create_dir_all(dir.join("crates").join(name))?;
            fs::write(
                dir.join("crates").join(name).join("Cargo.toml"),
                format!("[package]\nname = \"{name}\"\npublish = false\n"),
            )?;
        }
        assert!(super::check_unpublished_boundary(&dir).is_ok());
        fs::write(
            dir.join("crates/pn-shell/Cargo.toml"),
            "[package]\nname = \"pn-shell\"\n",
        )?;
        let err = match super::check_unpublished_boundary(&dir) {
            Ok(()) => return Err("expected unpublished boundary check to fail".into()),
            Err(e) => e,
        };
        assert!(
            err.contains("crates/pn-shell/Cargo.toml must keep publish = false"),
            "unexpected:\n{err}"
        );
        assert!(!err.contains("pn-diff"), "unexpected:\n{err}");
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    const GOOD_CI: &str = "jobs:\n  other:\n    runs-on: x\n  crates-publish-dry-run:\n    runs-on: ubuntu-latest\n    steps:\n      - run: cargo xtask version set 0.1.0-alpha.1\n      - run: cargo publish --workspace --dry-run --allow-dirty\n";

    fn good_release() -> String {
        let mut steps = String::new();
        for name in crate::release::PUBLISH_ORDER {
            if *name == "pn-desktop" || *name == "pn-kit" {
                steps.push_str(&format!(
                    "          cargo publish --manifest-path crates/{name}/Cargo.toml\n"
                ));
            } else {
                steps.push_str(&format!("          cargo publish -p {name}\n"));
            }
        }
        format!(
            "jobs:\n  plan:\n    runs-on: x\n  publish-crates:\n    if: startsWith(github.ref, 'refs/tags/v0.1.0-alpha.')\n    steps:\n      - env:\n          CARGO_REGISTRY_TOKEN: ${{{{ secrets.CARGO_REGISTRY_TOKEN }}}}\n        run: |\n          [[ \"${{GITHUB_REF}}\" =~ ^refs/tags/v0\\.1\\.0-alpha\\.[0-9]+$ ]] || exit 0\n          [[ -n \"${{CARGO_REGISTRY_TOKEN}}\" ]] || exit 0\n{steps}  later:\n    runs-on: x\n"
        )
    }

    #[test]
    fn crate_publish_workflows_accept_guarded_jobs() {
        let errors = super::crate_publish_workflow_errors(GOOD_CI, &good_release());
        assert!(errors.is_empty(), "unexpected: {errors:?}");
    }

    #[test]
    fn crate_publish_workflows_flag_missing_and_unguarded_jobs() {
        let errors = super::crate_publish_workflow_errors("jobs:\n", "jobs:\n");
        let joined = errors.join("\n");
        assert!(joined.contains("crates-publish-dry-run"), "{joined}");
        assert!(joined.contains("publish-crates"), "{joined}");

        let real_ci = GOOD_CI.replace("--dry-run ", "");
        let joined = super::crate_publish_workflow_errors(&real_ci, &good_release()).join("\n");
        assert!(joined.contains("without --dry-run"), "{joined}");

        let release = good_release();
        let no_token = release.replace("CARGO_REGISTRY_TOKEN", "TOKEN");
        let joined = super::crate_publish_workflow_errors(GOOD_CI, &no_token).join("\n");
        assert!(joined.contains("CARGO_REGISTRY_TOKEN"), "{joined}");

        let no_tag = release.replace("^refs/tags/v0\\.1\\.0-alpha\\.[0-9]+$", "^refs/tags/");
        let joined = super::crate_publish_workflow_errors(GOOD_CI, &no_tag).join("\n");
        assert!(joined.contains("alpha tag"), "{joined}");

        let swapped = release
            .replace("-p pn-core\n", "-p TMP\n")
            .replace("-p pn-layout\n", "-p pn-core\n")
            .replace("-p TMP\n", "-p pn-layout\n");
        let joined = super::crate_publish_workflow_errors(GOOD_CI, &swapped).join("\n");
        assert!(joined.contains("publish order"), "{joined}");

        let dry = release.replace(
            "cargo publish -p pn-seam",
            "cargo publish -p pn-seam --dry-run",
        );
        let joined = super::crate_publish_workflow_errors(GOOD_CI, &dry).join("\n");
        assert!(joined.contains("--dry-run"), "{joined}");
    }

    #[test]
    fn crate_publish_workflows_pass_for_live_repo() -> Result<(), Box<dyn std::error::Error>> {
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(std::path::Path::parent)
            .ok_or("missing repo root")?;
        if let Err(e) = super::check_crate_publish_workflows(repo_root) {
            return Err(e.into());
        }
        Ok(())
    }

    #[test]
    fn desktop_preview_boundary_passes_repo_and_flags_violations()
    -> Result<(), Box<dyn std::error::Error>> {
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(std::path::Path::parent)
            .ok_or("missing repo root")?;
        assert!(super::check_desktop_preview_boundary(repo_root).is_ok());

        let dir = std::env::temp_dir().join(format!(
            "pn-adr16-preview-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        ));
        let desktop_src = dir.join("crates/pn-desktop/src");
        let kit_src = dir.join("crates/pn-kit/src");
        fs::create_dir_all(&desktop_src)?;
        fs::create_dir_all(&kit_src)?;
        fs::write(dir.join("VERSION"), "0.0.1\n")?;
        fs::write(
            dir.join("crates/pn-desktop/Cargo.toml"),
            "[package]\nname = \"pn-desktop\"\n",
        )?;
        fs::write(desktop_src.join("lib.rs"), "pub fn missing_forbid() {}\n")?;
        fs::write(
            dir.join("crates/pn-kit/Cargo.toml"),
            "[package]\nname = \"pn-kit\"\npublish = false\n\n\
             [features]\ndefault = [\"window\"]\n\n\
             [dependencies]\npn-desktop = { path = \"../pn-desktop\" }\n",
        )?;
        fs::write(
            kit_src.join("lib.rs"),
            "#![forbid(unsafe_code)]\npub use pn_widgets::*;\npub mod internal {}\n",
        )?;
        fs::write(kit_src.join("extra.rs"), "#[allow(unsafe_code)]\n")?;

        let err = match super::check_desktop_preview_boundary(&dir) {
            Ok(()) => return Err("expected ADR-0016 boundary check to fail".into()),
            Err(e) => e,
        };
        for expected in [
            "crates/pn-desktop/src/lib.rs must declare #![forbid(unsafe_code)]",
            "allow(unsafe_code)",
            "must not glob-export pn_widgets::*",
            "default = []",
            "must be optional = true",
            "must keep publish = false",
        ] {
            assert!(
                err.contains(expected),
                "missing '{expected}' in error:\n{err}"
            );
        }
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
