//! Zero-dependency Wave 4 live OS fidelity probes feeding `pn-core::morph` and Wave 3 `.sn`.
//!
//! All helpers avoid `unsafe`, `unwrap`, `expect`, and floating-point arithmetic.
//! Missing, unreadable, or unverified OS sensors always fail closed to
//! [`OsProbeHealth::Unsupported`] so callers cap fidelity at `<= Balanced (F3)`.

use crate::wave3::{SrxFidelitySnapshotPod, SrxVramHeadroomPod};

mod live;

pub use live::{parse_linux_sysfs_u64, parse_macos_ioreg_vram, probe_live_os_fidelity};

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

#[cfg(test)]
mod tests;
