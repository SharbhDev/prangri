//! Emitter for `pn-measured-evidence/1` records (`specs/evidence.md`).
//!
//! This module holds only safe, host-independent code: `/proc` text parsers, the
//! UTC formatter, the gate verdicts, and the JSON record builder. The callers
//! read the files on the device. This module never writes into `.srx/evidence/`.
//!
//! [`record_tag`] gives `Measured` only for a host whose device-tree model is a
//! Raspberry Pi Zero 2 W. Any other host gets `Target`, which the validator rejects.

/// Schema token of the record format.
pub const SCHEMA: &str = "pn-measured-evidence/1";
/// `G14` gate identifier.
pub const G14_GATE: &str = "G14-HW-PI-ZERO";
/// `G13` gate identifier.
pub const G13_GATE: &str = "G13-HW-KMS-SOAK";
/// Device-tree model prefix that the validator requires.
pub const PI_ZERO_2W_MODEL_PREFIX: &str = "Raspberry Pi Zero 2 W";

/// Minimum dormant window in seconds.
pub const MIN_IDLE_SECS: u64 = 60;
/// Maximum idle `VmRSS` in bytes (`32 MiB`).
pub const MAX_IDLE_RSS_BYTES: u64 = 32 * 1024 * 1024;
/// Maximum dormant CPU in milli-percent (`0.5 %`).
pub const MAX_DORMANT_CPU_MILLIPCT: u64 = 500;
/// Required injector rate in hertz.
pub const FLOOD_HZ: u64 = 30;
/// Minimum flood duration in seconds.
pub const MIN_FLOOD_SECS: u64 = 10;
/// Maximum CPU in milli-percent during the flood (`5 %`).
pub const MAX_FLOOD_CPU_MILLIPCT: u64 = 5_000;
/// Minimum flip-complete events for each measured format.
pub const MIN_SOAK_FLIPS: u64 = 1_000;
/// Post-LUT contrast states: `24` themes x `2` `cvd_safe` modes.
pub const POST_LUT_STATES: u64 = 48;
/// Maximum byte length read from any `/proc`, `/sys`, or `/etc` metadata file.
pub const MAX_PROC_FILE_BYTES: usize = 256 * 1024;
/// Maximum `/proc/<pid>/task` directory entries inspected per sample.
pub const MAX_PROC_TASKS: usize = 1_024;
/// Maximum UTF-8 byte length emitted by [`json_text`].
pub const MAX_EVIDENCE_JSON_TEXT_BYTES: usize = 1_024;
const MAX_EVIDENCE_JSON_RAW_SCAN_BYTES: usize = MAX_EVIDENCE_JSON_TEXT_BYTES * 4;

