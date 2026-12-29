//! Zero-dependency Wave 4 live OS fidelity probes feeding `pn-core::morph` and Wave 3 `.sn`.
//!
//! All helpers avoid `unsafe`, `unwrap`, `expect`, and floating-point arithmetic.
//! Missing, unreadable, or unverified OS sensors always fail closed to
//! [`OsProbeHealth::Unsupported`] so callers cap fidelity at `<= Balanced (F3)`.

use crate::wave3::{SrxFidelitySnapshotPod, SrxVramHeadroomPod};

/// Maximum byte count read from any OS sysfs/procfs file or bounded probe command.
pub const MAX_PROBE_READ_BYTES: usize = 16_384;

/// Maximum total stdout bytes drained from a bounded probe command before stopping.
#[cfg(target_os = "macos")]
const MAX_PROBE_DRAIN_BYTES: usize = 262_144;

/// Critical VRAM headroom threshold (`< 512 MiB` free) matching `pn-core::morph`.
pub const CRITICAL_VRAM_FREE_BYTES: u64 = 512 * 1024 * 1024;

/// Elevated VRAM headroom threshold (`< 1,024 MiB` free) matching `pn-core::morph`.
pub const ELEVATED_VRAM_FREE_BYTES: u64 = 1_024 * 1024 * 1024;

/// Critical VRAM utilization ratio (`>= 90% = 9_000 bps`) matching `pn-core::morph`.
pub const CRITICAL_VRAM_USAGE_BPS: u16 = 9_000;

/// Elevated VRAM utilization ratio (`>= 80% = 8_000 bps`) matching `pn-core::morph`.
pub const ELEVATED_VRAM_USAGE_BPS: u16 = 8_000;

/// Classifies VRAM headroom into `0 = None`, `1 = Elevated`, or `2 = Critical`.
///
/// Missing budget (`None` or `0`) or missing usage (`None`) returns `0`.
#[must_use]
pub const fn classify_vram_pressure_u8(budget_bytes: Option<u64>, usage_bytes: Option<u64>) -> u8 {
    let budget = match budget_bytes {
        Some(b) if b > 0 => b,
        _ => return 0,
    };
    let usage = match usage_bytes {
        Some(u) => u,
        None => return 0,
    };
    let free = budget.saturating_sub(usage);
    let clamped_usage = if usage < budget { usage } else { budget };
    let used_bps = ((clamped_usage as u128 * 10_000) / (budget as u128)) as u16;
    if free < CRITICAL_VRAM_FREE_BYTES || used_bps >= CRITICAL_VRAM_USAGE_BPS {
        2
    } else if free < ELEVATED_VRAM_FREE_BYTES || used_bps >= ELEVATED_VRAM_USAGE_BPS {
        1
    } else {
        0
    }
}

/// Maximum wall-clock timeout in milliseconds for a single bounded macOS probe command.
pub const OS_PROBE_CMD_TIMEOUT_MS: u64 = 150;

/// Linux PSI `some avg10` threshold in basis points (`25.00%`) triggering memory pressure.
pub const CRITICAL_PSI_SOME_AVG10_BPS: u16 = 2_500;

/// Default fallback refresh rate in millihertz (`60 Hz`) when display probing is unavailable.
pub const DEFAULT_REFRESH_MHZ: u32 = 60_000;

/// Minimum accepted display refresh rate in hertz.
pub const MIN_REFRESH_HZ: u32 = 1;

/// Maximum accepted display refresh rate in hertz.
pub const MAX_REFRESH_HZ: u32 = 1_000;

const SOFTWARE_OR_VDD_ADAPTER_PATTERNS: &[&str] = &[
    "llvmpipe",
    "lavapipe",
    "lvp",
    "softpipe",
    "swiftshader",
    "microsoft basic render",
    "warp",
    "parsec virtual",
    "iddsampledriver",
];

/// Health status reported for one OS probe signal.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OsProbeHealth {
    /// Signal came from a live OS API, sysfs/procfs file, or environment marker.
    Live = 0,
    /// Signal came from a partial or degraded source.
    Degraded = 1,
    /// Signal could not be probed safely; callers must fail closed.
    Unsupported = 2,
}

impl OsProbeHealth {
    /// Returns the canonical lowercase string label used in JSON reports.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Degraded => "degraded",
            Self::Unsupported => "unsupported",
        }
    }
}

