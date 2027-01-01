//! Pure-data `graphics-boot-sentinel.v1` state machine and ASCII codec.
//!
//! Disarms on Frame-0 fence completion or clean exit so `Dormant0Hz`
//! single-frame launches never trigger false quarantine.

use core::fmt;

use crate::sanitize::is_unsafe_ui_char;

/// Maximum accepted byte length for a serialized sentinel record.
pub const MAX_SENTINEL_BYTES: usize = 256;

/// Canonical schema identifier for `graphics-boot-sentinel.v1`.
pub const SENTINEL_SCHEMA_V1: &str = "graphics-boot-sentinel.v1";

/// Persisted status of the graphics boot sentinel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SentinelStatus {
    /// Last startup completed Frame-0 or exited cleanly.
    #[default]
    Disarmed,
    /// Startup is in progress and has not yet disarmed.
    Armed { boot_seq: u64 },
    /// Prior startup crashed while armed; safe opaque mode stays latched.
    Quarantined { failed_boot_seq: u64 },
}

/// Fail-closed parsing error for `graphics-boot-sentinel.v1` text records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SentinelParseError {
    /// Input exceeded [`MAX_SENTINEL_BYTES`].
    TooLarge { len: usize, max: usize },
    /// Input contained a control, zero-width, or BiDi character.
    UnsafeChar,
    /// Input contained a non-ASCII character.
    NonAscii,
    /// A line did not match strict `key=value` syntax.
    InvalidLine,
    /// Unexpected trailing empty line or junk followed the record.
    TrailingJunk,
    /// Record contained an unrecognized key name.
    UnknownKey,
    /// Record repeated a key name.
    DuplicateKey,
    /// Record omitted a required key.
    MissingKey(&'static str),
    /// `schema` value did not equal [`SENTINEL_SCHEMA_V1`].
    InvalidSchema,
    /// `status` value did not match `disarmed`, `armed`, or `quarantined`.
    InvalidStatus,
    /// `boot_seq` was invalid, had a leading zero, was `0` when armed/quarantined, or was non-zero when disarmed.
    InvalidBootSeq,
}

impl fmt::Display for SentinelParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { len, max } => {
                write!(f, "sentinel record too large ({len} > {max} bytes)")
            }
            Self::UnsafeChar => f.write_str("sentinel record contains unsafe control or BiDi char"),
            Self::NonAscii => f.write_str("sentinel record must contain ASCII only"),
            Self::InvalidLine => f.write_str("sentinel line must match strict key=value syntax"),
            Self::TrailingJunk => f.write_str("sentinel record contains trailing junk"),
            Self::UnknownKey => f.write_str("sentinel record contains unknown key"),
            Self::DuplicateKey => f.write_str("sentinel record contains duplicate key"),
            Self::MissingKey(key) => write!(f, "sentinel record missing required key '{key}'"),
            Self::InvalidSchema => f.write_str("sentinel schema must be graphics-boot-sentinel.v1"),
            Self::InvalidStatus => f.write_str("sentinel status value is invalid"),
            Self::InvalidBootSeq => f.write_str("sentinel boot_seq value is invalid"),
        }
    }
}

impl core::error::Error for SentinelParseError {}

/// In-memory `graphics-boot-sentinel.v1` state machine.
///
/// [`SentinelStatus::Disarmed`] serializes canonically as `boot_seq=0` and does not
/// persist a prior sequence counter across restarts, so each fresh armed boot from
/// `None` or `Some(SentinelStatus::Disarmed)` starts at `boot_seq=1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BootSentinelState {
    status: SentinelStatus,
}

impl BootSentinelState {
    /// Transitions startup state from the prior persisted sentinel value.
    ///
    /// Uses `prev_seq.checked_add(1).unwrap_or(1)` for fresh armed boots from `None` or
    /// `Some(SentinelStatus::Disarmed)` (where `prev_seq` is `0`, yielding `boot_seq=1`).
    /// Returns `(state, true)` when quarantine is active.
    #[must_use]
    pub const fn on_startup(prev_persisted: Option<SentinelStatus>) -> (Self, bool) {
        match prev_persisted {
            Some(SentinelStatus::Armed { boot_seq }) => (
                Self {
                    status: SentinelStatus::Quarantined {
                        failed_boot_seq: boot_seq,
                    },
                },
                true,
            ),
            Some(SentinelStatus::Quarantined { failed_boot_seq }) => (
                Self {
                    status: SentinelStatus::Quarantined { failed_boot_seq },
                },
                true,
            ),
            Some(SentinelStatus::Disarmed) | None => {
                let next_seq = match 0u64.checked_add(1) {
                    Some(seq) => seq,
                    None => 1,
                };
                (
                    Self {
                        status: SentinelStatus::Armed { boot_seq: next_seq },
                    },
                    false,
                )
            }
        }
    }

    /// Returns the current [`SentinelStatus`].
    #[must_use]
    pub const fn status(&self) -> SentinelStatus {
        self.status
    }

