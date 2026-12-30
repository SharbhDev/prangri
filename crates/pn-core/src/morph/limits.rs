//! Tuning constants of the policy engine and of the `FidelityPolicyKernel`.

/// Default display refresh rate in millihertz (`60 Hz`) used when probing reports `0`.
pub const DEFAULT_REFRESH_MHZ: u32 = 60_000;
/// Maximum refresh rate (Hz) at which `BackdropMode::Auto` enables compositor vibrancy.
pub const BACKDROP_VIBRANCY_MAX_HZ: u32 = 144;
/// Full effect mix in fixed-point basis points (`10_000 bps = 100%`).
pub const EFFECT_MIX_FULL_BPS: u16 = 10_000;
/// Integer EWMA weight (`0.25 = 2_500 bps`) applied to active-render P95 frame times.
pub const EWMA_WEIGHT_BPS: u64 = 2_500;
/// Active-render sliding window duration in milliseconds.
pub const WINDOW_MS: u64 = 750;
/// Sustained active-render frame-miss duration before soft demotion (ms).
pub const SUSTAINED_MISS_MS: u64 = 250;
/// Minimum active-render stability duration before automatic step-up (ms).
pub const STABILITY_STEP_UP_MS: u64 = 5_000;
/// Base step-up cooldown duration after a frame-miss demotion (ms).
pub const BASE_COOLDOWN_MS: u64 = 30_000;
/// Sliding window for counting repeated demotions to escalate backoff (ms).
pub const BACKOFF_WINDOW_MS: u64 = 120_000;
/// Soft cross-fade duration for non-critical fidelity changes (ms, `<= 300 ms`).
pub const SOFT_FADE_MS: u16 = 250;
/// Maximum finite settle horizon for active visual transitions (ms).
pub const MAX_MOTION_HORIZON_MS: u16 = 300;
/// Minimum interval between non-critical visual transitions (`<= 3 Hz`, WCAG 2.3.1).
pub const NON_CRITICAL_RATE_LIMIT_MS: u64 = 350;
/// Maximum RAM pressure threshold (`< 1,536 MiB`) triggering immediate drop.
pub const CRITICAL_AVAILABLE_RAM_BYTES: u64 = 1_536 * 1024 * 1024;
/// Elevated RAM pressure threshold (`< 3,072 MiB`) triggering soft drop.
pub const ELEVATED_AVAILABLE_RAM_BYTES: u64 = 3_072 * 1024 * 1024;
/// Critical VRAM headroom threshold (`< 512 MiB` free) triggering immediate drop.
pub const CRITICAL_VRAM_FREE_BYTES: u64 = 512 * 1024 * 1024;
/// Elevated VRAM headroom threshold (`< 1,024 MiB` free) triggering soft drop.
pub const ELEVATED_VRAM_FREE_BYTES: u64 = 1_024 * 1024 * 1024;
/// Critical VRAM utilization ratio (`>= 90% = 9_000 bps`) triggering immediate drop.
pub const CRITICAL_VRAM_USAGE_BPS: u16 = 9_000;
/// Elevated VRAM utilization ratio (`>= 80% = 8_000 bps`) triggering soft drop.
pub const ELEVATED_VRAM_USAGE_BPS: u16 = 8_000;
/// Critical Linux PSI threshold (`25% = 2_500 bps`).
pub const CRITICAL_PSI_BPS: u16 = 2_500;
/// Elevated Linux PSI threshold (`5% = 500 bps`).
pub const ELEVATED_PSI_BPS: u16 = 500;
/// Maximum retained `MorphTransitionRecord` entries.
pub const MAX_MORPH_TRANSITION_RECORDS: usize = 10;
/// Minimum APCA contrast (`Lc`) required before enabling quarter-res modal blur.
pub const MIN_MODAL_BLUR_APCA_LC: u8 = 75;

/// Number of canonical Vyuha themes aligned with `pn_sbc::ALL_THEMES`.
pub const THEME_COUNT: usize = 24;

/// Number of budget-relative bins in the `750 ms` tumbling histogram (`64 B` POD).
pub const HISTOGRAM_BINS: usize = 32;

/// Duration of one tumbling frame-time measurement window in milliseconds.
pub const WINDOW_DURATION_MS: u64 = 750;

/// Minimum clean active time required before stepping up one fidelity tier (`5 s`).
pub const STEP_UP_CLEAN_ACTIVE_MS: u64 = 5_000;

/// Minimum clean active frame count required before stepping up one fidelity tier.
pub const STEP_UP_CLEAN_ACTIVE_FRAMES: u32 = 30;

/// Rate limit for non-urgent transitions in milliseconds.
pub const RATE_LIMIT_MS: u64 = 350;

/// Capacity of the inline transition history ring (zero heap allocation).
pub const TRANSITION_RING_CAP: usize = 10;

/// First-level `FRAME_BUDGET` oscillation cooldown (`30 s`).
pub const COOLDOWN_L1_MS: u64 = 30_000;

/// Second-level `FRAME_BUDGET` oscillation cooldown (`120 s`).
pub const COOLDOWN_L2_MS: u64 = 120_000;

/// Third-level `FRAME_BUDGET` oscillation cooldown (`600 s`).
pub const COOLDOWN_L3_MS: u64 = 600_000;

/// Transient `HostPolicyCeiling` preemption cooldown (`5 s`, never latches session).
pub const HOST_POLICY_COOLDOWN_MS: u64 = 5_000;

/// Scrim opacity threshold above which values snap to fully opaque `10_000 bps`.
pub const SCRIM_OPAQUE_SNAP_THRESHOLD_BPS: u16 = 9_200;