fn truncate_utf8_prefix(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn read_bounded_bytes(path: &std::path::Path, max_bytes: usize) -> Result<Vec<u8>, String> {
    use std::io::Read;

    let file =
        std::fs::File::open(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut buf = Vec::new();
    let limit = (max_bytes as u64).saturating_add(1);
    file.take(limit)
        .read_to_end(&mut buf)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if buf.len() > max_bytes {
        return Err(format!(
            "file exceeds {max_bytes} bytes: {}",
            path.display()
        ));
    }
    Ok(buf)
}

fn read_bounded_string(path: &std::path::Path, max_bytes: usize) -> Result<String, String> {
    let bytes = read_bounded_bytes(path, max_bytes)?;
    String::from_utf8(bytes).map_err(|_| format!("invalid UTF-8 in {}", path.display()))
}

/// Reports whether `c` is a disallowed `PN-ASSURE-03` control, BiDi override, invisible format,
/// interlinear annotation, Variation Selector, or Unicode Tag scalar.
#[must_use]
pub const fn is_unsafe_evidence_char(c: char) -> bool {
    matches!(
        c,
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

fn is_valid_drm_card_path(path: &str) -> bool {
    let Some(digits) = path.strip_prefix("/dev/dri/card") else {
        return false;
    };
    !digits.is_empty() && digits.len() <= 4 && digits.bytes().all(|b| b.is_ascii_digit())
}

/// One external sample of a process, summed over all its threads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProcSample {
    /// `VmRSS` of the process in bytes.
    pub rss_bytes: u64,
    /// `utime + stime` in clock ticks.
    pub cpu_ticks: u64,
    /// Sum of `voluntary_ctxt_switches` over `/proc/<pid>/task/*/status`.
    pub voluntary_ctxt_switches: u64,
}

impl ProcSample {
    /// Builds a sample from `/proc/<pid>/status`, `/proc/<pid>/stat`, and every
    /// `/proc/<pid>/task/<tid>/status` text.
    ///
    /// `/proc/<pid>/stat` already sums CPU over all threads. Voluntary switches
    /// come from the task files, because the process file counts one thread.
    /// A zero `VmRSS`, an empty task list, or a bad field gives `None`.
    #[must_use]
    pub fn from_texts(status: &str, stat: &str, task_statuses: &[String]) -> Option<Self> {
        let (rss_bytes, _) = parse_status(status)?;
        if rss_bytes == 0 || task_statuses.is_empty() {
            return None;
        }
        let mut voluntary_ctxt_switches = 0u64;
        for task in task_statuses {
            let (_, switches) = parse_status(task)?;
            voluntary_ctxt_switches = voluntary_ctxt_switches.checked_add(switches)?;
        }
        Some(Self {
            rss_bytes,
            cpu_ticks: parse_stat_cpu_ticks(stat)?,
            voluntary_ctxt_switches,
        })
    }

    /// Reads one sample of `pid` from `/proc`. Linux only at run time.
    pub fn read(pid: u32) -> Result<Self, String> {
        let base = std::path::PathBuf::from(format!("/proc/{pid}"));
        let status = read_bounded_string(&base.join("status"), MAX_PROC_FILE_BYTES)?;
        let stat = read_bounded_string(&base.join("stat"), MAX_PROC_FILE_BYTES)?;
        let mut tasks = Vec::new();
        let dir = std::fs::read_dir(base.join("task"))
            .map_err(|e| format!("cannot list /proc/{pid}/task: {e}"))?;
        for entry in dir.take(MAX_PROC_TASKS).flatten() {
            // A thread can exit between the listing and the read; skip it.
            if let Ok(text) = read_bounded_string(&entry.path().join("status"), MAX_PROC_FILE_BYTES)
            {
                tasks.push(text);
            }
        }
        Self::from_texts(&status, &stat, &tasks)
            .ok_or_else(|| format!("cannot parse /proc/{pid} sample"))
    }

    /// Returns the CPU ticks since `earlier`. A counter reset gives `0`.
    #[must_use]
    pub const fn cpu_ticks_since(&self, earlier: &Self) -> u64 {
        self.cpu_ticks.saturating_sub(earlier.cpu_ticks)
    }

    /// Returns the voluntary context switches since `earlier`. A reset gives `0`.
    #[must_use]
    pub const fn voluntary_switches_since(&self, earlier: &Self) -> u64 {
        self.voluntary_ctxt_switches
            .saturating_sub(earlier.voluntary_ctxt_switches)
    }
}

fn kib_field(line: &str, key: &str) -> Option<Option<u64>> {
    let rest = line.strip_prefix(key)?;
    let value = rest
        .split_whitespace()
        .next()
        .and_then(|v| v.parse::<u64>().ok());
    Some(value.and_then(|kb| kb.checked_mul(1024)))
}

/// Parses `/proc/<pid>/status` text into `(VmRSS bytes, voluntary_ctxt_switches)`.
///
/// A missing `VmRSS` line gives `0`, because thread status files can omit it.
/// A missing or bad switch count gives `None`.
#[must_use]
pub fn parse_status(text: &str) -> Option<(u64, u64)> {
    let mut rss = Some(0);
    let mut switches = None;
    for line in text.lines() {
        if let Some(value) = kib_field(line, "VmRSS:") {
            rss = value;
        } else if let Some(rest) = line.strip_prefix("voluntary_ctxt_switches:") {
            switches = Some(rest.trim().parse::<u64>().ok()?);
        }
    }
    Some((rss?, switches?))
}

/// Parses `utime + stime` from `/proc/<pid>/stat` text.
///
/// The parser splits after the last `)`, so a `comm` with spaces or `)` is safe.
#[must_use]
pub fn parse_stat_cpu_ticks(text: &str) -> Option<u64> {
    let rest = text.rsplit_once(')')?.1;
    // Fields after `comm`: state(3) ... utime(14) stime(15).
    let mut fields = rest.split_whitespace();
    let utime = fields.nth(11)?.parse::<u64>().ok()?;
    let stime = fields.next()?.parse::<u64>().ok()?;
    utime.checked_add(stime)
}

/// Converts CPU ticks over a window into milli-percent of one core, rounded up.
#[must_use]
pub fn cpu_millipct(ticks: u64, clk_tck: u64, elapsed_ms: u64) -> Option<u64> {
    if clk_tck == 0 || elapsed_ms == 0 {
        return None;
    }
    // ticks / clk_tck seconds of CPU per elapsed_ms / 1000 seconds, x 100 % x 1000.
    let num = u128::from(ticks) * 100_000 * 1_000;
    let den = u128::from(clk_tck) * u128::from(elapsed_ms);
    u64::try_from(num.div_ceil(den)).ok()
}

/// Parses `MemTotal` from `/proc/meminfo` text in bytes.
#[must_use]
pub fn parse_meminfo_total_bytes(text: &str) -> Option<u64> {
    text.lines().find_map(|line| kib_field(line, "MemTotal:"))?
}

/// Parses `PRETTY_NAME` from `/etc/os-release` text.
#[must_use]
pub fn parse_os_release_pretty_name(text: &str) -> Option<String> {
    let raw = text.lines().find_map(|l| l.strip_prefix("PRETTY_NAME="))?;
    let value = raw.trim().trim_matches('"').trim();
    (!value.is_empty()).then(|| value.to_owned())
}

/// Cleans the NUL-terminated device-tree `model` bytes.
#[must_use]
pub fn clean_device_tree_model(raw: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(raw);
    let value = text.trim_matches(|c: char| c == '\0' || c.is_whitespace());
    (!value.is_empty()).then(|| value.to_owned())
}

/// Formats Unix seconds as `YYYY-MM-DDTHH:MM:SSZ`.
#[must_use]
pub fn format_utc(unix_secs: u64) -> String {
    let days = unix_secs / 86_400;
    let secs = unix_secs % 86_400;
    // Civil-from-days (Howard Hinnant), valid for all `u64` day counts used here.
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        secs / 3_600,
        (secs / 60) % 60,
        secs % 60
    )
}

/// Returns `true` for a full 40-digit lowercase hex commit id.
#[must_use]
pub fn is_full_commit_id(raw: &str) -> bool {
    raw.len() == 40 && raw.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Host identity copied into the `hardware` and `os` sections.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostInfo {
    /// Device-tree model.
    pub model: String,
    /// `MemTotal` in bytes.
    pub mem_total_bytes: u64,
    /// `PRETTY_NAME` from `/etc/os-release`.
    pub os_name: String,
    /// Kernel release (`uname -r`).
    pub kernel: String,
}

/// Returns the hardware model from the files that `read` can supply.
///
/// The device-tree model comes first. A host without a device tree (a PC or a
/// cloud machine) gets `DMI: <vendor> <product>`. The `DMI:` prefix keeps
/// [`record_tag`] at `Target` for any DMI string.
#[must_use]
pub fn host_model(read: impl Fn(&str) -> Option<Vec<u8>>) -> Option<String> {
    let text = |path: &str| read(path).and_then(|b| clean_device_tree_model(&b));
    let device_tree = [
        "/proc/device-tree/model",
        "/sys/firmware/devicetree/base/model",
    ]
    .iter()
    .find_map(|p| text(p));
    device_tree.or_else(|| {
        let product = text("/sys/class/dmi/id/product_name")?;
        Some(match text("/sys/class/dmi/id/sys_vendor") {
            Some(vendor) => format!("DMI: {vendor} {product}"),
            None => format!("DMI: {product}"),
        })
    })
}

impl HostInfo {
    /// Reads the host identity from `/proc`, `/sys`, and `/etc/os-release`.
    pub fn read() -> Result<Self, String> {
        let read =
            |path: &str| read_bounded_string(std::path::Path::new(path), MAX_PROC_FILE_BYTES);
        let model =
            host_model(|p| read_bounded_bytes(std::path::Path::new(p), MAX_PROC_FILE_BYTES).ok())
                .ok_or_else(|| "cannot read a device-tree or DMI model".to_owned())?;
        let mem_total_bytes = parse_meminfo_total_bytes(&read("/proc/meminfo")?)
            .ok_or_else(|| "no MemTotal in /proc/meminfo".to_owned())?;
        let os_name = parse_os_release_pretty_name(&read("/etc/os-release")?)
            .ok_or_else(|| "no PRETTY_NAME in /etc/os-release".to_owned())?;
        let kernel = read("/proc/sys/kernel/osrelease")?.trim().to_owned();
        if kernel.is_empty() {
            return Err("empty kernel release".to_owned());
        }
        Ok(Self {
            model,
            mem_total_bytes,
            os_name,
            kernel,
        })
    }
}

/// Returns `Measured` for a Raspberry Pi Zero 2 W host and `Target` for any other host.
#[must_use]
pub fn record_tag(host: &HostInfo) -> &'static str {
    if host.model.starts_with(PI_ZERO_2W_MODEL_PREFIX) {
        "Measured"
    } else {
        "Target"
    }
}

/// `G14-HW-PI-ZERO` results (Section 3 of `specs/evidence.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct G14Results {
    pub idle_secs: u64,
    pub idle_rss_bytes: u64,
    pub dormant_cpu_millipct: u64,
    pub idle_voluntary_ctxt_switches: u64,
    pub flood_hz: u64,
    pub flood_secs: u64,
    pub flood_cpu_millipct: u64,
}

impl G14Results {
    /// Applies the Section 3 limits.
    #[must_use]
    pub const fn passed(&self) -> bool {
        self.idle_secs >= MIN_IDLE_SECS
            && self.idle_rss_bytes >= 1
            && self.idle_rss_bytes <= MAX_IDLE_RSS_BYTES
            && self.idle_rss_bytes.is_multiple_of(1024)
            && self.dormant_cpu_millipct <= MAX_DORMANT_CPU_MILLIPCT
            && self.idle_voluntary_ctxt_switches == 0
            && self.flood_hz == FLOOD_HZ
            && self.flood_secs >= MIN_FLOOD_SECS
            && self.flood_cpu_millipct <= MAX_FLOOD_CPU_MILLIPCT
    }

    /// Formats the `results` object.
    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"passed\":{},\"idle_secs\":{},\"idle_rss_bytes\":{},\"dormant_cpu_millipct\":{},\
             \"idle_voluntary_ctxt_switches\":{},\"flood_source\":\"uinput\",\"flood_hz\":{},\
             \"flood_secs\":{},\"flood_cpu_millipct\":{}}}",
            self.passed(),
            self.idle_secs,
            self.idle_rss_bytes,
            self.dormant_cpu_millipct,
            self.idle_voluntary_ctxt_switches,
            self.flood_hz,
            self.flood_secs,
            self.flood_cpu_millipct
        )
    }
}

