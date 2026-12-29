//! CLI entry point for the standalone pure-Rust Prangri starter.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use pn_core::sanitize::{is_unsafe_ui_char, strip_unsafe_ui_chars};
use pn_core::telemetry::scrub_k_inv_12;
use pn_example_rust::{parse_theme, render_starter_frame};
use pn_sbc::SbcThemeId;

const MAX_CLI_TOKEN_BYTES: usize = 96;
const MAX_CLI_OUTPUT_BYTES: usize = 256;
static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "dragonfly"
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
        target_os = "dragonfly",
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
        target_os = "ios",
        target_os = "dragonfly"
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
        target_os = "dragonfly",
        target_os = "linux"
    )))]
    {
        0
    }
}

fn truncate_utf8(raw: &str, max_bytes: usize) -> &str {
    if raw.len() <= max_bytes {
        return raw;
    }
    let mut end = max_bytes;
    while !raw.is_char_boundary(end) {
        end -= 1;
    }
    &raw[..end]
}

fn sanitize_cli_token(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(truncate_utf8(raw, MAX_CLI_TOKEN_BYTES));
    strip_unsafe_ui_chars(&scrubbed)
}

fn sanitize_cli_output(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(truncate_utf8(raw, MAX_CLI_OUTPUT_BYTES));
    strip_unsafe_ui_chars(&scrubbed)
}

fn validate_out_arg(raw: &str) -> Result<PathBuf, String> {
    if raw.is_empty() || raw.starts_with('-') || raw.chars().any(is_unsafe_ui_char) {
        return Err("invalid --out path".to_owned());
    }
    Ok(PathBuf::from(raw))
}

fn is_system_root_symlink(path: &Path) -> bool {
    #[cfg(target_os = "macos")]
    {
        matches!(path.to_str(), Some("/var" | "/tmp" | "/etc"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        false
    }
}

fn reject_symlink_ancestors(path: &Path) -> Result<(), String> {
    for ancestor in path.ancestors() {
        if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
            continue;
        }
        match fs::symlink_metadata(ancestor) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(format!(
                    "refusing to traverse or overwrite symlink {}",
                    ancestor.display()
                ));
            }
            Ok(_) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => {
                return Err(format!("inspect path failed: {err}"));
            }
        }
    }
    Ok(())
}

fn reject_non_regular_target(path: &Path) -> Result<(), String> {
    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            return Err(format!("refusing to overwrite symlink {}", path.display()));
        }
        if !meta.file_type().is_file() {
            return Err(format!(
                "refusing to overwrite non-regular file {}",
                path.display()
            ));
        }
    }
    Ok(())
}

fn write_ppm_atomic_nofollow(path: &Path, data: &[u8]) -> Result<(), String> {
    if path.as_os_str().is_empty() {
        return Err("output path must not be empty".to_owned());
    }
    reject_symlink_ancestors(path)?;
    reject_non_regular_target(path)?;

    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|err| format!("create dir failed: {err}"))?;
    reject_symlink_ancestors(parent)?;

    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("invalid output path {}", path.display()))?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    let mut created = None;
    for _ in 0..64 {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(
            ".{file_name}.tmp-{}-{nanos}-{seq}",
            std::process::id()
        ));
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
        }
        match opts.open(&candidate) {
            Ok(file) => {
                created = Some((candidate, file));
                break;
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(format!("create temp ppm failed: {err}")),
        }
    }
    let Some((tmp_path, mut file)) = created else {
        return Err("failed allocating unique temp ppm path".to_owned());
    };
    let meta = match file.metadata() {
        Ok(m) => m,
        Err(err) => {
            drop(file);
            let _ = fs::remove_file(&tmp_path);
            return Err(format!("stat temp ppm failed: {err}"));
        }
    };
    if !meta.file_type().is_file() {
        drop(file);
        let _ = fs::remove_file(&tmp_path);
        return Err("temp ppm is not a regular file".to_owned());
    }
    if let Err(err) = file.write_all(data).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("write ppm failed: {err}"));
    }
    drop(file);

    if let Err(err) = reject_symlink_ancestors(path).and_then(|()| reject_non_regular_target(path))
    {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }
    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("rename ppm failed: {err}"));
    }
    Ok(())
}

