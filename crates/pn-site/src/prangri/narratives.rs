//! Declarative engineering narratives and verified references for all 47 Prangri games.

use crate::core::error::SiteError;
use crate::core::markdown::html_escape;
use std::collections::BTreeSet;
use std::path::Path;

const GITHUB_BLOB_BASE: &str = "https://github.com/Tantrh/prangri/blob/main/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameKind {
    Flagship,
    Arcade,
}

#[derive(Debug, Clone, Copy)]
pub struct GameNarrativeRecord {
    pub slug: &'static str,
    pub kind: GameKind,
    pub domain_title: &'static str,
    pub subsystem: &'static str,
    pub summary: &'static str,
    pub principle_id: &'static str,
    pub principle_ref: &'static str,
    pub spec_ref: &'static str,
    pub adr_ref: &'static str,
    pub crate_anchor: &'static str,
    pub research_domain: &'static str,
    pub paper_url: &'static str,
    pub paper_label: &'static str,
    pub mechanic_map: [(&'static str, &'static str); 3],
    pub studio_cta_href: &'static str,
    pub studio_cta_label: &'static str,
    pub cli_proof_cmd: &'static str,
}

macro_rules! rec {
    (
        $slug:literal, $kind:ident, $title:literal, $sub:literal, $sum:literal,
        $pid:literal, $pref:literal, $sref:literal, $aref:literal, $canchor:literal,
        $rdom:literal, $url:literal, $plbl:literal,
        [($m1:literal, $i1:literal), ($m2:literal, $i2:literal), ($m3:literal, $i3:literal)],
        $chref:literal, $clbl:literal, $cmd:literal $(,)?
    ) => {
        GameNarrativeRecord {
            slug: $slug,
            kind: GameKind::$kind,
            domain_title: $title,
            subsystem: $sub,
            summary: $sum,
            principle_id: $pid,
            principle_ref: $pref,
            spec_ref: $sref,
            adr_ref: $aref,
            crate_anchor: $canchor,
            research_domain: $rdom,
            paper_url: $url,
            paper_label: $plbl,
            mechanic_map: [($m1, $i1), ($m2, $i2), ($m3, $i3)],
            studio_cta_href: $chref,
            studio_cta_label: $clbl,
            cli_proof_cmd: $cmd,
        }
    };
}

pub const EXPECTED_FLAGSHIP_COUNT: usize = 44;
pub const EXPECTED_ARCADE_COUNT: usize = 6;

