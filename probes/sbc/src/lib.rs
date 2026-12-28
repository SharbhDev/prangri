//! Zero-dependency pure-Rust `G14` and `G13` SBC hardware probe harnesses.

#![forbid(unsafe_code)]

pub mod g13;
pub mod g14;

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

fn is_system_root_symlink(path: &std::path::Path) -> bool {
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

fn reject_symlink_ancestors(path: &std::path::Path) -> Result<(), String> {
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
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(format!("failed inspecting '{}': {e}", ancestor.display()));
            }
        }
    }
    Ok(())
}

/// Atomically writes a JSON report line to `path`, rejecting empty paths and symlinks.
pub fn write_report_json(path: &std::path::Path, json: &str) -> Result<(), String> {
    use std::fs::{self, OpenOptions};
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

    if path.as_os_str().is_empty() {
        return Err("output JSON path must not be empty".to_owned());
    }
    reject_symlink_ancestors(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));
    fs::create_dir_all(parent)
        .map_err(|e| format!("failed creating parent dir '{}': {e}", parent.display()))?;
    reject_symlink_ancestors(parent)?;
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
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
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
        if let Ok(meta) = fs::symlink_metadata(path)
            && meta.file_type().is_symlink()
        {
            return Err(format!(
                "refusing to overwrite symlink '{}'",
                path.display()
            ));
        }
        fs::rename(&tmp_path, path)
            .map_err(|e| format!("failed renaming report to '{}': {e}", path.display()))
    })();
    if write_res.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    write_res
}
