//! Zero-dependency pure-Rust `G14` and `G13` SBC hardware probe harnesses.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

pub mod g13;
pub mod g14;

/// Maximum number of CLI arguments accepted by SBC probe binaries.
pub const MAX_CLI_ARGS: usize = 64;
/// Maximum byte length of a single CLI argument accepted by SBC probe binaries.
pub const MAX_CLI_ARG_BYTES: usize = 4_096;
/// Maximum byte length of a sanitized CLI token echoed into error messages.
pub const MAX_CLI_TOKEN_BYTES: usize = 96;
/// Maximum byte length of a sanitized CLI error line printed to `stderr`.
pub const MAX_CLI_OUTPUT_BYTES: usize = 256;

/// Computes the nearest-rank percentile in microseconds over a sorted slice.
#[must_use]
pub fn percentile_us(sorted: &[u64], pct: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = (sorted.len().saturating_mul(pct.min(100))) / 100;
    let clamped = idx.min(sorted.len().saturating_sub(1));
    sorted.get(clamped).copied().unwrap_or(0)
}

/// Reads current process `VmRSS` in bytes from `/proc/self/status` when available.
#[must_use]
pub fn read_proc_vm_rss_bytes() -> Option<u64> {
    let raw = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let kb_str = rest.split_whitespace().next()?;
            let kb = kb_str.parse::<u64>().ok()?;
            return Some(kb.saturating_mul(1024));
        }
    }
    None
}

/// Reads process user+system CPU ticks from `/proc/self/stat` when available.
#[must_use]
pub fn read_proc_cpu_ticks() -> Option<u64> {
    let raw = std::fs::read_to_string("/proc/self/stat").ok()?;
    let rest = raw.rsplit_once(')')?.1;
    let mut fields = rest.split_whitespace();
    let utime = fields.nth(11)?.parse::<u64>().ok()?;
    let stime = fields.next()?.parse::<u64>().ok()?;
    Some(utime.saturating_add(stime))
}

/// Returns Linux `CLK_TCK`. The probe uses `100` when the host value is unavailable.
#[must_use]
pub fn read_linux_clk_tck() -> u64 {
    100
}

/// Reads `MemTotal` from `/proc/meminfo` in bytes when available.
#[must_use]
pub fn read_mem_total_bytes() -> Option<u64> {
    let raw = std::fs::read_to_string("/proc/meminfo").ok()?;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            let kb_str = rest.split_whitespace().next()?;
            let kb = kb_str.parse::<u64>().ok()?;
            return Some(kb.saturating_mul(1024));
        }
    }
    None
}

/// Reads the device-tree model string used to identify Raspberry Pi Zero 2 W.
#[must_use]
pub fn read_hardware_model() -> Option<String> {
    for path in [
        "/proc/device-tree/model",
        "/sys/firmware/devicetree/base/model",
    ] {
        if let Ok(raw) = std::fs::read(path) {
            let text = String::from_utf8_lossy(&raw);
            let trimmed = text.trim_matches(|c: char| c == '\0' || c.is_whitespace());
            if !trimmed.is_empty() {
                return Some(trimmed.to_owned());
            }
        }
    }
    None
}

fn is_unsafe_cli_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{0000}'..='\u{001F}'
            | '\u{007F}'..='\u{009F}'
            | '\u{061C}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206F}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{E0000}'..='\u{E007F}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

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

fn strip_ansi_and_unsafe(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == 0x1B {
            i += 1;
            if i < bytes.len() && bytes[i] == b'[' {
                i += 1;
                while i < bytes.len() {
                    let b = bytes[i];
                    i += 1;
                    if (0x40..=0x7E).contains(&b) {
                        break;
                    }
                }
            } else if i < bytes.len() && bytes[i] == b']' {
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == 0x07 {
                        i += 1;
                        break;
                    }
                    if bytes[i] == 0x1B && i + 1 < bytes.len() && bytes[i + 1] == b'\\' {
                        i += 2;
                        break;
                    }
                    i += 1;
                }
            } else if i < bytes.len() {
                i += 1;
            }
            continue;
        }
        let Some(ch) = raw[i..].chars().next() else {
            break;
        };
        i += ch.len_utf8();
        if !is_unsafe_cli_char(ch) {
            out.push(ch);
        }
    }
    out
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn is_token_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'+' | b'/' | b'=' | b'~')
}

fn starts_with_ci(haystack: &[u8], pos: usize, needle: &[u8]) -> bool {
    haystack
        .get(pos..pos.saturating_add(needle.len()))
        .is_some_and(|slice| slice.eq_ignore_ascii_case(needle))
}