/// Seven-signal probe health vector aligned with `pn_core::morph::FidelityProbeHealthMap`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OsProbeHealthMap {
    pub display: OsProbeHealth,
    pub gpu: OsProbeHealth,
    pub memory: OsProbeHealth,
    pub power: OsProbeHealth,
    pub thermal: OsProbeHealth,
    pub remote: OsProbeHealth,
    pub accessibility: OsProbeHealth,
}

impl OsProbeHealthMap {
    /// Returns a health map where all seven signals are [`OsProbeHealth::Live`].
    #[must_use]
    pub const fn all_live() -> Self {
        Self {
            display: OsProbeHealth::Live,
            gpu: OsProbeHealth::Live,
            memory: OsProbeHealth::Live,
            power: OsProbeHealth::Live,
            thermal: OsProbeHealth::Live,
            remote: OsProbeHealth::Live,
            accessibility: OsProbeHealth::Live,
        }
    }

    /// Returns a fail-closed health map where all seven signals are [`OsProbeHealth::Unsupported`].
    #[must_use]
    pub const fn all_unsupported() -> Self {
        Self {
            display: OsProbeHealth::Unsupported,
            gpu: OsProbeHealth::Unsupported,
            memory: OsProbeHealth::Unsupported,
            power: OsProbeHealth::Unsupported,
            thermal: OsProbeHealth::Unsupported,
            remote: OsProbeHealth::Unsupported,
            accessibility: OsProbeHealth::Unsupported,
        }
    }

    /// Returns `true` only when every one of the seven signals is [`OsProbeHealth::Live`].
    #[must_use]
    pub const fn is_all_live(&self) -> bool {
        matches!(self.display, OsProbeHealth::Live)
            && matches!(self.gpu, OsProbeHealth::Live)
            && matches!(self.memory, OsProbeHealth::Live)
            && matches!(self.power, OsProbeHealth::Live)
            && matches!(self.thermal, OsProbeHealth::Live)
            && matches!(self.remote, OsProbeHealth::Live)
            && matches!(self.accessibility, OsProbeHealth::Live)
    }
}

/// Injectable pure-data OS probe inputs consumed by [`build_os_fidelity_probe_report`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OsFidelityProbeInput<'a> {
    pub ssh_connection: bool,
    pub ssh_tty: bool,
    pub term_dumb: bool,
    pub no_color: bool,
    pub rdp_session: bool,
    pub vnc_session: bool,
    pub headless_display: bool,
    pub force_flat_env: bool,
    pub gpu_adapter_name: Option<&'a str>,
    pub gpu_is_discrete: Option<bool>,
    pub refresh_hz: Option<u32>,
    pub on_ac_power: Option<bool>,
    pub low_power_mode: Option<bool>,
    pub thermal_temp_milli_c: Option<i64>,
    pub macos_thermal_level: Option<u8>,
    pub psi_some_avg10_bps: Option<u16>,
    pub vram_budget_bytes: Option<u64>,
    pub vram_usage_bytes: Option<u64>,
    pub reduced_motion: Option<bool>,
    pub reduced_transparency: Option<bool>,
    pub high_contrast: Option<bool>,
    pub true_black_oled: Option<bool>,
    pub backdrop_mode: u8,
    pub theme_index: u8,
}

/// Complete C11-mirror probe snapshot and seven-signal health report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OsFidelityProbeReport {
    pub source: &'static str,
    pub snapshot: SrxFidelitySnapshotPod,
    pub health: OsProbeHealthMap,
    pub vram: SrxVramHeadroomPod,
    pub vram_health: OsProbeHealth,
    pub vram_pressure_level: u8,
}

const fn is_invisible_or_bidi(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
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

fn push_json_escaped(out: &mut String, raw: &str) {
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let code = c as u32;
                let _ = core::fmt::Write::write_fmt(out, format_args!("\\u{code:04x}"));
            }
            c if is_invisible_or_bidi(c) => {}
            c => out.push(c),
        }
    }
}