struct CliArgs {
    show_help: bool,
    theme: SbcThemeId,
    cvd_safe: bool,
    out: Option<PathBuf>,
}

fn print_help() {
    println!("Usage: pn-example-rust [OPTIONS]");
    println!("Options:");
    println!("  --help, -h       Show this help text and exit.");
    println!("  --theme <slug>   Theme slug: dark, light, hc-dark, or hc-light.");
    println!("  --cvd-safe       Enable color-vision-safe palette mode.");
    println!("  --out <path>     Write rendered P6 PPM image to <path>.");
}

fn parse_args() -> Result<CliArgs, String> {
    let mut show_help = false;
    let mut theme = SbcThemeId::SharbhDark;
    let mut cvd_safe = false;
    let mut out = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                show_help = true;
            }
            "--theme" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing value for --theme".to_owned())?;
                theme = parse_theme(&raw)?;
            }
            "--cvd-safe" => {
                cvd_safe = true;
            }
            "--out" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing path for --out".to_owned())?;
                out = Some(validate_out_arg(&raw)?);
            }
            other => {
                return Err(format!(
                    "unknown argument '{}' (expected --help, --theme <slug>, --cvd-safe, or --out <path>)",
                    sanitize_cli_token(other)
                ));
            }
        }
    }
    Ok(CliArgs {
        show_help,
        theme,
        cvd_safe,
        out,
    })
}

fn main() {
    let cli = match parse_args() {
        Ok(args) => args,
        Err(err) => {
            eprintln!("pn-example-rust error: {}", sanitize_cli_output(&err));
            std::process::exit(1);
        }
    };
    if cli.show_help {
        print_help();
        return;
    }
    let (report, ppm) = match render_starter_frame(cli.theme, cli.cvd_safe) {
        Ok(res) => res,
        Err(err) => {
            eprintln!("pn-example-rust error: {}", sanitize_cli_output(&err));
            std::process::exit(1);
        }
    };
    if let Some(path) = cli.out
        && let Err(err) = write_ppm_atomic_nofollow(&path, &ppm)
    {
        eprintln!("pn-example-rust error: {}", sanitize_cli_output(&err));
        std::process::exit(1);
    }
    println!("{}", report.to_json());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_ppm_atomic_nofollow_writes_cleanly_and_rejects_symlinks() {
        let dir = std::env::temp_dir().join(format!("pn-example-rust-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let target = dir.join("out.ppm");
        assert!(write_ppm_atomic_nofollow(&target, b"P6\n").is_ok());
        assert_eq!(fs::read(&target).ok(), Some(b"P6\n".to_vec()));

        #[cfg(unix)]
        {
            let link = dir.join("link.ppm");
            let _ = fs::remove_file(&link);
            let sym = std::os::unix::fs::symlink(&target, &link);
            assert!(sym.is_ok());
            assert!(write_ppm_atomic_nofollow(&link, b"P6\n").is_err());
            let _ = fs::remove_file(&link);

            let real_dir = dir.join("real-dir");
            let sym_dir = dir.join("sym-dir");
            let _ = fs::create_dir_all(&real_dir);
            let _ = fs::remove_file(&sym_dir);
            assert!(std::os::unix::fs::symlink(&real_dir, &sym_dir).is_ok());
            assert!(write_ppm_atomic_nofollow(&sym_dir.join("out.ppm"), b"P6\n").is_err());
            let _ = fs::remove_file(&sym_dir);
            let _ = fs::remove_dir(&real_dir);
        }
        let _ = fs::remove_file(&target);
        let _ = fs::remove_dir(&dir);
    }
}