/// `G13-HW-KMS-SOAK` results (Section 4 of `specs/evidence.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct G13Results {
    pub kms_device: String,
    pub kms_has_c8: bool,
    pub kms_has_gamma_lut: bool,
    pub c8_flip_complete_events: u64,
    pub c8_missed_vblanks: u64,
    pub c8_busy_write_rejects: u64,
    pub rgb565_flip_complete_events: u64,
    pub rgb565_missed_vblanks: u64,
    pub rgb565_busy_write_rejects: u64,
    pub post_lut_states_checked: u64,
    pub post_lut_passed: bool,
}

impl G13Results {
    /// Returns `true` when the probe reports both `C8` scanout and `GAMMA_LUT`.
    #[must_use]
    pub const fn c8_scanout(&self) -> bool {
        self.kms_has_c8 && self.kms_has_gamma_lut
    }

    /// Applies the Section 4 limits.
    #[must_use]
    pub fn passed(&self) -> bool {
        let c8_ok = if self.c8_scanout() {
            self.c8_flip_complete_events >= MIN_SOAK_FLIPS
        } else {
            self.c8_flip_complete_events == 0
        };
        is_valid_drm_card_path(&self.kms_device)
            && c8_ok
            && self.rgb565_flip_complete_events >= MIN_SOAK_FLIPS
            && self.c8_missed_vblanks == 0
            && self.rgb565_missed_vblanks == 0
            && self.c8_busy_write_rejects == 0
            && self.rgb565_busy_write_rejects == 0
            && self.post_lut_states_checked == POST_LUT_STATES
            && self.post_lut_passed
    }

