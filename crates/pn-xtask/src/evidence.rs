//! `Measured` evidence records for the hardware gates (`specs/evidence.md`).
//!
//! A hardware gate moves to `live_gates` only with a record that passes every check here.
//! The checks reject missing, incomplete, inconsistent, and placeholder records. They cannot
//! prove that a device produced the values. The signed commit and its review do that.

mod json;
mod ledger;

use crate::read_regular_utf8_capped;
use json::{Object, Value};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// Tracked directory that holds one `<GATE-ID>.json` record for each measured gate.
pub const EVIDENCE_DIR: &str = ".srx/evidence";
/// Schema token of the record format.
pub const SCHEMA: &str = "pn-measured-evidence/1";

const MAX_RECORD_BYTES: u64 = 64 * 1024;
const MAX_LEDGER_BYTES: u64 = 4 * 1024 * 1024;
const CLOCK_SKEW_SECS: u64 = 86_400;
const MIB: u64 = 1024 * 1024;
const MIN_FRAMES: u64 = 1_000;
/// `24` themes x `2` `cvd_safe` modes.
const CONTRAST_STATES: u64 = 48;
/// Substrings that mark a template, a test value, or a run that did not use real hardware.
const PLACEHOLDERS: &[&str] = &[
    "<",
    "tbd",
    "todo",
    "placeholder",
    "example",
    "synthetic",
    "fixture",
    "fake",
    "dummy",
    "mock",
    "simulat",
    "emulat",
    "qemu",
    "virtual",
    "headless",
];

struct HardwareGate {
    id: &'static str,
    deferred_id: &'static str,
    /// The command must contain every part of one group, so a headless bench cannot stand in.
    commands: &'static [&'static [&'static str]],
    results: fn(&mut Section<'_, '_>),
}

const HARDWARE_GATES: &[HardwareGate] = &[
    HardwareGate {
        id: "G14-HW-PI-ZERO",
        deferred_id: "PN-DEF-001",
        commands: &[&["srx-sbc-kms"]],
        results: check_g14,
    },
    HardwareGate {
        id: "G13-HW-KMS-SOAK",
        deferred_id: "PN-DEF-002",
        commands: &[&["srx-sbc-kms"], &["pn-sbc-g13-soak", "--require-kms"]],
        results: check_g13,
    },
];

/// One JSON object of a record, with the errors found in it.
struct Section<'r, 'e> {
    name: &'static str,
    object: &'r Object,
    errors: &'e mut Vec<String>,
}

impl<'r> Section<'r, '_> {
    fn fail(&mut self, key: &str, why: &str) {
        self.errors.push(format!("{}{key}: {why}", self.name));
    }

    fn only(&mut self, keys: &[&str]) {
        let object = self.object;
        for key in object.keys().filter(|k| !keys.contains(&k.as_str())) {
            self.fail(key, "unknown field");
        }
    }

    fn string(&mut self, key: &str) -> Option<&'r str> {
        match self.object.get(key) {
            Some(Value::Str(s)) if !s.trim().is_empty() => Some(s),
            _ => {
                self.fail(key, "required non-empty string");
                None
            }
        }
    }

    fn int(&mut self, key: &str) -> Option<u64> {
        match self.object.get(key) {
            Some(Value::Int(n)) => Some(*n),
            _ => {
                self.fail(key, "required non-negative integer");
                None
            }
        }
    }

    fn boolean(&mut self, key: &str) -> Option<bool> {
        match self.object.get(key) {
            Some(Value::Bool(b)) => Some(*b),
            _ => {
                self.fail(key, "required boolean");
                None
            }
        }
    }

    fn require_int(&mut self, key: &str, rule: &str, ok: impl Fn(u64) -> bool) {
        if let Some(n) = self.int(key)
            && !ok(n)
        {
            self.fail(key, &format!("{n} fails the rule '{rule}'"));
        }
    }

    fn require_true(&mut self, key: &str) {
        if self.boolean(key) == Some(false) {
            self.fail(key, "must be true");
        }
    }

    fn require_text(&mut self, key: &str, rule: &str, ok: impl Fn(&str) -> bool) {
        if let Some(s) = self.string(key)
            && !ok(s)
        {
            self.fail(key, rule);
        }
    }

    /// Rejects an optional probe field that contradicts the envelope or the gate.
    fn optional_equals(&mut self, key: &str, want: &Value) {
        if self.object.get(key).is_some_and(|got| got != want) {
            self.fail(key, &format!("contradicts the required value {want:?}"));
        }
    }

    fn child(
        &mut self,
        key: &'static str,
        name: &'static str,
        check: impl FnOnce(&mut Section<'r, '_>),
    ) {
        match self.object.get(key) {
            Some(Value::Object(object)) => check(&mut Section {
                name,
                object,
                errors: self.errors,
            }),
            _ => self.fail(key, "required object"),
        }
    }
}

