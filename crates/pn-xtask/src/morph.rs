//! Zero-dependency adaptive fidelity verification orchestrator (`cargo xtask morph`).

use std::path::Path;
use std::process::{Command, Stdio};

fn run_inherited(repo_root: &Path, args: &[&str]) -> Result<(), String> {
    let status = Command::new("cargo")
        .args(args)
        .current_dir(repo_root)
        .stdin(Stdio::null())
        .status()
        .map_err(|e| format!("Failed starting 'cargo {}': {e}", args.join(" ")))?;
    if !status.success() {
        return Err(format!(
            "Command 'cargo {}' exited with status {status}.",
            args.join(" ")
        ));
    }
    Ok(())
}

fn run_capture(repo_root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("cargo")
        .args(args)
        .current_dir(repo_root)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Failed starting 'cargo {}': {e}", args.join(" ")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "Command 'cargo {}' failed ({}): {}",
            args.join(" "),
            output.status,
            stderr.trim()
        ));
    }
    String::from_utf8(output.stdout).map_err(|e| format!("Invalid UTF-8 stdout: {e}"))
}

fn validate_probe_json(json: &str) -> Result<(), String> {
    if !json.contains("\"source\":\"headless-simulated\"") {
        return Err("morph-probe JSON missing '\"source\":\"headless-simulated\"'.".to_owned());
    }
    if !json.contains("\"gpu\":\"unsupported\"") {
        return Err("morph-probe JSON missing '\"gpu\":\"unsupported\"'.".to_owned());
    }
    let fail_closed = json.contains("\"effective\":\"F3\"")
        || json.contains("\"effective\":\"F2\"")
        || json.contains("\"effective\":\"F1\"")
        || json.contains("\"effective\":\"F0\"");
    if !fail_closed
        || json.contains("\"effective\":\"F4\"")
        || json.contains("\"effective\":\"F5\"")
    {
        return Err("morph-probe JSON did not fail closed to <= F3.".to_owned());
    }
    Ok(())
}

fn validate_gates_json(json: &str) -> Result<(), String> {
    if !json.contains("\"all_passed\":true") {
        return Err("srx-gui gates JSON did not report all_passed=true.".to_owned());
    }
    if !json.contains("\"G17-adaptive-fidelity\"") {
        return Err("srx-gui gates JSON missing G17-adaptive-fidelity.".to_owned());
    }
    if !json.contains("\"G18-optical-safety\"") {
        return Err("srx-gui gates JSON missing G18-optical-safety.".to_owned());
    }
    Ok(())
}

/// Runs `cargo xtask morph <check|probe>`.
pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match refs.as_slice() {
        ["probe"] => run_inherited(repo_root, &["run", "--bin", "srx-gui", "--", "morph-probe"]),
        ["probe", "--json"] => run_inherited(
            repo_root,
            &["run", "--bin", "srx-gui", "--", "morph-probe", "--json"],
        ),
        ["check"] => run_check(repo_root, false),
        ["check", "--with-shulni"] => run_check(repo_root, true),
        _ => Err(format!(
            "Unknown morph arguments '{}'. Use `morph check [--with-shulni]` or `morph probe [--json]`.",
            args.join(" ")
        )),
    }
}

fn run_check(repo_root: &Path, force_shulni: bool) -> Result<(), String> {
    run_inherited(repo_root, &["test", "--workspace"])?;

    let probe_json = run_capture(
        repo_root,
        &["run", "--bin", "srx-gui", "--", "morph-probe", "--json"],
    )?;
    validate_probe_json(&probe_json)?;

    let gates_json = run_capture(
        repo_root,
        &["run", "--bin", "srx-gui", "--", "gates", "--json"],
    )?;
    validate_gates_json(&gates_json)?;

    run_inherited(
        repo_root,
        &["test", "--manifest-path", "crates/pn-ffi/Cargo.toml"],
    )?;

    let has_sn_bin = std::env::var_os("SRX_SN_BIN").is_some_and(|v| !v.is_empty());
    if force_shulni || has_sn_bin {
        run_inherited(
            repo_root,
            &[
                "test",
                "--manifest-path",
                "crates/pn-ffi/Cargo.toml",
                "--features",
                "link-wave3",
            ],
        )?;
    }

    println!("OK: morph check passed (workspace tests, morph-probe, 22 live gates, pn-ffi ABI).");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_morph_probe_and_gates_json() {
        let valid_probe = r#"{"source":"headless-simulated","effective":"F3","probe_health":{"gpu":"unsupported"}}"#;
        assert!(validate_probe_json(valid_probe).is_ok());

        let bad_f4 = r#"{"source":"headless-simulated","effective":"F4","probe_health":{"gpu":"unsupported"}}"#;
        assert!(validate_probe_json(bad_f4).is_err());

        let bad_f5 = r#"{"source":"headless-simulated","effective":"F5","probe_health":{"gpu":"unsupported"}}"#;
        assert!(validate_probe_json(bad_f5).is_err());

        let bad_src = r#"{"source":"live","effective":"F3","probe_health":{"gpu":"unsupported"}}"#;
        assert!(validate_probe_json(bad_src).is_err());

        let valid_gates = r#"{"all_passed":true,"gates":[{"id":"G17-adaptive-fidelity"},{"id":"G18-optical-safety"}]}"#;
        assert!(validate_gates_json(valid_gates).is_ok());
        assert!(validate_gates_json(r#"{"all_passed":false}"#).is_err());
    }

    #[test]
    fn rejects_unknown_morph_subcommands() {
        let root = Path::new(".");
        assert!(run(root, &["unknown".to_owned()]).is_err());
        assert!(run(root, &["probe".to_owned(), "--bad".to_owned()]).is_err());
        assert!(run(root, &["check".to_owned(), "--bad".to_owned()]).is_err());
    }
}
