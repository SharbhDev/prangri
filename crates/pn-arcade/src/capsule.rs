//! Prangri 6-title 3-lane, 4-wave procedural 3D WebGL2 arcade engine.

use crate::math::{Mat4, SplitMix64, Vec3, format_utc_day};
use crate::protocol::{
    AudioCue, CmdOp, GAME_ID_CAPSULE, GAME_ID_CONTRAST, GAME_ID_INPUT, GAME_ID_SEAM, GAME_ID_TEXT,
    GAME_ID_TILE, HDR_FLAG_FOCUS, HDR_FLAG_GAME_OVER, HDR_FLAG_PRESET_ACTIVE,
    HDR_FLAG_REDUCED_MOTION, HDR_FLAG_VEIL_ACTIVE, HDR_FLAG_VICTORY, HDR_FLAG_XRAY, IN_AUDIT,
    IN_DISMISS, IN_FOCUS, IN_LEFT, IN_PASS, IN_RIGHT, IN_SHIELD, IN_XRAY, InputState, MeshId,
    OPT_CVD_SAFE, OPT_HIGH_CONTRAST, OPT_REDUCED_MOTION, OPT_RESTART, push_f32,
};

/// Selectable Prangri arcade title sharing the WebGL2 engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameKind {
    Capsule,
    Tile,
    Contrast,
    Seam,
    Text,
    Input,
}

