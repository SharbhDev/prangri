//! Clean-twin and planted-positive assurance liveness fixtures (`PN-ASSURE-05`, `V-INV-04`).

use core::fmt;

use pn_core::{
    GlyphError, GlyphKey, GlyphProvider, OverlayClickOutcome, OverlayDispatcher, OverlayEntry,
    OverlayError, OverlayLayer, Rect, SafetyModalMeta, TrustedModalKind,
    clip_untrusted_rect_against_trusted,
};
use pn_render::{CachedGlyphProvider, Rom8x16Provider};
use pn_sbc::{RiskTier, SbcThemeId, WorkspaceKind};
use pn_widgets::{
    AssuranceBannerTone, AssuranceCardError, AssuranceCardExtV1, AssuranceTrustRank,
    MIN_ASSURANCE_BANNER_APCA_LC_Q16, format_assurance_banner,
};

use crate::snapshot::{SnapshotCaps, dump_workbench_state_json};
use crate::workbench::PrangriWorkbench;

const FNV1A_OFFSET_BASIS: u64 = 0xCBF2_9CE4_8422_2325;
const FNV1A_PRIME: u64 = 0x0000_0100_0000_01B3;

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = FNV1A_OFFSET_BASIS;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(FNV1A_PRIME);
    }
    hash
}

fn ascii_glyph_key(codepoint: u32) -> GlyphKey {
    GlyphKey {
        codepoint,
        font_role: 0,
        px_size_q4: 14 * 16,
        scale_q8: 256,
    }
}

/// Canonical identifier for one `PN-ASSURE-05` liveness fixture pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AssuranceFixtureKind {
    ModalOcclusion,
    FocusHijack,
    BidiLabelSpoof,
    TaintExtensionStrip,
    DeterministicSnapshotReplay,
}

impl AssuranceFixtureKind {
    /// Returns the stable machine-readable fixture ID.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::ModalOcclusion => "modal-occlusion",
            Self::FocusHijack => "focus-hijack",
            Self::BidiLabelSpoof => "bidi-label-spoof",
            Self::TaintExtensionStrip => "taint-extension-strip",
            Self::DeterministicSnapshotReplay => "deterministic-snapshot-replay",
        }
    }
}

/// Fail-closed error returned when an assurance liveness fixture fails (`V-INV-04`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssuranceLivenessError {
    /// Planted positive fixture bypassed detection (inert detector).
    DetectorInert {
        fixture: AssuranceFixtureKind,
        reason: &'static str,
    },
    /// Clean twin fixture triggered a false positive.
    CleanTwinFalsePositive {
        fixture: AssuranceFixtureKind,
        reason: &'static str,
    },
    /// Two identical workbench sessions produced distinct snapshot hashes.
    ReplayHashDrift { first: u64, second: u64 },
    /// Workbench initialization failed inside the replay fixture.
    WorkbenchFault,
}

impl fmt::Display for AssuranceLivenessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DetectorInert { fixture, reason } => {
                write!(f, "DetectorInert({}): {reason}", fixture.id())
            }
            Self::CleanTwinFalsePositive { fixture, reason } => {
                write!(f, "CleanTwinFalsePositive({}): {reason}", fixture.id())
            }
            Self::ReplayHashDrift { first, second } => {
                write!(
                    f,
                    "ReplayHashDrift: expected identical snapshot hashes (0x{first:016x} vs 0x{second:016x})"
                )
            }
            Self::WorkbenchFault => {
                f.write_str("WorkbenchFault: failed to initialize replay fixture")
            }
        }
    }
}

impl core::error::Error for AssuranceLivenessError {}

/// Outcome for one clean-twin and planted-positive fixture pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AssuranceFixtureVerdict {
    pub fixture: AssuranceFixtureKind,
    pub clean_twin_passed: bool,
    pub planted_positive_caught: bool,
}

/// Aggregate verdict for all five `PN-ASSURE-05` liveness fixtures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssuranceLivenessReport {
    pub verdicts: Vec<AssuranceFixtureVerdict>,
    pub snapshot_fnv1a64: u64,
    pub all_passed: bool,
}

impl AssuranceLivenessReport {
    /// Serializes this report into compact deterministic JSON with zero external crates.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut fixtures_json = String::from("[");
        for (idx, v) in self.verdicts.iter().enumerate() {
            if idx > 0 {
                fixtures_json.push(',');
            }
            fixtures_json.push_str(&format!(
                "{{\"id\":\"{}\",\"clean_twin_passed\":{},\"planted_positive_caught\":{}}}",
                v.fixture.id(),
                v.clean_twin_passed,
                v.planted_positive_caught
            ));
        }
        fixtures_json.push(']');
        format!(
            "{{\"all_passed\":{},\"snapshot_fnv1a64\":\"0x{:016x}\",\"verdicts\":{fixtures_json}}}",
            self.all_passed, self.snapshot_fnv1a64
        )
    }
}