    /// Reports whether graphics quarantine is currently latched.
    #[must_use]
    pub const fn is_quarantined(&self) -> bool {
        matches!(self.status, SentinelStatus::Quarantined { .. })
    }

    /// Disarms an armed sentinel after Frame-0 fence completion.
    ///
    /// Leaves [`SentinelStatus::Quarantined`] latched.
    pub const fn on_frame0_fence_complete(&mut self) {
        if matches!(self.status, SentinelStatus::Armed { .. }) {
            self.status = SentinelStatus::Disarmed;
        }
    }

    /// Disarms an armed sentinel during clean application exit.
    ///
    /// Leaves [`SentinelStatus::Quarantined`] latched.
    pub const fn on_clean_exit(&mut self) {
        if matches!(self.status, SentinelStatus::Armed { .. }) {
            self.status = SentinelStatus::Disarmed;
        }
    }

    /// Clears quarantine after explicit user recovery.
    pub const fn reset_quarantine(&mut self) {
        self.status = SentinelStatus::Disarmed;
    }

    /// Serializes the sentinel state to deterministic ASCII `key=value` lines.
    #[must_use]
    pub fn serialize_v1(&self) -> String {
        let (status_label, boot_seq) = match self.status {
            SentinelStatus::Disarmed => ("disarmed", 0),
            SentinelStatus::Armed { boot_seq } => ("armed", boot_seq),
            SentinelStatus::Quarantined { failed_boot_seq } => ("quarantined", failed_boot_seq),
        };
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus={status_label}\nboot_seq={boot_seq}\n")
    }
}

/// Parses and validates a deterministic ASCII `graphics-boot-sentinel.v1` record.
pub fn parse_v1(raw: &str) -> Result<SentinelStatus, SentinelParseError> {
    if raw.len() > MAX_SENTINEL_BYTES {
        return Err(SentinelParseError::TooLarge {
            len: raw.len(),
            max: MAX_SENTINEL_BYTES,
        });
    }
    for ch in raw.chars() {
        if ch == '\n' {
            continue;
        }
        if is_unsafe_ui_char(ch) {
            return Err(SentinelParseError::UnsafeChar);
        }
        if !ch.is_ascii() {
            return Err(SentinelParseError::NonAscii);
        }
        if ch == ' ' {
            return Err(SentinelParseError::InvalidLine);
        }
    }

    if raw.is_empty() {
        return Err(SentinelParseError::MissingKey("schema"));
    }

    let body = raw.strip_suffix('\n').unwrap_or(raw);
    let mut schema: Option<&str> = None;
    let mut status_raw: Option<&str> = None;
    let mut boot_seq_raw: Option<&str> = None;

    for line in body.split('\n') {
        if line.is_empty() {
            return Err(SentinelParseError::TrailingJunk);
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(SentinelParseError::InvalidLine);
        };
        if value.is_empty() || value.contains('=') {
            return Err(SentinelParseError::InvalidLine);
        }
        match key {
            "schema" => {
                if schema.replace(value).is_some() {
                    return Err(SentinelParseError::DuplicateKey);
                }
            }
            "status" => {
                if status_raw.replace(value).is_some() {
                    return Err(SentinelParseError::DuplicateKey);
                }
            }
            "boot_seq" => {
                if boot_seq_raw.replace(value).is_some() {
                    return Err(SentinelParseError::DuplicateKey);
                }
            }
            _ => return Err(SentinelParseError::UnknownKey),
        }
    }

    let schema = schema.ok_or(SentinelParseError::MissingKey("schema"))?;
    if schema != SENTINEL_SCHEMA_V1 {
        return Err(SentinelParseError::InvalidSchema);
    }
    let status_raw = status_raw.ok_or(SentinelParseError::MissingKey("status"))?;
    let boot_seq_raw = boot_seq_raw.ok_or(SentinelParseError::MissingKey("boot_seq"))?;
    if boot_seq_raw.is_empty()
        || !boot_seq_raw.bytes().all(|b| b.is_ascii_digit())
        || (boot_seq_raw.len() > 1 && boot_seq_raw.starts_with('0'))
    {
        return Err(SentinelParseError::InvalidBootSeq);
    }
    let boot_seq = boot_seq_raw
        .parse::<u64>()
        .map_err(|_| SentinelParseError::InvalidBootSeq)?;

    match status_raw {
        "disarmed" => {
            if boot_seq != 0 {
                return Err(SentinelParseError::InvalidBootSeq);
            }
            Ok(SentinelStatus::Disarmed)
        }
        "armed" => {
            if boot_seq == 0 {
                return Err(SentinelParseError::InvalidBootSeq);
            }
            Ok(SentinelStatus::Armed { boot_seq })
        }
        "quarantined" => {
            if boot_seq == 0 {
                return Err(SentinelParseError::InvalidBootSeq);
            }
            Ok(SentinelStatus::Quarantined {
                failed_boot_seq: boot_seq,
            })
        }
        _ => Err(SentinelParseError::InvalidStatus),
    }
}