fn check_g14(r: &mut Section<'_, '_>) {
    r.require_int("idle_secs", ">= 60", |n| n >= 60);
    r.require_int("idle_rss_bytes", "kB-aligned, 1..=32 MiB", |n| {
        n > 0 && n <= 32 * MIB && n % 1024 == 0
    });
    // `G14` RSS and CPU limits are the Target column of the `ADR-0002` table.
    r.require_int("dormant_cpu_millipct", "<= 500", |n| n <= 500);
    r.require_int("idle_voluntary_ctxt_switches", "== 0", |n| n == 0);
    r.optional_equals("idle_timers", &Value::Int(0));
    r.require_text("flood_source", "must be 'uinput'", |s| s == "uinput");
    r.require_int("flood_hz", "== 30", |n| n == 30);
    r.require_int("flood_secs", ">= 10", |n| n >= 10);
    r.require_int("flood_cpu_millipct", "<= 5000", |n| n <= 5_000);
}

fn check_g13(r: &mut Section<'_, '_>) {
    r.require_text("kms_device", "must be a /dev/dri/card node", |s| {
        s.starts_with("/dev/dri/card")
    });
    let has_c8 = r.boolean("kms_has_c8");
    let has_lut = r.boolean("kms_has_gamma_lut");
    // `pn-sbc` scans out C8 only with both caps. Without them no C8 flip is possible.
    if has_c8 == Some(true) && has_lut == Some(true) {
        r.require_int("c8_flip_complete_events", ">= 1000", |n| n >= MIN_FRAMES);
    } else {
        r.require_int("c8_flip_complete_events", "== 0 without C8 scanout", |n| {
            n == 0
        });
    }
    r.require_int("rgb565_flip_complete_events", ">= 1000", |n| {
        n >= MIN_FRAMES
    });
    for key in [
        "c8_missed_vblanks",
        "c8_busy_write_rejects",
        "rgb565_missed_vblanks",
        "rgb565_busy_write_rejects",
    ] {
        r.require_int(key, "== 0", |n| n == 0);
    }
    r.require_int("post_lut_states_checked", "== 48", |n| n == CONTRAST_STATES);
    r.require_true("post_lut_passed");
}

fn find_placeholders(path: &str, value: &Value, errors: &mut Vec<String>) {
    match value {
        Value::Str(s) => {
            let lower = s.to_lowercase();
            if let Some(mark) = PLACEHOLDERS.iter().find(|m| lower.contains(*m)) {
                errors.push(format!(
                    "{path}: placeholder or non-physical marker '{mark}'"
                ));
            }
        }
        Value::Array(items) => {
            for item in items {
                find_placeholders(path, item, errors);
            }
        }
        Value::Object(object) => {
            for (key, item) in object {
                find_placeholders(&format!("{path}.{key}"), item, errors);
            }
        }
        Value::Null | Value::Bool(_) | Value::Int(_) => {}
    }
}

