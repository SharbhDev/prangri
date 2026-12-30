//! Result, report, and error types of [`super::PrangriWorkbench`].

use core::fmt;

use pn_core::{DisplayListError, OverlayError, OverlayLayer, RenderError};
use pn_platform::QuarantineError;
use pn_sbc::PaneId;
use pn_seam::SeamError;

#[cfg(doc)]
use super::PrangriWorkbench;

/// Operator decision on a quarantined Lane B diff review.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneBDecision {
    Approved,
    Rejected,
}

/// Active Lane B diff quarantine state isolated behind `OverlayLayer::SafetyModal`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaneBQuarantineView {
    pub bundle_id: String,
    pub raw_bytes_stripped: bool,
    pub active: bool,
}

/// Unified error type emitted by [`PrangriWorkbench`] operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkbenchError {
    Render(RenderError),
    DisplayList(DisplayListError),
    Overlay(OverlayError),
    Seam(SeamError),
    Quarantine(QuarantineError),
    InvalidReceipt(&'static str),
    FailedToSettle { max_ticks: u32 },
}

/// Summary returned by [`PrangriWorkbench::settle_with`] and [`PrangriWorkbench::settle`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettleReport {
    pub ticks_executed: u32,
    pub final_now_us: u64,
}

impl From<RenderError> for WorkbenchError {
    fn from(err: RenderError) -> Self {
        Self::Render(err)
    }
}

impl From<DisplayListError> for WorkbenchError {
    fn from(err: DisplayListError) -> Self {
        Self::DisplayList(err)
    }
}

impl From<OverlayError> for WorkbenchError {
    fn from(err: OverlayError) -> Self {
        Self::Overlay(err)
    }
}

impl From<SeamError> for WorkbenchError {
    fn from(err: SeamError) -> Self {
        Self::Seam(err)
    }
}

impl From<QuarantineError> for WorkbenchError {
    fn from(err: QuarantineError) -> Self {
        Self::Quarantine(err)
    }
}

impl fmt::Display for WorkbenchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Render(err) => err.fmt(f),
            Self::DisplayList(err) => err.fmt(f),
            Self::Overlay(err) => err.fmt(f),
            Self::Seam(err) => err.fmt(f),
            Self::Quarantine(err) => err.fmt(f),
            Self::InvalidReceipt(msg) => f.write_str(msg),
            Self::FailedToSettle { max_ticks } => {
                write!(f, "workbench failed to settle within {max_ticks} ticks")
            }
        }
    }
}

impl core::error::Error for WorkbenchError {}

/// Outcome of routing a pointer click through Band 2 overlays and Band 1 panes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkbenchClickResult {
    /// Click landed inside an active overlay card and stopped propagation.
    OverlayCard { id: u64, layer: OverlayLayer },
    /// Click landed on the scrim of a dismissible focus-trapping overlay and dismissed it.
    OverlayScrimDismissed { id: u64, layer: OverlayLayer },
    /// Click landed on the scrim of a sealed `SafetyModal`; modal and panes stayed unchanged.
    SafetyModalScrimAbsorbed { id: u64 },
    /// Click passed through overlays and focused a visible pane.
    PaneFocused(PaneId),
    /// Click passed through overlays without hitting a visible pane.
    ChromeOrOutside,
}

/// Telemetry emitted after one [`PrangriWorkbench::step_frame`] invocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkbenchFrameReport {
    pub painted: bool,
    pub ops_submitted: usize,
    pub dirty_panes: u32,
    pub untouched_panes: u32,
    pub buffer_rev: u64,
    pub active_observers: usize,
    pub frame_arena_used_after_reset: usize,
    pub idle_timers: u32,
    pub webview_occluded: bool,
}