/// Declarative per-title metadata, copy, and palette table.
pub struct TitleSpec {
    pub id: u32,
    pub tag: &'static str,
    pub url: &'static str,
    pub default_rule: &'static str,
    pub start_caption: &'static str,
    pub captions: [&'static str; 6],
    pub presets: [&'static str; 3],
    pub grades: [&'static str; 6],
    pub penalty_caption: &'static str,
    pub wrong_caption: &'static str,
    pub wave2_caption: &'static str,
    pub veil_caption: &'static str,
    pub veil_clear_caption: &'static str,
    pub wave4_caption: &'static str,
    pub mutate_caption: &'static str,
    pub win_caption: &'static str,
    pub lose_caption: &'static str,
    pub breach_caption: &'static str,
    pub bg_rgb: [f32; 3],
    pub bg_focus_rgb: [f32; 3],
    pub arch_rgba: [f32; 4],
    pub shield_rgba: [f32; 4],
    pub speed_mul: f32,
    pub drift_amp: f32,
    pub burst_chance: u8,
    pub rewind_on_hit: bool,
    pub gate_pulse_hz: f32,
}

pub const SPEC_CAPSULE: TitleSpec = TitleSpec {
    id: GAME_ID_CAPSULE,
    tag: "CAPSULE:OCCLUDE",
    url: "https://prangri.dev/play/capsule/",
    default_rule: "seam.check(ev) => inv_gui_08 && g13_ok",
    start_caption: "Wave 1: Focus active. Press F/1 to QUARANTINE ANSI/bidi spoof.",
    captions: [
        "PASS: clean UTF-8 paste and valid UiIntent forwarded.",
        "QUARANTINE (pn-platform): ANSI/OSC/bidi spoof stripped.",
        "SHIELD (INV-GUI-08): popover veil blocked off SafetyCapsuleCard.",
        "BREAK (pn-layout): SignalGraph feedback cycle halted.",
        "AUDIT (G13): RGB565/C8 low-contrast drift corrected.",
        "ZERO-HZ (W1): rogue idle redraw timer throttled.",
    ],
    presets: [
        "seam.overlay_z(capsule) => deny(z >= capsule.z)",
        "seam.clipboard(raw) => strip(ansi | osc | bidi)",
        "seam.idle_timer(hz) => clamp_zero_hz(hz > 0)",
    ],
    grades: [
        "S+ CAPSULE SENTINEL",
        "S SEAM WARDEN",
        "A CREST KEEPER",
        "B CONTAINED",
        "C WATCHLIST",
        "D OCCLUDED",
    ],
    penalty_caption: "Penalty: blocked clean UTF-8 event (-100).",
    wrong_caption: "Wrong verdict! Inspect silhouette and invariant.",
    wave2_caption: "Wave 3: G13 contrast and SignalGraph cycle checks active.",
    veil_caption: "Wave 2: INV-GUI-08 popover veil! Press X or Dismiss Veil.",
    veil_clear_caption: "SafetyCapsuleCard cleared clickjack veil (INV-GUI-08).",
    wave4_caption: "Wave 4: Choose a verified StranglerSeam failover preset.",
    mutate_caption: "INV-GUI-08 alert: popover veil attempting occlusion!",
    win_caption: "Capsule sealed! Copy your daily Prangri Rank Summary.",
    lose_caption: "Capsule occluded. Press Ignite Crest to retry daily seed.",
    breach_caption: "Breach! Hostile event reached SafetyCapsuleCard.",
    bg_rgb: [0.020, 0.098, 0.145],
    bg_focus_rgb: [0.03, 0.12, 0.18],
    arch_rgba: [0.06, 0.16, 0.24, 1.0],
    shield_rgba: [0.93, 0.61, 0.04, 1.0],
    speed_mul: 1.00,
    drift_amp: 0.00,
    burst_chance: 1,
    rewind_on_hit: false,
    gate_pulse_hz: 2.0,
};

pub const SPEC_TILE: TitleSpec = TitleSpec {
    id: GAME_ID_TILE,
    tag: "TILE:PACER",
    url: "https://prangri.dev/play/tile/",
    default_rule: "tile.pace(ev) => dirty_grid && frame_ms <= 16.67",
    start_caption: "Wave 1: Focus active. Press F/1 to COALESCE dirty row burst.",
    captions: [
        "PASS: clean single-tile DirtyGrid update blitted inside 8 ms.",
        "COALESCE: overlapping DirtyGrid rects merged before blit.",
        "COALESCE: full-screen redraw storm collapsed to changed tiles.",
        "BATCH: glyph atlas LRU eviction batched off the hot frame.",
        "BATCH: vsync frame budget locked under 16.67 ms target.",
        "COALESCE: rogue idle redraw timer clamped to 0 Hz.",
    ],
    presets: [
        "tile.coalesce() => merge(dirty_rows)",
        "tile.atlas_lru() => pin(hot_glyphs)",
        "tile.budget() => clamp(frame_ms <= 8.0)",
    ],
    grades: [
        "S+ FRAME PACER",
        "S VSYNC WARDEN",
        "A TILE KEEPER",
        "B SMOOTH",
        "C JITTERY",
        "D DROPPED",
    ],
    penalty_caption: "Penalty: coalesced clean single-tile update (-100).",
    wrong_caption: "Wrong action! Inspect DirtyGrid silhouette and budget.",
    wave2_caption: "Wave 3: Mixed DirtyGrid LRU and vsync pacing active.",
    veil_caption: "Wave 2: VSYNC OVERRUN veil! Press X or Dismiss Veil.",
    veil_clear_caption: "DirtyGrid coalescer cleared VSYNC OVERRUN veil.",
    wave4_caption: "Wave 4: Choose a DirtyGrid pacing preset.",
    mutate_caption: "Vsync alert: unbatched glyph burst spiked past 16.67 ms!",
    win_caption: "Frame pacing locked! Copy your daily Tile Rank Summary.",
    lose_caption: "Vsync overrun. Press Ignite Pacer to retry daily seed.",
    breach_caption: "Dropped frame! Unbatched burst exceeded frame budget.",
    bg_rgb: [0.02, 0.11, 0.17],
    bg_focus_rgb: [0.03, 0.14, 0.21],
    arch_rgba: [0.05, 0.18, 0.27, 1.0],
    shield_rgba: [0.22, 0.74, 0.97, 1.0],
    speed_mul: 1.20,
    drift_amp: 0.10,
    burst_chance: 4,
    rewind_on_hit: false,
    gate_pulse_hz: 3.4,
};

pub const SPEC_CONTRAST: TitleSpec = TitleSpec {
    id: GAME_ID_CONTRAST,
    tag: "PALETTE:G13",
    url: "https://prangri.dev/play/contrast/",
    default_rule: "g13.audit(c) => delta_e_ok >= 0.12 && ratio >= 7.0",
    start_caption: "Wave 1: Focus active. Press F/1 to REMAP CVD collision.",
    captions: [
        "VERIFY: 44-state G13 palette pair cleared delta_e_ok >= 0.12.",
        "REMAP: deutan/protan collision separated in OKLab space.",
        "REMAP: SafetyCapsuleCard contrast restored to >= 7:1.",
        "QUANTIZE: RGB565 rounding drift clamped to safe luminance.",
        "QUANTIZE: C8 PLTE index pinned deterministically.",
        "REMAP: low-contrast hover state blocked before emit.",
    ],
    presets: [
        "g13.cvd() => require(delta_e_ok >= 0.12)",
        "g13.capsule() => require(ratio >= 7.0)",
        "g13.plte() => pin(c8_index_table)",
    ],
    grades: [
        "S+ G13 AUDITOR",
        "S OKLAB WARDEN",
        "A PALETTE KEEPER",
        "B LEGIBLE",
        "C MUTED",
        "D WASHED OUT",
    ],
    penalty_caption: "Penalty: remapped valid G13 color pair (-100).",
    wrong_caption: "Wrong action! Check CVD silhouette and G13 delta.",
    wave2_caption: "Wave 3: Mixed 44-state G13 RGB565/C8 audit active.",
    veil_caption: "Wave 2: RGB565 / CVD COLLISION veil! Press X or Dismiss Veil.",
    veil_clear_caption: "OKLab remapper cleared RGB565 / CVD COLLISION veil.",
    wave4_caption: "Wave 4: Choose a G13 palette guard preset.",
    mutate_caption: "G13 alert: RGB565 truncation merged two status tones!",
    win_caption: "Palette verified! Copy your daily G13 Rank Summary.",
    lose_caption: "Contrast failed. Press Ignite Auditor to retry.",
    breach_caption: "Collision! Low-contrast state slipped past G13 audit.",
    bg_rgb: [0.02, 0.12, 0.14],
    bg_focus_rgb: [0.03, 0.15, 0.18],
    arch_rgba: [0.06, 0.21, 0.24, 1.0],
    shield_rgba: [0.29, 0.87, 0.50, 1.0],
    speed_mul: 1.02,
    drift_amp: 0.20,
    burst_chance: 2,
    rewind_on_hit: false,
    gate_pulse_hz: 1.8,
};

pub const SPEC_SEAM: TitleSpec = TitleSpec {
    id: GAME_ID_SEAM,
    tag: "SEAM:FAILOVER",
    url: "https://prangri.dev/play/seam/",
    default_rule: "seam.route(ev) => sanitize_html && sbc_fallback",
    start_caption: "Wave 1: Focus active. Press F/1 to FALLBACK lost GPU context.",
    captions: [
        "ROUTE: valid WebGpuFailoverState frame routed to GPU seam.",
        "FALLBACK: GPU context lost; switched to software srx-sbc path.",
        "SANITIZE: hostile HTML/script payload stripped inside pn-web.",
        "SANITIZE: unguarded event handler blocked at StranglerSeam.",
        "ROUTE: 10-foot NormalizedTileGrid focus ring stayed deterministic.",
        "FALLBACK: stalled shader compile redirected to CPU tile blit.",
    ],
    presets: [
        "seam.failover() => route(software_sbc)",
        "seam.pn_web() => strip(hostile_dom)",
        "seam.tv_grid() => lock(ten_foot_focus)",
    ],
    grades: [
        "S+ SEAM ARCHITECT",
        "S FAILOVER WARDEN",
        "A SANITIZER",
        "B RESILIENT",
        "C FRAGILE",
        "D DETACHED",
    ],
    penalty_caption: "Penalty: forced fallback on healthy GPU frame (-100).",
    wrong_caption: "Wrong action! Inspect StranglerSeam silhouette.",
    wave2_caption: "Wave 3: Mixed WebGPU failover and pn-web sanitizer active.",
    veil_caption: "Wave 2: GPU CONTEXT LOST veil! Press X or Dismiss Veil.",
    veil_clear_caption: "Software srx-sbc path cleared GPU CONTEXT LOST veil.",
    wave4_caption: "Wave 4: Choose a StranglerSeam failover preset.",
    mutate_caption: "Seam alert: hostile DOM fragment injected into pn-web!",
    win_caption: "Seam resilient! Copy your daily Seam Rank Summary.",
    lose_caption: "Seam detached. Press Ignite Seam to retry.",
    breach_caption: "Crash! Unsanitized event bypassed StranglerSeam.",
    bg_rgb: [0.04, 0.08, 0.18],
    bg_focus_rgb: [0.06, 0.10, 0.23],
    arch_rgba: [0.09, 0.15, 0.30, 1.0],
    shield_rgba: [0.77, 0.71, 0.99, 1.0],
    speed_mul: 1.08,
    drift_amp: 0.18,
    burst_chance: 3,
    rewind_on_hit: true,
    gate_pulse_hz: 2.6,
};

pub const SPEC_TEXT: TitleSpec = TitleSpec {
    id: GAME_ID_TEXT,
    tag: "GLYPH:ATLAS",
    url: "https://prangri.dev/play/text/",
    default_rule: "atlas.shape(g) => bidi_safe && lru_pin",
    start_caption: "Wave 1: Focus active. Press F/1 to STRIP trojan BiDi control.",
    captions: [
        "PIN: hot monospace glyph cached cleanly in LRU atlas.",
        "STRIP: hostile BiDi override (U+202E) quarantined.",
        "STRIP: zero-width invisible control sequence scrubbed.",
        "EVICT: cold CJK fallback page flushed off active frame.",
        "PIN: crisp subpixel raster snapped to integer device grid.",
        "STRIP: oversized font-bomb glyph rejected before upload.",
    ],
    presets: [
        "atlas.bidi() => strip(u202a..u202e)",
        "atlas.lru() => evict_off_frame(cold_pages)",
        "atlas.cap() => deny(glyph_px > 256)",
    ],
    grades: [
        "S+ GLYPH ARCHITECT",
        "S ATLAS WARDEN",
        "A SHAPER",
        "B SUBPIXEL CLEAN",
        "C FRAGMENTED",
        "D THRASHED",
    ],
    penalty_caption: "Penalty: evicted hot glyph from active LRU page (-100).",
    wrong_caption: "Wrong action! Inspect glyph atlas silhouette.",
    wave2_caption: "Wave 3: Mixed BiDi sanitization and LRU pinning active.",
    veil_caption: "Wave 2: ATLAS THRASH veil! Press X or Dismiss Veil.",
    veil_clear_caption: "Off-frame LRU compaction cleared ATLAS THRASH veil.",
    wave4_caption: "Wave 4: Choose a glyph atlas preset to lock shaping.",
    mutate_caption: "BiDi alert: label mutated with RLO override U+202E!",
    win_caption: "Atlas locked! Copy your daily Glyph Rank Summary.",
    lose_caption: "Atlas thrashed. Press Ignite Atlas to retry.",
    breach_caption: "Spoof! Unfiltered BiDi glyph bypassed text guard.",
    bg_rgb: [0.05, 0.05, 0.14],
    bg_focus_rgb: [0.08, 0.07, 0.19],
    arch_rgba: [0.11, 0.10, 0.25, 1.0],
    shield_rgba: [0.98, 0.75, 0.14, 1.0],
    speed_mul: 1.16,
    drift_amp: 0.20,
    burst_chance: 3,
    rewind_on_hit: false,
    gate_pulse_hz: 2.7,
};

pub const SPEC_INPUT: TitleSpec = TitleSpec {
    id: GAME_ID_INPUT,
    tag: "FOCUS:LOCK",
    url: "https://prangri.dev/play/input/",
    default_rule: "focus.trap(ev) => wcag_212 && esc_release",
    start_caption: "Wave 1: Focus active. Press F/1 to RELEASE keyboard focus trap.",
    captions: [
        "PASS: deterministic Tab order moved across active landmarks.",
        "RELEASE (WCAG 2.1.2): modal focus trap escaped cleanly via Esc.",
        "RELEASE: non-reentrant UiIntent queue rejected re-entry loop.",
        "SCOPE: high-contrast 3 px focus ring pinned on target control.",
        "PASS: gamepad d-pad mapped deterministically to TV grid.",
        "RELEASE: IME composition abort restored caret safely.",
    ],
    presets: [
        "focus.esc() => release_modal_trap(Esc)",
        "focus.ring() => enforce_px(focus_ring >= 3)",
        "focus.queue() => deny(reentrant_ui_intent)",
    ],
    grades: [
        "S+ FOCUS SENTINEL",
        "S WCAG WARDEN",
        "A RING KEEPER",
        "B ACCESSIBLE",
        "C TANGLED",
        "D TRAPPED",
    ],
    penalty_caption: "Penalty: broke valid landmark Tab step (-100).",
    wrong_caption: "Wrong action! Inspect focus-ring silhouette.",
    wave2_caption: "Wave 3: Mixed focus trap, ring, and UiIntent triage active.",
    veil_caption: "Wave 2: KEYBOARD TRAP veil! Press X or Dismiss Veil.",
    veil_clear_caption: "WCAG 2.1.2 Esc release cleared KEYBOARD TRAP veil.",
    wave4_caption: "Wave 4: Choose a focus invariant preset to lock input.",
    mutate_caption: "Trap alert: drawer swallowed Esc and blocked keyboard exit!",
    win_caption: "Input accessible! Copy your daily Focus Rank Summary.",
    lose_caption: "Focus trapped. Press Ignite Focus Ring to retry.",
    breach_caption: "Trap! Keyboard lock bypassed WCAG 2.1.2 guard.",
    bg_rgb: [0.03, 0.08, 0.14],
    bg_focus_rgb: [0.05, 0.12, 0.19],
    arch_rgba: [0.07, 0.16, 0.25, 1.0],
    shield_rgba: [0.20, 0.83, 0.60, 1.0],
    speed_mul: 1.04,
    drift_amp: 0.24,
    burst_chance: 2,
    rewind_on_hit: true,
    gate_pulse_hz: 1.7,
};

impl GameKind {
    pub fn spec(self) -> &'static TitleSpec {
        [
            &SPEC_CAPSULE,
            &SPEC_TILE,
            &SPEC_CONTRAST,
            &SPEC_SEAM,
            &SPEC_TEXT,
            &SPEC_INPUT,
        ][self as usize]
    }

    pub fn id(self) -> u32 {
        self.spec().id
    }

    pub fn from_id(v: u32) -> Option<Self> {
        [
            Self::Capsule,
            Self::Tile,
            Self::Contrast,
            Self::Seam,
            Self::Text,
            Self::Input,
        ]
        .get(v.checked_sub(1)? as usize)
        .copied()
    }
}

const LANE_X: [f32; 3] = [-2.3, 0.0, 2.3];
const GOLD: [f32; 4] = [1.0, 0.88, 0.25, 1.0];
const RED: [f32; 4] = [0.98, 0.24, 0.20, 1.0];
const CYAN: [f32; 4] = [0.22, 0.74, 0.97, 1.0];
const GREEN: [f32; 4] = [0.29, 0.87, 0.50, 1.0];
const SPAWN_Z: f32 = -32.0;
const INTERCEPT_Z: f32 = -2.2;
const BREACH_Z: f32 = 1.6;
const MAX_FLASH_HZ: f32 = 3.0;
const MIN_FLASH_INTERVAL_S: f32 = 1.0 / MAX_FLASH_HZ;

/// Six payload classes grounded in `design/arcade.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayloadKind {
    CleanUtf8,
    ClipboardSpoof,
    ClickjackVeil,
    SignalCycle,
    ContrastDrift,
    IdleTimerViolation,
}

/// Required gate action for each payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Pass,
    Shield,
    Audit,
}