fn digits(raw: &str, len: usize) -> Option<u64> {
    (raw.len() == len && raw.bytes().all(|b| b.is_ascii_digit()))
        .then(|| raw.parse().ok())
        .flatten()
}

/// Parses `YYYY-MM-DDTHH:MM:SSZ` to Unix seconds.
fn utc_seconds(raw: &str) -> Option<u64> {
    let (date, time) = raw.strip_suffix('Z')?.split_once('T')?;
    let mut d = date.split('-');
    let (year, month, day) = (
        digits(d.next()?, 4)?,
        digits(d.next()?, 2)?,
        digits(d.next()?, 2)?,
    );
    let mut t = time.split(':');
    let (hour, minute, second) = (
        digits(t.next()?, 2)?,
        digits(t.next()?, 2)?,
        digits(t.next()?, 2)?,
    );
    let leap = |y: u64| y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    let month_days = |y: u64, m: u64| match m {
        4 | 6 | 9 | 11 => 30,
        2 => 28 + u64::from(leap(y)),
        _ => 31,
    };
    if d.next().is_some()
        || t.next().is_some()
        || year < 1970
        || !(1..=12).contains(&month)
        || !(1..=month_days(year, month)).contains(&day)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    let days = (1970..year).map(|y| 365 + u64::from(leap(y))).sum::<u64>()
        + (1..month).map(|m| month_days(year, m)).sum::<u64>()
        + day
        - 1;
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second)
}

fn is_full_commit_id(raw: &str) -> bool {
    raw.len() == 40 && raw.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_linux_kernel_release(raw: &str) -> bool {
    let mut parts = raw.splitn(3, '.');
    let major = parts.next().and_then(|p| p.parse::<u32>().ok());
    let minor = parts.next().and_then(|p| p.parse::<u32>().ok());
    let patch = parts.next().unwrap_or_default();
    major.is_some_and(|m| m >= 4)
        && minor.is_some()
        && patch.starts_with(|c: char| c.is_ascii_digit())
}

fn check_envelope(
    gate: &HardwareGate,
    record: &mut Section<'_, '_>,
    now_unix: u64,
    commit_time: &dyn Fn(&str) -> Result<u64, String>,
) {
    record.only(&[
        "schema",
        "gate_id",
        "tag",
        "captured_utc",
        "hardware",
        "os",
        "commit",
        "command",
        "results",
    ]);
    record.require_text("schema", &format!("must be '{SCHEMA}'"), |s| s == SCHEMA);
    record.require_text("gate_id", &format!("must be '{}'", gate.id), |s| {
        s == gate.id
    });
    record.require_text("tag", "must be 'Measured'", |s| s == "Measured");

    let captured = record.string("captured_utc").and_then(|raw| {
        let parsed = utc_seconds(raw);
        if parsed.is_none() {
            record.fail("captured_utc", "must be a real 'YYYY-MM-DDTHH:MM:SSZ' time");
        }
        parsed
    });
    if captured.is_some_and(|at| at > now_unix.saturating_add(CLOCK_SKEW_SECS)) {
        record.fail("captured_utc", "is in the future");
    }

    if let Some(sha) = record.string("commit") {
        if !is_full_commit_id(sha) {
            record.fail("commit", "must be a full 40-digit lowercase hex id");
        } else {
            match commit_time(sha) {
                Ok(at) if captured.is_some_and(|c| c.saturating_add(CLOCK_SKEW_SECS) < at) => {
                    record.fail("captured_utc", "is older than the measured commit");
                }
                Ok(_) => {}
                Err(e) => record.fail("commit", &e),
            }
        }
    }

    record.require_text(
        "command",
        &format!(
            "command must run one of {:?} as a measurement",
            gate.commands
        ),
        |s| {
            let runs = |group: &&[&str]| group.iter().all(|part| s.contains(part));
            let reports_only = s
                .split_whitespace()
                .any(|arg| matches!(arg, "--probe" | "--help" | "-h"));
            gate.commands.iter().any(runs) && !reports_only
        },
    );

    let mut model = None;
    let mut memory = None;
    record.child("hardware", "hardware.", |hw| {
        hw.only(&["model", "mem_total_bytes"]);
        hw.require_text("model", "must be a Raspberry Pi Zero 2 W", |s| {
            s.starts_with("Raspberry Pi Zero 2 W")
        });
        hw.require_int("mem_total_bytes", "kB-aligned, 256..=512 MiB", |n| {
            (256 * MIB..=512 * MIB).contains(&n) && n % 1024 == 0
        });
        model = hw.object.get("model");
        memory = hw.object.get("mem_total_bytes");
    });
    record.child("os", "os.", |os| {
        os.only(&["name", "kernel"]);
        os.string("name");
        os.require_text(
            "kernel",
            "must be a Linux kernel release (uname -r)",
            is_linux_kernel_release,
        );
    });
    record.child("results", "results.", |results| {
        results.require_true("passed");
        if let Some(model) = model {
            results.optional_equals("hardware_model", model);
        }
        if let Some(memory) = memory {
            results.optional_equals("mem_total_bytes", memory);
        }
        let measured = Value::Str("measured".to_owned());
        results.optional_equals("physical_pi_zero_2w", &measured);
        results.optional_equals("physical_kms_drm", &measured);
        (gate.results)(results);
    });
}

fn validate(
    gate: &HardwareGate,
    raw: &str,
    now_unix: u64,
    commit_time: &dyn Fn(&str) -> Result<u64, String>,
) -> Result<(), String> {
    if raw.len() as u64 > MAX_RECORD_BYTES {
        return Err(format!(
            "{}: record exceeds {MAX_RECORD_BYTES} bytes",
            gate.id
        ));
    }
    let root = json::parse(raw).map_err(|e| format!("{}: {e}", gate.id))?;
    let Value::Object(object) = &root else {
        return Err(format!("{}: record must be one JSON object", gate.id));
    };
    let mut errors = Vec::new();
    check_envelope(
        gate,
        &mut Section {
            name: "",
            object,
            errors: &mut errors,
        },
        now_unix,
        commit_time,
    );
    find_placeholders("record", &root, &mut errors);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{}: invalid evidence record:\n  - {}",
            gate.id,
            errors.join("\n  - ")
        ))
    }
}

