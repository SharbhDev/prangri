//! Thin delegator forwarding `flow` and `agents render|check` to canonical `srx-flow`.

use std::env;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const MIN_SRX_FLOW_VERSION: (u64, u64, u64) = (0, 0, 1);

const INSTALL_HINT: &str = "Install canonical srx-flow: cargo install --path crates/srx-flow --locked --force --root ~/.local";
const MAX_VERSION_STDOUT_BYTES: u64 = 8 * 1024;
const VERSION_TIMEOUT: Duration = Duration::from_secs(5);

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return false;
    };
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = meta.permissions().mode();
        (mode & 0o111) != 0 && (mode & 0o002) == 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// Resolve canonical `srx-flow` binary: `$SRX_FLOW_BIN` -> `~/.local/bin/srx-flow` -> `~/.cargo/bin/srx-flow`.
pub fn resolve_srx_flow_bin() -> Result<PathBuf, String> {
    resolve_srx_flow_bin_with(
        env::var_os("SRX_FLOW_BIN").map(PathBuf::from),
        env::var_os("HOME").map(PathBuf::from),
    )
}

pub fn resolve_srx_flow_bin_with(
    env_override: Option<PathBuf>,
    home: Option<PathBuf>,
) -> Result<PathBuf, String> {
    if let Some(candidate) = env_override
        && !candidate.as_os_str().is_empty()
    {
        if is_executable_file(&candidate) {
            return Ok(candidate);
        }
        return Err(format!(
            "SRX_FLOW_BIN '{}' must be a regular non-symlink executable. {INSTALL_HINT}",
            candidate.display()
        ));
    }
    if let Some(home_dir) = home {
        let local_bin = home_dir.join(".local/bin/srx-flow");
        if is_executable_file(&local_bin) {
            return Ok(local_bin);
        }
        let cargo_bin = home_dir.join(".cargo/bin/srx-flow");
        if is_executable_file(&cargo_bin) {
            return Ok(cargo_bin);
        }
    }
    Err(format!(
        "Canonical srx-flow binary not found. {INSTALL_HINT}"
    ))
}

/// Parse `srx-flow X.Y.Z...` (tolerating `-alpha.N` suffixes) into `(major, minor, patch)`.
pub fn parse_srx_flow_semver(output: &str) -> Option<(u64, u64, u64)> {
    let token = output
        .split_whitespace()
        .find(|t| t.as_bytes().first().is_some_and(|b| b.is_ascii_digit()))?;
    let mut parts = token.trim_start_matches('v').split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch_raw = parts.next().unwrap_or("0");
    let patch_digits: String = patch_raw
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    let patch = patch_digits.parse::<u64>().ok()?;
    Some((major, minor, patch))
}

fn check_version(bin: &Path) -> Result<(), String> {
    let mut child = Command::new(bin)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed executing '{} --version': {e}", bin.display()))?;
    let stdout_pipe = child.stdout.take();
    let reader = std::thread::spawn(move || -> Result<Vec<u8>, std::io::Error> {
        let mut buf = Vec::new();
        if let Some(mut pipe) = stdout_pipe {
            pipe.by_ref()
                .take(MAX_VERSION_STDOUT_BYTES)
                .read_to_end(&mut buf)?;
            let mut drain = [0u8; 512];
            while pipe.read(&mut drain)? > 0 {}
        }
        Ok(buf)
    });
    let deadline = Instant::now() + VERSION_TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!(
                        "'{} --version' timed out after {}s. {INSTALL_HINT}",
                        bin.display(),
                        VERSION_TIMEOUT.as_secs()
                    ));
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "Failed waiting for '{} --version': {e}",
                    bin.display()
                ));
            }
        }
    };
    let raw_stdout = reader
        .join()
        .map_err(|_| format!("Failed reading '{} --version' stdout", bin.display()))?
        .map_err(|e| format!("Failed reading '{} --version' stdout: {e}", bin.display()))?;
    if !status.success() {
        return Err(format!(
            "'{} --version' failed ({status}). {INSTALL_HINT}",
            bin.display()
        ));
    }
    let stdout = String::from_utf8_lossy(&raw_stdout);
    let Some(ver) = parse_srx_flow_semver(&stdout) else {
        return Err(format!(
            "Could not parse srx-flow version from '{}'. {INSTALL_HINT}",
            stdout.trim()
        ));
    };
    if ver < MIN_SRX_FLOW_VERSION {
        return Err(format!(
            "srx-flow {}.{}.{} < required {}.{}.{}. {INSTALL_HINT}",
            ver.0,
            ver.1,
            ver.2,
            MIN_SRX_FLOW_VERSION.0,
            MIN_SRX_FLOW_VERSION.1,
            MIN_SRX_FLOW_VERSION.2
        ));
    }
    Ok(())
}