pub const GAME_NARRATIVES: &[GameNarrativeRecord] = &[
    // 6 Arcade scenario drills (live pure-HTML fallback + scoped WebGL2)
    rec!(
        "capsule",
        Arcade,
        "Unoccludable Safety Capsule",
        "Safety Capsules",
        "Models Band-2 overlay sealing, clipboard quarantine, and zero-Hz dormancy checks.",
        "P-03",
        "principles/capsules.md",
        "specs/renderer.md",
        "adr/0010-component-architecture.md",
        "crates/pn-core/src/lib.rs",
        "security",
        "https://doi.org/10.1109/PROC.1975.9939",
        "Saltzer & Schroeder (1975)",
        [
            ("Shield action", "Block clickjack overlay veil"),
            ("Clipboard check", "Strip BiDi and C0 escapes"),
            ("Idle clamp", "Hold dormant loop at 0 Hz")
        ],
        "/play/studio/",
        "Test Band-2 overlays in Live Studio",
        "cargo xtask learn start 04-band2-seal"
    ),
    rec!(
        "tile",
        Arcade,
        "DirtyGrid Frame Pacer",
        "Compositor and Pacing",
        "Models dirty-tile coalescing and bounded frame budgets across SBC and desktop targets.",
        "P-07",
        "principles/frugality.md",
        "specs/sbc.md",
        "adr/0002-sbc-architecture.md",
        "crates/pn-render/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/108844.108874",
        "Card et al. (1991)",
        [
            ("Coalesce pass", "Merge adjacent dirty rectangles"),
            ("Atlas batch", "Evict cold glyphs off-frame"),
            ("Frame meter", "Hold render under 16.67 ms")
        ],
        "/play/studio/",
        "Inspect SBC frames in Live Studio",
        "cargo xtask learn start 14-dirty-tile-cap"
    ),
    rec!(
        "contrast",
        Arcade,
        "G13 Contrast and CVD Bank",
        "Accessibility and Color",
        "Models 48-state OKLab separation and 7:1 capsule contrast across CVD and RGB565.",
        "P-09",
        "principles/ergonomics.md",
        "specs/evidence.md",
        "adr/0014-design-system-and-display-op-v2.md",
        "crates/pn-sbc/src/lib.rs",
        "accessibility",
        "https://doi.org/10.1109/TVCG.2009.113",
        "Machado CVD (2009)",
        [
            ("CVD remap", "Hold delta_e_ok >= 0.12"),
            ("RGB565 snap", "Preserve luminance under 16-bit"),
            ("Capsule ratio", "Enforce >= 7:1 alert text")
        ],
        "/play/studio/",
        "Compare CVD heatmaps in Live Studio",
        "cargo xtask learn start 09-contrast-apca"
    ),
    rec!(
        "seam",
        Arcade,
        "StranglerSeam Failover Gate",
        "Seam and Portability",
        "Models headless ViewModel routing, software SBC fallback, and hostile-DOM scrubbing.",
        "P-05",
        "principles/seam.md",
        "specs/seam.md",
        "adr/0015-pn-kit-and-host-abi.md",
        "crates/pn-seam/src/lib.rs",
        "surfaces",
        "https://doi.org/10.1145/361598.361623",
        "Parnas (1972)",
        [
            ("Fallback trigger", "Switch lost GPU to pn-sbc"),
            ("Sanitize pass", "Strip hostile HTML handlers"),
            ("TV focus grid", "Route 10-foot navigation cleanly")
        ],
        "/play/studio/",
        "Inspect seams in Live Studio",
        "cargo xtask learn start 06-dormant-wake"
    ),
    rec!(
        "text",
        Arcade,
        "Glyph Atlas and BiDi Guard",
        "Text and Confinement",
        "Models LRU glyph pinning, Trojan-Source BiDi stripping, and font-bomb caps.",
        "P-02",
        "principles/confinement.md",
        "specs/renderer.md",
        "adr/0006-os-leaf-ime-dpi-a11y.md",
        "crates/pn-platform/src/lib.rs",
        "security",
        "https://unicode.org/reports/tr9/",
        "Unicode UAX #9 BiDi",
        [
            ("BiDi strip", "Remove U+202E override controls"),
            ("Atlas pin", "Keep hot monospace pages warm"),
            ("Size cap", "Reject glyphs above 256 px")
        ],
        "/play/studio/",
        "Run BiDi sanitizer in Live Studio",
        "cargo xtask learn start 03-bidi-strip"
    ),
    rec!(
        "input",
        Arcade,
        "WCAG 2.1.2 Focus Ring Lock",
        "Input and Accessibility",
        "Models deterministic keyboard escape, 3 px focus rings, and non-reentrant intents.",
        "P-09",
        "principles/ergonomics.md",
        "specs/web.md",
        "adr/0006-os-leaf-ime-dpi-a11y.md",
        "crates/pn-layout/src/lib.rs",
        "accessibility",
        "https://www.w3.org/TR/WCAG21/",
        "W3C WCAG 2.1",
        [
            ("Esc release", "Exit modal focus trap cleanly"),
            ("Ring width", "Keep 3 px focus outline visible"),
            ("Queue guard", "Reject re-entrant UiIntent")
        ],
        "/play/studio/",
        "Probe focus traps in Live Studio",
        "cargo xtask learn start 13-focus-trap-escape"
    ),
    // 41 Flagship WebGL2 PBR games (skyrail .. prismdive)
    rec!(
        "skyrail",
        Flagship,
        "Scroll Offset Clamp Rail",
        "Layout and Bounds",
        "Maps 3-lane rail positioning to bounded scroll offset clamping without overshoot.",
        "P-04",
        "principles/determinism.md",
        "specs/renderer.md",
        "adr/0001-toolkit.md",
        "crates/pn-layout/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/108844.108874",
        "Card et al. (1991)",
        [
            ("Lane track", "Clamp offset inside viewport"),
            ("Hover jump", "Bound scroll delta per tick"),
            ("Obstacle gap", "Keep scroll state monotonic")
        ],
        "/play/studio/",
        "Check kata 01 in Live Studio",
        "cargo xtask learn start 01-clamp-bounds"
    ),
    rec!(
        "prism",
        Flagship,
        "High Scrim Alpha Optical Grid",
        "Adaptive Fidelity",
        "Connects refractive 9x9 match clears to deterministic scrim opacity snapping.",
        "P-03",
        "principles/capsules.md",
        "specs/morph.md",
        "adr/0011-adaptive-fidelity-unification.md",
        "crates/pn-core/src/lib.rs",
        "rendering",
        "https://bottosson.github.io/posts/oklab/",
        "Ottosson OKLab (2020)",
        [
            ("Scrim snap", "Clamp high-risk alpha floor"),
            ("Crystal match", "Preserve foreground legibility"),
            ("Combo cascade", "Keep contrast invariant stable")
        ],
        "/play/studio/",
        "Check kata 02 in Live Studio",
        "cargo xtask learn start 02-scrim-snap"
    ),
    rec!(
        "shatter",
        Flagship,
        "BiDi and Control Stripper",
        "Hostile Input Quarantine",
        "Relates brick shatters and laser sweeps to Trojan-Source control stripping.",
        "P-02",
        "principles/confinement.md",
        "specs/web.md",
        "adr/0006-os-leaf-ime-dpi-a11y.md",
        "crates/pn-platform/src/lib.rs",
        "security",
        "https://unicode.org/reports/tr9/",
        "Unicode UAX #9 BiDi",
        [
            ("Crystal break", "Strip U+202E directional bytes"),
            ("Paddle block", "Drop C0 control escapes"),
            ("Clean shard", "Preserve safe UTF-8 grapheme")
        ],
        "/play/studio/",
        "Check kata 03 in Live Studio",
        "cargo xtask learn start 03-bidi-strip"
    ),
    rec!(
        "beacon",
        Flagship,
        "Band-2 Safety Seal Citadel",
        "Safety Capsules",
        "Maps tower placement and prism beams to Band-2 SafetyModal hit-test sealing.",
        "P-03",
        "principles/capsules.md",
        "specs/renderer.md",
        "adr/0010-component-architecture.md",
        "crates/pn-core/src/lib.rs",
        "security",
        "https://doi.org/10.1109/PROC.1975.9939",
        "Saltzer & Schroeder (1975)",
        [
            ("Prism spire", "Reject lower-band click-through"),
            ("Seal ring", "Pin modal above WebView layer"),
            ("Wave gate", "Fail closed on z-order breach")
        ],
        "/play/studio/",
        "Check kata 04 in Live Studio",
        "cargo xtask learn start 04-band2-seal"
    ),
    rec!(
        "ricochet",
        Flagship,
        "Concentric Radius Pinball",
        "Design System Geometry",
        "Connects bumper rebounds and twin splits to concentric nested corner radius math.",
        "P-09",
        "principles/ergonomics.md",
        "specs/morph.md",
        "adr/0014-design-system-and-display-op-v2.md",
        "crates/pn-kit/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/1073204.1073303",
        "Loop & Blinn (2005)",
        [
            ("Bumper arc", "Compute inner_r = outer_r - pad"),
            ("Chromatic split", "Clamp nested radius at zero"),
            ("Flipper rail", "Preserve optical corner parity")
        ],
        "/play/studio/",
        "Check kata 05 in Live Studio",
        "cargo xtask learn start 05-concentric-radii"
    ),
    rec!(
        "apex",
        Flagship,
        "Dormant 0 Hz Step-Up Circuit",
        "Misery-Floor Frugality",
        "Pairs drift boosts and idle coasts with tickless 0 Hz wake step-up rules.",
        "P-07",
        "principles/frugality.md",
        "specs/morph.md",
        "adr/0009-morph.md",
        "crates/pn-shell/src/lib.rs",
        "surfaces",
        "https://doi.org/10.1145/108844.108874",
        "Card et al. (1991)",
        [
            ("Apex coast", "Park render loop at 0 Hz idle"),
            ("Ghost split", "Wake only on verified input"),
            ("Lap gate", "Drop timers once motion ends")
        ],
        "/play/studio/",
        "Check kata 06 in Live Studio",
        "cargo xtask learn start 06-dormant-wake"
    ),
    rec!(
        "pulsar",
        Flagship,
        "SafetyModal Overlay Priority",
        "Safety Capsules",
        "Maps rail-shooter target locks to strict SafetyModal overlay stack priority.",
        "P-03",
        "principles/capsules.md",
        "specs/renderer.md",
        "adr/0010-component-architecture.md",
        "crates/pn-core/src/lib.rs",
        "security",
        "https://doi.org/10.1109/PROC.1975.9939",
        "Saltzer & Schroeder (1975)",
        [
            ("Triple laser", "Block tooltip above SafetyModal"),
            ("Shield lock", "Sort bands deterministically"),
            ("Core strike", "Keep highest risk band on top")
        ],
        "/play/studio/",
        "Check kata 07 in Live Studio",
        "cargo xtask learn start 07-overlay-priority"
    ),
    rec!(
        "prismputt",
        Flagship,
        "Degraded Fidelity Budget Course",
        "Adaptive Fidelity",
        "Maps portal putts and stroke limits to fail-closed degraded fidelity latching.",
        "P-08",
        "principles/surfaces.md",
        "specs/morph.md",
        "adr/0011-adaptive-fidelity-unification.md",
        "crates/pn-core/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/108844.108874",
        "Card et al. (1991)",
        [
            ("Par window", "Detect overrun past frame budget"),
            ("Portal warp", "Latch lower fidelity tier cleanly"),
            ("Hole sink", "Prevent frame-tier oscillation")
        ],
        "/play/studio/",
        "Check kata 08 in Live Studio",
        "cargo xtask learn start 08-frame-budget"
    ),
    rec!(
        "prismcue",
        Flagship,
        "APCA Contrast Floor Billiards",
        "Accessibility and Color",
        "Connects bank shots and rack clears to minimum APCA and WCAG contrast floors.",
        "P-09",
        "principles/ergonomics.md",
        "specs/evidence.md",
        "adr/0014-design-system-and-display-op-v2.md",
        "crates/pn-diff/src/lib.rs",
        "accessibility",
        "https://www.w3.org/TR/WCAG21/",
        "W3C WCAG 2.1",
        [
            ("Refract bank", "Check luminance contrast ratio"),
            ("Pocket drop", "Reject foreground below floor"),
            ("Rack break", "Verify OKLab token distance")
        ],
        "/play/studio/",
        "Check kata 09 in Live Studio",
        "cargo xtask learn start 09-contrast-apca"
    ),
    rec!(
        "prismbowl",
        Flagship,
        "Framebuffer Cell Bounds Lanes",
        "SBC Framebuffer",
        "Maps ten-pin alley geometry to checked framebuffer cell coordinates.",
        "P-04",
        "principles/determinism.md",
        "specs/sbc.md",
        "adr/0002-sbc-architecture.md",
        "crates/pn-sbc/src/lib.rs",
        "rendering",
        "https://doi.org/10.1006/inco.1996.2613",
        "Tofte & Talpin (1997)",
        [
            ("Pin grid", "Reject x or y past fb bounds"),
            ("Gutter wall", "Clip blit rect before write"),
            ("Strike split", "Keep stride multiplication safe")
        ],
        "/play/studio/",
        "Check kata 10 in Live Studio",
        "cargo xtask learn start 10-grid-bounds"
    ),
    rec!(
        "prismrink",
        Flagship,
        "HiDPI Scale Clamp Rink",
        "Multi-Surface Scaling",
        "Relates air-hockey puck speeds to clamped HiDPI device-pixel scale ratios.",
        "P-08",
        "principles/surfaces.md",
        "specs/renderer.md",
        "adr/0006-os-leaf-ime-dpi-a11y.md",
        "crates/pn-platform/src/lib.rs",
        "surfaces",
        "https://doi.org/10.1145/344949.344959",
        "Myers et al. (2000)",
        [
            ("Puck clamp", "Bound DPR inside [1.0, 4.0]"),
            ("Prism bumper", "Reject NaN or zero scale"),
            ("Goal line", "Keep physical pixels finite")
        ],
        "/play/studio/",
        "Check kata 11 in Live Studio",
        "cargo xtask learn start 11-hidpi-scale-clamp"
    ),
    rec!(
        "prismstack",
        Flagship,
        "Clip Stack Balance Stacker",
        "Display List Soundness",
        "Pairs tetromino locks and cascades with balanced per-band clip push and pop.",
        "P-04",
        "principles/determinism.md",
        "specs/renderer.md",
        "adr/0014-design-system-and-display-op-v2.md",
        "crates/pn-render/src/lib.rs",
        "rendering",
        "https://doi.org/10.1137/0201010",
        "Tarjan (1972)",
        [
            ("Row clear", "Match every PushClip with Pop"),
            ("Stack floor", "Reject pop on empty depth"),
            ("Cascade check", "Require depth 0 at band exit")
        ],
        "/play/studio/",
        "Check kata 12 in Live Studio",
        "cargo xtask learn start 12-clip-stack-balance"
    ),
    rec!(
        "prismmaze",
        Flagship,
        "Modal Escape Focus Maze",
        "Input and Accessibility",
        "Maps corridor navigation and phase-blink exits to clean modal focus restoration.",
        "P-09",
        "principles/ergonomics.md",
        "specs/web.md",
        "adr/0006-os-leaf-ime-dpi-a11y.md",
        "crates/pn-layout/src/lib.rs",
        "accessibility",
        "https://www.w3.org/TR/WCAG21/",
        "W3C WCAG 2.1",
        [
            ("Prism warp", "Restore prior focus target"),
            ("Sentinel wall", "Prevent trapped tab cycle"),
            ("Power core", "Emit AccessKit focus event")
        ],
        "/play/studio/",
        "Check kata 13 in Live Studio",
        "cargo xtask learn start 13-focus-trap-escape"
    ),
    rec!(
        "prismcycle",
        Flagship,
        "Dirty Tile Counter Light-Cycles",
        "Compositor and Pacing",
        "Relates solid light ribbons to bounded dirty-tile counters before full-frame fallback.",
        "P-07",
        "principles/frugality.md",
        "specs/sbc.md",
        "adr/0002-sbc-architecture.md",
        "crates/pn-render/src/lib.rs",
        "rendering",
        "https://doi.org/10.1006/inco.1996.2613",
        "Tofte & Talpin (1997)",
        [
            ("Ribbon cell", "Increment dirty count saturating"),
            ("Tile cap", "Promote to full blit at limit"),
            ("Phase turn", "Reset dirty bitset per present")
        ],
        "/play/studio/",
        "Check kata 14 in Live Studio",
        "cargo xtask learn start 14-dirty-tile-cap"
    ),
    rec!(
        "prismroll",
        Flagship,
        "Scroll Velocity Clamp Sky-Run",
        "Input and Motion",
        "Maps marble momentum and moving bridges to deterministic scroll velocity clamps.",
        "P-09",
        "principles/ergonomics.md",
        "specs/morph.md",
        "adr/0009-morph.md",
        "crates/pn-layout/src/lib.rs",
        "surfaces",
        "https://doi.org/10.1109/MC.1983.1654471",
        "Shneiderman (1983)",
        [
            ("Slope speed", "Clamp velocity to max px/s"),
            ("Prism hop", "Respect reduced-motion 0 ms"),
            ("Bridge edge", "Damp kinetic scroll cleanly")
        ],
        "/play/studio/",
        "Check kata 15 in Live Studio",
        "cargo xtask learn start 15-scroll-velocity-clamp"
    ),
    rec!(
        "prismcross",
        Flagship,
        "Phase Blink Row Target Clamp",
        "Layout and Bounds",
        "Connects river rafts and blink leaps to bounded row index clamping.",
        "P-04",
        "principles/determinism.md",
        "specs/renderer.md",
        "adr/0002-sbc-architecture.md",
        "crates/pn-layout/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/108844.108874",
        "Card et al. (1991)",
        [
            ("Blink leap", "Clamp target row inside grid"),
            ("Traffic lane", "Reject negative index wrap"),
            ("Raft step", "Keep row cursor deterministic")
        ],
        "/play/studio/",
        "Check kata 16 in Live Studio",
        "cargo xtask learn start 16-blink-row-clamp"
    ),
    rec!(
        "prismtank",
        Flagship,
        "Bounded Ricochet Gain Arena",
        "Determinism",
        "Pairs wall ricochet shots with bounded integer score multipliers.",
        "P-04",
        "principles/determinism.md",
        "specs/evidence.md",
        "adr/0012-testing.md",
        "crates/pn-core/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/1281500.1281665",
        "Green (2007) SDF",
        [
            ("Ricochet hit", "Cap bounce bonus at max tier"),
            ("Prism wall", "Compute exact angle reflection"),
            ("Shell pool", "Bound active projectile count")
        ],
        "/play/studio/",
        "Check kata 17 in Live Studio",
        "cargo xtask learn start 17-prism-bounce-gain"
    ),
    rec!(
        "prismhop",
        Flagship,
        "Single-Use Warp Disc Quota",
        "State Machines",
        "Maps pyramid warp discs to affine single-consumption state transitions.",
        "P-04",
        "principles/determinism.md",
        "specs/seam.md",
        "adr/0012-testing.md",
        "crates/pn-core/src/lib.rs",
        "surfaces",
        "https://doi.org/10.1145/344949.344959",
        "Myers et al. (2000)",
        [
            ("Warp disc", "Consume token exactly once"),
            ("Pyramid step", "Reject double-spend trigger"),
            ("Apex jump", "Restore quota on stage reset")
        ],
        "/play/studio/",
        "Check kata 18 in Live Studio",
        "cargo xtask learn start 18-warp-disc-quota"
    ),
    rec!(
        "prisminvade",
        Flagship,
        "Survivor Tempo Cadence Curve",
        "Adaptive Pacing",
        "Connects formation march speed to monotonic cadence clamping as survivors drop.",
        "P-07",
        "principles/frugality.md",
        "specs/morph.md",
        "adr/0011-adaptive-fidelity-unification.md",
        "crates/pn-render/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/108844.108874",
        "Card et al. (1991)",
        [
            ("Cadence step", "Clamp interval at min tick"),
            ("Survivor count", "Prevent divide-by-zero rate"),
            ("Split volley", "Bound particle burst budget")
        ],
        "/play/studio/",
        "Check kata 19 in Live Studio",
        "cargo xtask learn start 19-tempo-cadence-curve"
    ),
    rec!(
        "prismbomber",
        Flagship,
        "Saturating Fuse Tick Scheduler",
        "Determinism",
        "Maps bomb fuse countdowns to deterministic saturating tick scheduling.",
        "P-04",
        "principles/determinism.md",
        "specs/evidence.md",
        "adr/0012-testing.md",
        "crates/pn-core/src/lib.rs",
        "rendering",
        "https://doi.org/10.1137/0201010",
        "Tarjan (1972)",
        [
            ("Fuse tick", "Decrement counter saturating"),
            ("Cross blast", "Fire trigger once at zero"),
            ("Grid slot", "Keep queue capacity constant")
        ],
        "/play/studio/",
        "Check kata 20 in Live Studio",
        "cargo xtask learn start 20-fuse-tick-scheduler"
    ),
    rec!(
        "prismmeteor",
        Flagship,
        "Inertia Drag Velocity Clamp",
        "Determinism",
        "Pairs toroidal ship inertia with clamped vector magnitude and damping.",
        "P-04",
        "principles/determinism.md",
        "specs/renderer.md",
        "adr/0012-testing.md",
        "crates/pn-render/src/lib.rs",
        "rendering",
        "https://www.w3.org/TR/webgpu/",
        "W3C WebGPU",
        [
            ("Inertia drag", "Damp speed monotonically"),
            ("Max speed", "Clamp velocity magnitude"),
            ("Wrap field", "Keep coordinates finite")
        ],
        "/play/studio/",
        "Check kata 21 in Live Studio",
        "cargo xtask learn start 21-inertia-drag-clamp"
    ),
    rec!(
        "prismmissile",
        Flagship,
        "MIRV Split Altitude Guard",
        "Bounds and Safety",
        "Maps interceptor defenses to guarded split altitude thresholds and shard caps.",
        "P-04",
        "principles/determinism.md",
        "specs/evidence.md",
        "adr/0012-testing.md",
        "crates/pn-core/src/lib.rs",
        "security",
        "https://doi.org/10.1109/PROC.1975.9939",
        "Saltzer & Schroeder (1975)",
        [
            ("Split band", "Trigger only inside altitude range"),
            ("Shard cap", "Bound child warhead count"),
            ("Lens blast", "Clamp blast radius safely")
        ],
        "/play/studio/",
        "Check kata 22 in Live Studio",
        "cargo xtask learn start 22-mirv-split-altitude"
    ),
    rec!(
        "prismlander",
        Flagship,
        "Checked Pad Score Multiplier",
        "Determinism",
        "Relates precision lunar pad touchdowns to overflow-checked multiplier math.",
        "P-04",
        "principles/determinism.md",
        "specs/evidence.md",
        "adr/0012-testing.md",
        "crates/pn-core/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/108844.108874",
        "Card et al. (1991)",
        [
            ("Pad factor", "Multiply with checked arithmetic"),
            ("Touchdown check", "Verify low impact velocity"),
            ("Fuel bonus", "Clamp total score cleanly")
        ],
        "/play/studio/",
        "Check kata 23 in Live Studio",
        "cargo xtask learn start 23-pad-score-multiplier"
    ),
    rec!(
        "prismviper",
        Flagship,
        "Turret Zone Bounds Clamp",
        "Layout and Bounds",
        "Maps centipede turret movement to strict bottom-zone rectangle clamping.",
        "P-04",
        "principles/determinism.md",
        "specs/renderer.md",
        "adr/0002-sbc-architecture.md",
        "crates/pn-layout/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/344949.344959",
        "Myers et al. (2000)",
        [
            ("Zone clamp", "Restrict turret to lower band"),
            ("Chain hit", "Prevent out-of-grid segment"),
            ("Beam fire", "Keep bolt origin in bounds")
        ],
        "/play/studio/",
        "Check kata 24 in Live Studio",
        "cargo xtask learn start 24-zone-bounds-clamp"
    ),
    rec!(
        "prismvortex",
        Flagship,
        "Zapper Charge Gate Tube",
        "State Machines",
        "Connects 12-lane tube zappers to explicit charge and target-presence gates.",
        "P-05",
        "principles/seam.md",
        "specs/seam.md",
        "adr/0015-pn-kit-and-host-abi.md",
        "crates/pn-seam/src/lib.rs",
        "surfaces",
        "https://doi.org/10.1145/361598.361623",
        "Parnas (1972)",
        [
            ("Charge check", "Require full bar before zap"),
            ("Target check", "Avoid empty-tube misfire"),
            ("Lane wrap", "Keep modular lane index safe")
        ],
        "/play/studio/",
        "Check kata 25 in Live Studio",
        "cargo xtask learn start 25-zapper-charge-gate"
    ),
    rec!(
        "prismdig",
        Flagship,
        "Escalating Boulder Crush Bonus",
        "Determinism",
        "Maps subterranean boulder drops to bounded escalating crush score schedules.",
        "P-04",
        "principles/determinism.md",
        "specs/evidence.md",
        "adr/0012-testing.md",
        "crates/pn-core/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/108844.108874",
        "Card et al. (1991)",
        [
            ("Crush chain", "Escalate bonus without overflow"),
            ("Tunnel carve", "Keep cell updates in grid"),
            ("Gem drop", "Reward verified crush count")
        ],
        "/play/studio/",
        "Check kata 26 in Live Studio",
        "cargo xtask learn start 26-boulder-crush-bonus"
    ),
    rec!(
        "prismdefend",
        Flagship,
        "Lander Abduction State Guard",
        "State Machines",
        "Pairs colonist defense with guarded abduction state-machine transitions.",
        "P-05",
        "principles/seam.md",
        "specs/seam.md",
        "adr/0015-pn-kit-and-host-abi.md",
        "crates/pn-seam/src/lib.rs",
        "surfaces",
        "https://doi.org/10.1145/361598.361623",
        "Parnas (1972)",
        [
            ("Lock target", "Bind one lander per colonist"),
            ("Rescue catch", "Transition safely to carried"),
            ("Safe drop", "Reject illegal state jump")
        ],
        "/play/studio/",
        "Check kata 27 in Live Studio",
        "cargo xtask learn start 27-lander-abduct-state"
    ),
    rec!(
        "prismjoust",
        Flagship,
        "Flap and Gravity Velocity Clamp",
        "Determinism",
        "Maps aerial lance duels to clamped upward flap and downward gravity limits.",
        "P-04",
        "principles/determinism.md",
        "specs/morph.md",
        "adr/0009-morph.md",
        "crates/pn-render/src/lib.rs",
        "rendering",
        "https://doi.org/10.1109/MC.1983.1654471",
        "Shneiderman (1983)",
        [
            ("Flap pulse", "Clamp upward vertical speed"),
            ("Gravity tick", "Cap terminal fall velocity"),
            ("Lance check", "Resolve height tie cleanly")
        ],
        "/play/studio/",
        "Check kata 28 in Live Studio",
        "cargo xtask learn start 28-flap-velocity-clamp"
    ),
    rec!(
        "prismclimb",
        Flagship,
        "Ladder Alignment Window Check",
        "Layout and Hit-Testing",
        "Connects girder climbs to exact horizontal ladder alignment hit-test windows.",
        "P-09",
        "principles/ergonomics.md",
        "specs/renderer.md",
        "adr/0010-component-architecture.md",
        "crates/pn-layout/src/lib.rs",
        "accessibility",
        "https://doi.org/10.1145/1476589.1476628",
        "Engelbart (1968)",
        [
            ("Snap window", "Require |dx| <= half_width"),
            ("Deck clamp", "Hold runner on sloped girder"),
            ("Barrel vault", "Prevent hit-box tunneling")
        ],
        "/play/studio/",
        "Check kata 29 in Live Studio",
        "cargo xtask learn start 29-ladder-align-window"
    ),
    rec!(
        "prismblitz",
        Flagship,
        "Symmetric Bolt Spread Angles",
        "Geometry and Rendering",
        "Maps arena survivor multishots to symmetric clamped bolt spread angles.",
        "P-04",
        "principles/determinism.md",
        "specs/renderer.md",
        "adr/0014-design-system-and-display-op-v2.md",
        "crates/pn-render/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/1073204.1073303",
        "Loop & Blinn (2005)",
        [
            ("Spread fan", "Center odd and even fans evenly"),
            ("Angle clamp", "Prevent cone wraparound"),
            ("Arena wall", "Keep all bolts inside bounds")
        ],
        "/play/studio/",
        "Check kata 30 in Live Studio",
        "cargo xtask learn start 30-bolt-spread-angle"
    ),
    rec!(
        "prismslice",
        Flagship,
        "Trail Self-Intersection Detector",
        "Geometry and Graphs",
        "Relates territory slicing paths to deterministic trail self-intersection checks.",
        "P-04",
        "principles/determinism.md",
        "specs/renderer.md",
        "adr/0012-testing.md",
        "crates/pn-layout/src/lib.rs",
        "rendering",
        "https://doi.org/10.1137/0201010",
        "Tarjan (1972)",
        [
            ("Path grid", "Detect revisited trail cell"),
            ("Claim fill", "Close loop on perimeter touch"),
            ("Sparx edge", "Keep boundary walk consistent")
        ],
        "/play/studio/",
        "Check kata 31 in Live Studio",
        "cargo xtask learn start 31-trail-self-hit"
    ),
    rec!(
        "prismburst",
        Flagship,
        "Cluster Match Count Solver",
        "Graphs and Rendering",
        "Maps odd-r hex orb bursts to iterative same-color connected-component counts.",
        "P-04",
        "principles/determinism.md",
        "specs/renderer.md",
        "adr/0012-testing.md",
        "crates/pn-render/src/lib.rs",
        "rendering",
        "https://doi.org/10.1137/0201010",
        "Tarjan (1972)",
        [
            ("Cluster BFS", "Count matching hex neighbors"),
            ("Clear gate", "Pop only when count >= 3"),
            ("Anchor check", "Drop detached orbs iteratively")
        ],
        "/play/studio/",
        "Check kata 32 in Live Studio",
        "cargo xtask learn start 32-cluster-match-count"
    ),
    rec!(
        "prismdash",
        Flagship,
        "Gem Quota Exit Gate",
        "State Machines",
        "Pairs cavern gem collection with deterministic exit-door unlock predicates.",
        "P-05",
        "principles/seam.md",
        "specs/seam.md",
        "adr/0015-pn-kit-and-host-abi.md",
        "crates/pn-seam/src/lib.rs",
        "surfaces",
        "https://doi.org/10.1145/361598.361623",
        "Parnas (1972)",
        [
            ("Gem counter", "Track collected count saturating"),
            ("Exit latch", "Unlock door at quota threshold"),
            ("Boulder tick", "Step falling cells deterministically")
        ],
        "/play/studio/",
        "Check kata 33 in Live Studio",
        "cargo xtask learn start 33-gem-quota-exit"
    ),
    rec!(
        "prismslide",
        Flagship,
        "Ice-Block Crush Combo Score",
        "Determinism",
        "Maps sliding ice-block chains to checked combo-chain score accumulation.",
        "P-04",
        "principles/determinism.md",
        "specs/evidence.md",
        "adr/0012-testing.md",
        "crates/pn-core/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/108844.108874",
        "Card et al. (1991)",
        [
            ("Crush combo", "Scale score by chained hits"),
            ("Slide stop", "Halt block cleanly on obstacle"),
            ("Triad bonus", "Award bonus once per line")
        ],
        "/play/studio/",
        "Check kata 34 in Live Studio",
        "cargo xtask learn start 34-crush-combo-score"
    ),
    rec!(
        "prismvial",
        Flagship,
        "Vial Cascade Chain Scorer",
        "Determinism",
        "Connects capsule clears and gravity settles to bounded cascade chain scoring.",
        "P-04",
        "principles/determinism.md",
        "specs/evidence.md",
        "adr/0012-testing.md",
        "crates/pn-core/src/lib.rs",
        "rendering",
        "https://doi.org/10.1137/0201010",
        "Tarjan (1972)",
        [
            ("Cascade step", "Cap chain multiplier cleanly"),
            ("Gravity pass", "Settle cells before rescan"),
            ("Vial bound", "Keep all reads inside grid")
        ],
        "/play/studio/",
        "Check kata 35 in Live Studio",
        "cargo xtask learn start 35-chain-cascade-score"
    ),
    rec!(
        "prismraid",
        Flagship,
        "Canyon Bridge Clear Gate",
        "State Machines",
        "Maps canyon flights and bridge destructions to checked checkpoint score gates.",
        "P-05",
        "principles/seam.md",
        "specs/seam.md",
        "adr/0012-testing.md",
        "crates/pn-seam/src/lib.rs",
        "surfaces",
        "https://doi.org/10.1145/361598.361623",
        "Parnas (1972)",
        [
            ("Bridge clear", "Advance sector checkpoint once"),
            ("Fuel depot", "Refill reserve without wrap"),
            ("Canyon wall", "Clamp jet X inside banks")
        ],
        "/play/studio/",
        "Check kata 36 in Live Studio",
        "cargo xtask learn start 36-bridge-gate-score"
    ),
    rec!(
        "prismlode",
        Flagship,
        "Gold Quota Escape Unlock",
        "State Machines",
        "Relates gold pickups and escape ladders to explicit quota unlock invariants.",
        "P-05",
        "principles/seam.md",
        "specs/seam.md",
        "adr/0015-pn-kit-and-host-abi.md",
        "crates/pn-seam/src/lib.rs",
        "surfaces",
        "https://doi.org/10.1145/361598.361623",
        "Parnas (1972)",
        [
            ("Gold check", "Count each pickup once"),
            ("Escape rung", "Reveal top ladder at full quota"),
            ("Pit refill", "Step cavity timer cleanly")
        ],
        "/play/studio/",
        "Check kata 37 in Live Studio",
        "cargo xtask learn start 37-gold-exit-unlock"
    ),
    rec!(
        "prismrover",
        Flagship,
        "Twin Cannon Hit Evaluator",
        "Geometry and Hit-Testing",
        "Maps lunar patrol forward and upward bolts to deterministic dual-axis hit tests.",
        "P-04",
        "principles/determinism.md",
        "specs/renderer.md",
        "adr/0012-testing.md",
        "crates/pn-render/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/1281500.1281665",
        "Green (2007) SDF",
        [
            ("Forward bolt", "Test boulder AABB overlap"),
            ("Upward bolt", "Test saucer vertical band"),
            ("Crater leap", "Clamp buggy jump arc")
        ],
        "/play/studio/",
        "Check kata 38 in Live Studio",
        "cargo xtask learn start 38-twin-cannon-hit"
    ),
    rec!(
        "prismheli",
        Flagship,
        "Bunker Door HP Crack Gate",
        "Bounds and Safety",
        "Maps rescue chopper bunker strikes to saturating door durability transitions.",
        "P-04",
        "principles/determinism.md",
        "specs/evidence.md",
        "adr/0012-testing.md",
        "crates/pn-core/src/lib.rs",
        "security",
        "https://doi.org/10.1109/PROC.1975.9939",
        "Saltzer & Schroeder (1975)",
        [
            ("Door hit", "Subtract HP without underflow"),
            ("Breach state", "Open hostage release at zero"),
            ("Cabin limit", "Cap airlift occupancy cleanly")
        ],
        "/play/studio/",
        "Check kata 39 in Live Studio",
        "cargo xtask learn start 39-bunker-door-crack"
    ),
    rec!(
        "prismlift",
        Flagship,
        "Blackout Sight Cap Heist",
        "Security and Confinement",
        "Maps skyscraper blackout sweeps to clamped guard sight-distance predicates.",
        "P-02",
        "principles/confinement.md",
        "specs/renderer.md",
        "adr/0010-component-architecture.md",
        "crates/pn-core/src/lib.rs",
        "security",
        "https://doi.org/10.1109/PROC.1975.9939",
        "Saltzer & Schroeder (1975)",
        [
            ("Blackout mode", "Clamp guard vision radius"),
            ("Red door", "Record intel sweep once"),
            ("Lift shaft", "Bound floor index cleanly")
        ],
        "/play/studio/",
        "Check kata 40 in Live Studio",
        "cargo xtask learn start 40-blackout-sight-cap"
    ),
    rec!(
        "prismdive",
        Flagship,
        "Torpedo Depth Band Hit Dive",
        "Geometry and Hit-Testing",
        "Maps deep-sea submarine torpedoes to exact horizontal and depth-band hit checks.",
        "P-04",
        "principles/determinism.md",
        "specs/renderer.md",
        "adr/0012-testing.md",
        "crates/pn-render/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/1281500.1281665",
        "Green (2007) SDF",
        [
            ("Depth band", "Require |dy| within hit band"),
            ("O2 meter", "Saturate air reserve at zero"),
            ("Crew rescue", "Cap boarded divers cleanly")
        ],
        "/play/studio/",
        "Check kata 41 in Live Studio",
        "cargo xtask learn start 41-torpedo-depth-hit"
    ),
    rec!(
        "prismdome",
        Flagship,
        "Orbital Homing Step Dome",
        "Geometry and Hit-Testing",
        "Maps homing mines and 3 counter-rotating defense rings to clamped integer step bounds.",
        "P-04",
        "principles/determinism.md",
        "specs/renderer.md",
        "adr/0012-testing.md",
        "crates/pn-render/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/1281500.1281665",
        "Green (2007) SDF",
        [
            ("Mine step", "Clamp i64 delta to max_step"),
            ("Ring layers", "Deterministic 36-sector array"),
            ("Prism Orbit", "Bounded twin-bolt shield pulse")
        ],
        "/play/studio/",
        "Check kata 42 in Live Studio",
        "cargo xtask learn start 42-mine-homing-step"
    ),
    rec!(
        "prismfort",
        Flagship,
        "Shadow Altitude Band Fortress",
        "Geometry and Hit-Testing",
        "Maps isometric altitude shadow alignment and barrier gate clearance to exact integer bands.",
        "P-04",
        "principles/determinism.md",
        "specs/renderer.md",
        "adr/0012-testing.md",
        "crates/pn-render/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/1281500.1281665",
        "Green (2007) SDF",
        [
            ("Alt band", "Exact unsigned abs_diff check"),
            ("Deck shadow", "Project craft onto y=0 plane"),
            ("Prism Shadow", "Bounded triple-bolt salvo")
        ],
        "/play/studio/",
        "Check kata 43 in Live Studio",
        "cargo xtask learn start 43-shadow-alt-band"
    ),
    rec!(
        "prismdisc",
        Flagship,
        "Bank Angle Clamp Arena Duel",
        "Geometry and Hit-Testing",
        "Clamps dual-court light-disc bank angles in millidegrees fail-closed against symmetric bounds.",
        "P-04",
        "principles/determinism.md",
        "specs/renderer.md",
        "adr/0012-testing.md",
        "crates/pn-render/src/lib.rs",
        "rendering",
        "https://doi.org/10.1145/1281500.1281665",
        "Green (2007) SDF",
        [
            ("Bank clamp", "Symmetric millidegree bounds guard"),
            ("Parry window", "Exact counter-deflect angle check"),
            ("Prism Deflect", "Full-court refractive shield")
        ],
        "/play/studio/",
        "Check kata 44 in Live Studio",
        "cargo xtask learn start 44-bank-angle-clamp"
    ),
];

