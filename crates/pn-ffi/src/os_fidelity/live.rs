//! Bounded file reads, bounded commands, and live OS probes.

use super::*;

#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
pub(super) const UNIX_O_NOFOLLOW: i32 = 0o100000;

#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
pub(super) const UNIX_O_NOFOLLOW: i32 = 0x20000;

#[cfg(all(target_os = "linux", miri))]
pub(super) const UNIX_O_NONBLOCK: i32 = 0;

#[cfg(all(target_os = "linux", not(miri)))]
pub(super) const UNIX_O_NONBLOCK: i32 = 0x800;

#[cfg(target_os = "linux")]
pub(super) fn read_regular_capped(path: &std::path::Path, cap: usize) -> Option<String> {
    use std::io::Read;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};

    let pre = std::fs::symlink_metadata(path).ok()?;
    if pre.file_type().is_symlink() || !pre.is_file() {
        return None;
    }
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK)
        .open(path)
        .ok()?;
    let post = file.metadata().ok()?;
    if !post.file_type().is_file() || pre.dev() != post.dev() || pre.ino() != post.ino() {
        return None;
    }
    let mut buf = Vec::new();
    file.take(cap as u64).read_to_end(&mut buf).ok()?;
    String::from_utf8(buf).ok()
}

#[cfg(target_os = "linux")]
pub(super) const MAX_SYSFS_DIR_ENTRIES: usize = 256;

#[cfg(target_os = "linux")]
pub(super) fn probe_linux_drm_refresh_hz() -> Option<u32> {
    let entries = std::fs::read_dir("/sys/class/drm").ok()?;
    let mut best: Option<u32> = None;
    for entry in entries.flatten().take(MAX_SYSFS_DIR_ENTRIES) {
        let modes_path = entry.path().join("modes");
        if let Some(contents) = read_regular_capped(&modes_path, MAX_PROBE_READ_BYTES)
            && let Some(hz) = parse_linux_drm_mode_hz(&contents)
        {
            best = Some(best.map_or(hz, |cur| cur.max(hz)));
        }
    }
    best
}

/// Parses a single unsigned integer from Linux sysfs/sysctl output (ASCII digits only).
#[must_use]
pub fn parse_linux_sysfs_u64(contents: &str) -> Option<u64> {
    let trimmed = cap_probe_str(contents).trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    trimmed.parse::<u64>().ok()
}

pub(super) fn parse_u64_after_quoted_key(line: &str, key: &str) -> Option<u64> {
    let pos = line.find(key)?;
    let tail = line[pos + key.len()..].trim_start();
    let tail = tail.strip_prefix('=')?.trim_start();
    let digits = tail
        .split(|c: char| !c.is_ascii_digit())
        .next()
        .unwrap_or("");
    if digits.is_empty() {
        return None;
    }
    digits.parse::<u64>().ok()
}

/// Parses macOS `ioreg -r -c IOAccelerator -d 1` VRAM counters into `(budget_bytes, usage_bytes)`.
///
/// Prefers discrete `"vramUsedBytes"` + `"vramFreeBytes"`. Falls back to Apple Silicon unified
/// `"In use system memory"` (excluding `"(driver)"`) with a `75%` budget derived from `hw.memsize`.
#[must_use]
pub fn parse_macos_ioreg_vram(
    ioreg_output: &str,
    hw_memsize_bytes: Option<u64>,
) -> Option<(u64, u64)> {
    let capped = cap_probe_str(ioreg_output);
    let mut best_discrete: Option<(u64, u64)> = None;
    let mut best_unified: Option<(u64, u64)> = None;
    for line in capped.lines() {
        if !line.contains("PerformanceStatistics") {
            continue;
        }
        if let (Some(used), Some(free)) = (
            parse_u64_after_quoted_key(line, "\"vramUsedBytes\""),
            parse_u64_after_quoted_key(line, "\"vramFreeBytes\""),
        ) {
            let total = used.saturating_add(free);
            if total > 0 {
                let candidate = (total, used);
                best_discrete = Some(match best_discrete {
                    Some(cur)
                        if cur.0 > candidate.0
                            || (cur.0 == candidate.0 && cur.1 >= candidate.1) =>
                    {
                        cur
                    }
                    _ => candidate,
                });
            }
        } else if let Some(used) = parse_u64_after_quoted_key(line, "\"In use system memory\"")
            && let Some(memsize) = hw_memsize_bytes.filter(|&m| m > 0)
        {
            let budget = (memsize / 4).saturating_mul(3);
            if budget > 0 {
                let candidate = (budget, used);
                best_unified = Some(match best_unified {
                    Some(cur)
                        if cur.0 > candidate.0
                            || (cur.0 == candidate.0 && cur.1 >= candidate.1) =>
                    {
                        cur
                    }
                    _ => candidate,
                });
            }
        }
    }
    best_discrete.or(best_unified)
}

