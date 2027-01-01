//! CLI entry point for the standalone pure-Rust Prangri starter.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use pn_core::sanitize::{is_unsafe_ui_char, sanitize_bounded_ui_text};
use pn_example_rust::{parse_theme, render_starter_frame};
use pn_sbc::SbcThemeId;

const MAX_CLI_ARGS: usize = 64;
const MAX_CLI_ARG_BYTES: usize = 4_096;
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
    #[cfg(all(
        target_os = "linux",
        any(
            target_arch = "aarch64",
            target_arch = "arm",
            target_arch = "powerpc",
            target_arch = "powerpc64"
        )
    ))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(
            target_arch = "aarch64",
            target_arch = "arm",
            target_arch = "powerpc",
            target_arch = "powerpc64"
        ))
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

fn sanitize_cli_token(raw: &str) -> String {
    sanitize_bounded_ui_text(raw, MAX_CLI_TOKEN_BYTES)
}

fn sanitize_cli_output(raw: &str) -> String {
    sanitize_bounded_ui_text(raw, MAX_CLI_OUTPUT_BYTES)
}

fn collect_cli_args<I: IntoIterator<Item = OsString>>(raw: I) -> Result<Vec<String>, String> {
    let mut args = Vec::new();
    for item in raw {
        if args.len() >= MAX_CLI_ARGS {
            return Err(format!("too many CLI arguments (max {MAX_CLI_ARGS})"));
        }
        if item.len() > MAX_CLI_ARG_BYTES {
            return Err(format!("CLI argument exceeds {MAX_CLI_ARG_BYTES} bytes"));
        }
        let s = item
            .into_string()
            .map_err(|_| "CLI arguments must be valid UTF-8".to_owned())?;
        if s.contains('\0') {
            return Err("CLI argument must not contain NUL byte".to_owned());
        }
        args.push(s);
    }
    Ok(args)
}

fn is_windows_reserved_segment(seg: &str) -> bool {
    if seg.is_empty()
        || seg.starts_with(' ')
        || seg.ends_with(['.', ' '])
        || seg.contains(':')
        || seg
            .chars()
            .any(|c| matches!(c, '<' | '>' | '|' | '?' | '*' | '"'))
    {
        return true;
    }
    let trimmed = seg.trim_end_matches(['.', ' ']);
    let stem = trimmed
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end_matches(' ');
    if stem.eq_ignore_ascii_case("CON")
        || stem.eq_ignore_ascii_case("PRN")
        || stem.eq_ignore_ascii_case("AUX")
        || stem.eq_ignore_ascii_case("NUL")
        || stem.eq_ignore_ascii_case("CONIN$")
        || stem.eq_ignore_ascii_case("CONOUT$")
    {
        return true;
    }
    let bytes = stem.as_bytes();
    if bytes.len() == 4
        && let Some(&last) = bytes.get(3)
        && last.is_ascii_digit()
    {
        let prefix = &stem[..3];
        return prefix.eq_ignore_ascii_case("COM") || prefix.eq_ignore_ascii_case("LPT");
    }
    false
}

fn has_windows_reserved_component(path: &Path) -> bool {
    for comp in path.components() {
        if let Component::Normal(seg) = comp
            && let Some(name) = seg.to_str()
            && name.split(['/', '\\']).any(is_windows_reserved_segment)
        {
            return true;
        }
    }
    false
}

