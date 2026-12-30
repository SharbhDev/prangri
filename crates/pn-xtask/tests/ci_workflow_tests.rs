//! The macOS CI legs run in `ci-macos.yml`. These tests stop drift from `ci.yml`.

use std::fs;
use std::path::PathBuf;

/// Jobs that run on Linux or Windows in `ci.yml` and on macOS in `ci-macos.yml`.
const SPLIT_JOBS: &[&str] = &["sbc-parity", "rust-workspace", "pn-ffi-desktop-host"];

fn workflow(name: &str) -> Result<String, String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.github/workflows")
        .join(name);
    fs::read_to_string(&path).map_err(|e| format!("Failed reading {}: {e}", path.display()))
}

/// Returns the lines of the block that starts at `header`, up to the next key
/// with the same or a smaller indent. Blank lines and the `os:` list are not kept.
fn block<'a>(text: &'a str, header: &str) -> Vec<&'a str> {
    let indent = header.len() - header.trim_start().len();
    text.lines()
        .skip_while(|line| line.trim_end() != header)
        .enumerate()
        .take_while(|(i, line)| {
            *i == 0 || line.trim().is_empty() || line.len() - line.trim_start().len() > indent
        })
        .map(|(_, line)| line)
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with("os:"))
        .collect()
}

#[test]
fn macos_jobs_have_the_same_steps_as_ci() -> Result<(), String> {
    let ci = workflow("ci.yml")?;
    let macos = workflow("ci-macos.yml")?;
    for job in SPLIT_JOBS {
        let header = format!("  {job}:");
        let steps = block(&ci, &header);
        assert!(steps.len() > 10, "ci.yml job '{job}' is missing");
        assert_eq!(steps, block(&macos, &header), "job '{job}' differs");
    }
    Ok(())
}

#[test]
fn macos_workflow_has_the_same_triggers_and_permissions() -> Result<(), String> {
    let ci = workflow("ci.yml")?;
    let macos = workflow("ci-macos.yml")?;
    for header in ["on:", "permissions:"] {
        assert!(!block(&ci, header).is_empty(), "{header}");
        assert_eq!(block(&ci, header), block(&macos, header), "{header}");
    }
    Ok(())
}

#[test]
fn only_the_macos_workflow_needs_macos_runners() -> Result<(), String> {
    let ci = workflow("ci.yml")?;
    let macos = workflow("ci-macos.yml")?;
    let uses_macos = |line: &str| {
        let line = line.trim_start();
        (line.starts_with("os:") || line.starts_with("runs-on:")) && line.contains("macos")
    };
    assert_eq!(ci.lines().filter(|l| uses_macos(l)).count(), 0);
    let legs: Vec<&str> = macos
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("os:"))
        .collect();
    assert_eq!(legs, vec!["os: [macos-latest]"; SPLIT_JOBS.len()]);
    Ok(())
}

#[test]
fn macos_workflow_cancels_superseded_runs_in_its_own_group() -> Result<(), String> {
    let macos = workflow("ci-macos.yml")?;
    assert!(macos.lines().any(|l| l == "name: ci-macos"));
    assert_eq!(
        block(&macos, "concurrency:"),
        vec![
            "concurrency:",
            "  group: ${{ github.workflow }}-${{ github.ref }}",
            "  cancel-in-progress: true",
        ]
    );
    Ok(())
}
