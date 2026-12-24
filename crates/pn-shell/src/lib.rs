//! Integrated pure-Rust Prangri workbench shell and 20-gate verification suite.

#![forbid(unsafe_code)]

pub mod gates;
pub mod workbench;

pub use gates::{GateResult, GateSuiteReport, run_all_gates};
pub use pn_seam::{
    AirgapBadgeState, AirgapViewModel, ProximityPostureView, ProximityViewModel, RadioAdvisory,
};
pub use workbench::{
    DtnSpoolHudView, DtnTransportMode, PrangriWorkbench, WorkbenchError, WorkbenchFrameReport,
};
