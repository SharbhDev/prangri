//! `SbcIntent` to `UiIntent` mapping (`ADR-0017`).

use pn_sbc::{RiskTier, SbcIntent};

use crate::intent::UiIntent;

/// Maps one SBC appliance intent to its `StranglerSeam` command.
///
/// `risk_tier` and `cvd_safe` are the current `SbcHost` values. `UiIntent` sets both at once,
/// so a change to one value keeps the other value.
///
/// Returns `None` for a host-local action:
///
/// * `Key`, `Paste`: `SbcHost` edits its own buffer and owns paste sanitization.
/// * `FocusNext`, `FocusPrev`: the result depends on the `SbcHost` focus ring.
/// * `SetTheme`, `Resize`: `UiIntent` has no display command.
#[must_use]
pub const fn sbc_intent_to_ui_intent(
    intent: &SbcIntent,
    risk_tier: RiskTier,
    cvd_safe: bool,
) -> Option<UiIntent> {
    // No wildcard arm: a new `SbcIntent` variant must get a mapping decision here.
    match intent {
        SbcIntent::FocusPane(pane) => Some(UiIntent::FocusPane(*pane)),
        SbcIntent::MorphWorkspace(workspace) => Some(UiIntent::MorphWorkspace(*workspace)),
        SbcIntent::SetRiskTier(tier) => Some(UiIntent::SetSafetyTier {
            tier: *tier,
            cvd_safe,
        }),
        SbcIntent::ToggleCvdSafe => Some(UiIntent::SetSafetyTier {
            tier: risk_tier,
            cvd_safe: !cvd_safe,
        }),
        SbcIntent::Key(_)
        | SbcIntent::Paste(_)
        | SbcIntent::FocusNext
        | SbcIntent::FocusPrev
        | SbcIntent::SetTheme(_)
        | SbcIntent::Resize { .. } => None,
    }
}