fn validate_out_arg(raw: &str) -> Result<PathBuf, String> {
    let path = Path::new(raw);
    if raw.trim().is_empty()
        || raw.len() > MAX_CLI_ARG_BYTES
        || raw.starts_with('-')
        || raw.ends_with('/')
        || raw.ends_with('\\')
        || raw.chars().any(is_unsafe_ui_char)
        || path.file_name().is_none()
        || has_windows_reserved_component(path)
    {
        return Err("invalid --out path".to_owned());
    }
    Ok(path.to_path_buf())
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

fn is_symlink_or_reparse(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        meta.file_type().is_symlink()
            || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

fn reject_symlink_ancestors(path: &Path) -> Result<(), String> {
    for ancestor in path.ancestors() {
        if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
            continue;
        }
        match fs::symlink_metadata(ancestor) {
            Ok(meta) if is_symlink_or_reparse(&meta) => {
                return Err(format!(
                    "refusing to traverse or overwrite symlink {}",
                    ancestor.display()
                ));
            }
            Ok(meta) if ancestor != path && !meta.file_type().is_dir() => {
                return Err(format!(
                    "refusing non-directory ancestor {}",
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

fn ensure_safe_dir_nofollow(dir: &Path) -> Result<(), String> {
    if dir.as_os_str().is_empty() {
        return Ok(());
    }
    let mut to_create: Vec<PathBuf> = Vec::new();
    let mut cur = dir;
    loop {
        match fs::symlink_metadata(cur) {
            Ok(meta) => {
                if is_symlink_or_reparse(&meta) || (!is_system_root_symlink(cur) && !meta.is_dir())
                {
                    return Err(format!(
                        "refusing symlink or non-directory ancestor {}",
                        cur.display()
                    ));
                }
                reject_symlink_ancestors(cur)?;
                break;
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                to_create.push(cur.to_path_buf());
                match cur.parent() {
                    Some(p) if !p.as_os_str().is_empty() && p != cur => cur = p,
                    _ => break,
                }
            }
            Err(err) => return Err(format!("inspect dir failed: {err}")),
        }
    }
    for sub in to_create.into_iter().rev() {
        match fs::create_dir(&sub) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(format!("create dir failed: {err}")),
        }
        let meta = fs::symlink_metadata(&sub)
            .map_err(|err| format!("inspect created dir failed: {err}"))?;
        if is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
            return Err(format!(
                "refusing symlink or non-directory ancestor {}",
                sub.display()
            ));
        }
        reject_symlink_ancestors(&sub)?;
    }
    Ok(())
}

fn reject_non_regular_target(path: &Path) -> Result<(), String> {
    if let Ok(meta) = fs::symlink_metadata(path) {
        if is_symlink_or_reparse(&meta) {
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
    if path.as_os_str().is_empty()
        || path.file_name().is_none()
        || has_windows_reserved_component(path)
    {
        return Err("output path must not be empty, directory-only, or reserved".to_owned());
    }
    reject_symlink_ancestors(path)?;
    reject_non_regular_target(path)?;

    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    ensure_safe_dir_nofollow(parent)?;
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

fn parse_args_from(args: &[String]) -> Result<CliArgs, String> {
    let mut show_help = false;
    let mut theme: Option<SbcThemeId> = None;
    let mut cvd_safe = false;
    let mut out: Option<PathBuf> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                if args.len() > 1 {
                    return Err("--help cannot be combined with other arguments".to_owned());
                }
                show_help = true;
                i += 1;
            }
            "--theme" => {
                if theme.is_some() {
                    return Err("duplicate --theme flag".to_owned());
                }
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --theme".to_owned())?;
                theme = Some(parse_theme(raw)?);
                i += 2;
            }
            "--cvd-safe" => {
                if cvd_safe {
                    return Err("duplicate --cvd-safe flag".to_owned());
                }
                cvd_safe = true;
                i += 1;
            }
            "--out" => {
                if out.is_some() {
                    return Err("duplicate --out flag".to_owned());
                }
                let raw = args
                    .get(i + 1)
                    .ok_or_else(|| "missing path for --out".to_owned())?;
                out = Some(validate_out_arg(raw)?);
                i += 2;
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
        theme: theme.unwrap_or(SbcThemeId::SharbhDark),
        cvd_safe,
        out,
    })
}

fn parse_args() -> Result<CliArgs, String> {
    let args = collect_cli_args(std::env::args_os().skip(1))?;
    parse_args_from(&args)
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

    #[test]
    fn cli_bounds_reserved_paths_and_csi_k_inv_12_scrubbing() {
        let too_many: Vec<OsString> = (0..=MAX_CLI_ARGS)
            .map(|i| OsString::from(format!("a{i}")))
            .collect();
        assert!(collect_cli_args(too_many).is_err());
        assert!(collect_cli_args([OsString::from("x".repeat(MAX_CLI_ARG_BYTES + 1))]).is_err());
        assert!(collect_cli_args([OsString::from("bad\0arg")]).is_err());
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt as _;
            assert!(collect_cli_args([OsString::from_vec(vec![0xFF, 0xFE])]).is_err());
        }

        let to_vec = |xs: &[&str]| xs.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        for bad in [
            to_vec(&["--theme", "dark", "--theme", "light"]),
            to_vec(&["--out", "a.ppm", "--out", "b.ppm"]),
            to_vec(&["--cvd-safe", "--cvd-safe"]),
            to_vec(&["--help", "--cvd-safe"]),
        ] {
            assert!(parse_args_from(&bad).is_err(), "expected reject: {bad:?}");
        }
        assert!(parse_args_from(&to_vec(&["--theme", "dark", "--cvd-safe"])).is_ok());

        for bad_path in [
            "CON",
            "CONIN$",
            "CONOUT$",
            "COM0",
            "LPT0.ppm",
            "CON .ppm",
            " out.ppm",
            "out.ppm.",
            "out:ads",
            "out*.ppm",
            "out?.ppm",
            "out|a.ppm",
            "out\"a.ppm",
            "out<a.ppm",
            "out>a.ppm",
            "dir/",
        ] {
            assert!(
                validate_out_arg(bad_path).is_err(),
                "expected reject for {bad_path:?}"
            );
        }

        for (raw, leak) in [
            ("gh\x1b[p_barecsi456", "barecsi456"),
            ("sk\x1b[-ant-secret789", "secret789"),
            ("SRX-SECRET\x1b[:topsecret", "topsecret"),
            ("ghp_abc\x1b[31;1mdef999", "def999"),
            (
                "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_pem\n-----END PRIVATE KEY-----",
                "MIIE_pem",
            ),
        ] {
            let out = sanitize_cli_output(raw);
            let tok = sanitize_cli_token(raw);
            for cleaned in [&out, &tok] {
                assert!(!cleaned.contains(leak), "leaked {leak:?} in {cleaned:?}");
                assert!(!cleaned.contains('\x1b'), "leaked ESC in {cleaned:?}");
                assert!(
                    cleaned.contains("[REDACTED:secret]"),
                    "missing redaction in {cleaned:?}"
                );
            }
        }
    }
}