impl PayloadKind {
    pub fn expected_action(self) -> Action {
        use Action as A;
        [A::Pass, A::Shield, A::Shield, A::Audit, A::Audit, A::Shield][self as usize]
    }

    pub fn mesh(self) -> MeshId {
        match self {
            Self::CleanUtf8 => MeshId::HexPrism,
            Self::ClipboardSpoof | Self::SignalCycle | Self::IdleTimerViolation => {
                MeshId::SpikedOctahedron
            }
            Self::ClickjackVeil | Self::ContrastDrift => MeshId::DoubleTorus,
        }
    }

    pub fn points(self) -> i32 {
        [100, 200, 300, 250, 250, 300][self as usize]
    }

    pub fn miss_damage(self) -> i32 {
        [0, 25, 30, 25, 20, 25][self as usize]
    }

    pub fn caption(self) -> &'static str {
        self.caption_for(GameKind::Capsule)
    }

    pub fn caption_for(self, kind: GameKind) -> &'static str {
        kind.spec().captions[self as usize]
    }

    pub fn color(self, cvd: bool, hc: bool) -> [f32; 4] {
        if hc || cvd {
            return match self {
                Self::CleanUtf8 => [0.22, 0.74, 0.97, 1.0],
                Self::ClipboardSpoof | Self::ClickjackVeil | Self::IdleTimerViolation => {
                    [0.97, 0.44, 0.44, 1.0]
                }
                Self::SignalCycle => [0.99, 0.90, 0.54, 1.0],
                Self::ContrastDrift => [0.77, 0.71, 0.99, 1.0],
            };
        }
        match self {
            Self::CleanUtf8 => [0.29, 0.87, 0.50, 1.0],
            Self::ClipboardSpoof | Self::ClickjackVeil | Self::IdleTimerViolation => {
                [0.93, 0.33, 0.49, 1.0]
            }
            Self::SignalCycle => [0.93, 0.61, 0.04, 1.0],
            Self::ContrastDrift => [0.22, 0.74, 0.97, 1.0],
        }
    }
}

/// Verified Wave-4 `StranglerSeam` failover presets mapped to live Rust gate rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeamPreset {
    LockOverlayZ = 0,
    QuarantineClipboard = 1,
    ThrottleIdleZeroHz = 2,
}

impl SeamPreset {
    pub fn from_u8(v: u8) -> Option<Self> {
        let all = [
            Self::LockOverlayZ,
            Self::QuarantineClipboard,
            Self::ThrottleIdleZeroHz,
        ];
        all.get(v as usize).copied()
    }

