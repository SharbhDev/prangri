//! Pure-Rust `StranglerSeam` headless host, retained arenas, and non-reentrant `UiIntent` queue.

#![forbid(unsafe_code)]

pub mod arena;
pub mod host;
pub mod intent;
pub mod posture;
mod sbc_map;
pub mod xr;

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
pub use xr::{
    MAX_XR_COORD_Q16, MAX_XR_EDGE_WEIGHT_BPS, MAX_XR_EDGES, MAX_XR_FIDELITY_TIER,
    MAX_XR_FRAME_BYTES, MAX_XR_LABEL_BYTES, MAX_XR_NODES, MAX_XR_PROMPT_BYTES,
    XR_FRAME_HEADER_BYTES, XR_FRAME_MAGIC, XR_FRAME_VERSION, XR_PEER_CAP_TOKEN,
    XR_TAINT_OVERLAY_TAG, XrError, XrFrameKind, XrIntentProposalV1, XrProposalMode, XrSceneDeltaV1,
    XrSceneEdgeV1, XrSceneNodeV1,
};
