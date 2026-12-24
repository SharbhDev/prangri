//! Integrated pure-Rust Prangri workbench shell and 20-gate verification suite.

#![forbid(unsafe_code)]

pub mod gates;
pub mod workbench;

pub use gates::{GateResult, GateSuiteReport, run_all_gates};
pub use pn_seam::{
    AirgapBadgeState, AirgapViewModel, DtnSpoolHudView, DtnTransportMode, ProximityPostureView,
    ProximityViewModel, RadioAdvisory,
};
pub use workbench::{
    PrangriWorkbench, WorkbenchError, WorkbenchFrameReport, render_dtn_spool_hud_from_view,
};