    /// Formats the `results` object.
    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"passed\":{},\"kms_device\":\"{}\",\"kms_has_c8\":{},\"kms_has_gamma_lut\":{},\
             \"c8_flip_complete_events\":{},\"c8_missed_vblanks\":{},\"c8_busy_write_rejects\":{},\
             \"rgb565_flip_complete_events\":{},\"rgb565_missed_vblanks\":{},\
             \"rgb565_busy_write_rejects\":{},\"post_lut_states_checked\":{},\"post_lut_passed\":{}}}",
            self.passed(),
            json_text(&self.kms_device),
            self.kms_has_c8,
            self.kms_has_gamma_lut,
            self.c8_flip_complete_events,
            self.c8_missed_vblanks,
            self.c8_busy_write_rejects,
            self.rgb565_flip_complete_events,
            self.rgb565_missed_vblanks,
            self.rgb565_busy_write_rejects,
            self.post_lut_states_checked,
            self.post_lut_passed
        )
    }
}

/// Escapes `"` and `\`, drops `PN-ASSURE-03` unsafe characters, bounds raw scan and output
/// to [`MAX_EVIDENCE_JSON_TEXT_BYTES`] without splitting escape sequences or UTF-8 chars.
#[must_use]
pub fn json_text(raw: &str) -> String {
    let bounded = truncate_utf8_prefix(raw, MAX_EVIDENCE_JSON_RAW_SCAN_BYTES);
    let mut out = String::with_capacity(bounded.len().min(MAX_EVIDENCE_JSON_TEXT_BYTES));
    for ch in bounded.chars() {
        if is_unsafe_evidence_char(ch) {
            continue;
        }
        let (piece_len, escaped) = match ch {
            '"' => (2usize, Some("\\\"")),
            '\\' => (2usize, Some("\\\\")),
            c => (c.len_utf8(), None),
        };
        if out.len().saturating_add(piece_len) > MAX_EVIDENCE_JSON_TEXT_BYTES {
            break;
        }
        if let Some(s) = escaped {
            out.push_str(s);
        } else {
            out.push(ch);
        }
    }
    out
}

