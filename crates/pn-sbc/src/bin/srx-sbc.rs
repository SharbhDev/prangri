//! Zero-dependency pure-Rust CLI for Prangri `pn-sbc` audits, workloads, and PPM frames.

#![forbid(unsafe_code)]

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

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

fn check_safe_ancestors_nofollow(dir: &Path) -> io::Result<()> {
    for ancestor in dir.ancestors() {
        if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
            continue;
        }
        match fs::symlink_metadata(ancestor) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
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
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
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

fn cmd_audit_themes(args: &[String]) -> ExitCode {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => {
                if json {
                    eprintln!("ERR duplicate flag --json for audit-themes");
                    return ExitCode::FAILURE;
                }
                json = true;
            }
            other => {
                eprintln!(
                    "ERR unknown flag for audit-themes: {}",
                    sanitize_cli_token(other)
                );
                return ExitCode::FAILURE;
            }
        }
    }

    let report = audit_all_quantized_themes();
    if json {
        println!(
            "{{\"states_checked\":{},\"min_fg_canvas_ratio\":{:.4},\"min_capsule_ratio\":{:.4},\"hc_aaa_passed\":{},\"all_aa_passed\":{},\"all_under_256_slots\":{},\"passed\":{}}}",
            report.states_checked,
            report.min_fg_canvas_ratio,
            report.min_capsule_ratio,
            report.hc_aaa_passed,
            report.all_aa_passed,
            report.all_under_256_slots,
            report.passed
        );
    } else if report.passed {
        println!(
            "OK states={} min_fg={:.2} min_capsule={:.2} hc_aaa={} all_aa={} slots_ok={}",
            report.states_checked,
            report.min_fg_canvas_ratio,
            report.min_capsule_ratio,
            report.hc_aaa_passed,
            report.all_aa_passed,
            report.all_under_256_slots
        );
    } else {
        eprintln!(
            "FAIL states={} min_fg={:.2} min_capsule={:.2} hc_aaa={} all_aa={} slots_ok={}",
            report.states_checked,
            report.min_fg_canvas_ratio,
            report.min_capsule_ratio,
            report.hc_aaa_passed,
            report.all_aa_passed,
            report.all_under_256_slots
        );
    }

    if report.passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn cmd_workloads(args: &[String]) -> ExitCode {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => {
                if json {
                    eprintln!("ERR duplicate flag --json for workloads");
                    return ExitCode::FAILURE;
                }
                json = true;
            }
            other => {
                eprintln!(
                    "ERR unknown flag for workloads: {}",
                    sanitize_cli_token(other)
                );
                return ExitCode::FAILURE;
            }
        }
    }

    let report = match run_sbc_workloads() {
        Ok(r) => r,
        Err(err) => {
            eprintln!("ERR workloads failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    if json {
        println!(
            "{{\"w1_idle_timers\":{},\"w2_keystrokes\":{},\"w2_editor_repaints\":{},\"w2_untouched_pane_repaints\":{},\"w3_pty_lines\":{},\"w4_frames_presented\":{},\"w4_morph_cycles\":{},\"w4_busy_write_rejects\":{},\"theme_audit_passed\":{},\"all_passed\":{}}}",
            report.w1_idle_timers,
            report.w2_keystrokes,
            report.w2_editor_repaints,
            report.w2_untouched_pane_repaints,
            report.w3_pty_lines,
            report.w4_frames_presented,
            report.w4_morph_cycles,
            report.w4_busy_write_rejects,
            report.theme_audit.passed,
            report.all_passed
        );
    } else if report.all_passed {
        println!(
            "OK w1_idle={} w2_repaints={}/{} untouched={} w3_lines={} w4_frames={} morph={} busy_rejects={}",
            report.w1_idle_timers,
            report.w2_editor_repaints,
            report.w2_keystrokes,
            report.w2_untouched_pane_repaints,
            report.w3_pty_lines,
            report.w4_frames_presented,
            report.w4_morph_cycles,
            report.w4_busy_write_rejects
        );
    } else {
        eprintln!(
            "FAIL w1_idle={} w2_repaints={}/{} untouched={} w3_lines={} w4_frames={} morph={} busy_rejects={} theme_ok={}",
            report.w1_idle_timers,
            report.w2_editor_repaints,
            report.w2_keystrokes,
            report.w2_untouched_pane_repaints,
            report.w3_pty_lines,
            report.w4_frames_presented,
            report.w4_morph_cycles,
            report.w4_busy_write_rejects,
            report.theme_audit.passed
        );
    }

    if report.all_passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn cmd_g14_check(args: &[String]) -> ExitCode {
    let mut width: Option<u32> = None;
    let mut height: Option<u32> = None;
    let mut rss_bytes: Option<u64> = None;
    let mut cpu_millipct: Option<u32> = None;
    let mut idle_timers: Option<u32> = None;
    let mut busy_rejects: Option<u32> = None;
    let mut json = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--width" => {
                if width.is_some() {
                    eprintln!("ERR duplicate flag --width for g14-check");
                    return ExitCode::FAILURE;
                }
                match parse_next_u32(args, &mut i, "--width") {
                    Ok(v) => width = Some(v),
                    Err(code) => return code,
                }
            }
            "--height" => {
                if height.is_some() {
                    eprintln!("ERR duplicate flag --height for g14-check");
                    return ExitCode::FAILURE;
                }
                match parse_next_u32(args, &mut i, "--height") {
                    Ok(v) => height = Some(v),
                    Err(code) => return code,
                }
            }
            "--rss-bytes" => {
                if rss_bytes.is_some() {
                    eprintln!("ERR duplicate flag --rss-bytes for g14-check");
                    return ExitCode::FAILURE;
                }
                match parse_next_u64(args, &mut i, "--rss-bytes") {
                    Ok(v) => rss_bytes = Some(v),
                    Err(code) => return code,
                }
            }
            "--cpu-millipct" => {
                if cpu_millipct.is_some() {
                    eprintln!("ERR duplicate flag --cpu-millipct for g14-check");
                    return ExitCode::FAILURE;
                }
                match parse_next_u32(args, &mut i, "--cpu-millipct") {
                    Ok(v) => cpu_millipct = Some(v),
                    Err(code) => return code,
                }
            }
            "--idle-timers" => {
                if idle_timers.is_some() {
                    eprintln!("ERR duplicate flag --idle-timers for g14-check");
                    return ExitCode::FAILURE;
                }
                match parse_next_u32(args, &mut i, "--idle-timers") {
                    Ok(v) => idle_timers = Some(v),
                    Err(code) => return code,
                }
            }
            "--busy-rejects" => {
                if busy_rejects.is_some() {
                    eprintln!("ERR duplicate flag --busy-rejects for g14-check");
                    return ExitCode::FAILURE;
                }
                match parse_next_u32(args, &mut i, "--busy-rejects") {
                    Ok(v) => busy_rejects = Some(v),
                    Err(code) => return code,
                }
            }
            "--json" => {
                if json {
                    eprintln!("ERR duplicate flag --json for g14-check");
                    return ExitCode::FAILURE;
                }
                json = true;
            }
            other => {
                eprintln!(
                    "ERR unknown flag for g14-check: {}",
                    sanitize_cli_token(other)
                );
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let (Some(w), Some(h), Some(rss), Some(cpu)) = (width, height, rss_bytes, cpu_millipct) else {
        eprintln!("ERR g14-check requires --width, --height, --rss-bytes, and --cpu-millipct");
        return ExitCode::FAILURE;
    };

    let sample = G14BudgetSample {
        width: w,
        height: h,
        idle_rss_bytes: rss,
        dormant_cpu_millipct: cpu,
        idle_timers: idle_timers.unwrap_or(0),
        busy_write_rejects: busy_rejects.unwrap_or(0),
    };
    let verdict = evaluate_g14_budget(&sample);

    if json {
        println!(
            "{{\"within_probe_rss_target\":{},\"within_dormant_cpu_target\":{},\"within_1080p_cap\":{},\"stop_loss_triggered\":{},\"passed\":{}}}",
            verdict.within_probe_rss_target,
            verdict.within_dormant_cpu_target,
            verdict.within_1080p_cap,
            verdict.stop_loss_triggered,
            verdict.passed
        );
    } else if verdict.passed {
        println!(
            "OK rss_target={} cpu_target={} cap_1080p={} stop_loss={}",
            verdict.within_probe_rss_target,
            verdict.within_dormant_cpu_target,
            verdict.within_1080p_cap,
            verdict.stop_loss_triggered
        );
    } else {
        eprintln!(
            "FAIL rss_target={} cpu_target={} cap_1080p={} stop_loss={}",
            verdict.within_probe_rss_target,
            verdict.within_dormant_cpu_target,
            verdict.within_1080p_cap,
            verdict.stop_loss_triggered
        );
    }

    if verdict.passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn cmd_render_ppm(args: &[String]) -> ExitCode {
    let mut out_path: Option<String> = None;
    let mut width: Option<u32> = None;
    let mut height: Option<u32> = None;
    let mut theme: Option<SbcThemeId> = None;
    let mut cvd_safe = false;
    let mut rgb565 = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                if out_path.is_some() {
                    eprintln!("ERR duplicate flag --out for render-ppm");
                    return ExitCode::FAILURE;
                }
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --out");
                    return ExitCode::FAILURE;
                };
                if let Err(msg) = validate_out_path(val) {
                    eprintln!("ERR {msg}");
                    return ExitCode::FAILURE;
                }
                out_path = Some(val.clone());
            }
            "--width" => {
                if width.is_some() {
                    eprintln!("ERR duplicate flag --width for render-ppm");
                    return ExitCode::FAILURE;
                }
                match parse_next_u32(args, &mut i, "--width") {
                    Ok(v) => width = Some(v),
                    Err(code) => return code,
                }
            }
            "--height" => {
                if height.is_some() {
                    eprintln!("ERR duplicate flag --height for render-ppm");
                    return ExitCode::FAILURE;
                }
                match parse_next_u32(args, &mut i, "--height") {
                    Ok(v) => height = Some(v),
                    Err(code) => return code,
                }
            }
            "--theme" => {
                if theme.is_some() {
                    eprintln!("ERR duplicate flag --theme for render-ppm");
                    return ExitCode::FAILURE;
                }
                i += 1;
                let Some(slug) = args.get(i) else {
                    eprintln!("ERR missing value for --theme");
                    return ExitCode::FAILURE;
                };
                let Some(parsed) = SbcThemeId::from_slug(slug) else {
                    eprintln!("ERR unknown theme slug: {}", sanitize_cli_token(slug));
                    return ExitCode::FAILURE;
                };
                theme = Some(parsed);
            }
            "--cvd" => {
                if cvd_safe {
                    eprintln!("ERR duplicate flag --cvd for render-ppm");
                    return ExitCode::FAILURE;
                }
                cvd_safe = true;
            }
            "--rgb565" => {
                if rgb565 {
                    eprintln!("ERR duplicate flag --rgb565 for render-ppm");
                    return ExitCode::FAILURE;
                }
                rgb565 = true;
            }
            other => {
                eprintln!(
                    "ERR unknown flag for render-ppm: {}",
                    sanitize_cli_token(other)
                );
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let Some(path) = out_path else {
        eprintln!("ERR render-ppm requires --out PATH");
        return ExitCode::FAILURE;
    };
    let width = width.unwrap_or(1280);
    let height = height.unwrap_or(720);
    let theme = theme.unwrap_or(SbcThemeId::PrangriDark);

    let caps = if rgb565 {
        PlaneCaps::new(false, false)
    } else {
        PlaneCaps::new(true, true)
    };
    let mut host = match SbcHost::new(
        width,
        height,
        caps,
        theme,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        cvd_safe,
    ) {
        Ok(h) => h,
        Err(err) => {
            eprintln!("ERR host init failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    let vm = SbcViewModel::sample_ide(theme, cvd_safe);
    if let Err(err) = host.apply_view_model(&vm) {
        eprintln!("ERR apply view model failed: {err}");
        return ExitCode::FAILURE;
    }
    if let Err(err) = host.flush_to_idle() {
        eprintln!("ERR frame render failed: {err}");
        return ExitCode::FAILURE;
    }

    let ppm = host.encode_front_ppm();
    let digest = host.front_fnv1a64();
    if let Err(err) = write_atomic_nofollow(Path::new(&path), &ppm) {
        eprintln!("ERR write failed for {}: {err}", sanitize_cli_token(&path));
        return ExitCode::FAILURE;
    }

    let fmt_label = if rgb565 { "rgb565" } else { "c8" };
    println!(
        "OK ppm={} width={width} height={height} format={fmt_label} theme={} fnv1a64=0x{digest:016x}",
        sanitize_cli_token(&path),
        theme.slug()
    );
    ExitCode::SUCCESS
}

fn parse_next_u32(args: &[String], index: &mut usize, flag: &str) -> Result<u32, ExitCode> {
    *index += 1;
    let Some(raw) = args.get(*index) else {
        eprintln!("ERR missing value for {flag}");
        return Err(ExitCode::FAILURE);
    };
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        eprintln!("ERR invalid u32 for {flag}: {}", sanitize_cli_token(raw));
        return Err(ExitCode::FAILURE);
    }
    raw.parse::<u32>().map_err(|_| {
        eprintln!("ERR invalid u32 for {flag}: {}", sanitize_cli_token(raw));
        ExitCode::FAILURE
    })
}

fn parse_next_u64(args: &[String], index: &mut usize, flag: &str) -> Result<u64, ExitCode> {
    *index += 1;
    let Some(raw) = args.get(*index) else {
        eprintln!("ERR missing value for {flag}");
        return Err(ExitCode::FAILURE);
    };
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        eprintln!("ERR invalid u64 for {flag}: {}", sanitize_cli_token(raw));
        return Err(ExitCode::FAILURE);
    }
    raw.parse::<u64>().map_err(|_| {
        eprintln!("ERR invalid u64 for {flag}: {}", sanitize_cli_token(raw));
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn write_atomic_nofollow_writes_ppm_and_rejects_symlink() -> io::Result<()> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("pn-sbc-cli-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir)?;
        let out = dir.join("frame.ppm");
        write_atomic_nofollow(&out, b"P6\n1 1\n255\n\x00\x00\x00")?;
        assert!(out.is_file());

        #[cfg(unix)]
        {
            let victim = dir.join("victim.ppm");
            fs::write(&victim, "keep")?;
            let link = dir.join("link.ppm");
            std::os::unix::fs::symlink(&victim, &link)?;
            assert!(write_atomic_nofollow(&link, b"bad").is_err());
            assert_eq!(fs::read_to_string(&victim)?, "keep");

            let real_dir = dir.join("real_dir");
            fs::create_dir_all(&real_dir)?;
            let evil_link = dir.join("evil_link");
            std::os::unix::fs::symlink(&real_dir, &evil_link)?;
            let through_link = evil_link.join("nested").join("frame.ppm");
            assert!(write_atomic_nofollow(&through_link, b"bad").is_err());
            assert!(!real_dir.join("nested").exists());
        }

        assert!(write_atomic_nofollow(Path::new(""), b"bad").is_err());

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn sanitize_cli_token_strips_controls_bidi_invisibles_and_bounds_length() {
        let dirty = "ok\x1b\x7f\u{009B}\u{202E}\u{0600}\u{1BCA0}\u{E0041}end";
        assert_eq!(sanitize_cli_token(dirty), "okend");
        assert_eq!(
            sanitize_cli_token("ok\x1b[31m\x1b]0;spoof\x07\x1b(Bred"),
            "okred"
        );

        let huge = "x".repeat(8_192);
        let bounded = sanitize_cli_token(&huge);
        assert!(bounded.len() <= MAX_CLI_TOKEN_CHARS + 3);
        assert!(bounded.ends_with("..."));
    }

    #[test]
    fn validate_out_path_rejects_whitespace_controls_bidi_and_windows_reserved_names() {
        assert!(validate_out_path("frame.ppm").is_ok());
        assert!(validate_out_path("/tmp/dir/frame.ppm").is_ok());
        for bad in [
            "",
            "   ",
            "frame\x00.ppm",
            "frame\u{202E}.ppm",
            "CON",
            "dir/NUL.ppm",
            "dir/CONIN$.ppm",
            "dir/COM0.ppm",
            "dir/LPT0.ppm",
            "dir/CON .ppm",
        ] {
            assert!(
                validate_out_path(bad).is_err(),
                "expected --out rejection for {bad:?}"
            );
        }
    }
}