pub fn find_game_narrative(slug: &str) -> Option<&'static GameNarrativeRecord> {
    GAME_NARRATIVES.iter().find(|r| r.slug == slug)
}

fn doc_route(md_rel_path: &str) -> String {
    let stem = md_rel_path.strip_suffix(".md").unwrap_or(md_rel_path);
    format!("/docs/{stem}/")
}

pub fn render_game_brief(rec: &GameNarrativeRecord, href: &dyn Fn(&str) -> String) -> String {
    let mut rows = String::new();
    for (mech, inv) in rec.mechanic_map {
        rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td></tr>",
            html_escape(mech),
            html_escape(inv)
        ));
    }
    let principle_href = href(&doc_route(rec.principle_ref));
    let spec_href = href(&doc_route(rec.spec_ref));
    let adr_href = href(&doc_route(rec.adr_ref));
    let research_href = href(&format!("/docs/research/{}/", rec.research_domain));
    let crate_url = format!("{GITHUB_BLOB_BASE}{}", rec.crate_anchor);
    let cta_href = href(rec.studio_cta_href);
    format!(
        "<aside class=\"card game-brief\" aria-label=\"Engineering Brief\">\n\
<div class=\"eyebrow\">ENGINEERING BRIEF &middot; {}</div>\n\
<p><span class=\"status-pill status-pill--info\">Interactive Concept Trainer &middot; Not a Runtime Benchmark</span></p>\n\
<h2>{}</h2>\n\
<p>{}</p>\n\
<div class=\"table-scroll\"><table><thead><tr><th>Game Mechanic</th><th>Prangri Invariant</th></tr></thead><tbody>{rows}</tbody></table></div>\n\
<p class=\"muted\">Verified references: \
<a href=\"{}\">{}</a> &middot; \
<a href=\"{}\"><code>{}</code></a> &middot; \
<a href=\"{}\"><code>{}</code></a> &middot; \
<a href=\"{}\">Research: {}</a> &middot; \
<a href=\"{}\" rel=\"noopener noreferrer\">{}</a> &middot; \
<a href=\"{}\" rel=\"noopener noreferrer\"><code>{}</code></a>.</p>\n\
<div class=\"btn-row\"><a class=\"btn\" href=\"{}\">{}</a><span class=\"muted\">CLI check: <code>{}</code></span></div>\n\
</aside>\n",
        html_escape(rec.subsystem),
        html_escape(rec.domain_title),
        html_escape(rec.summary),
        html_escape(&principle_href),
        html_escape(rec.principle_id),
        html_escape(&spec_href),
        html_escape(rec.spec_ref),
        html_escape(&adr_href),
        html_escape(rec.adr_ref),
        html_escape(&research_href),
        html_escape(rec.research_domain),
        html_escape(rec.paper_url),
        html_escape(rec.paper_label),
        html_escape(&crate_url),
        html_escape(rec.crate_anchor),
        html_escape(&cta_href),
        html_escape(rec.studio_cta_label),
        html_escape(rec.cli_proof_cmd),
    )
}