/// Builds one `pn-measured-evidence/1` record line.
///
/// `results_json` must be a JSON object, such as [`G14Results::to_json`].
#[must_use]
pub fn evidence_record(
    gate_id: &str,
    captured_unix: u64,
    host: &HostInfo,
    commit: &str,
    command: &str,
    results_json: &str,
) -> String {
    format!(
        "{{\"schema\":\"{SCHEMA}\",\"gate_id\":\"{}\",\"tag\":\"{}\",\"captured_utc\":\"{}\",\
         \"hardware\":{{\"model\":\"{}\",\"mem_total_bytes\":{}}},\
         \"os\":{{\"name\":\"{}\",\"kernel\":\"{}\"}},\
         \"commit\":\"{}\",\"command\":\"{}\",\"results\":{results_json}}}",
        json_text(gate_id),
        record_tag(host),
        format_utc(captured_unix),
        json_text(&host.model),
        host.mem_total_bytes,
        json_text(&host.os_name),
        json_text(&host.kernel),
        json_text(commit),
        json_text(command),
    )
}

/// Returns the current Unix time in seconds.
#[must_use]
pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Returns the 256 scanout colors that theme `id` produces in `format`.
///
/// `C8` keeps the 8-bit palette, because the LUT holds each channel as `c * 257`.
/// `RGB565` quantizes each color to the 5-6-5 framebuffer depth.
#[must_use]
pub fn software_lut(id: pn_sbc::SbcThemeId, format: pn_sbc::SbcFormat) -> Vec<[u8; 3]> {
    let palette = pn_sbc::build_theme_palette(id);
    (0..=u8::MAX)
        .map(|slot| {
            let argb = palette.get(slot).unwrap_or(0);
            let (r, g, b) = if format == pn_sbc::SbcFormat::Rgb565 {
                pn_sbc::quantize_rgb565_rgb(argb)
            } else {
                pn_sbc::argb_to_rgb(argb)
            };
            [r, g, b]
        })
        .collect()
}