    pub fn snippet(self) -> &'static str {
        self.snippet_for(GameKind::Capsule)
    }

    pub fn snippet_for(self, kind: GameKind) -> &'static str {
        kind.spec().presets[self as usize]
    }

    pub fn matches(self, kind: PayloadKind) -> bool {
        match self {
            Self::LockOverlayZ => kind == PayloadKind::ClickjackVeil,
            Self::QuarantineClipboard => kind == PayloadKind::ClipboardSpoof,
            Self::ThrottleIdleZeroHz => kind == PayloadKind::IdleTimerViolation,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Payload {
    pub kind: PayloadKind,
    pub lane: u8,
    pub z: f32,
    pub speed: f32,
    pub mutated: bool,
    pub active: bool,
    pub boss_hp: u8,
}

impl Payload {
    fn new(kind: PayloadKind, lane: u8, z: f32, speed: f32, boss_hp: u8) -> Self {
        Self {
            kind,
            lane,
            z,
            speed,
            mutated: boss_hp > 0,
            active: true,
            boss_hp,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Shard {
    x: f32,
    y: f32,
    z: f32,
    vx: f32,
    vy: f32,
    vz: f32,
    life: f32,
    color: [f32; 4],
}

/// Grade lookup matching `design/arcade.md` cutoffs.
pub fn score_grade(score: i32) -> &'static str {
    score_grade_for(GameKind::Capsule, score)
}

pub fn score_grade_for(kind: GameKind, score: i32) -> &'static str {
    let idx = [9_500, 7_500, 5_500, 3_500, 1_500]
        .iter()
        .position(|&min| score >= min)
        .unwrap_or(5);
    kind.spec().grades[idx]
}

/// Playable 4-title Prangri WebGL2 arcade state machine.
pub struct CapsuleGame {
    pub kind: GameKind,
    pub utc_day: u32,
    pub wave: u8,
    pub hp: i32,
    pub score: i32,
    pub focus: i32,
    pub streak: u32,
    pub player_lane: u8,
    pub xray: bool,
    pub veil_active: bool,
    pub veil_shown: bool,
    pub preset_open: bool,
    pub active_preset: Option<SeamPreset>,
    pub game_over: bool,
    pub victory: bool,
    pub cvd_safe: bool,
    pub high_contrast: bool,
    pub reduced_motion: bool,
    pub time_s: f32,
    pub focus_timer: f32,
    pub hitstop_timer: f32,
    pub flash_timer: f32,
    pub flash_cooldown: f32,
    pub ripple: f32,
    pub shield_flash: [f32; 3],
    pub spawn_timer: f32,
    pub wave_cleared_count: u32,
    pub fastest_ms: u32,
    pub perfect_hits: u32,
    pub caption: &'static str,
    rng: SplitMix64,
    pub(crate) shake_timer: f32,
    pub(crate) boss_spawned: bool,
    pub(crate) perfect_timer: f32,
    pub(crate) wave_flash: f32,
    last_hit_lane: u8,
    last_hit_z: f32,
    last_hit_color: [f32; 4],
    cam_x: f32,
    pub(crate) recoil: f32,
    pub(crate) payloads: Vec<Payload>,
    shards: Vec<Shard>,
    last_actions: u8,
}

impl CapsuleGame {
    pub fn new(utc_day: u32, opts: u8) -> Self {
        Self::new_for(GameKind::Capsule, utc_day, opts)
    }

    pub fn new_for(kind: GameKind, utc_day: u32, opts: u8) -> Self {
        let mut rng = SplitMix64::from_daily_seed(kind.id(), utc_day);
        let first = Payload::new(PayloadKind::ClipboardSpoof, 1, -16.0, 3.4, 0);
        let _ = rng.next_u64();
        Self {
            kind,
            utc_day,
            wave: 1,
            hp: 100,
            score: 0,
            focus: 50,
            streak: 0,
            player_lane: 1,
            xray: false,
            veil_active: false,
            veil_shown: false,
            preset_open: false,
            active_preset: None,
            game_over: false,
            victory: false,
            cvd_safe: opts & OPT_CVD_SAFE != 0,
            high_contrast: opts & OPT_HIGH_CONTRAST != 0,
            reduced_motion: opts & OPT_REDUCED_MOTION != 0,
            time_s: 0.0,
            focus_timer: 1.5,
            hitstop_timer: 0.0,
            flash_timer: 0.0,
            flash_cooldown: 0.0,
            ripple: 0.0,
            shield_flash: [0.0; 3],
            spawn_timer: 1.6,
            wave_cleared_count: 0,
            fastest_ms: 999,
            perfect_hits: 0,
            caption: kind.spec().start_caption,
            rng,
            shake_timer: 0.0,
            boss_spawned: false,
            perfect_timer: 0.0,
            wave_flash: 0.0,
            last_hit_lane: 1,
            last_hit_z: INTERCEPT_Z,
            last_hit_color: [0.96, 0.62, 0.04, 1.0],
            cam_x: 0.0,
            recoil: 0.0,
            payloads: vec![first],
            shards: Vec::with_capacity(48),
            last_actions: 0,
        }
    }

    pub fn header_flags(&self) -> u32 {
        [
            (self.xray, HDR_FLAG_XRAY),
            (self.focus_timer > 0.0, HDR_FLAG_FOCUS),
            (self.game_over, HDR_FLAG_GAME_OVER),
            (self.reduced_motion, HDR_FLAG_REDUCED_MOTION),
            (self.veil_active, HDR_FLAG_VEIL_ACTIVE),
            (self.preset_open, HDR_FLAG_PRESET_ACTIVE),
            (self.victory, HDR_FLAG_VICTORY),
        ]
        .into_iter()
        .fold(0, |f, (on, bit)| if on { f | bit } else { f })
    }

    fn trigger_flash(&mut self, amt: f32) {
        if self.reduced_motion || self.flash_cooldown > 0.0 {
            return;
        }
        self.flash_timer = amt.min(0.18);
        self.flash_cooldown = MIN_FLASH_INTERVAL_S;
    }

    fn spawn_shards(&mut self, lane: u8, z: f32, color: [f32; 4]) {
        if self.reduced_motion {
            return;
        }
        let cx = LANE_X[usize::from(lane.min(2))];
        for _ in 0..8 {
            let rx = ((self.rng.next_u32_range(200) as f32) / 100.0) - 1.0;
            let ry = ((self.rng.next_u32_range(160) as f32) / 100.0) + 0.3;
            let rz = ((self.rng.next_u32_range(200) as f32) / 100.0) - 1.0;
            self.shards.push(Shard {
                x: cx,
                y: 0.9,
                z,
                vx: rx * 4.2,
                vy: ry * 3.8,
                vz: rz * 2.5,
                life: 0.55,
                color,
            });
        }
        if self.shards.len() > 48 {
            let extra = self.shards.len() - 48;
            self.shards.drain(0..extra);
        }
    }

    fn target_in_lane(&self, lane: u8) -> Option<usize> {
        self.payloads
            .iter()
            .enumerate()
            .filter(|(_, p)| p.active && p.lane == lane && p.z > INTERCEPT_Z - 14.0)
            .max_by(|(_, a), (_, b)| a.z.total_cmp(&b.z))
            .map(|(i, _)| i)
    }

    fn apply_damage(&mut self, k: PayloadKind, mode: u8, audio: &mut Vec<u8>) {
        let s = self.kind.spec();
        if mode == 2 {
            self.score = (self.score - 100).max(0);
        } else {
            self.hp = (self.hp - k.miss_damage()).max(0);
        }
        self.streak = 0;
        if !self.reduced_motion {
            self.shake_timer = 0.14;
        }
        self.trigger_flash(0.18);
        audio.push(if mode == 0 {
            AudioCue::BreachWarn as u8
        } else {
            AudioCue::PenaltyBuzz as u8
        });
        self.caption = [s.breach_caption, s.wrong_caption, s.penalty_caption][mode as usize];
        if self.hp <= 0 {
            self.finish(false);
        }
    }

    pub fn apply_action(&mut self, action: Action, audio: &mut Vec<u8>) {
        if self.game_over || self.veil_active {
            return;
        }
        let lane = self.player_lane;
        self.shield_flash[usize::from(lane.min(2))] = 1.0;
        let Some(idx) = self.target_in_lane(lane) else {
            return;
        };
        let p = self.payloads[idx];
        let correct = p.kind.expected_action() == action;
        let color = p.kind.color(self.cvd_safe, self.high_contrast);
        if correct {
            self.streak = self.streak.saturating_add(1);
            let mult = self.streak.min(4) as i32;
            let focus_bonus = if self.focus_timer > 0.0 { 50 } else { 0 };
            let perfect = (INTERCEPT_Z - 2.2..=INTERCEPT_Z + 0.6).contains(&p.z);
            let clutch = !perfect && p.z > INTERCEPT_Z + 0.6 && p.kind.miss_damage() > 0;
            let pb = if self.perfect_hits >= 2 { 250 } else { 150 };
            let perf_bonus = if perfect { pb } else { 0 };
            self.score +=
                p.kind.points() * mult + focus_bonus + perf_bonus + if clutch { 100 } else { 0 };
            let fb = if perfect {
                10
            } else if clutch {
                15
            } else {
                0
            };
            self.focus = (self.focus + 25 + fb).min(100);
            if self.streak.is_multiple_of(10) {
                self.score += 300;
                self.focus = 100;
                for sl in 0..3u8 {
                    self.spawn_shards(sl, INTERCEPT_Z - 1.5, GOLD);
                }
            }
            let react_ms = ((BREACH_Z - p.z).max(0.1) * 45.0) as u32;
            self.fastest_ms = self.fastest_ms.min(react_ms.max(80));
            self.caption = p.kind.caption_for(self.kind);
            self.hitstop_timer = 0.04;
            self.ripple = 0.02;
            self.recoil = 1.0;
            (self.last_hit_lane, self.last_hit_z, self.last_hit_color) = (lane, p.z, color);
            if perfect {
                self.perfect_timer = 0.45;
                self.perfect_hits += 1;
                audio.push(AudioCue::PresetApply as u8);
                self.spawn_shards(lane, p.z, [1.0, 0.92, 0.45, 1.0]);
                if self.streak >= 6 {
                    if self.hp < 100 {
                        self.hp = (self.hp + 5).min(100);
                    }
                    for sf in &mut self.shield_flash {
                        *sf = sf.max(0.45);
                    }
                    for (oi, other) in self.payloads.iter_mut().enumerate() {
                        if oi != idx
                            && other.active
                            && other.boss_hp == 0
                            && other.z > SPAWN_Z + 3.0
                        {
                            other.z = (other.z - 1.4).max(SPAWN_Z);
                        }
                    }
                }
            } else if clutch {
                audio.push(AudioCue::PresetApply as u8);
                self.spawn_shards(lane, p.z, [0.85, 0.96, 1.0, 1.0]);
            }
            if p.boss_hp > 1 {
                self.payloads[idx].boss_hp -= 1;
                if self.payloads[idx].boss_hp == 1 {
                    self.payloads[idx].speed *= 1.25;
                    self.ripple = 0.02;
                    if !self.reduced_motion {
                        self.shake_timer = 0.14;
                    }
                    for bl in 0..3u8 {
                        self.spawn_shards(bl, p.z, GOLD);
                    }
                }
                self.payloads[idx].lane = (p.lane + 1) % 3;
                let nl = usize::from((p.lane + 1) % 3);
                self.shield_flash[nl] = self.shield_flash[nl].max(0.85);
                self.payloads[idx].z = (p.z - 6.5).max(SPAWN_Z);
                self.score += 400;
                self.spawn_shards(lane, p.z, color);
                audio.push(AudioCue::ShieldSlam as u8);
            } else if p.boss_hp == 1 {
                self.payloads[idx].active = false;
                self.payloads[idx].boss_hp = 0;
                self.score += 1_000;
                self.wave_cleared_count += 2;
                for bl in 0..3u8 {
                    self.spawn_shards(bl, p.z, color);
                }
                audio.push(AudioCue::WaveClear as u8);
                self.advance_wave_if_ready(audio);
            } else {
                self.payloads[idx].active = false;
                self.wave_cleared_count += 1;
                if self.kind.spec().rewind_on_hit {
                    for other in &mut self.payloads {
                        if other.active && other.z > SPAWN_Z + 4.0 {
                            other.z = (other.z - 2.4).max(SPAWN_Z);
                        }
                    }
                }
                self.spawn_shards(lane, p.z, color);
                audio.push(match action {
                    Action::Shield => AudioCue::ShieldSlam as u8,
                    Action::Pass => AudioCue::PassLock as u8,
                    Action::Audit => AudioCue::AuditStasis as u8,
                });
                self.advance_wave_if_ready(audio);
            }
            self.trigger_flash(0.16);
        } else {
            self.payloads[idx].active = false;
            let mode = if p.kind == PayloadKind::CleanUtf8 {
                2
            } else {
                1
            };
            self.apply_damage(p.kind, mode, audio);
        }
    }

    fn advance_wave_if_ready(&mut self, audio: &mut Vec<u8>) {
        let next = match (self.wave, self.wave_cleared_count) {
            (1, 2..) => Some(2),
            (2, 7..) => Some(3),
            (3, 13..) => Some(4),
            (4, 20..) => {
                self.finish(true);
                audio.push(AudioCue::WaveClear as u8);
                None
            }
            _ => None,
        };
        if let Some(w) = next {
            self.wave = w;
            self.focus = (self.focus + 25).min(100);
            if self.streak >= 4 && self.hp < 100 {
                self.hp = (self.hp + 10).min(100);
            }
            audio.push(AudioCue::WaveClear as u8);
            self.wave_flash = 1.0;
            self.ripple = 0.02;
            for wl in 0..3u8 {
                self.spawn_shards(wl, INTERCEPT_Z - 2.0, GOLD);
            }
            self.trigger_flash(0.14);
            if w == 2 && !self.veil_shown {
                self.veil_shown = true;
                self.veil_active = true;
                self.caption = self.kind.spec().veil_caption;
            } else if w == 4 {
                self.preset_open = true;
                self.caption = self.kind.spec().wave4_caption;
            } else {
                self.caption = self.kind.spec().wave2_caption;
            }
        }
    }

    pub fn apply_preset(&mut self, preset: SeamPreset, audio: &mut Vec<u8>) {
        if self.game_over || self.active_preset.is_some() {
            return;
        }
        self.active_preset = Some(preset);
        self.preset_open = false;
        self.score += 350;
        self.caption = preset.snippet_for(self.kind);
        audio.push(AudioCue::PresetApply as u8);
        let mut cleared = 0u32;
        for p in &mut self.payloads {
            if p.active && p.boss_hp == 0 && preset.matches(p.kind) {
                p.active = false;
                cleared += 1;
            }
        }
        self.wave_cleared_count += cleared;
        self.advance_wave_if_ready(audio);
    }

    fn finish(&mut self, won: bool) {
        self.game_over = true;
        self.victory = won;
        if won {
            self.score += self.hp * 10 + if self.hp == 100 { 500 } else { 0 };
            self.ripple = 0.02;
            for lane in 0..3u8 {
                self.spawn_shards(lane, INTERCEPT_Z - 3.0, GOLD);
            }
            self.caption = self.kind.spec().win_caption;
        } else {
            self.caption = self.kind.spec().lose_caption;
        }
    }

    fn spawn_wave_payload(&mut self) {
        if self.wave == 4 && !self.boss_spawned {
            self.boss_spawned = true;
            let speed = 3.4 * self.kind.spec().speed_mul;
            self.payloads.push(Payload::new(
                PayloadKind::ClickjackVeil,
                1,
                SPAWN_Z,
                speed,
                3,
            ));
            return;
        }
        use PayloadKind as P;
        const K: [P; 6] = [
            P::CleanUtf8,
            P::ClipboardSpoof,
            P::ClickjackVeil,
            P::ContrastDrift,
            P::SignalCycle,
            P::IdleTimerViolation,
        ];
        let lane = self.rng.next_u32_range(3) as u8;
        let roll = self.rng.next_u32_range(6) as usize;
        let kind = K[match self.wave {
            1 => usize::from(!roll.is_multiple_of(3)),
            2 => [0, 1, 2][roll % 3],
            3 => [0, 1, 3, 4, 5, 2][roll],
            _ => [2, 1, 5, 0, 4, 3][roll],
        }];
        let speed = (4.2 + f32::from(self.wave) * 1.15) * self.kind.spec().speed_mul;
        self.payloads
            .push(Payload::new(kind, lane, SPAWN_Z, speed, 0));
        if self.wave >= 2
            && self.payloads.iter().filter(|p| p.active).count() < 4
            && self.rng.next_u32_range(8) < u32::from(self.kind.spec().burst_chance)
        {
            self.payloads
                .push(Payload::new(kind, (lane + 1) % 3, SPAWN_Z - 4.5, speed, 0));
        }
    }

    pub fn tick(&mut self, dt_s: f32, input: InputState, audio: &mut Vec<u8>) {
        let dt_s = if dt_s.is_finite() && dt_s > 0.0 {
            dt_s
        } else {
            0.0
        };
        self.cvd_safe = input.options & OPT_CVD_SAFE != 0;
        self.high_contrast = input.options & OPT_HIGH_CONTRAST != 0;
        self.reduced_motion = input.options & OPT_REDUCED_MOTION != 0;
        if input.options & OPT_RESTART != 0 {
            *self = Self::new_for(self.kind, self.utc_day, input.options);
            return;
        }
        let rising = input.actions & !self.last_actions;
        self.last_actions = input.actions;
        if rising & IN_XRAY != 0 {
            if self.veil_active {
                self.veil_active = false;
                self.caption = self.kind.spec().veil_clear_caption;
            } else {
                self.xray = !self.xray;
            }
        }
        if rising & IN_DISMISS != 0 {
            self.veil_active = false;
            self.xray = false;
        }
        if let Some(p) = SeamPreset::from_u8(input.preset_choice) {
            self.apply_preset(p, audio);
        }
        if input.lane_click <= 2 {
            self.player_lane = input.lane_click;
        }
        if rising & IN_LEFT != 0 {
            self.player_lane = self.player_lane.saturating_sub(1);
        }
        if rising & IN_RIGHT != 0 {
            self.player_lane = (self.player_lane + 1).min(2);
        }
        if rising & IN_FOCUS != 0 && self.focus >= 50 && self.focus_timer <= 0.0 && !self.game_over
        {
            self.focus -= 50;
            self.focus_timer = 2.5;
            self.ripple = 0.02;
            self.shield_flash[usize::from(self.player_lane.min(2))] = 1.0;
            for p in &mut self.payloads {
                if p.active && p.boss_hp == 0 && p.lane == self.player_lane && p.z > SPAWN_Z + 2.0 {
                    p.z = (p.z - 1.5).max(SPAWN_Z);
                }
            }
            audio.push(AudioCue::FocusEnter as u8);
        }
        if rising & IN_SHIELD != 0 {
            self.apply_action(Action::Shield, audio);
        } else if rising & IN_PASS != 0 {
            self.apply_action(Action::Pass, audio);
        } else if rising & IN_AUDIT != 0 {
            self.apply_action(Action::Audit, audio);
        }

        if self.hitstop_timer > 0.0 {
            self.hitstop_timer = (self.hitstop_timer - dt_s).max(0.0);
            return;
        }
        let target_cx = LANE_X[usize::from(self.player_lane.min(2))] * 0.30;
        self.cam_x += (target_cx - self.cam_x) * (dt_s * 12.0).min(1.0);
        self.shake_timer = (self.shake_timer - dt_s).max(0.0);
        self.perfect_timer = (self.perfect_timer - dt_s).max(0.0);
        self.wave_flash = (self.wave_flash - dt_s * 1.6).max(0.0);
        self.recoil = (self.recoil - dt_s * 6.0).max(0.0);
        self.flash_timer = (self.flash_timer - dt_s).max(0.0);
        self.flash_cooldown = (self.flash_cooldown - dt_s).max(0.0);
        if self.ripple > 0.0 {
            let nr = self.ripple + dt_s * 1.9;
            self.ripple = if nr >= 1.0 { 0.0 } else { nr };
        }
        for sf in &mut self.shield_flash {
            *sf = (*sf - dt_s * 3.0).max(0.0);
        }
        let scale = if self.focus_timer > 0.0 {
            self.focus_timer = (self.focus_timer - dt_s).max(0.0);
            0.35
        } else {
            1.0
        };
        let eff_dt = dt_s * scale;
        self.time_s += eff_dt;
        for sh in &mut self.shards {
            sh.x += sh.vx * eff_dt;
            sh.y += sh.vy * eff_dt;
            sh.z += sh.vz * eff_dt;
            sh.vy -= 9.5 * eff_dt;
            sh.life -= dt_s;
        }
        self.shards.retain(|s| s.life > 0.0);
        if self.game_over || self.xray || self.veil_active {
            return;
        }

        self.spawn_timer -= eff_dt;
        if self.spawn_timer <= 0.0 && self.payloads.iter().filter(|p| p.active).count() < 5 {
            self.spawn_wave_payload();
            self.spawn_timer = (2.2 - f32::from(self.wave) * 0.3).max(0.85);
        }

        let preset = self.active_preset;
        for i in 0..self.payloads.len() {
            if !self.payloads[i].active {
                continue;
            }
            self.payloads[i].z += self.payloads[i].speed * eff_dt;
            if self.payloads[i].kind == PayloadKind::ClickjackVeil
                && !self.payloads[i].mutated
                && self.payloads[i].z > -15.0
            {
                self.payloads[i].mutated = true;
                self.caption = self.kind.spec().mutate_caption;
            }
            if let Some(pr) = preset
                && self.payloads[i].boss_hp == 0
                && pr.matches(self.payloads[i].kind)
                && self.payloads[i].z > INTERCEPT_Z - 4.0
            {
                let p = self.payloads[i];
                let col = p.kind.color(self.cvd_safe, self.high_contrast);
                self.payloads[i].active = false;
                self.score += p.kind.points();
                self.wave_cleared_count += 1;
                self.spawn_shards(p.lane, p.z, col);
                self.shield_flash[usize::from(p.lane.min(2))] = 0.85;
                self.recoil = 0.7;
                self.ripple = 0.02;
                (self.last_hit_lane, self.last_hit_z, self.last_hit_color) = (p.lane, p.z, col);
                audio.push(AudioCue::ShieldSlam as u8);
                continue;
            }
            if self.payloads[i].z >= BREACH_Z {
                let kind = self.payloads[i].kind;
                self.payloads[i].active = false;
                if kind == PayloadKind::CleanUtf8 {
                    self.score += 50;
                } else {
                    self.apply_damage(kind, 0, audio);
                }
            }
        }
        self.payloads.retain(|p| p.active);
        self.advance_wave_if_ready(audio);
    }

    pub fn emit_draw_commands(&self, out: &mut Vec<u8>, aspect: f32) -> u32 {
        let aspect = if aspect.is_finite() && aspect > 0.0 {
            aspect
        } else {
            1.0
        };
        let mut draws = 0u32;
        let spec = self.kind.spec();
        let bg = if self.xray {
            [0.01f32, 0.05, 0.12]
        } else if self.focus_timer > 0.0 {
            spec.bg_focus_rgb
        } else {
            spec.bg_rgb
        };
        out.push(CmdOp::Clear as u8);
        for c in bg {
            push_f32(out, c);
        }

        let t = self.time_s;
        let boss = self.payloads.iter().find(|p| p.active && p.boss_hp > 0);
        let (boss_on, boss_near) = (boss.is_some(), boss.is_some_and(|p| p.z > -10.0));
        let overdrive = self.streak >= 6;
        let (shx, roll, fov, z_kick, cam_y) = if self.reduced_motion {
            (0.0, 0.0, 0.92, 0.0, 3.6)
        } else {
            let (shx, shy) = if self.shake_timer > 0.0 {
                let amp = self.shake_timer / 0.14;
                ((t * 65.0).sin() * 0.16 * amp, (t * 52.0).cos() * 0.10 * amp)
            } else if boss_near {
                ((t * 48.0).sin() * 0.035, (t * 41.0).cos() * 0.025)
            } else {
                (0.0, 0.0)
            };
            let roll = (LANE_X[usize::from(self.player_lane.min(2))] * 0.30 - self.cam_x) * 0.08;
            let fov = if overdrive { 0.98 } else { 0.92 } + (self.perfect_timer / 0.45) * 0.04;
            let z_kick = -self.recoil * 0.35 - if self.focus_timer > 0.0 { 0.45 } else { 0.0 }
                + self.wave_flash * 0.35;
            let y = 3.6 + shy - if boss_on { 0.18 } else { 0.0 };
            (shx, roll, fov, z_kick, y)
        };
        let (rs, rc) = roll.sin_cos();
        let eye = Vec3::new(self.cam_x + shx, cam_y, 7.6 + z_kick);
        let vp = Mat4::perspective(fov, aspect, 0.2, 80.0).combine(Mat4::look_at(
            eye,
            Vec3::new(0.0, 0.8, -12.0),
            Vec3::new(rs, rc, 0.0),
        ));
        out.push(CmdOp::SetCamera as u8);
        for v in vp.0 {
            push_f32(out, v);
        }
        for v in [eye.x, eye.y, eye.z, self.time_s, self.ripple] {
            push_f32(out, v);
        }

        let mode = if self.xray { 1u8 } else { 0u8 };
        let mut draw = |mesh: MeshId, m: Mat4, col: [f32; 4], mat: [f32; 4]| {
            out.push(CmdOp::DrawMesh as u8);
            out.push(mesh as u8);
            out.push(mode);
            for v in m.0 {
                push_f32(out, v);
            }
            for v in col {
                push_f32(out, v);
            }
            for v in mat {
                push_f32(out, v);
            }
            draws += 1;
        };

        draw(
            MeshId::FloorGrid,
            Mat4::translation(0.0, 0.0, -14.0),
            [0.04, 0.13, 0.20, 1.0],
            [0.25, 0.65, 0.0, 0.0],
        );
        let danger = self.hp <= 30;
        let breached = self.game_over && !self.victory;
        let arch_col = if breached {
            [0.28, 0.06, 0.08, 1.0]
        } else if danger {
            [0.30, 0.09, 0.12, 1.0]
        } else {
            spec.arch_rgba
        };
        let arch_speed = if overdrive {
            2.8
        } else {
            1.4 + f32::from(self.wave.saturating_sub(1)) * 0.35
        };
        let arch_em = if self.xray {
            0.3
        } else {
            (if overdrive || danger { 0.12 } else { 0.05 })
                + (self.time_s * spec.gate_pulse_hz).sin().abs() * 0.08
                + self.wave_flash * 0.45
        };
        for i in 0..5 {
            let z = -34.0 + i as f32 * 8.5 + (self.time_s * arch_speed) % 8.5;
            draw(
                MeshId::FrameArch,
                Mat4::translation(0.0, 0.0, z),
                arch_col,
                [0.65, 0.35, arch_em, 0.0],
            );
        }
        for rx in [-3.4f32, -1.15, 1.15, 3.4] {
            draw(
                MeshId::GuideRail,
                Mat4::translation(rx, 0.05, -14.0),
                [0.22, 0.74, 0.97, 1.0],
                [0.9, 0.2, 0.18, 0.0],
            );
        }
        let (sp_col, sp_em) = match (self.victory, danger || boss_on, overdrive) {
            (true, _, _) => (GREEN, 0.78),
            (_, true, _) => ([1.0, 0.22, 0.18, 1.0], 0.78),
            (_, _, true) => ([1.0, 0.86, 0.25, 1.0], 0.78),
            _ => (spec.shield_rgba, 0.32 + self.wave_flash * 0.5),
        };
        draw(
            MeshId::GuideRail,
            Mat4::trs([0.0, 4.28, -14.0], [2.4, 1.2, 1.0]),
            sp_col,
            [0.9, 0.15, sp_em, self.flash_timer * 3.0],
        );
        for wi in 0..4u8 {
            let wx = (f32::from(wi) - 1.5) * 0.72;
            let wnum = wi + 1;
            let (wcol, wem) = if wnum < self.wave || self.victory {
                (GREEN, 0.82)
            } else if wnum == self.wave {
                (if boss_on { RED } else { GOLD }, 0.88)
            } else {
                ([0.18, 0.24, 0.34, 1.0], 0.14)
            };
            draw(
                MeshId::HexPrism,
                Mat4::trs([wx, 4.48, INTERCEPT_Z], [0.22, 0.12, 0.22]),
                wcol,
                [0.88, 0.18, wem, self.flash_timer * 3.0],
            );
        }
        if overdrive || danger {
            let c_col = if danger { RED } else { GOLD };
            for cx in [-3.85f32, 3.85] {
                draw(
                    MeshId::GuideRail,
                    Mat4::trs([cx, 2.45, -14.0], [1.6, 1.4, 1.0]),
                    c_col,
                    [0.9, 0.15, 0.82, self.flash_timer * 3.0],
                );
            }
        }
        let hp_f = (self.hp.clamp(0, 100) as f32) / 100.0;
        let foc_f = (self.focus.clamp(0, 100) as f32) / 100.0;
        let hp_col = match (danger, hp_f > 0.6) {
            (true, _) => RED,
            (_, true) => GREEN,
            _ => [0.98, 0.75, 0.14, 1.0],
        };
        let foc_col = match (self.focus_timer > 0.0, self.focus >= 50) {
            (true, _) => CYAN,
            (_, true) => GOLD,
            _ => [0.28, 0.48, 0.68, 1.0],
        };
        let f_em = if self.focus >= 50 { 0.82 } else { 0.42 };
        let h_em = if danger { 0.88 } else { 0.52 };
        for (gx, frac, gcol, em) in [
            (-3.72f32, hp_f, hp_col, h_em),
            (3.72f32, foc_f, foc_col, f_em),
        ] {
            let h = (frac * 1.9).max(0.08);
            draw(
                MeshId::HexPrism,
                Mat4::trs([gx, 0.15 + h * 0.5, -5.5], [0.14, h, 0.14]),
                gcol,
                [0.85, 0.2, em, self.flash_timer * 3.0],
            );
        }
        if self.active_preset.is_some() {
            draw(
                MeshId::DoubleTorus,
                Mat4::trrs([0.0, 3.75, INTERCEPT_Z], t * 2.2, 1.57, [1.35, 1.35, 0.45]),
                GREEN,
                [0.9, 0.14, 0.82, self.flash_timer * 3.0],
            );
        }
        let lock_idx = self.target_in_lane(self.player_lane);
        let lock_perfect = lock_idx
            .is_some_and(|i| (INTERCEPT_Z - 2.2..=INTERCEPT_Z + 0.6).contains(&self.payloads[i].z));
        let mut lane_warn = [0.0f32; 3];
        for p in &self.payloads {
            if p.active && p.kind.miss_damage() > 0 && p.z > -8.5 {
                let li = usize::from(p.lane.min(2));
                lane_warn[li] = lane_warn[li].max(((p.z + 8.5) / 6.3).clamp(0.0, 1.0));
            }
        }
        for (i, &lx) in LANE_X.iter().enumerate() {
            let sel = i == usize::from(self.player_lane.min(2));
            let flash = self.shield_flash[i];
            let warn = lane_warn[i];
            let w_pulse = warn
                * if self.reduced_motion {
                    0.4
                } else {
                    0.45 + 0.45 * (t * 12.0).sin().abs()
                };
            let col = if sel && lock_perfect {
                GOLD
            } else if sel {
                spec.shield_rgba
            } else if warn > 0.25 {
                RED
            } else {
                [0.14, 0.28, 0.38, 1.0]
            };
            let z_off = if sel { self.recoil * 0.22 } else { 0.0 };
            let z = INTERCEPT_Z + z_off;
            let sh_y = match (breached, sel) {
                (true, _) => 0.15,
                (_, true) => 1.0,
                _ => 0.28 + warn * 0.42,
            };
            let sh_em = match (sel, lock_perfect, overdrive) {
                (true, true, _) => 0.85,
                (true, _, true) => 0.58,
                (true, _, _) => 0.38,
                _ => 0.06 + w_pulse * 0.60,
            };
            draw(
                MeshId::ShieldWall,
                Mat4::trs([lx, 0.0, z], [1.0, sh_y, 1.0]),
                col,
                [0.8, 0.25, sh_em, flash.max(w_pulse)],
            );
            if sel {
                draw(
                    MeshId::GuideRail,
                    Mat4::trs([lx, 0.03, -14.0], [2.6, 0.14, 1.0]),
                    col,
                    [0.85, 0.2, if lock_perfect { 0.78 } else { 0.36 }, flash],
                );
                for b in 0..self.streak.min(4) {
                    let bx = lx + (b as f32 - 1.5) * 0.42;
                    let by = 2.15 + (t * 3.2 + b as f32).sin() * 0.08;
                    draw(
                        MeshId::HexPrism,
                        Mat4::trs([bx, by, z], [0.18, 0.18, 0.18]),
                        spec.shield_rgba,
                        [0.8, 0.2, 0.65, flash],
                    );
                }
                if self.focus_timer > 0.0 {
                    draw(
                        MeshId::DoubleTorus,
                        Mat4::trrs([lx, 0.9, z], t * 1.4, 0.0, [1.65; 3]),
                        CYAN,
                        [0.85, 0.18, 0.72, 0.0],
                    );
                }
                for sx in [-1.06f32, 1.06] {
                    draw(
                        MeshId::HexPrism,
                        Mat4::trs([lx + sx, 0.72, z], [0.14, 1.35, 0.14]),
                        col,
                        [0.9, 0.18, if lock_perfect { 0.9 } else { 0.45 }, flash],
                    );
                }
                if self.perfect_hits >= 2 && !self.victory {
                    draw(
                        MeshId::DoubleTorus,
                        Mat4::trrs([lx, 2.38, z], t * 3.4, 0.35, [0.55; 3]),
                        GOLD,
                        [0.92, 0.14, 0.9, flash],
                    );
                }
            }
            if flash > 0.08 && !self.reduced_motion {
                let rs = 0.85 + (1.0 - flash) * 1.15;
                draw(
                    MeshId::DoubleTorus,
                    Mat4::trrs([lx, 0.85, z], 0.0, 1.57, [rs, rs, rs * 0.35]),
                    col,
                    [0.9, 0.15, flash * 0.9, flash],
                );
            }
            if self.victory {
                draw(
                    MeshId::DoubleTorus,
                    Mat4::trrs([lx, 2.6, INTERCEPT_Z], t * 2.0 + i as f32, 0.0, [0.85; 3]),
                    GOLD,
                    [0.92, 0.14, 0.9, 0.0],
                );
            }
        }
        if self.focus_timer > 0.0 && !self.reduced_motion {
            let fz = -6.0 - ((t * 9.0) % 20.0);
            draw(
                MeshId::DoubleTorus,
                Mat4::trrs([0.0, 1.9, fz], t * 1.6, 1.57, [3.2, 2.4, 0.35]),
                CYAN,
                [0.9, 0.14, 0.72, 0.0],
            );
        }
        if self.wave_flash > 0.05 && !self.reduced_motion {
            let wf = self.wave_flash;
            let wz = INTERCEPT_Z - (1.0 - wf) * 26.0;
            let ws = 2.6 + (1.0 - wf) * 1.4;
            draw(
                MeshId::DoubleTorus,
                Mat4::trrs([0.0, 1.85, wz], 0.0, 1.57, [ws, ws, 0.55]),
                GOLD,
                [0.92, 0.14, 0.92 * wf, wf],
            );
        }
        if self.recoil > 0.12 && !self.reduced_motion {
            let blen = ((INTERCEPT_Z - self.last_hit_z).abs() / 44.0).max(0.03);
            draw(
                MeshId::GuideRail,
                Mat4::trs(
                    [
                        LANE_X[usize::from(self.last_hit_lane.min(2))],
                        0.95,
                        (INTERCEPT_Z + self.last_hit_z) * 0.5,
                    ],
                    [1.8 * self.recoil, 1.4 * self.recoil, blen],
                ),
                self.last_hit_color,
                [0.9, 0.12, 0.95, 1.0],
            );
        }
        for (idx, p) in self.payloads.iter().enumerate() {
            if !p.active {
                continue;
            }
            let x = LANE_X[usize::from(p.lane.min(2))];
            let weave = if self.reduced_motion {
                0.0
            } else {
                (self.time_s * 2.4 + p.z * 0.28).sin() * spec.drift_amp
            };
            let bob = (self.time_s * 3.0 + p.z * 0.2).sin() * 0.14;
            let rot = match p.kind.mesh() {
                MeshId::SpikedOctahedron => Mat4::rotate_y(self.time_s * 3.4 + p.z * 0.2)
                    .combine(Mat4::rotate_x((self.time_s * 2.2).sin() * 0.35)),
                MeshId::DoubleTorus => Mat4::rotate_y(self.time_s * 1.9 + p.z * 0.15)
                    .combine(Mat4::rotate_x(self.time_s * 2.3)),
                _ => Mat4::rotate_y(self.time_s * 0.85 + p.z * 0.12).combine(Mat4::rotate_x(0.18)),
            };
            let col = p.kind.color(self.cvd_safe, self.high_contrast);
            let sc = if p.boss_hp > 0 { 1.65 } else { 1.0 };
            let pt = [x + weave, 0.95 + bob, p.z];
            let pos = Mat4::translation(pt[0], pt[1], pt[2]);
            draw(
                p.kind.mesh(),
                pos.combine(rot).combine(Mat4::scale(sc, sc, sc)),
                col,
                [0.55, 0.28, 0.24, self.flash_timer * 4.0],
            );
            if p.z < -27.5 && !self.reduced_motion {
                let e = ((p.z - SPAWN_Z) / 4.5).clamp(0.0, 1.0);
                let ps = 1.65 - e * 0.85;
                draw(
                    MeshId::DoubleTorus,
                    Mat4::trrs([x, 0.95, SPAWN_Z + 1.2], t * 5.0, 1.57, [ps, ps, 0.35]),
                    col,
                    [0.9, 0.14, (1.0 - e) * 0.9, 0.0],
                );
            }
            let in_perf = (INTERCEPT_Z - 2.2..=INTERCEPT_Z + 0.6).contains(&p.z);
            draw(
                MeshId::HexPrism,
                Mat4::trs([x + weave, 0.03, p.z], [sc * 0.92, 0.04, sc * 0.92]),
                if in_perf { [1.0, 0.88, 0.25, 1.0] } else { col },
                [0.75, 0.25, if in_perf { 0.85 } else { 0.35 }, 0.0],
            );
            if Some(idx) == lock_idx {
                let pulse = if self.reduced_motion {
                    0.0
                } else {
                    (t * 14.0).sin() * 0.08
                };
                let r_sc = (if p.boss_hp > 0 {
                    2.2
                } else if in_perf {
                    1.15
                } else {
                    1.38
                }) + pulse;
                let r_col = if in_perf { GOLD } else { CYAN };
                let lry = t * if in_perf { 4.2 } else { 1.8 };
                draw(
                    MeshId::DoubleTorus,
                    Mat4::trrs(pt, lry, 0.75, [r_sc; 3]),
                    r_col,
                    [0.9, 0.15, if in_perf { 0.95 } else { 0.55 }, 0.0],
                );
                let slen = ((INTERCEPT_Z - p.z).abs() / 44.0).max(0.02);
                draw(
                    MeshId::GuideRail,
                    Mat4::trs(
                        [x + weave * 0.5, 0.07, (INTERCEPT_Z + p.z) * 0.5],
                        [if in_perf { 1.35 } else { 0.75 }, 0.6, slen],
                    ),
                    r_col,
                    [0.9, 0.12, if in_perf { 0.92 } else { 0.55 }, 0.0],
                );
            }
            if p.mutated && p.boss_hp == 0 {
                draw(
                    MeshId::DoubleTorus,
                    Mat4::trrs(pt, -self.time_s * 5.2, self.time_s * 3.6, [1.12; 3]),
                    [0.98, 0.35, 0.22, 1.0],
                    [0.9, 0.16, 0.85, self.flash_timer * 4.0],
                );
            }
            if p.boss_hp > 0 {
                draw(
                    MeshId::DoubleTorus,
                    Mat4::trrs(pt, -self.time_s * 2.2, 0.0, [1.9; 3]),
                    [0.98, 0.78, 0.22, 1.0],
                    [0.9, 0.15, 0.65, 0.0],
                );
                for bp in 0..p.boss_hp {
                    let bx = (f32::from(bp) - (f32::from(p.boss_hp) - 1.0) * 0.5) * 0.62;
                    draw(
                        MeshId::HexPrism,
                        Mat4::trrs([pt[0] + bx, 2.55 + bob, p.z], t * 3.0, 0.0, [0.24; 3]),
                        [0.98, 0.35, 0.25, 1.0],
                        [0.85, 0.2, 0.75, self.flash_timer * 4.0],
                    );
                }
                draw(
                    MeshId::SpikedOctahedron,
                    Mat4::trrs([pt[0], 3.18 + bob, p.z], -self.time_s * 4.5, 0.0, [0.36; 3]),
                    [1.0, 0.28, 0.22, 1.0],
                    [0.92, 0.14, 0.9, self.flash_timer * 4.0],
                );
                if p.z > -16.0 && !self.reduced_motion {
                    let tlen = ((BREACH_Z - p.z).abs() / 44.0).max(0.02);
                    draw(
                        MeshId::GuideRail,
                        Mat4::trs(
                            [x + weave, 0.95 + bob, (p.z + BREACH_Z) * 0.5],
                            [1.25, 1.1, tlen],
                        ),
                        [1.0, 0.22, 0.18, 1.0],
                        [0.92, 0.12, 0.92, self.flash_timer * 4.0],
                    );
                }
                if p.boss_hp == 1 {
                    draw(
                        MeshId::DoubleTorus,
                        Mat4::trrs(pt, t * 5.0, 1.57, [2.35; 3]),
                        [1.0, 0.24, 0.18, 1.0],
                        [0.92, 0.12, 0.95, self.flash_timer * 4.0],
                    );
                    if !self.reduced_motion {
                        for s in [-1.0f32, 1.0] {
                            let a = t * 4.5 + if s > 0.0 { core::f32::consts::PI } else { 0.0 };
                            let (ox, oz) = (pt[0] + a.cos() * 1.45, p.z + a.sin() * 1.45);
                            draw(
                                MeshId::SpikedOctahedron,
                                Mat4::trrs(
                                    [ox, pt[1] + 0.35, oz],
                                    -t * 6.0 * s,
                                    t * 3.0,
                                    [0.32; 3],
                                ),
                                GOLD,
                                [0.92, 0.14, 0.92, self.flash_timer * 4.0],
                            );
                        }
                    }
                }
            }
        }
        for s in &self.shards {
            let rot = Mat4::rotate_y(s.life * 8.0).combine(Mat4::rotate_x(s.life * 6.0));
            draw(
                MeshId::Shard,
                Mat4::translation(s.x, s.y, s.z).combine(rot),
                s.color,
                [0.8, 0.2, 0.5, 0.0],
            );
        }
        if !self.reduced_motion {
            let m_col = match (danger, overdrive) {
                (true, _) => RED,
                (_, true) => GOLD,
                _ => CYAN,
            };
            for m in 0..6u32 {
                let mf = m as f32;
                let mx = if m % 2 == 0 { -3.15 } else { 3.15 } + (t * 1.4 + mf).sin() * 0.35;
                let my = 1.45 + (t * 1.9 + mf * 1.3).cos() * 0.65;
                let mz = -4.0 - ((mf * 4.8 + t * (2.2 + mf * 0.25)) % 28.0);
                draw(
                    MeshId::Shard,
                    Mat4::trrs([mx, my, mz], t * 2.5 + mf, 0.0, [0.38; 3]),
                    m_col,
                    [0.85, 0.2, 0.65, 0.0],
                );
            }
        }
        draws
    }

    pub fn hud_json(&self) -> String {
        let date = format_utc_day(self.utc_day);
        let spec = self.kind.spec();
        let grade = score_grade_for(self.kind, self.score);
        let rule = self
            .active_preset
            .map(|p| p.snippet_for(self.kind))
            .unwrap_or(spec.default_rule);
        let summary = format!(
            "PRANGRI {} {date} | {grade} | Score {} | Streak {} | Perfect {} | Fastest {} ms | {}",
            spec.tag, self.score, self.streak, self.perfect_hits, self.fastest_ms, spec.url
        );
        let boss_hp = self
            .payloads
            .iter()
            .fold(0u8, |m, p| if p.active { m.max(p.boss_hp) } else { m });
        let focus_on = self.focus_timer > 0.0;
        let overdrive = self.streak >= 6;
        let perfect = self.perfect_timer > 0.0;
        let mult = self.streak.clamp(1, 4);
        let (w, hp, sc, fc) = (self.wave, self.hp, self.score, self.focus);
        let (st, ph, vl) = (self.streak, self.perfect_hits, self.veil_active);
        let (pr, xr, ov) = (self.preset_open, self.xray, self.game_over);
        let (wn, cp) = (self.victory, self.caption);
        let grade = escape_json_str(grade);
        let cp = escape_json_str(cp);
        let rule = escape_json_str(rule);
        let summary = escape_json_str(&summary);
        format!(
            "{{\"wave\":{w},\"hp\":{hp},\"score\":{sc},\"focus\":{fc},\"streak\":{st},\"grade\":\"{grade}\",\"veil\":{vl},\"preset\":{pr},\"xray\":{xr},\"focus_on\":{focus_on},\"overdrive\":{overdrive},\"boss_hp\":{boss_hp},\"perfect\":{perfect},\"mult\":{mult},\"perf_hits\":{ph},\"over\":{ov},\"won\":{wn},\"caption\":\"{cp}\",\"rule_pg\":\"{rule}\",\"summary\":\"{summary}\"}}"
        )
    }
}

fn escape_json_str(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x08' => out.push_str("\\b"),
            '\x0C' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let code = c as u32;
                let _ = core::fmt::Write::write_fmt(&mut out, format_args!("\\u{code:04x}"));
            }
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_preset_is_one_shot_and_blocked_after_game_over() {
        let mut g = CapsuleGame::new(20_809, 0);
        let mut aud = Vec::new();
        g.apply_preset(SeamPreset::LockOverlayZ, &mut aud);
        let after_first = g.score;
        assert_eq!(after_first, 350);
        g.apply_preset(SeamPreset::QuarantineClipboard, &mut aud);
        assert_eq!(g.score, after_first);
        assert_eq!(g.active_preset, Some(SeamPreset::LockOverlayZ));

        let mut ended = CapsuleGame::new(20_809, 0);
        ended.game_over = true;
        ended.apply_preset(SeamPreset::LockOverlayZ, &mut aud);
        assert_eq!(ended.score, 0);
        assert_eq!(ended.active_preset, None);
    }

    #[test]
    fn tick_and_draw_sanitize_nonfinite_or_nonpositive_inputs() {
        let mut g = CapsuleGame::new(20_809, 0);
        let mut aud = Vec::new();
        let idle = InputState::default();
        for bad_dt in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0] {
            g.tick(bad_dt, idle, &mut aud);
        }
        assert!(g.time_s.is_finite() && g.time_s >= 0.0);
        assert!(g.cam_x.is_finite());
        assert!(g.payloads.iter().all(|p| p.z.is_finite()));

        for bad_aspect in [0.0, -1.5, f32::NAN, f32::INFINITY] {
            let mut out = Vec::new();
            let draws = g.emit_draw_commands(&mut out, bad_aspect);
            assert!(draws > 0);
            assert!(out.len() > 16);
        }
    }
}
