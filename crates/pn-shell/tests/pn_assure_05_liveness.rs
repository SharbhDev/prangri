//! Verification suite for `PN-ASSURE-05` clean-twin and planted-positive liveness gates.

use pn_shell::{
    AssuranceFixtureKind, AssuranceLivenessError, evaluate_liveness_pair, run_all_gates,
    run_assurance_liveness_suite,
};

#[test]
fn assurance_liveness_suite_passes_all_five_clean_and_planted_fixtures()
-> Result<(), AssuranceLivenessError> {
    let first = run_assurance_liveness_suite()?;
    let second = run_assurance_liveness_suite()?;

    assert!(first.all_passed);
    assert_eq!(first.verdicts.len(), 5);
    assert_ne!(first.snapshot_fnv1a64, 0);
    assert_eq!(first.snapshot_fnv1a64, second.snapshot_fnv1a64);

    let json = first.to_json();
    assert!(json.contains("\"all_passed\":true"));
    for fixture in [
        AssuranceFixtureKind::ModalOcclusion,
        AssuranceFixtureKind::FocusHijack,
        AssuranceFixtureKind::BidiLabelSpoof,
        AssuranceFixtureKind::TaintExtensionStrip,
        AssuranceFixtureKind::DeterministicSnapshotReplay,
    ] {
        assert!(
            json.contains(fixture.id()),
            "missing fixture id {} in {json}",
            fixture.id()
        );
    }
    Ok(())
}

#[test]
fn inert_detector_and_false_positive_return_structured_errors() {
    assert_eq!(
        evaluate_liveness_pair(
            AssuranceFixtureKind::ModalOcclusion,
            true,
            false,
            "clean failed",
            "planted escaped",
        ),
        Err(AssuranceLivenessError::DetectorInert {
            fixture: AssuranceFixtureKind::ModalOcclusion,
            reason: "planted escaped",
        })
    );
    assert_eq!(
        evaluate_liveness_pair(
            AssuranceFixtureKind::BidiLabelSpoof,
            false,
            true,
            "clean rejected",
            "planted escaped",
        ),
        Err(AssuranceLivenessError::CleanTwinFalsePositive {
            fixture: AssuranceFixtureKind::BidiLabelSpoof,
            reason: "clean rejected",
        })
    );
}

#[test]
fn live_gate_suite_enforces_inv_gui_08_with_assurance_liveness() {
    let report = run_all_gates();
    assert_eq!(report.gates.len(), 23);
    assert!(report.all_passed, "gates failed: {:?}", report.gates);
    let gate = report.gates.iter().find(|g| g.id == "INV-GUI-08-occlusion");
    assert!(gate.is_some_and(|g| g.passed && g.detail.contains("PN-ASSURE-05")));
}
