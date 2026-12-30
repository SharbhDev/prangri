//! Desktop preview, unpublished crate, and crate publish workflow checks.

use super::*;

pub(super) const DESKTOP_PREVIEW_CRATES: &[&str] = &["pn-desktop", "pn-kit"];

/// Verifies `ADR-0016` desktop preview invariants for `pn-desktop` and `pn-kit`.
pub fn check_desktop_preview_boundary(repo_root: &Path) -> Result<(), String> {
    let mut errors = Vec::new();

    for name in DESKTOP_PREVIEW_CRATES {
        let lib_rs = repo_root.join("crates").join(name).join("src/lib.rs");
        match read_regular_utf8_capped(&lib_rs, MAX_GATE_FILE_BYTES) {
            Ok(text) => {
                if !text.contains("#![forbid(unsafe_code)]") {
                    errors.push(format!(
                        "ADR-0016: crates/{name}/src/lib.rs must declare #![forbid(unsafe_code)]."
                    ));
                }
            }
            Err(e) => errors.push(format!(
                "ADR-0016: failed reading crates/{name}/src/lib.rs: {e}"
            )),
        }
        let src_dir = repo_root.join("crates").join(name).join("src");
        if is_real_dir(&src_dir) {
            let mut visited = 0usize;
            walk_allow_unsafe_rs(repo_root, &src_dir, 0, &mut visited, &mut errors);
        }
    }

    let kit_manifest = repo_root.join("crates/pn-kit/Cargo.toml");
    match read_regular_utf8_capped(&kit_manifest, MAX_GATE_FILE_BYTES) {
        Ok(text) => {
            let mut section = "";
            let mut has_empty_default = false;
            for raw_line in text.lines() {
                let line = raw_line.trim();
                if line.starts_with('[') {
                    section = line;
                    continue;
                }
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if section == "[features]" && line == "default = []" {
                    has_empty_default = true;
                } else if section == "[dependencies]"
                    && line
                        .strip_prefix("pn-desktop")
                        .is_some_and(|rest| rest.starts_with('=') || rest.starts_with(' '))
                    && !line.contains("optional = true")
                {
                    errors.push(
                        "ADR-0016: pn-desktop dependency in crates/pn-kit/Cargo.toml must be optional = true."
                            .to_owned(),
                    );
                }
            }
            if !has_empty_default {
                errors.push(
                    "ADR-0016: crates/pn-kit/Cargo.toml must keep default = [] under [features]."
                        .to_owned(),
                );
            }
        }
        Err(e) => errors.push(format!(
            "ADR-0016: failed reading crates/pn-kit/Cargo.toml: {e}"
        )),
    }

    let version_path = repo_root.join("VERSION");
    match read_regular_utf8_capped(&version_path, 128) {
        Ok(version) if version.trim() == "0.0.1" => {
            for name in DESKTOP_PREVIEW_CRATES {
                let manifest = repo_root.join("crates").join(name).join("Cargo.toml");
                match read_regular_utf8_capped(&manifest, MAX_GATE_FILE_BYTES) {
                    Ok(text) => {
                        if !text.lines().any(|l| l.trim() == "publish = false") {
                            errors.push(format!(
                                "ADR-0016: crates/{name}/Cargo.toml must keep publish = false while VERSION is 0.0.1."
                            ));
                        }
                    }
                    Err(e) => errors.push(format!(
                        "ADR-0016: failed reading crates/{name}/Cargo.toml: {e}"
                    )),
                }
            }
        }
        Ok(_) => {}
        Err(e) => errors.push(format!("ADR-0016: failed reading VERSION: {e}")),
    }

    let kit_lib = repo_root.join("crates/pn-kit/src/lib.rs");
    match read_regular_utf8_capped(&kit_lib, MAX_GATE_FILE_BYTES) {
        Ok(text) => {
            for line in text.lines() {
                if line.contains("pub mod internal") {
                    break;
                }
                if line.trim() == "pub use pn_widgets::*;" {
                    errors.push(
                        "ADR-0016: crates/pn-kit/src/lib.rs must not glob-export pn_widgets::* at crate root."
                            .to_owned(),
                    );
                }
            }
        }
        Err(e) => errors.push(format!(
            "ADR-0016: failed reading crates/pn-kit/src/lib.rs: {e}"
        )),
    }

    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    Ok(())
}

/// Crates that `design/usability.md` keeps off crates.io at every version.
pub(super) const UNPUBLISHED_CRATES: &[&str] =
    &["pn-ffi", "pn-diff", "pn-shell", "pn-site", "pn-xtask"];