/// Validates the text of one record for `gate_id`.
pub fn validate_record(
    gate_id: &str,
    raw: &str,
    now_unix: u64,
    commit_time: &dyn Fn(&str) -> Result<u64, String>,
) -> Result<(), String> {
    let gate = HARDWARE_GATES
        .iter()
        .find(|g| g.id == gate_id)
        .ok_or_else(|| format!("'{gate_id}' is not a hardware gate"))?;
    validate(gate, raw, now_unix, commit_time)
}

fn git(repo_root: &Path, args: &[&str]) -> Result<String, String> {
    let mut command = Command::new("git");
    command
        .current_dir(repo_root)
        .args(args)
        .env("GIT_NO_REPLACE_OBJECTS", "1");
    // Git hooks export these. They must not redirect the lookup to another repository.
    for var in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_OBJECT_DIRECTORY",
    ] {
        command.env_remove(var);
    }
    let out = command.output().map_err(|e| format!("git failed: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    } else {
        Err(format!("git {} failed", args.join(" ")))
    }
}

/// Returns the commit time of `sha` when it is an ancestor of `HEAD`.
pub fn git_commit_time(repo_root: &Path, sha: &str) -> Result<u64, String> {
    if !is_full_commit_id(sha) {
        return Err("not a full commit id".to_owned());
    }
    git(repo_root, &["merge-base", "--is-ancestor", sha, "HEAD"]).map_err(|_| {
        format!("{sha} is not an ancestor of HEAD (a shallow clone needs full history)")
    })?;
    git(repo_root, &["show", "-s", "--format=%ct", sha])?
        .parse()
        .map_err(|e| format!("unreadable commit time: {e}"))
}

