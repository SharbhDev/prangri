//! Pure-Rust `StranglerSeam` headless host, retained arenas, and non-reentrant `UiIntent` queue.

#![forbid(unsafe_code)]

pub mod arena;
pub mod host;
pub mod intent;
pub mod posture;
mod sbc_map;

pub use arena::{
    AtlasSlab, AtlasStats, FrameArena, MAX_ATLAS_SLAB_CAPACITY, MAX_FRAME_ARENA_BYTES,
    MAX_PANE_OBSERVERS, ObserverHandle, PaneEpochArena,
};
pub use host::{RenderGuard, SeamHost, StepReport};
pub use intent::{DrainError, IntentQueue, MAX_INTENT_QUEUE, SeamError, UiIntent};
pub use posture::{
    AIRGAP_BADGE_LOCAL, AirgapBadgeState, AirgapReceiptPrompt, AirgapViewModel,
    DTN_TELEMETRY_WIRE_BYTES, DtnSpoolHudView, DtnTransportMode, PROXIMITY_BADGE_ACTIVE,
    PROXIMITY_CONTROLLER_POWER_DISCLOSURE, PROXIMITY_HOSTNAME_EXPOSURE_WARNING,
    PROXIMITY_OVERSIZE_FALLBACK_HINT, ProximityPairingSheet, ProximityPostureView,
    ProximityViewModel, RadioAdvisory, sanitize_lane_b_text,
};
pub use sbc_map::sbc_intent_to_ui_intent;