/// Verifies `ADR-0016` crates outside the publish order keep `publish = false`.
pub fn check_unpublished_boundary(repo_root: &Path) -> Result<(), String> {
    let mut errors = Vec::new();
    for name in UNPUBLISHED_CRATES {
        let manifest = repo_root.join("crates").join(name).join("Cargo.toml");
        match read_regular_utf8_capped(&manifest, MAX_GATE_FILE_BYTES) {
            Ok(text) => {
                if !text.lines().any(|l| l.trim() == "publish = false") {
                    errors.push(format!(
                        "ADR-0016: crates/{name}/Cargo.toml must keep publish = false (not in the design/usability.md publish order)."
                    ));
                }
            }
            Err(e) => errors.push(format!(
                "ADR-0016: failed reading crates/{name}/Cargo.toml: {e}"
            )),
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

/// Returns the lines of one top-level job (two-space indent) in a workflow.
pub(super) fn workflow_job<'a>(text: &'a str, job: &str) -> Option<Vec<&'a str>> {
    let header = format!("  {job}:");
    let mut lines = text.lines();
    lines.by_ref().find(|l| l.trim_end() == header)?;
    Some(
        lines
            .take_while(|l| l.is_empty() || l.starts_with("   "))
            .collect(),
    )
}

pub(super) const CI_DRY_RUN_JOB: &str = "crates-publish-dry-run";

pub(super) const RELEASE_PUBLISH_JOB: &str = "publish-crates";

pub(super) const ALPHA_TAG_REGEX: &str = r"^refs/tags/v0\.1\.0-alpha\.[0-9]+$";

/// Returns the shell command text of one workflow line without `- ` or `run:` prefixes.
pub(super) fn command_text(line: &str) -> &str {
    let t = line.trim();
    let t = t.strip_prefix("- ").unwrap_or(t).trim_start();
    t.strip_prefix("run:").unwrap_or(t).trim_start()
}

/// Returns the crate that one `cargo publish` line uploads, if any.
pub(super) fn published_crate(line: &str) -> Option<&str> {
    let rest = command_text(line).strip_prefix("cargo publish")?;
    let mut words = rest.split_whitespace();
    while let Some(word) = words.next() {
        match word {
            "-p" | "--package" => return words.next(),
            "--manifest-path" => {
                return words
                    .next()?
                    .strip_prefix("crates/")?
                    .strip_suffix("/Cargo.toml");
            }
            _ => {}
        }
    }
    None
}

/// Reports `ADR-0016` crate publish workflow violations.
///
/// * `ci.yml` has a `crates-publish-dry-run` job that runs
///   `cargo publish --workspace --dry-run`, and never runs a real `cargo publish`.
/// * `release.yml` has a `publish-crates` job guarded by the exact alpha tag
///   pattern and `CARGO_REGISTRY_TOKEN`. It publishes every crate of
///   `release::PUBLISH_ORDER` once, in that order, without `--dry-run`.
pub fn crate_publish_workflow_errors(ci: &str, release: &str) -> Vec<String> {
    let mut errors = Vec::new();

    for line in ci.lines() {
        if command_text(line).starts_with("cargo publish") && !line.contains("--dry-run") {
            errors.push(format!(
                "ADR-0016: ci.yml runs cargo publish without --dry-run: '{}'.",
                line.trim()
            ));
        }
    }
    match workflow_job(ci, CI_DRY_RUN_JOB) {
        Some(job)
            if job.iter().any(|l| {
                l.contains("cargo publish") && l.contains("--workspace") && l.contains("--dry-run")
            }) => {}
        Some(_) => errors.push(format!(
            "ADR-0016: ci.yml job '{CI_DRY_RUN_JOB}' must run cargo publish --workspace --dry-run."
        )),
        None => errors.push(format!(
            "ADR-0016: ci.yml is missing job '{CI_DRY_RUN_JOB}'."
        )),
    }

    let Some(job) = workflow_job(release, RELEASE_PUBLISH_JOB) else {
        errors.push(format!(
            "ADR-0016: release.yml is missing job '{RELEASE_PUBLISH_JOB}'."
        ));
        return errors;
    };
    if !job.iter().any(|l| l.contains(ALPHA_TAG_REGEX)) {
        errors.push(format!(
            "ADR-0016: release.yml job '{RELEASE_PUBLISH_JOB}' must check the alpha tag pattern {ALPHA_TAG_REGEX}."
        ));
    }
    if !job
        .iter()
        .any(|l| l.contains("secrets.CARGO_REGISTRY_TOKEN"))
        || !job.iter().any(|l| {
            l.contains("-n \"${CARGO_REGISTRY_TOKEN}\"")
                || l.contains("-z \"${CARGO_REGISTRY_TOKEN}\"")
        })
    {
        errors.push(format!(
            "ADR-0016: release.yml job '{RELEASE_PUBLISH_JOB}' must read secrets.CARGO_REGISTRY_TOKEN and skip when it is empty."
        ));
    }
    let mut published = Vec::new();
    for line in &job {
        if !command_text(line).starts_with("cargo publish") {
            continue;
        }
        if line.contains("--dry-run") {
            errors.push(format!(
                "ADR-0016: release.yml job '{RELEASE_PUBLISH_JOB}' must not use --dry-run: '{}'.",
                line.trim()
            ));
        }
        match published_crate(line) {
            Some(name) => published.push(name),
            None => errors.push(format!(
                "ADR-0016: release.yml job '{RELEASE_PUBLISH_JOB}' must name one crate per cargo publish (-p or --manifest-path): '{}'.",
                line.trim()
            )),
        }
    }
    if published != crate::release::PUBLISH_ORDER {
        errors.push(format!(
            "ADR-0016: release.yml job '{RELEASE_PUBLISH_JOB}' publish order {published:?} must equal {:?}.",
            crate::release::PUBLISH_ORDER
        ));
    }
    errors
}

/// Verifies the `ci.yml` dry-run job and the tag-gated `release.yml` publish job.
pub fn check_crate_publish_workflows(repo_root: &Path) -> Result<(), String> {
    let read = |rel: &str| {
        read_regular_utf8_capped(&repo_root.join(rel), MAX_GATE_FILE_BYTES)
            .map_err(|e| format!("ADR-0016: failed reading {rel}: {e}"))
    };
    let errors = crate_publish_workflow_errors(
        &read(".github/workflows/ci.yml")?,
        &read(".github/workflows/release.yml")?,
    );
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}
