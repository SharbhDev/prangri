//! Zero-dependency pure-Rust CLI for Prangri `pn-sbc` audits, workloads, and PPM frames.

#![forbid(unsafe_code)]

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

#[path = "srx-sbc/commands.rs"]
mod commands;

use commands::{cmd_audit_themes, cmd_g14_check, cmd_render_ppm, cmd_workloads};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);
const MAX_CLI_ARGS: usize = 64;
const MAX_CLI_ARG_BYTES: usize = 4_096;
const MAX_CLI_TOKEN_RAW_BYTES: usize = 4_096;
const MAX_CLI_TOKEN_CHARS: usize = 64;

fn truncate_utf8(raw: &str, max_bytes: usize) -> &str {
    if raw.len() <= max_bytes {
        return raw;
    }
    let mut end = max_bytes;
    while end > 0 && !raw.is_char_boundary(end) {
        end -= 1;
    }
    &raw[..end]
}

const fn is_unsafe_cli_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{0000}'..='\u{001F}'
            | '\u{007F}'..='\u{009F}'
            | '\u{00AD}'
            | '\u{034F}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E007F}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

fn skip_csi_sequence(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    while chars.peek().is_some_and(|c| ('0'..='?').contains(c)) {
        let _ = chars.next();
    }
    while chars.peek().is_some_and(|c| (' '..='/').contains(c)) {
        let _ = chars.next();
    }
    if chars.peek().is_some_and(|c| ('@'..='~').contains(c)) {
        let _ = chars.next();
    }
}

fn skip_st_sequence(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, allow_bel: bool) {
    while let Some(c) = chars.next() {
        if (allow_bel && c == '\x07') || c == '\u{009C}' {
            break;
        }
        if c == '\x1b' && chars.peek().copied() == Some('\\') {
            let _ = chars.next();
            break;
        }
    }
}

fn sanitize_cli_token(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_CLI_TOKEN_RAW_BYTES);
    let mut out = String::new();
    let mut count = 0usize;
    let mut chars = bounded.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    skip_csi_sequence(&mut chars);
                }
                Some(']') => {
                    let _ = chars.next();
                    skip_st_sequence(&mut chars, true);
                }
                Some('P' | 'X' | '^' | '_') => {
                    let _ = chars.next();
                    skip_st_sequence(&mut chars, false);
                }
                Some(' '..='/') => {
                    while chars.peek().is_some_and(|c| (' '..='/').contains(c)) {
                        let _ = chars.next();
                    }
                    if chars.peek().is_some_and(|c| ('0'..='~').contains(c)) {
                        let _ = chars.next();
                    }
                }
                _ => {}
            }
            continue;
        }
        if ch == '\u{009B}' {
            skip_csi_sequence(&mut chars);
            continue;
        }
        if ch == '\u{009D}' {
            skip_st_sequence(&mut chars, true);
            continue;
        }
        if matches!(ch, '\u{0090}' | '\u{0098}' | '\u{009E}' | '\u{009F}') {
            skip_st_sequence(&mut chars, false);
            continue;
        }
        if is_unsafe_cli_char(ch) {
            continue;
        }
        if count >= MAX_CLI_TOKEN_CHARS {
            out.push_str("...");
            break;
        }
        out.push(ch);
        count += 1;
    }
    out
}

fn is_windows_reserved_device_name(seg: &str) -> bool {
    let stem = seg.split('.').next().unwrap_or(seg).trim_end_matches(' ');
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "CONIN$"
            | "CONOUT$"
            | "COM0"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT0"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn validate_out_path(raw: &str) -> Result<(), &'static str> {
    if raw.trim().is_empty() {
        return Err("empty value for --out");
    }
    if raw.chars().any(is_unsafe_cli_char) {
        return Err("unsafe control or invisible character in --out path");
    }
    if raw.split(['/', '\\']).any(is_windows_reserved_device_name) {
        return Err("reserved Windows device name rejected in --out path");
    }
    Ok(())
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

fn check_safe_ancestors_nofollow(dir: &Path) -> io::Result<()> {
    for ancestor in dir.ancestors() {
        if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
            continue;
        }
        match fs::symlink_metadata(ancestor) {
            Ok(meta) => {
                if is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!(
                            "refusing symlink or non-directory ancestor {}",
                            sanitize_cli_token(&ancestor.display().to_string())
                        ),
                    ));
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            Err(err) => return Err(err),
        }
    }
    Ok(())
}

#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0x20000;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(
    unix,
    not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;

#[cfg(target_os = "linux")]
const UNIX_O_NONBLOCK: i32 = 0x800;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NONBLOCK: i32 = 0x0004;
#[cfg(all(
    unix,
    not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))
))]
const UNIX_O_NONBLOCK: i32 = 0;