impl OsFidelityProbeReport {
    /// Serializes this probe report into deterministic escaped JSON.
    #[must_use]
    pub fn to_json(&self) -> String {
        let s = self.snapshot;
        let h = self.health;
        let mut out = String::with_capacity(384);
        out.push_str("{\"source\":\"");
        push_json_escaped(&mut out, self.source);
        out.push_str("\",");
        let _ = core::fmt::Write::write_fmt(
            &mut out,
            format_args!(
                "\"min_tier\":{},\"max_tier\":{},\"refresh_mhz\":{},\"adapter_kind\":{},\"power_source\":{},\"thermal_level\":{},\"remote_kind\":{},\"probe_ok\":{},\"backdrop_mode\":{},\"theme_index\":{},\"reduced_motion\":{},\"reduced_transparency\":{},\"high_contrast\":{},\"true_black_oled\":{},\"memory_pressure\":{},\"software_fallback\":{},\"vram_budget_bytes\":{},\"vram_usage_bytes\":{},\"vram_pressure_level\":{},\"vram_health\":\"{}\",\"health\":{{\"display\":\"{}\",\"gpu\":\"{}\",\"memory\":\"{}\",\"power\":\"{}\",\"thermal\":\"{}\",\"remote\":\"{}\",\"accessibility\":\"{}\"}}}}",
                s.min_tier,
                s.max_tier,
                s.refresh_mhz,
                s.adapter_kind,
                s.power_source,
                s.thermal_level,
                s.remote_kind,
                s.probe_ok,
                s.backdrop_mode,
                s.theme_index,
                s.reduced_motion,
                s.reduced_transparency,
                s.high_contrast,
                s.true_black_oled,
                s.memory_pressure,
                s.software_fallback,
                self.vram.budget_bytes,
                self.vram.usage_bytes,
                self.vram_pressure_level,
                self.vram_health.as_str(),
                h.display.as_str(),
                h.gpu.as_str(),
                h.memory.as_str(),
                h.power.as_str(),
                h.thermal.as_str(),
                h.remote.as_str(),
                h.accessibility.as_str(),
            ),
        );
        out
    }
}

/// Returns `true` if `name` matches a known software rasterizer or virtual display driver.
#[must_use]
pub fn is_software_or_vdd_adapter(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    SOFTWARE_OR_VDD_ADAPTER_PATTERNS
        .iter()
        .any(|pat| lower.contains(pat))
}

fn cap_probe_str(raw: &str) -> &str {
    if raw.len() <= MAX_PROBE_READ_BYTES {
        return raw;
    }
    let mut end = MAX_PROBE_READ_BYTES;
    while end > 0 && !raw.is_char_boundary(end) {
        end -= 1;
    }
    &raw[..end]
}

/// Parses Linux `/proc/pressure/memory` `some avg10=XX.YY` into integer basis points (`0..=10_000`).
#[must_use]
pub fn parse_linux_psi_some_avg10_bps(contents: &str) -> Option<u16> {
    let capped = cap_probe_str(contents);
    let some_line = capped
        .lines()
        .find(|line| line.trim_start().starts_with("some "))?;
    let token = some_line
        .split_whitespace()
        .skip(1)
        .find_map(|tok| tok.strip_prefix("avg10="))?;
    let (whole_str, frac_str) = match token.split_once('.') {
        Some((w, f)) => {
            if f.is_empty() {
                return None;
            }
            (w, f)
        }
        None => (token, ""),
    };
    if whole_str.is_empty() || !whole_str.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if !frac_str.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let whole: u32 = whole_str.parse().ok()?;
    let mut frac_bytes = frac_str.bytes();
    let d1 = match frac_bytes.next() {
        Some(b) => u32::from(b - b'0'),
        None => 0,
    };
    let d2 = match frac_bytes.next() {
        Some(b) => u32::from(b - b'0'),
        None => 0,
    };
    let bps = whole
        .saturating_mul(100)
        .saturating_add(d1.saturating_mul(10))
        .saturating_add(d2)
        .min(10_000);
    Some(bps as u16)
}

/// Parses Linux `/sys/class/thermal/thermal_zone*/temp` millidegrees Celsius (`-50_000..=200_000`).
#[must_use]
pub fn parse_linux_thermal_milli_c(contents: &str) -> Option<i64> {
    let trimmed = cap_probe_str(contents).trim();
    if trimmed.is_empty() {
        return None;
    }
    let value: i64 = trimmed.parse().ok()?;
    if (-50_000..=200_000).contains(&value) {
        Some(value)
    } else {
        None
    }
}