/// Validates every file in [`EVIDENCE_DIR`] and returns the gates that have a record.
fn read_records(
    repo_root: &Path,
    now_unix: u64,
    commit_time: &dyn Fn(&str) -> Result<u64, String>,
) -> Result<Vec<&'static str>, String> {
    let dir = repo_root.join(EVIDENCE_DIR);
    match fs::symlink_metadata(&dir) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Err(format!("{EVIDENCE_DIR} must be a real directory")),
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("Failed inspecting {EVIDENCE_DIR}: {e}")),
    }
    let mut found = Vec::new();
    let entries = fs::read_dir(&dir).map_err(|e| format!("Failed reading {EVIDENCE_DIR}: {e}"))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("Failed reading {EVIDENCE_DIR}: {e}"))?;
        let name = entry.file_name();
        if name == ".DS_Store" {
            continue;
        }
        let gate = HARDWARE_GATES
            .iter()
            .find(|g| name.to_str() == Some(format!("{}.json", g.id).as_str()))
            .ok_or_else(|| format!("unexpected file {name:?} in {EVIDENCE_DIR}"))?;
        let raw = read_regular_utf8_capped(&entry.path(), MAX_RECORD_BYTES)
            .map_err(|e| format!("{}: {e}", gate.id))?;
        validate(gate, &raw, now_unix, commit_time)?;
        found.push(gate.id);
    }
    Ok(found)
}

/// Enforces the promotion rules and returns the hardware gates that are live.
pub fn check_hardware_gates(
    repo_root: &Path,
    ledger: &str,
    now_unix: u64,
    commit_time: &dyn Fn(&str) -> Result<u64, String>,
) -> Result<Vec<&'static str>, String> {
    let records = read_records(repo_root, now_unix, commit_time)?;
    let deferred = read_regular_utf8_capped(&repo_root.join("DEFERRED.md"), MAX_LEDGER_BYTES)
        .map_err(|e| format!("Failed reading DEFERRED.md: {e}"))?;
    let entries = ledger::parse(ledger)?;
    let mut promoted = Vec::new();
    for gate in HARDWARE_GATES {
        let id = gate.id;
        let Some(entry) = entries.iter().find(|e| e.id == id) else {
            return Err(format!(
                "{id}: .srx/gates.yaml must list this hardware gate exactly once"
            ));
        };
        let row = gate.deferred_id;
        if !entry.live {
            if entry.status() == Some("pass") {
                return Err(format!(
                    "{id}: a roadmap hardware gate must not have status pass"
                ));
            }
            if !ledger::register_has_row(&deferred, row) {
                return Err(format!(
                    "{id}: keep {row} in the DEFERRED.md register until the gate is live"
                ));
            }
            continue;
        }
        let path = format!("{EVIDENCE_DIR}/{id}.json");
        if !records.contains(&id) {
            return Err(format!(
                "{id}: a live hardware gate needs the record {path}"
            ));
        }
        if entry.status() != Some("pass") {
            return Err(format!("{id}: a live hardware gate needs status pass"));
        }
        if entry.evidence() != Some(path.as_str()) {
            return Err(format!("{id}: a live hardware gate needs evidence {path}"));
        }
        if ledger::any_row_names(&deferred, row) {
            return Err(format!(
                "{id}: remove {} from DEFERRED.md for a live gate",
                gate.deferred_id
            ));
        }
        promoted.push(id);
    }
    Ok(promoted)
}

/// Runs [`check_hardware_gates`] with the system clock and the Git history.
pub fn check_repo(repo_root: &Path, ledger: &str) -> Result<Vec<&'static str>, String> {
    let now_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("system clock is before 1970: {e}"))?
        .as_secs();
    check_hardware_gates(repo_root, ledger, now_unix, &|sha| {
        git_commit_time(repo_root, sha)
    })
}