fn redact_url_userinfo(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(scheme_end) = rest.find("://") {
        let after_scheme = scheme_end + 3;
        out.push_str(&rest[..after_scheme]);
        let tail = &rest[after_scheme..];
        let authority_end = tail
            .find(|c: char| matches!(c, '/' | '?' | '#') || c.is_whitespace())
            .unwrap_or(tail.len());
        let authority = &tail[..authority_end];
        if let Some(at_pos) = authority.rfind('@') {
            out.push_str("[REDACTED]");
            out.push_str(&authority[at_pos..]);
        } else {
            out.push_str(authority);
        }
        rest = &tail[authority_end..];
    }
    out.push_str(rest);
    out
}

fn redact_cli_secrets(raw: &str) -> String {
    const KV_KEYS: [&[u8]; 7] = [
        b"authorization",
        b"password",
        b"apikey",
        b"api_key",
        b"passwd",
        b"secret",
        b"token",
    ];
    const PREFIXES: [&[u8]; 8] = [
        b"github_pat_",
        b"ghp_",
        b"gho_",
        b"ghu_",
        b"ghs_",
        b"ghr_",
        b"AKIA",
        b"sk-",
    ];

    let pass1 = redact_url_userinfo(raw);
    let bytes = pass1.as_bytes();
    let mut out = String::with_capacity(pass1.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let prev_word = i > 0 && is_word_byte(bytes[i - 1]);
        if !prev_word && starts_with_ci(bytes, i, b"bearer") {
            let after = i + 6;
            if after < bytes.len() && bytes[after].is_ascii_whitespace() {
                let mut j = after;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && is_token_byte(bytes[j]) {
                    out.push_str(&pass1[i..j]);
                    out.push_str("[REDACTED]");
                    while j < bytes.len() && is_token_byte(bytes[j]) {
                        j += 1;
                    }
                    i = j;
                    continue;
                }
            }
        }
        if !prev_word
            && let Some(key) = KV_KEYS.iter().copied().find(|k| {
                starts_with_ci(bytes, i, k)
                    && bytes.get(i + k.len()).is_none_or(|&b| !is_word_byte(b))
            })
        {
            let mut j = i + key.len();
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && matches!(bytes[j], b'=' | b':') {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() {
                    out.push_str(&pass1[i..j]);
                    out.push_str("[REDACTED]");
                    if matches!(bytes[j], b'"' | b'\'') {
                        let quote = bytes[j];
                        j += 1;
                        while j < bytes.len() && bytes[j] != quote {
                            j += 1;
                        }
                        if j < bytes.len() {
                            j += 1;
                        }
                    } else {
                        while j < bytes.len()
                            && !bytes[j].is_ascii_whitespace()
                            && !matches!(bytes[j], b',' | b';' | b')' | b']' | b'}' | b'"' | b'\'')
                        {
                            j += 1;
                        }
                    }
                    i = j;
                    continue;
                }
            }
        }
        if !prev_word
            && let Some(prefix) = PREFIXES.iter().copied().find(|p| bytes[i..].starts_with(p))
        {
            let mut j = i + prefix.len();
            if j < bytes.len() && is_token_byte(bytes[j]) {
                out.push_str("[REDACTED]");
                while j < bytes.len() && is_token_byte(bytes[j]) {
                    j += 1;
                }
                i = j;
                continue;
            }
        }
        let Some(ch) = pass1[i..].chars().next() else {
            break;
        };
        i += ch.len_utf8();
        out.push(ch);
    }
    out
}

/// Strips ANSI escapes, control/invisible characters, and secrets, capped to `MAX_CLI_TOKEN_BYTES`.
#[must_use]
pub fn sanitize_cli_token(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_CLI_ARG_BYTES);
    let cleaned = strip_ansi_and_unsafe(bounded);
    let redacted = redact_cli_secrets(&cleaned);
    truncate_utf8(&redacted, MAX_CLI_TOKEN_BYTES).to_owned()
}

/// Strips ANSI escapes, control/invisible characters, and secrets, capped to `MAX_CLI_OUTPUT_BYTES`.
#[must_use]
pub fn sanitize_cli_output(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_CLI_ARG_BYTES);
    let cleaned = strip_ansi_and_unsafe(bounded);
    let redacted = redact_cli_secrets(&cleaned);
    truncate_utf8(&redacted, MAX_CLI_OUTPUT_BYTES).to_owned()
}