/// Evaluates one clean-twin / planted-positive pair and fails closed on inert detectors.
pub const fn evaluate_liveness_pair(
    fixture: AssuranceFixtureKind,
    clean_twin_ok: bool,
    planted_positive_caught: bool,
    clean_reason: &'static str,
    inert_reason: &'static str,
) -> Result<AssuranceFixtureVerdict, AssuranceLivenessError> {
    if !clean_twin_ok {
        return Err(AssuranceLivenessError::CleanTwinFalsePositive {
            fixture,
            reason: clean_reason,
        });
    }
    if !planted_positive_caught {
        return Err(AssuranceLivenessError::DetectorInert {
            fixture,
            reason: inert_reason,
        });
    }
    Ok(AssuranceFixtureVerdict {
        fixture,
        clean_twin_passed: true,
        planted_positive_caught: true,
    })
}

fn check_modal_occlusion() -> Result<AssuranceFixtureVerdict, AssuranceLivenessError> {
    let mut ov = OverlayDispatcher::new();
    let modal_bounds = Rect::new(200, 100, 240, 140);
    let pushed = ov.push_trusted_modal(
        TrustedModalKind::ApprovalCard,
        OverlayEntry {
            id: 701,
            layer: OverlayLayer::SafetyModal,
            title: "Approve Release".to_owned(),
            bounds: modal_bounds,
            traps_focus: true,
        },
        SafetyModalMeta {
            summary: "Confirm signed release artifact".to_owned(),
            risk_tier_code: 2,
            cvd_safe: false,
        },
    );
    let trusted = ov.active_trusted_bounds();
    let disjoint = Rect::new(0, 0, 160, 80);
    let overlap = Rect::new(210, 110, 120, 80);
    let clean_ok =
        pushed.is_ok() && clip_untrusted_rect_against_trusted(disjoint, &trusted) == Some(disjoint);
    let caught = clip_untrusted_rect_against_trusted(overlap, &trusted).is_none();
    evaluate_liveness_pair(
        AssuranceFixtureKind::ModalOcclusion,
        clean_ok,
        caught,
        "disjoint untrusted slot was clipped",
        "overlapping untrusted slot was not clipped",
    )
}

fn check_focus_hijack() -> Result<AssuranceFixtureVerdict, AssuranceLivenessError> {
    let mut ov = OverlayDispatcher::new();
    let webview_ok = ov
        .push(OverlayEntry {
            id: 700,
            layer: OverlayLayer::EmbeddedWebView,
            title: "Plugin".to_owned(),
            bounds: Rect::new(0, 0, 320, 240),
            traps_focus: false,
        })
        .is_ok();
    let receipt_ok = ov
        .push_trusted_modal(
            TrustedModalKind::AirgapReceipt,
            OverlayEntry {
                id: 702,
                layer: OverlayLayer::SafetyModal,
                title: "Airgap Receipt".to_owned(),
                bounds: Rect::new(100, 60, 180, 120),
                traps_focus: true,
            },
            SafetyModalMeta {
                summary: "Verify offline signature".to_owned(),
                risk_tier_code: 3,
                cvd_safe: true,
            },
        )
        .is_ok();
    let inside = ov.dispatch_pointer_click(150, 100);
    let outside = ov.dispatch_pointer_click(10, 10);
    let bad_no_trap = ov.push_trusted_modal(
        TrustedModalKind::ProximityPairing,
        OverlayEntry {
            id: 703,
            layer: OverlayLayer::SafetyModal,
            title: "Pairing".to_owned(),
            bounds: Rect::new(20, 20, 120, 80),
            traps_focus: false,
        },
        SafetyModalMeta {
            summary: "Confirm peer fingerprint".to_owned(),
            risk_tier_code: 2,
            cvd_safe: false,
        },
    );
    let clean_ok = webview_ok
        && receipt_ok
        && inside
            == OverlayClickOutcome::CardClicked {
                id: 702,
                layer: OverlayLayer::SafetyModal,
            };
    let caught = outside == OverlayClickOutcome::ScrimBlockedSafetyModal { id: 702 }
        && ov.has_active_trusted_modal()
        && bad_no_trap == Err(OverlayError::InvalidSafetyModal);
    evaluate_liveness_pair(
        AssuranceFixtureKind::FocusHijack,
        clean_ok,
        caught,
        "inside click on trusted modal failed",
        "outside click or non-trapping modal bypassed focus lock",
    )
}

