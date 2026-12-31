//! `release.yml` Homebrew and Scoop disclosure: gate rules and step behavior.

use pn_xtask::gates::release_registry_errors;

const WORKFLOW: &str = include_str!("../../../.github/workflows/release.yml");

fn assert_rejected(workflow: &str, needle: &str) {
    assert_ne!(
        workflow, WORKFLOW,
        "mutation for '{needle}' changed nothing"
    );
    let errors = release_registry_errors(workflow).join("\n");
    assert!(errors.contains(needle), "expected '{needle}' in: {errors}");
}

#[test]
fn repository_workflow_passes() {
    let errors = release_registry_errors(WORKFLOW);
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn rejects_missing_preflight() {
    let wf = WORKFLOW.replace("Require registry credentials", "Other step");
    assert_rejected(&wf, "Require registry credentials");
}

#[test]
fn rejects_preflight_that_can_pass_without_secrets() {
    let wf = WORKFLOW.replace("          exit \"${MISSING}\"\n", "          exit 0\n");
    assert_rejected(&wf, "exit \"${MISSING}\"");
    let wf = WORKFLOW.replace(
        "      - name: Require registry credentials\n",
        "      - name: Require registry credentials\n        continue-on-error: true\n",
    );
    assert_rejected(&wf, "continue-on-error");
}

#[test]
fn rejects_preflight_after_the_github_release() {
    let start = WORKFLOW.find("      - name: Require registry credentials");
    let end = WORKFLOW.find("      - name: Checkout repository\n        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\n\n      - name: Install pinned Rust toolchain\n        uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable\n        with:\n          toolchain: 1.101.0\n\n      - name: Download release archives");
    let (Some(start), Some(end)) = (start, end) else {
        panic!("preflight step or assemble checkout not found");
    };
    let step = &WORKFLOW[start..end];
    let wf = WORKFLOW.replacen(step, "", 1).replace(
        "\n  publish-registries:\n",
        &format!("\n{step}\n  publish-registries:\n"),
    );
    assert_rejected(&wf, "before 'gh release create'");
}

#[test]
fn rejects_preflight_condition_drift() {
    let wf = WORKFLOW.replacen(
        "        if: startsWith(github.ref, 'refs/tags/v') && inputs.draft != true\n",
        "        if: github.event_name == 'push'\n",
        1,
    );
    assert_rejected(&wf, "same condition");
}

#[test]
fn rejects_silent_skip_in_publish_steps() {
    for product in ["Homebrew tap", "Scoop bucket"] {
        let marker = format!("skipping {product} update");
        let wf = WORKFLOW.replace(
            &format!("no {product} credential.\"\n            exit 1"),
            &format!("{marker}.\"\n            exit 0"),
        );
        assert_rejected(&wf, product);
    }
}

#[test]
fn rejects_missing_or_weak_report_job() {
    let wf = WORKFLOW.replace("report-registry-failure:", "other-job:");
    assert_rejected(&wf, "report-registry-failure");
    for (from, to) in [
        ("      always()\n      && startsWith", "      startsWith"),
        (
            "needs.publish-registries.result != 'success'",
            "needs.publish-registries.result == 'failure'",
        ),
        ("gh release edit", "echo"),
    ] {
        assert_rejected(&WORKFLOW.replacen(from, to, 1), "report-registry-failure");
    }
}

/// Runs the workflow scripts themselves. No step reaches the network.
#[cfg(unix)]
mod scripts {
    use super::WORKFLOW;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};
    use std::sync::atomic::{AtomicU64, Ordering};

    /// Returns the dedented `run: |` block of one named step.
    fn script(step: &str) -> String {
        let header = format!("- name: {step}");
        let mut lines = WORKFLOW.lines();
        assert!(
            lines.by_ref().any(|l| l.trim() == header),
            "missing step '{step}'"
        );
        assert!(
            lines.by_ref().any(|l| l.trim() == "run: |"),
            "step '{step}' has no run block"
        );
        lines
            .take_while(|l| l.is_empty() || l.starts_with("          "))
            .map(|l| format!("{}\n", l.get(10..).unwrap_or_default()))
            .collect()
    }

    fn scratch() -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "pn-xtask-registry-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        assert!(fs::create_dir_all(&dir).is_ok());
        dir
    }

    fn run(dir: &Path, step: &str, env: &[(&str, &str)]) -> Output {
        let path = format!(
            "{}:{}",
            dir.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let out = Command::new("bash")
            .arg("-c")
            .arg(script(step))
            .current_dir(dir)
            .env_clear()
            .env("PATH", path)
            .envs(env.iter().copied())
            .output();
        match out {
            Ok(out) => out,
            Err(e) => panic!("bash failed to start: {e}"),
        }
    }

    fn preflight(env: &[(&str, &str)]) -> (bool, String) {
        let dir = scratch();
        let mut all = vec![
            ("TAP_DEPLOY_KEY", ""),
            ("TAP_TOKEN", ""),
            ("SCOOP_DEPLOY_KEY", ""),
            ("SCOOP_TOKEN", ""),
        ];
        all.extend_from_slice(env);
        let out = run(&dir, "Require registry credentials", &all);
        let _ = fs::remove_dir_all(&dir);
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    #[test]
    fn preflight_names_every_missing_secret() {
        let (ok, err) = preflight(&[]);
        assert!(!ok);
        for name in [
            "HOMEBREW_TAP_DEPLOY_KEY",
            "HOMEBREW_TAP_TOKEN",
            "SCOOP_BUCKET_DEPLOY_KEY",
            "SCOOP_BUCKET_TOKEN",
        ] {
            assert!(err.contains(name), "missing '{name}' in: {err}");
        }
    }

    #[test]
    fn preflight_needs_one_credential_per_registry() {
        for only in ["TAP_DEPLOY_KEY", "TAP_TOKEN"] {
            let (ok, err) = preflight(&[(only, "x")]);
            assert!(!ok);
            assert!(err.contains("SCOOP_BUCKET_TOKEN"), "{err}");
            assert!(!err.contains("HOMEBREW_TAP_TOKEN"), "{err}");
        }
        for only in ["SCOOP_DEPLOY_KEY", "SCOOP_TOKEN"] {
            let (ok, err) = preflight(&[(only, "x")]);
            assert!(!ok);
            assert!(err.contains("HOMEBREW_TAP_TOKEN"), "{err}");
        }
        assert!(preflight(&[("TAP_TOKEN", "x"), ("SCOOP_DEPLOY_KEY", "x")]).0);
    }

    #[test]
    fn publish_steps_fail_without_credentials() {
        for (step, vars) in [
            ("Update Homebrew tap", ["TAP_DEPLOY_KEY", "TAP_TOKEN"]),
            ("Update Scoop bucket", ["SCOOP_DEPLOY_KEY", "SCOOP_TOKEN"]),
        ] {
            let dir = scratch();
            let out = run(&dir, step, &[(vars[0], ""), (vars[1], "")]);
            let _ = fs::remove_dir_all(&dir);
            assert_eq!(out.status.code(), Some(1), "{step}");
        }
    }

    #[test]
    fn report_appends_to_release_notes_and_fails() {
        let dir = scratch();
        let gh = dir.join("gh");
        let fake = "#!/bin/sh\n\
            if [ \"$2\" = view ]; then echo 'Generated notes'; exit 0; fi\n\
            while [ $# -gt 1 ]; do\n\
              if [ \"$1\" = --notes-file ]; then cat \"$2\" > edited.md; fi\n\
              shift\n\
            done\n";
        assert!(fs::write(&gh, fake).is_ok());
        assert!(fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).is_ok());
        let out = run(
            &dir,
            "Record the skipped update in the release notes",
            &[
                ("TAG", "v0.1.0-alpha.1"),
                ("RESULT", "failure"),
                ("GITHUB_REPOSITORY", "Tantrh/prangri"),
                ("GITHUB_SERVER_URL", "https://github.com"),
                ("GITHUB_RUN_ID", "7"),
                ("GITHUB_RUN_ATTEMPT", "1"),
            ],
        );
        let notes = fs::read_to_string(dir.join("edited.md")).unwrap_or_default();
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(out.status.code(), Some(1));
        assert!(notes.starts_with("Generated notes\n"), "{notes}");
        assert!(
            notes.contains("## Homebrew and Scoop not updated"),
            "{notes}"
        );
        assert!(notes.contains("job result: failure"), "{notes}");
        assert!(notes.contains("actions/runs/7"), "{notes}");
    }
}