pub fn validate_game_narratives(repo_root: &Path) -> Result<(), SiteError> {
    let catalog_path = repo_root.join("research/catalog.yaml");
    let catalog_bytes = crate::read_regular_asset_capped(&catalog_path, "research catalog")?;
    let catalog_lower = String::from_utf8(catalog_bytes)
        .map_err(|e| SiteError::InvalidInput(format!("research/catalog.yaml is not UTF-8: {e}")))?
        .to_ascii_lowercase();

    let mut seen_slugs = BTreeSet::new();
    let mut flagship_count = 0usize;
    let mut arcade_count = 0usize;
    for rec in GAME_NARRATIVES {
        if rec.slug.is_empty() || !seen_slugs.insert(rec.slug) {
            return Err(SiteError::InvalidInput(format!(
                "Duplicate or empty game narrative slug '{}'.",
                rec.slug
            )));
        }
        match rec.kind {
            GameKind::Flagship => flagship_count += 1,
            GameKind::Arcade => arcade_count += 1,
        }
        if rec.domain_title.trim().is_empty()
            || rec.subsystem.trim().is_empty()
            || rec.summary.trim().is_empty()
            || rec.principle_id.trim().is_empty()
            || rec.paper_label.trim().is_empty()
            || rec.studio_cta_label.trim().is_empty()
            || rec.cli_proof_cmd.trim().is_empty()
        {
            return Err(SiteError::InvalidInput(format!(
                "Game narrative '{}' contains an empty required field.",
                rec.slug
            )));
        }
        if !rec.studio_cta_href.starts_with('/') || !rec.studio_cta_href.ends_with('/') {
            return Err(SiteError::InvalidInput(format!(
                "Game narrative '{}' studio_cta_href '{}' must start and end with '/'.",
                rec.slug, rec.studio_cta_href
            )));
        }
        for rel in [
            rec.principle_ref,
            rec.spec_ref,
            rec.adr_ref,
            rec.crate_anchor,
        ] {
            if !repo_root.join(rel).is_file() {
                return Err(SiteError::InvalidInput(format!(
                    "Game narrative '{}' references missing file '{rel}'.",
                    rec.slug
                )));
            }
        }
        let research_rel = format!("research/{}.md", rec.research_domain);
        if !repo_root.join(&research_rel).is_file() {
            return Err(SiteError::InvalidInput(format!(
                "Game narrative '{}' references missing research domain '{research_rel}'.",
                rec.slug
            )));
        }
        let url_lower = rec.paper_url.to_ascii_lowercase();
        if !url_lower.starts_with("https://") || !catalog_lower.contains(&url_lower) {
            return Err(SiteError::InvalidInput(format!(
                "Game narrative '{}' paper_url '{}' is invalid or absent from research/catalog.yaml.",
                rec.slug, rec.paper_url
            )));
        }
    }

    if flagship_count != EXPECTED_FLAGSHIP_COUNT || arcade_count != EXPECTED_ARCADE_COUNT {
        return Err(SiteError::InvalidInput(format!(
            "Expected {EXPECTED_FLAGSHIP_COUNT} flagship and {EXPECTED_ARCADE_COUNT} arcade narratives, found {flagship_count} and {arcade_count}."
        )));
    }
    for slug in crate::core::verify::flagship_slugs() {
        if find_game_narrative(slug).is_none_or(|r| r.kind != GameKind::Flagship) {
            return Err(SiteError::InvalidInput(format!(
                "Flagship route '{slug}' is missing a GameKind::Flagship narrative record."
            )));
        }
    }
    for slug in crate::core::verify::arcade_slugs() {
        if find_game_narrative(slug).is_none_or(|r| r.kind != GameKind::Arcade) {
            return Err(SiteError::InvalidInput(format!(
                "Arcade route '{slug}' is missing a GameKind::Arcade narrative record."
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap_or_else(|_| PathBuf::from("../.."))
    }

    #[test]
    fn all_47_game_narratives_resolve_against_repo() -> Result<(), SiteError> {
        validate_game_narratives(&repo_root())
    }

    #[test]
    fn render_game_brief_escapes_and_emits_required_elements() -> Result<(), String> {
        for slug in ["skyrail", "prismdive", "capsule"] {
            let rec = find_game_narrative(slug)
                .ok_or_else(|| format!("missing narrative for '{slug}'"))?;
            let html = render_game_brief(rec, &|p| format!("/prangri{p}"));
            assert!(html.contains("class=\"card game-brief\""));
            assert!(html.contains("Interactive Concept Trainer"));
            assert!(html.contains("Not a Runtime Benchmark"));
            for (mech, inv) in rec.mechanic_map {
                assert!(html.contains(mech));
                assert!(html.contains(inv));
            }
            assert!(html.contains("href=\"/prangri/docs/principles/"));
            assert!(html.contains("href=\"/prangri/docs/specs/"));
            assert!(html.contains("href=\"/prangri/docs/adr/"));
            assert!(html.contains("href=\"/prangri/docs/research/"));
            assert!(html.contains(rec.paper_url));
            assert!(html.contains(GITHUB_BLOB_BASE));
            assert!(html.contains("href=\"/prangri/play/studio/\""));
        }
        Ok(())
    }
}