/// Collects CLI arguments with strict count, byte-length, UTF-8, and NUL bounds.
pub fn collect_bounded_cli_args<I, S>(iter: I) -> Result<Vec<String>, String>
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    let mut out = Vec::new();
    for raw in iter {
        if out.len() >= MAX_CLI_ARGS {
            return Err(format!("too many arguments (max {MAX_CLI_ARGS})"));
        }
        let os = raw.into();
        let text = os
            .into_string()
            .map_err(|_| "CLI argument must be valid UTF-8".to_owned())?;
        if text.len() > MAX_CLI_ARG_BYTES {
            return Err(format!("CLI argument exceeds {MAX_CLI_ARG_BYTES} bytes"));
        }
        if text.contains('\0') {
            return Err("CLI argument must not contain NUL byte".to_owned());
        }
        out.push(text);
    }
    Ok(out)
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
        match std::fs::symlink_metadata(ancestor) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(format!(
                    "refusing to traverse or overwrite symlink '{}'",
                    ancestor.display()
                ));
            }
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => {
                return Err(format!("failed inspecting '{}': {e}", ancestor.display()));
            }
        }
    }
    Ok(())
}

fn ensure_safe_dir_nofollow(dir: &Path) -> Result<(), String> {
    let mut acc = PathBuf::new();
    for comp in dir.components() {
        match comp {
            Component::Prefix(prefix) => {
                acc.push(prefix.as_os_str());
                continue;
            }
            Component::RootDir => {
                acc.push(comp.as_os_str());
                continue;
            }
            Component::CurDir => continue,
            Component::ParentDir | Component::Normal(_) => {
                acc.push(comp.as_os_str());
            }
        }
        if is_system_root_symlink(&acc) {
            continue;
        }
        match std::fs::symlink_metadata(&acc) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(format!(
                    "refusing to traverse symlink directory '{}'",
                    acc.display()
                ));
            }
            Ok(meta) if !meta.file_type().is_dir() => {
                return Err(format!(
                    "parent path component '{}' is not a directory",
                    acc.display()
                ));
            }
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::NotFound => match std::fs::create_dir(&acc) {
                Ok(()) => {}
                Err(err) if err.kind() == ErrorKind::AlreadyExists => {
                    let meta = std::fs::symlink_metadata(&acc)
                        .map_err(|me| format!("failed inspecting '{}': {me}", acc.display()))?;
                    if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                        return Err(format!(
                            "refusing non-directory or symlink '{}'",
                            acc.display()
                        ));
                    }
                }
                Err(err) => {
                    return Err(format!("failed creating dir '{}': {err}", acc.display()));
                }
            },
            Err(e) => {
                return Err(format!("failed inspecting '{}': {e}", acc.display()));
            }
        }
    }
    reject_symlink_ancestors(dir)
}

/// Atomically writes a JSON report line to `path`, rejecting empty paths and symlinks.
pub fn write_report_json(path: &Path, json: &str) -> Result<(), String> {
    use std::fs::{self, OpenOptions};
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

    if path.as_os_str().is_empty() {
        return Err("output JSON path must not be empty".to_owned());
    }
    if let Some(text) = path.to_str()
        && text.chars().any(is_unsafe_cli_char)
    {
        return Err("output JSON path contains unsafe control characters".to_owned());
    }
    reject_symlink_ancestors(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    ensure_safe_dir_nofollow(parent)?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("invalid output JSON filename '{}'", path.display()))?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut created = None;
    for _ in 0..64 {
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(".{name}.tmp.{}.{nanos}.{seq}", std::process::id()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => {
                created = Some((candidate, file));
                break;
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => {
                return Err(format!(
                    "failed creating temp file '{}': {e}",
                    candidate.display()
                ));
            }
        }
    }
    let Some((tmp_path, mut file)) = created else {
        return Err(format!(
            "failed allocating unique temp file for '{}'",
            path.display()
        ));
    };
    let write_res = (|| -> Result<(), String> {
        file.write_all(json.as_bytes())
            .and_then(|()| file.write_all(b"\n"))
            .and_then(|()| file.flush())
            .map_err(|e| format!("failed writing temp file '{}': {e}", tmp_path.display()))?;
        drop(file);
        reject_symlink_ancestors(parent)?;
        match fs::symlink_metadata(path) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(format!(
                    "refusing to overwrite symlink '{}'",
                    path.display()
                ));
            }
            Ok(meta) if !meta.file_type().is_file() => {
                return Err(format!(
                    "refusing to overwrite non-regular path '{}'",
                    path.display()
                ));
            }
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => {
                return Err(format!("failed inspecting '{}': {e}", path.display()));
            }
        }
        fs::rename(&tmp_path, path)
            .map_err(|e| format!("failed renaming report to '{}': {e}", path.display()))
    })();
    if write_res.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    write_res
}