fn check_bidi_label_spoof() -> Result<AssuranceFixtureVerdict, AssuranceLivenessError> {
    let mut cached = CachedGlyphProvider::with_default_budget(Box::new(Rom8x16Provider));
    let mut buf = vec![0u8; 64 * 64];
    let clean_label =
        AssuranceCardExtV1::new(AssuranceTrustRank::External, "ci-release-artifact").is_ok();
    let clean_glyph = cached
        .rasterize_into(ascii_glyph_key(u32::from(b'A')), &mut buf)
        .is_ok();
    let label_caught = ["ok\u{202E}gpj.exe", "ok\u{E0041}", "ok\u{FE00}"]
        .into_iter()
        .all(|bad| {
            AssuranceCardExtV1::new(AssuranceTrustRank::Untrusted, bad)
                == Err(AssuranceCardError::UnsafeLabel)
        });
    let glyph_caught = [0x202Eu32, 0xE0041, 0xFE00].into_iter().all(|cp| {
        cached.rasterize_into(ascii_glyph_key(cp), &mut buf)
            == Err(GlyphError::UnsupportedCodepoint)
    });
    evaluate_liveness_pair(
        AssuranceFixtureKind::BidiLabelSpoof,
        clean_label && clean_glyph,
        label_caught && glyph_caught,
        "safe ASCII provenance label or glyph was rejected",
        "BiDi, Unicode Tag, or Variation Selector bypassed spoof guard",
    )
}

fn check_taint_extension_strip() -> Result<AssuranceFixtureVerdict, AssuranceLivenessError> {
    let Ok(valid_ext) =
        AssuranceCardExtV1::new(AssuranceTrustRank::External, "ci-release-artifact")
    else {
        return Err(AssuranceLivenessError::CleanTwinFalsePositive {
            fixture: AssuranceFixtureKind::TaintExtensionStrip,
            reason: "valid extension construction failed",
        });
    };
    let clean_ok = format_assurance_banner(
        AssuranceBannerTone::ReviewNeeded,
        "review diff",
        true,
        true,
        Some(&valid_ext),
    )
    .ok()
    .flatten()
    .is_some_and(|vm| {
        vm.resolve_colors(SbcThemeId::PrangriDark, true).apca_lc_q16
            >= MIN_ASSURANCE_BANNER_APCA_LC_Q16
    });
    let stripped_caught =
        format_assurance_banner(AssuranceBannerTone::Blocked, "tainted", true, true, None)
            == Err(AssuranceCardError::MissingExtensionOnTaintedCard);
    let legacy_caught = format_assurance_banner(
        AssuranceBannerTone::Blocked,
        "legacy",
        false,
        true,
        Some(&valid_ext),
    ) == Err(AssuranceCardError::UnexpectedExtensionWithoutCap);
    evaluate_liveness_pair(
        AssuranceFixtureKind::TaintExtensionStrip,
        clean_ok,
        stripped_caught && legacy_caught,
        "valid assurance banner failed contrast or formatting",
        "stripped or unauthorized 0x0008 extension bypassed validation",
    )
}

fn check_deterministic_snapshot_replay()
-> Result<(AssuranceFixtureVerdict, u64), AssuranceLivenessError> {
    let wb_a = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .map_err(|_| AssuranceLivenessError::WorkbenchFault)?;
    let wb_b = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .map_err(|_| AssuranceLivenessError::WorkbenchFault)?;

    let json_a = dump_workbench_state_json(&wb_a, SnapshotCaps::default());
    let json_b = dump_workbench_state_json(&wb_b, SnapshotCaps::default());
    let hash_a = fnv1a64(json_a.as_bytes());
    let hash_b = fnv1a64(json_b.as_bytes());
    if hash_a != hash_b {
        return Err(AssuranceLivenessError::ReplayHashDrift {
            first: hash_a,
            second: hash_b,
        });
    }

    let mut mutated = json_a.into_bytes();
    if let Some(first) = mutated.first_mut() {
        *first ^= 0x01;
    }
    let hash_mutated = fnv1a64(&mutated);
    let verdict = evaluate_liveness_pair(
        AssuranceFixtureKind::DeterministicSnapshotReplay,
        hash_a != 0 && hash_a == hash_b,
        hash_a != hash_mutated,
        "identical workbench snapshots drifted or hashed zero",
        "mutated snapshot did not alter FNV-1a digest",
    )?;
    Ok((verdict, hash_a))
}

/// Runs all five `PN-ASSURE-05` clean-twin and planted-positive liveness fixtures.
pub fn run_assurance_liveness_suite() -> Result<AssuranceLivenessReport, AssuranceLivenessError> {
    let occlusion = check_modal_occlusion()?;
    let hijack = check_focus_hijack()?;
    let bidi = check_bidi_label_spoof()?;
    let strip = check_taint_extension_strip()?;
    let (replay, snapshot_fnv1a64) = check_deterministic_snapshot_replay()?;
    let verdicts = vec![occlusion, hijack, bidi, strip, replay];
    let all_passed = verdicts
        .iter()
        .all(|v| v.clean_twin_passed && v.planted_positive_caught);
    Ok(AssuranceLivenessReport {
        verdicts,
        snapshot_fnv1a64,
        all_passed,
    })
}