fn check_regular_target_or_missing(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "refusing to overwrite symlink or non-regular {}",
                        sanitize_cli_token(&path.display().to_string())
                    ),
                ));
            }
            Ok(())
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if path.as_os_str().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "output path must not be empty",
        ));
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        check_safe_ancestors_nofollow(parent)?;
        fs::create_dir_all(parent)?;
        let meta = fs::symlink_metadata(parent)?;
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "refusing to write under symlink parent {}",
                    sanitize_cli_token(&parent.display().to_string())
                ),
            ));
        }
    }
    check_regular_target_or_missing(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let base = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("frame.ppm");
    let pid = std::process::id();
    let mut opened = None;
    for _ in 0..64u32 {
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp = parent.join(format!(".{base}.tmp.{pid}.{seq}"));
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            opts.mode(0o600)
                .custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
        }
        match opts.open(&tmp) {
            Ok(file) => {
                opened = Some((tmp, file));
                break;
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }
    let Some((tmp, mut file)) = opened else {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("failed allocating unique temp file for {}", path.display()),
        ));
    };
    let write_res = (|| -> io::Result<()> {
        let meta = file.metadata()?;
        if !meta.file_type().is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("temp file {} is not regular", tmp.display()),
            ));
        }
        file.write_all(bytes)?;
        file.sync_all()
    })();
    drop(file);
    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    if let Some(p) = path.parent()
        && !p.as_os_str().is_empty()
    {
        if let Err(err) = check_safe_ancestors_nofollow(p) {
            let _ = fs::remove_file(&tmp);
            return Err(err);
        }
        let parent_ok = if is_system_root_symlink(p) {
            fs::metadata(p).is_ok_and(|m| m.file_type().is_dir())
        } else {
            fs::symlink_metadata(p)
                .is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_dir())
        };
        if !parent_ok {
            let _ = fs::remove_file(&tmp);
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "refusing to write under symlink parent {}",
                    sanitize_cli_token(&p.display().to_string())
                ),
            ));
        }
    }
    if let Err(err) = check_regular_target_or_missing(path) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    Ok(())
}

use pn_sbc::{
    G14BudgetSample, PlaneCaps, RiskTier, SbcHost, SbcThemeId, SbcViewModel, WorkspaceKind,
    audit_all_quantized_themes, evaluate_g14_budget, run_sbc_workloads,
};

fn main() -> ExitCode {
    let mut args: Vec<String> = Vec::new();
    for raw in env::args_os().skip(1) {
        if args.len() >= MAX_CLI_ARGS {
            eprintln!("ERR too many CLI arguments (max {MAX_CLI_ARGS})");
            return ExitCode::FAILURE;
        }
        let Ok(s) = raw.into_string() else {
            eprintln!("ERR CLI arguments must be valid UTF-8");
            return ExitCode::FAILURE;
        };
        if s.len() > MAX_CLI_ARG_BYTES {
            eprintln!("ERR CLI argument exceeds {MAX_CLI_ARG_BYTES} byte limit");
            return ExitCode::FAILURE;
        }
        args.push(s);
    }
    if args.is_empty() {
        print_help();
        return ExitCode::SUCCESS;
    }

    let first = args[0].as_str();
    match first {
        "--help" | "-h" | "help" => {
            if args.len() > 1 {
                eprintln!(
                    "ERR unexpected argument after {}: {}",
                    sanitize_cli_token(first),
                    sanitize_cli_token(&args[1])
                );
                return ExitCode::FAILURE;
            }
            print_help();
            ExitCode::SUCCESS
        }
        "--version" | "-V" => {
            if args.len() > 1 {
                eprintln!(
                    "ERR unexpected argument after {}: {}",
                    sanitize_cli_token(first),
                    sanitize_cli_token(&args[1])
                );
                return ExitCode::FAILURE;
            }
            println!("srx-sbc {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        "audit-themes" => cmd_audit_themes(&args[1..]),
        "workloads" => cmd_workloads(&args[1..]),
        "g14-check" => cmd_g14_check(&args[1..]),
        "render-ppm" => cmd_render_ppm(&args[1..]),
        other => {
            eprintln!("ERR unknown command: {}", sanitize_cli_token(other));
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        "srx-sbc — Prangri pure-Rust SBC renderer and gate CLI\n\
         \n\
         USAGE:\n\
         \tsrx-sbc audit-themes [--json]\n\
         \tsrx-sbc workloads [--json]\n\
         \tsrx-sbc g14-check --width W --height H --rss-bytes N --cpu-millipct N [--idle-timers N] [--busy-rejects N] [--json]\n\
         \tsrx-sbc render-ppm --out PATH [--width W] [--height H] [--theme SLUG] [--cvd] [--rgb565]\n\
         \tsrx-sbc --help | --version"
    );
}

#[cfg(test)]
#[path = "srx-sbc/tests.rs"]
mod tests;