#[cfg(target_os = "linux")]
pub(super) fn probe_linux_drm_vram() -> Option<(u64, u64)> {
    let entries = std::fs::read_dir("/sys/class/drm").ok()?;
    let mut best: Option<(u64, u64)> = None;
    for entry in entries.flatten().take(MAX_SYSFS_DIR_ENTRIES) {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        let Some(card_digits) = name_str.strip_prefix("card") else {
            continue;
        };
        if card_digits.is_empty() || !card_digits.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let dev_dir = entry.path().join("device");
        let Some(total_raw) = read_regular_capped(&dev_dir.join("mem_info_vram_total"), 64) else {
            continue;
        };
        let Some(used_raw) = read_regular_capped(&dev_dir.join("mem_info_vram_used"), 64) else {
            continue;
        };
        let (Some(total), Some(used)) = (
            parse_linux_sysfs_u64(&total_raw),
            parse_linux_sysfs_u64(&used_raw),
        ) else {
            continue;
        };
        if total == 0 {
            continue;
        }
        best = Some(match best {
            Some(cur) if cur.0 > total || (cur.0 == total && cur.1 >= used) => cur,
            _ => (total, used),
        });
    }
    best
}

#[cfg(target_os = "macos")]
pub(super) fn decode_utf8_prefix(mut buf: Vec<u8>) -> Option<String> {
    match String::from_utf8(buf) {
        Ok(s) => Some(s),
        Err(err) => {
            if err.utf8_error().error_len().is_some() {
                return None;
            }
            let valid_up_to = err.utf8_error().valid_up_to();
            buf = err.into_bytes();
            buf.truncate(valid_up_to);
            String::from_utf8(buf).ok()
        }
    }
}

#[cfg(target_os = "macos")]
pub(super) fn run_bounded_command(bin: &str, args: &[&str], timeout_ms: u64) -> Option<String> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    if !std::path::Path::new(bin).is_file() {
        return None;
    }
    let mut child = Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    // Drain stdout concurrently to prevent pipe deadlock on large outputs like `ioreg`.
    let reader = std::thread::spawn(move || {
        let mut retained = Vec::with_capacity(MAX_PROBE_READ_BYTES.min(4_096));
        let mut scratch = [0u8; 4_096];
        let mut drained = 0usize;
        while drained < MAX_PROBE_DRAIN_BYTES {
            let chunk_cap = scratch.len().min(MAX_PROBE_DRAIN_BYTES - drained);
            match stdout.read(&mut scratch[..chunk_cap]) {
                Ok(0) => break,
                Ok(n) => {
                    drained += n;
                    if retained.len() < MAX_PROBE_READ_BYTES {
                        let keep = n.min(MAX_PROBE_READ_BYTES - retained.len());
                        retained.extend_from_slice(&scratch[..keep]);
                    }
                }
                Err(_) => break,
            }
        }
        retained
    });
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    let _ = reader.join();
                    return None;
                }
                break;
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = reader.join();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                return None;
            }
        }
    }
    let buf = reader.join().ok()?;
    decode_utf8_prefix(buf)
}

pub(super) fn env_nonempty(key: &str) -> bool {
    std::env::var_os(key).is_some_and(|v| !v.is_empty())
}

