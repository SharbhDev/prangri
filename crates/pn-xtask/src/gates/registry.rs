//! Homebrew and Scoop disclosure rules for `release.yml`.

use super::publish::workflow_job;
use super::*;

const RELEASE_JOB: &str = "assemble-and-release";
const REGISTRY_JOB: &str = "publish-registries";
const REPORT_JOB: &str = "report-registry-failure";
const PREFLIGHT_STEP: &str = "Require registry credentials";
const PUBLISH_STEPS: &[&str] = &["Update Homebrew tap", "Update Scoop bucket"];
const REGISTRY_SECRETS: &[&str] = &[
    "secrets.HOMEBREW_TAP_DEPLOY_KEY",
    "secrets.HOMEBREW_TAP_TOKEN",
    "secrets.SCOOP_BUCKET_DEPLOY_KEY",
    "secrets.SCOOP_BUCKET_TOKEN",
];

/// Returns the line index and the lines of one named step in a job.
fn workflow_step<'a, 'j>(job: &'j [&'a str], name: &str) -> Option<(usize, &'j [&'a str])> {
    let header = format!("      - name: {name}");
    let start = job.iter().position(|l| l.trim_end() == header)?;
    let len = job[start + 1..]
        .iter()
        .take_while(|l| l.is_empty() || l.starts_with("        "))
        .count();
    Some((start, &job[start..=start + len]))
}

/// Returns the job-level or step-level `if:` value at the given indent.
fn condition<'a>(lines: &[&'a str], indent: usize) -> Option<&'a str> {
    lines.iter().find_map(|l| {
        let (pad, rest) = l.split_at_checked(indent)?;
        if !pad.trim().is_empty() {
            return None;
        }
        rest.strip_prefix("if:").map(str::trim)
    })
}

fn has_line(lines: &[&str], needle: &str) -> bool {
    lines.iter().any(|l| l.contains(needle))
}

/// Reports Homebrew and Scoop disclosure violations in `release.yml`.
///
/// * `assemble-and-release` stops a real tag without credentials, before it
///   creates the GitHub Release.
/// * `publish-registries` never exits 0 when a credential is missing.
/// * `report-registry-failure` writes an incomplete update to the release notes.
pub fn release_registry_errors(release: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let registry = workflow_job(release, REGISTRY_JOB).unwrap_or_default();
    let assemble = workflow_job(release, RELEASE_JOB).unwrap_or_default();

    match workflow_step(&assemble, PREFLIGHT_STEP) {
        Some((at, step)) => {
            if assemble
                .iter()
                .position(|l| l.contains("gh release create"))
                .is_none_or(|create| create < at)
            {
                errors.push(format!(
                    "release.yml: step '{PREFLIGHT_STEP}' must run before 'gh release create'."
                ));
            }
            if condition(step, 8).is_none() || condition(step, 8) != condition(&registry, 4) {
                errors.push(format!(
                    "release.yml: step '{PREFLIGHT_STEP}' must use the same condition as job '{REGISTRY_JOB}'."
                ));
            }
            for needle in REGISTRY_SECRETS.iter().chain(&["exit \"${MISSING}\""]) {
                if !has_line(step, needle) {
                    errors.push(format!(
                        "release.yml: step '{PREFLIGHT_STEP}' must contain '{needle}'."
                    ));
                }
            }
            if has_line(step, "continue-on-error") {
                errors.push(format!(
                    "release.yml: step '{PREFLIGHT_STEP}' must not set continue-on-error."
                ));
            }
        }
        None => errors.push(format!(
            "release.yml: job '{RELEASE_JOB}' is missing step '{PREFLIGHT_STEP}'."
        )),
    }

    for name in PUBLISH_STEPS {
        let Some((_, step)) = workflow_step(&registry, name) else {
            errors.push(format!(
                "release.yml: job '{REGISTRY_JOB}' is missing step '{name}'."
            ));
            continue;
        };
        // The last branch before the first `fi` handles the missing credential.
        let missing: Vec<&str> = step
            .iter()
            .map(|l| l.trim())
            .skip_while(|l| *l != "else")
            .take_while(|l| *l != "fi")
            .collect();
        if !missing.contains(&"exit 1") || has_line(step, "continue-on-error") {
            errors.push(format!(
                "release.yml: step '{name}' must exit 1 when its credential is missing."
            ));
        }
    }

    let report = workflow_job(release, REPORT_JOB).unwrap_or_default();
    for needle in [
        "always()",
        "needs.assemble-and-release.result == 'success'",
        "needs.publish-registries.result != 'success'",
        "contents: write",
        "gh release edit",
    ] {
        if !has_line(&report, needle) {
            errors.push(format!(
                "release.yml: job '{REPORT_JOB}' must contain '{needle}'."
            ));
        }
    }
    errors
}

/// Verifies that a real tag cannot omit a Homebrew or Scoop update silently.
pub fn check_release_registry_disclosure(repo_root: &Path) -> Result<(), String> {
    let path = repo_root.join(".github/workflows/release.yml");
    let release = read_regular_utf8_capped(&path, MAX_GATE_FILE_BYTES)
        .map_err(|e| format!("Failed reading .github/workflows/release.yml: {e}"))?;
    let errors = release_registry_errors(&release);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}
