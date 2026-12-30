//! `SbcIntent` to `UiIntent` mapping contract (`ADR-0017` follow-up 2).

use pn_sbc::{KeyEvent, PaneId, RiskTier, SbcIntent, SbcThemeId, WorkspaceKind};
use pn_seam::{UiIntent, sbc_intent_to_ui_intent};

fn map(intent: SbcIntent) -> Option<UiIntent> {
    sbc_intent_to_ui_intent(&intent, RiskTier::Medium, false)
}

#[test]
fn shared_variants_map_to_one_ui_intent() {
    for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
        assert_eq!(
            map(SbcIntent::FocusPane(pane)),
            Some(UiIntent::FocusPane(pane))
        );
    }
    for workspace in [WorkspaceKind::IdeFull, WorkspaceKind::ThreadFirst] {
        assert_eq!(
            map(SbcIntent::MorphWorkspace(workspace)),
            Some(UiIntent::MorphWorkspace(workspace))
        );
    }
}

#[test]
fn safety_variants_keep_the_other_half_of_the_host_state() {
    for cvd_safe in [false, true] {
        assert_eq!(
            sbc_intent_to_ui_intent(
                &SbcIntent::SetRiskTier(RiskTier::High),
                RiskTier::Low,
                cvd_safe
            ),
            Some(UiIntent::SetSafetyTier {
                tier: RiskTier::High,
                cvd_safe,
            })
        );
        assert_eq!(
            sbc_intent_to_ui_intent(&SbcIntent::ToggleCvdSafe, RiskTier::High, cvd_safe),
            Some(UiIntent::SetSafetyTier {
                tier: RiskTier::High,
                cvd_safe: !cvd_safe,
            })
        );
    }
}

#[test]
fn host_local_variants_have_no_ui_intent() {
    for intent in [
        SbcIntent::Key(KeyEvent::Char('a')),
        SbcIntent::Key(KeyEvent::Tab),
        SbcIntent::Paste(b"text".to_vec()),
        SbcIntent::FocusNext,
        SbcIntent::FocusPrev,
        SbcIntent::SetTheme(SbcThemeId::PrangriDark),
        SbcIntent::Resize {
            width: 800,
            height: 480,
        },
    ] {
        assert_eq!(map(intent.clone()), None, "{intent:?}");
    }
}