/// Return `true` only when appending `--repo <root>` is valid for the subcommand.
pub fn should_append_repo(args: &[String]) -> bool {
    let Some(first) = args.first().map(String::as_str) else {
        return false;
    };
    if matches!(
        first,
        "-h" | "--help" | "help" | "-V" | "--version" | "check-ref-tx"
    ) {
        return false;
    }
    if first == "report" && args.get(1).map(String::as_str) == Some("schema") {
        return false;
    }
    !args
        .iter()
        .any(|a| a == "--repo" || a.starts_with("--repo="))
}

/// Execute canonical `srx-flow` with safe `--repo <repo_root>` forwarding.
pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let bin = resolve_srx_flow_bin()?;
    check_version(&bin)?;
    let mut final_args = args.to_vec();
    if should_append_repo(args) {
        final_args.push("--repo".to_owned());
        final_args.push(repo_root.to_string_lossy().into_owned());
    }
    let status = Command::new(&bin)
        .args(&final_args)
        .status()
        .map_err(|e| format!("Failed executing '{}': {e}", bin.display()))?;
    if !status.success() {
        return Err(format!(
            "srx-flow exited with status {}.",
            status.code().unwrap_or(1)
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{parse_srx_flow_semver, resolve_srx_flow_bin_with, should_append_repo};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|v| (*v).to_owned()).collect()
    }

    #[test]
    fn parses_srx_flow_version_including_prerelease() {
        assert_eq!(parse_srx_flow_semver("srx-flow 0.0.1"), Some((0, 0, 1)));
        assert_eq!(
            parse_srx_flow_semver("srx-flow 0.1.0-alpha.1"),
            Some((0, 1, 0))
        );
        assert_eq!(parse_srx_flow_semver("invalid"), None);
    }

    #[test]
    fn forwards_repo_only_when_supported() {
        assert!(should_append_repo(&s(&["issue", "fetch"])));
        assert!(should_append_repo(&s(&["agents", "check"])));
        assert!(!should_append_repo(&s(&[])));
        assert!(!should_append_repo(&s(&["--help"])));
        assert!(!should_append_repo(&s(&["--version"])));
        assert!(!should_append_repo(&s(&["check-ref-tx", "prepared"])));
        assert!(!should_append_repo(&s(&["report", "schema", "bug"])));
        assert!(!should_append_repo(&s(&[
            "issue", "fetch", "--repo", "/tmp/x"
        ])));
        assert!(!should_append_repo(&s(&[
            "issue",
            "fetch",
            "--repo=/tmp/x"
        ])));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_and_world_writable_override_for_srx_flow_bin()
    -> Result<(), Box<dyn std::error::Error>> {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let dir = std::env::temp_dir().join(format!(
            "pn-flow-sym-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        ));
        fs::create_dir_all(&dir)?;
        let real = dir.join("real-srx-flow");
        fs::write(&real, "#!/bin/sh\necho ok\n")?;
        fs::set_permissions(&real, fs::Permissions::from_mode(0o755))?;
        let link = dir.join("link-srx-flow");
        symlink(&real, &link)?;
        let writable = dir.join("world-writable-srx-flow");
        fs::write(&writable, "#!/bin/sh\necho ok\n")?;
        fs::set_permissions(&writable, fs::Permissions::from_mode(0o777))?;

        assert!(resolve_srx_flow_bin_with(Some(real), None).is_ok());
        assert!(resolve_srx_flow_bin_with(Some(link), None).is_err());
        assert!(resolve_srx_flow_bin_with(Some(writable), None).is_err());

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