/// Parses Linux `/sys/class/drm/*/modes` and returns the highest refresh rate in `1..=1_000 Hz`.
#[must_use]
pub fn parse_linux_drm_mode_hz(contents: &str) -> Option<u32> {
    let capped = cap_probe_str(contents);
    let mut best: Option<u32> = None;
    for raw_line in capped.lines() {
        let line = raw_line.trim();
        let hz_str = if let Some((_, tail)) = line.rsplit_once('@') {
            tail
        } else if let Some((head, tail)) = line.rsplit_once('p') {
            if head.contains('x') && !tail.is_empty() {
                tail
            } else {
                continue;
            }
        } else {
            continue;
        };
        let digits: &str = hz_str
            .split(|c: char| !c.is_ascii_digit())
            .next()
            .unwrap_or("");
        if digits.is_empty() {
            continue;
        }
        let Ok(hz) = digits.parse::<u32>() else {
            continue;
        };
        if (MIN_REFRESH_HZ..=MAX_REFRESH_HZ).contains(&hz) {
            best = Some(best.map_or(hz, |cur| cur.max(hz)));
        }
    }
    best
}

/// Parses macOS `pmset -g batt` output into `Some(true)` for AC power and `Some(false)` for battery.
#[must_use]
pub fn parse_macos_pmset_power(output: &str) -> Option<bool> {
    let capped = cap_probe_str(output);
    let has_ac = capped.contains("AC Power");
    let has_batt = capped.contains("Battery Power");
    match (has_ac, has_batt) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

/// Parses macOS `pmset -g therm` `CPU_Speed_Limit = <N>` into `0=Nominal..=3=Critical`.
#[must_use]
pub fn parse_macos_pmset_thermal(output: &str) -> Option<u8> {
    let capped = cap_probe_str(output);
    for line in capped.lines() {
        if let Some(pos) = line.find("CPU_Speed_Limit") {
            let after = &line[pos + "CPU_Speed_Limit".len()..];
            let (_, val_part) = after.split_once('=')?;
            let digits = val_part
                .trim()
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .unwrap_or("");
            if digits.is_empty() {
                return None;
            }
            let limit: u32 = digits.parse().ok()?;
            if limit > 100 {
                return None;
            }
            return Some(match limit {
                95..=100 => 0,
                75..=94 => 1,
                50..=74 => 2,
                _ => 3,
            });
        }
    }
    None
}

/// Parses a macOS `defaults read` boolean response into `Option<bool>`.
#[must_use]
pub fn parse_macos_bool_default(output: &str) -> Option<bool> {
    match cap_probe_str(output).trim() {
        "1" | "true" | "YES" | "yes" => Some(true),
        "0" | "false" | "NO" | "no" => Some(false),
        _ => None,
    }
}

/// Converts injectable OS signals into a fail-closed [`OsFidelityProbeReport`] matching Wave 3 ABI.
#[must_use]
pub fn build_os_fidelity_probe_report(
    input: &OsFidelityProbeInput<'_>,
    source: &'static str,
) -> OsFidelityProbeReport {
    let mut health = OsProbeHealthMap::all_unsupported();
    let mut min_tier: u8 = 2;
    let mut max_tier: u8 = 5;
    let mut software_fallback: u8 = 0;

    let remote_kind: u8 = if input.ssh_connection || input.ssh_tty || input.term_dumb {
        min_tier = 0;
        max_tier = 0;
        3
    } else if input.rdp_session {
        min_tier = 2;
        max_tier = 2;
        1
    } else if input.vnc_session {
        min_tier = 2;
        max_tier = 2;
        2
    } else if input.headless_display {
        min_tier = 2;
        max_tier = 2;
        4
    } else {
        0
    };
    health.remote = OsProbeHealth::Live;

    let adapter_kind: u8 = if input.force_flat_env
        || input
            .gpu_adapter_name
            .is_some_and(is_software_or_vdd_adapter)
    {
        software_fallback = 1;
        health.gpu = OsProbeHealth::Live;
        if max_tier > 0 {
            min_tier = 1;
            max_tier = 2;
        }
        2
    } else if input.headless_display {
        health.gpu = OsProbeHealth::Live;
        3
    } else if input.gpu_adapter_name.is_some() || input.gpu_is_discrete.is_some() {
        health.gpu = OsProbeHealth::Live;
        if remote_kind == 0 {
            min_tier = 2;
            max_tier = 5;
        }
        if input.gpu_is_discrete == Some(true) {
            0
        } else {
            1
        }
    } else {
        health.gpu = OsProbeHealth::Unsupported;
        1
    };

    let refresh_mhz = match input.refresh_hz {
        Some(hz) if (MIN_REFRESH_HZ..=MAX_REFRESH_HZ).contains(&hz) => {
            health.display = OsProbeHealth::Live;
            hz.saturating_mul(1_000)
        }
        _ => {
            health.display = OsProbeHealth::Unsupported;
            DEFAULT_REFRESH_MHZ
        }
    };

    let power_source: u8 = if input.low_power_mode == Some(true) {
        health.power = OsProbeHealth::Live;
        2
    } else {
        match input.on_ac_power {
            Some(true) => {
                health.power = OsProbeHealth::Live;
                0
            }
            Some(false) => {
                health.power = OsProbeHealth::Live;
                1
            }
            None => {
                health.power = OsProbeHealth::Unsupported;
                3
            }
        }
    };

    let thermal_level: u8 = if let Some(level) = input.macos_thermal_level {
        health.thermal = OsProbeHealth::Live;
        level.min(3)
    } else if let Some(milli_c) = input.thermal_temp_milli_c {
        health.thermal = OsProbeHealth::Live;
        if milli_c < 70_000 {
            0
        } else if milli_c < 85_000 {
            1
        } else if milli_c < 95_000 {
            2
        } else {
            3
        }
    } else {
        health.thermal = OsProbeHealth::Unsupported;
        0
    };

    let memory_pressure: u8 = if let Some(bps) = input.psi_some_avg10_bps {
        health.memory = OsProbeHealth::Live;
        u8::from(bps >= CRITICAL_PSI_SOME_AVG10_BPS)
    } else {
        health.memory = OsProbeHealth::Unsupported;
        0
    };

    let has_a11y = input.reduced_motion.is_some()
        || input.reduced_transparency.is_some()
        || input.high_contrast.is_some();
    health.accessibility = if has_a11y {
        OsProbeHealth::Live
    } else {
        OsProbeHealth::Unsupported
    };

    let probe_ok = u8::from(health.is_all_live());
    let has_vram_budget = input.vram_budget_bytes.is_some_and(|b| b > 0);
    let has_vram_usage = input.vram_usage_bytes.is_some();
    let vram = SrxVramHeadroomPod {
        has_budget: u8::from(has_vram_budget),
        has_usage: u8::from(has_vram_usage),
        budget_bytes: input.vram_budget_bytes.unwrap_or(0),
        usage_bytes: input.vram_usage_bytes.unwrap_or(0),
    };
    let vram_health = if has_vram_budget && has_vram_usage {
        OsProbeHealth::Live
    } else {
        OsProbeHealth::Unsupported
    };
    let vram_pressure_level =
        classify_vram_pressure_u8(input.vram_budget_bytes, input.vram_usage_bytes);
    OsFidelityProbeReport {
        source,
        snapshot: SrxFidelitySnapshotPod {
            min_tier,
            max_tier,
            refresh_mhz,
            adapter_kind,
            power_source,
            thermal_level,
            remote_kind,
            probe_ok,
            backdrop_mode: input.backdrop_mode.min(3),
            theme_index: input.theme_index,
            reduced_motion: u8::from(input.reduced_motion.unwrap_or(false)),
            reduced_transparency: u8::from(input.reduced_transparency.unwrap_or(false)),
            high_contrast: u8::from(input.high_contrast.unwrap_or(false)),
            true_black_oled: u8::from(input.true_black_oled.unwrap_or(false)),
            memory_pressure,
            software_fallback,
        },
        health,
        vram,
        vram_health,
        vram_pressure_level,
    }
}

#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0x20000;
#[cfg(target_os = "linux")]
const UNIX_O_NONBLOCK: i32 = 0x800;

#[cfg(target_os = "linux")]
fn read_regular_capped(path: &std::path::Path, cap: usize) -> Option<String> {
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
const MAX_SYSFS_DIR_ENTRIES: usize = 256;

#[cfg(target_os = "linux")]
fn probe_linux_drm_refresh_hz() -> Option<u32> {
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

fn parse_u64_after_quoted_key(line: &str, key: &str) -> Option<u64> {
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
fn probe_linux_drm_vram() -> Option<(u64, u64)> {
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
fn decode_utf8_prefix(mut buf: Vec<u8>) -> Option<String> {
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
fn run_bounded_command(bin: &str, args: &[&str], timeout_ms: u64) -> Option<String> {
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

fn env_nonempty(key: &str) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn psi_parser_requires_exact_avg10_token_and_fractional_digits() {
        assert_eq!(
            parse_linux_psi_some_avg10_bps("some fakeavg10=99.00\n"),
            None
        );
        assert_eq!(
            parse_linux_psi_some_avg10_bps("some fakeavg10=99.00 avg10=12.50\n"),
            Some(1_250)
        );
        assert_eq!(parse_linux_psi_some_avg10_bps("some avg10=12.\n"), None);
        assert_eq!(
            parse_linux_psi_some_avg10_bps("some avg10=12.34\n"),
            Some(1_234)
        );

        let mut huge = " ".repeat(MAX_PROBE_READ_BYTES);
        huge.push_str("some avg10=50.00\n");
        assert_eq!(parse_linux_psi_some_avg10_bps(&huge), None);
    }

    #[test]
    fn macos_pmset_parsers_reject_ambiguous_power_and_out_of_range_thermal() {
        assert_eq!(parse_macos_pmset_power("AC Power and Battery Power"), None);
        assert_eq!(
            parse_macos_pmset_power("Now drawing from 'AC Power'"),
            Some(true)
        );
        assert_eq!(
            parse_macos_pmset_power("Now drawing from 'Battery Power'"),
            Some(false)
        );
        assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 101"), None);
        assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 999"), None);
        assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 100"), Some(0));
        assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 0"), Some(3));
    }

    #[test]
    fn linux_sysfs_and_macos_ioreg_vram_parsers_handle_discrete_and_unified() {
        assert_eq!(parse_linux_sysfs_u64("12884901888\n"), Some(12_884_901_888));
        assert_eq!(parse_linux_sysfs_u64(""), None);
        assert_eq!(parse_linux_sysfs_u64("-1"), None);
        assert_eq!(parse_linux_sysfs_u64("123abc"), None);

        // Discrete GPU sample
        let discrete = r#"  |   "PerformanceStatistics" = {"vramFreeBytes"=4294967296,"vramUsedBytes"=12884901888}"#;
        assert_eq!(
            parse_macos_ioreg_vram(discrete, None),
            Some((17_179_869_184, 12_884_901_888))
        );

        // Apple Silicon unified sample must ignore "In use system memory (driver)"=0
        let unified = r#"  |   "PerformanceStatistics" = {"In use system memory (driver)"=0,"Alloc system memory"=8935047168,"In use system memory"=6200344576}"#;
        assert_eq!(
            parse_macos_ioreg_vram(unified, Some(38_654_705_664)),
            Some((28_991_029_248, 6_200_344_576))
        );
        assert_eq!(parse_macos_ioreg_vram(unified, None), None);
        assert_eq!(parse_macos_ioreg_vram("unrelated line", Some(16_000)), None);

        let gib = 1_024 * 1_024 * 1_024u64;
        let elev = build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                vram_budget_bytes: Some(10 * gib),
                vram_usage_bytes: Some(8 * gib),
                ..OsFidelityProbeInput::default()
            },
            "vram-elevated",
        );
        assert_eq!(elev.vram_health, OsProbeHealth::Live);
        assert_eq!(elev.vram_pressure_level, 1);
        assert_eq!(elev.vram.has_budget, 1);
        assert_eq!(elev.vram.has_usage, 1);
        assert!(elev.to_json().contains("\"vram_pressure_level\":1"));
        assert!(elev.to_json().contains("\"vram_health\":\"live\""));

        let crit = build_os_fidelity_probe_report(
            &OsFidelityProbeInput {
                vram_budget_bytes: Some(10 * gib),
                vram_usage_bytes: Some(9 * gib),
                ..OsFidelityProbeInput::default()
            },
            "vram-critical",
        );
        assert_eq!(crit.vram_health, OsProbeHealth::Live);
        assert_eq!(crit.vram_pressure_level, 2);
        assert!(crit.to_json().contains("\"vram_pressure_level\":2"));

        let missing = build_os_fidelity_probe_report(&OsFidelityProbeInput::default(), "vram-none");
        assert_eq!(missing.vram_health, OsProbeHealth::Unsupported);
        assert_eq!(missing.vram_pressure_level, 0);
        assert_eq!(missing.vram.has_budget, 0);
        assert_eq!(missing.vram.has_usage, 0);
    }

    #[test]
    fn push_json_escaped_escapes_controls_and_strips_bidi_invisibles() {
        let mut out = String::new();
        push_json_escaped(
            &mut out,
            "ok\0\x1b\x7f\u{009b}\u{202E}\u{200B}\u{0600}\u{1BCA0}\u{E0041}end",
        );
        assert_eq!(out, "ok\\u0000\\u001b\\u007f\\u009bend");
    }
}