/// Probes the live host OS safely without `unsafe`, `wgpu`, or unbounded waits.
///
/// Missing or unprobed signals remain [`OsProbeHealth::Unsupported`] and fail closed.
#[must_use]
pub fn probe_live_os_fidelity(theme_index: u8, backdrop_mode: u8) -> OsFidelityProbeReport {
    let term_dumb = std::env::var("TERM")
        .map(|v| v.trim().eq_ignore_ascii_case("dumb"))
        .unwrap_or(false);
    let force_flat_env = std::env::var("SRX_RENDER_PROFILE")
        .map(|v| v.trim().eq_ignore_ascii_case("flat"))
        .unwrap_or(false);
    let rdp_session = std::env::var("SESSIONNAME")
        .map(|v| v.to_ascii_lowercase().starts_with("rdp-"))
        .unwrap_or(false);

    #[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(unused_mut))]
    let mut input = OsFidelityProbeInput {
        ssh_connection: env_nonempty("SSH_CONNECTION"),
        ssh_tty: env_nonempty("SSH_TTY"),
        term_dumb,
        no_color: env_nonempty("NO_COLOR"),
        rdp_session,
        vnc_session: env_nonempty("VNCDESKTOP") || env_nonempty("VNC_DESKTOP"),
        force_flat_env,
        backdrop_mode,
        theme_index,
        ..OsFidelityProbeInput::default()
    };

    #[cfg(target_os = "linux")]
    let source = {
        input.headless_display = !env_nonempty("DISPLAY") && !env_nonempty("WAYLAND_DISPLAY");
        input.refresh_hz = probe_linux_drm_refresh_hz();
        if let Some(psi) = read_regular_capped(
            std::path::Path::new("/proc/pressure/memory"),
            MAX_PROBE_READ_BYTES,
        ) {
            input.psi_some_avg10_bps = parse_linux_psi_some_avg10_bps(&psi);
        }
        for ac_path in [
            "/sys/class/power_supply/AC/online",
            "/sys/class/power_supply/ACAD/online",
            "/sys/class/power_supply/ADP1/online",
        ] {
            if let Some(raw) = read_regular_capped(std::path::Path::new(ac_path), 64) {
                match raw.trim() {
                    "1" => {
                        input.on_ac_power = Some(true);
                        break;
                    }
                    "0" => {
                        input.on_ac_power = Some(false);
                        break;
                    }
                    _ => {}
                }
            }
        }
        if let Some(raw) = read_regular_capped(
            std::path::Path::new("/sys/class/thermal/thermal_zone0/temp"),
            64,
        ) {
            input.thermal_temp_milli_c = parse_linux_thermal_milli_c(&raw);
        }
        if let Some((budget, usage)) = probe_linux_drm_vram() {
            input.vram_budget_bytes = Some(budget);
            input.vram_usage_bytes = Some(usage);
        }
        "linux-live-sysfs"
    };

    #[cfg(target_os = "macos")]
    let source = {
        if let Some(batt) =
            run_bounded_command("/usr/bin/pmset", &["-g", "batt"], OS_PROBE_CMD_TIMEOUT_MS)
        {
            input.on_ac_power = parse_macos_pmset_power(&batt);
        }
        if let Some(therm) =
            run_bounded_command("/usr/bin/pmset", &["-g", "therm"], OS_PROBE_CMD_TIMEOUT_MS)
        {
            input.macos_thermal_level = parse_macos_pmset_thermal(&therm);
        }
        if let Some(rm) = run_bounded_command(
            "/usr/bin/defaults",
            &["read", "com.apple.universalaccess", "reduceMotion"],
            OS_PROBE_CMD_TIMEOUT_MS,
        ) {
            input.reduced_motion = parse_macos_bool_default(&rm);
        }
        if let Some(rt) = run_bounded_command(
            "/usr/bin/defaults",
            &["read", "com.apple.universalaccess", "reduceTransparency"],
            OS_PROBE_CMD_TIMEOUT_MS,
        ) {
            input.reduced_transparency = parse_macos_bool_default(&rt);
        }
        let hw_memsize = run_bounded_command(
            "/usr/sbin/sysctl",
            &["-n", "hw.memsize"],
            OS_PROBE_CMD_TIMEOUT_MS,
        )
        .and_then(|s| parse_linux_sysfs_u64(&s));
        if let Some(ioreg) = run_bounded_command(
            "/usr/sbin/ioreg",
            &["-r", "-c", "IOAccelerator", "-d", "1"],
            OS_PROBE_CMD_TIMEOUT_MS,
        ) && let Some((budget, usage)) = parse_macos_ioreg_vram(&ioreg, hw_memsize)
        {
            input.vram_budget_bytes = Some(budget);
            input.vram_usage_bytes = Some(usage);
        }
        "macos-live-cli"
    };

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let source = "os-env-only";

    build_os_fidelity_probe_report(&input, source)
}
