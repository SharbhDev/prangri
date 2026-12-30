//! Replay errors, events, fixture, and output types.

use core::fmt;

use pn_core::SafetyDecision;
use pn_platform::KeyChord;
use pn_sbc::{PaneId, SbcThemeId, WorkspaceKind};

#[cfg(doc)]
use crate::workbench::PrangriWorkbench;

/// Exit-code-mapped errors returned by offline replay execution (`ADR-0008`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayError {
    /// I/O or runtime initialization error (`exit 1`).
    Io(String),
    /// Malformed JSON, unknown field/kind, schema skew, or event cap violation (`exit 2`).
    Schema(String),
    /// Workbench invariant failure during replay (`exit 3`).
    Invariant(String),
    /// Final rendered surface FNV-1a digest mismatch (`exit 4`).
    ParityMismatch { expected: u64, actual: u64 },
}

impl ReplayError {
    /// Returns the documented `ADR-0008` CLI exit code for this error variant.
    #[must_use]
    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::Io(_) => 1,
            Self::Schema(_) => 2,
            Self::Invariant(_) => 3,
            Self::ParityMismatch { .. } => 4,
        }
    }
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(msg) => write!(f, "io error: {msg}"),
            Self::Schema(msg) => write!(f, "schema error: {msg}"),
            Self::Invariant(msg) => write!(f, "invariant violation: {msg}"),
            Self::ParityMismatch { expected, actual } => {
                write!(
                    f,
                    "parity mismatch: expected 0x{expected:016x}, got 0x{actual:016x}"
                )
            }
        }
    }
}

impl core::error::Error for ReplayError {}

/// Single deterministic event executed against [`PrangriWorkbench`] during replay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayEvent {
    KeyChord {
        chord: KeyChord,
        now_ms: u64,
    },
    SetPaneText {
        pane: PaneId,
        text: String,
    },
    ClipboardText {
        text: String,
        now_ms: u64,
    },
    OpenLaneBQuarantine {
        bundle_id: String,
        diff: String,
        now_ms: u64,
    },
    ResolveSafetyModal {
        decision: SafetyDecision,
    },
    ReopenMinimizedSafetyModal,
    PointerClick {
        x: i32,
        y: i32,
    },
    StepFrame {
        now_us: u64,
    },
}

/// Parsed offline replay fixture (`schema_version: 1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayFixture {
    pub schema_version: u32,
    pub width: u32,
    pub height: u32,
    pub theme: SbcThemeId,
    pub workspace: WorkspaceKind,
    pub cvd_safe: bool,
    pub events: Vec<ReplayEvent>,
}

/// Output emitted after a deterministic replay completes cleanly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayOutput {
    pub fnv1a64: u64,
    pub events_applied: usize,
    pub snapshot_json: String,
}