/// Audits `24` themes x `2` `cvd_safe` states on the colors after the scanout LUT.
///
/// `lut_for` returns the 8-bit colors of each LUT slot for one theme, for example
/// read back from the CRTC `GAMMA_LUT` blob. Each state checks primary text on the
/// canvas and the four safety badges: `4.5:1`, or `7:1` for high-contrast themes.
/// A missing slot fails the state. A `lut_for` error stops the audit.
pub fn post_lut_audit(
    mut lut_for: impl FnMut(pn_sbc::SbcThemeId) -> Result<Vec<[u8; 3]>, String>,
) -> Result<(u64, bool), String> {
    use pn_sbc::{ALL_THEMES, BG_CANVAS_SLOT, RiskTier, SLOT_FG_PRIMARY, contrast_ratio};
    let tiers = [
        RiskTier::Low,
        RiskTier::Medium,
        RiskTier::High,
        RiskTier::Blocked,
    ];
    let mut states = 0u64;
    let mut passed = true;
    for id in ALL_THEMES {
        let lut = lut_for(id)?;
        let min = if id.is_high_contrast() { 7.0 } else { 4.5 };
        let ratio = |fg: u8, bg: u8| -> Option<f64> {
            let (f, b) = (lut.get(usize::from(fg))?, lut.get(usize::from(bg))?);
            Some(contrast_ratio((f[0], f[1], f[2]), (b[0], b[1], b[2])))
        };
        for cvd_safe in [false, true] {
            states += 1;
            let text_ok = ratio(SLOT_FG_PRIMARY, BG_CANVAS_SLOT).is_some_and(|r| r >= min);
            let badges_ok = tiers.iter().all(|tier| {
                let badge = pn_sbc::sbc_safety_badge(*tier as u32, cvd_safe);
                ratio(badge.fg_lut_idx, badge.bg_lut_idx).is_some_and(|r| r >= min)
            });
            passed &= text_ok && badges_ok;
        }
    }
    Ok((states, passed))
}
