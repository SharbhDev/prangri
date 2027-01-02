//! Integration tests for quarantined `xr_peer_v1` DTOs, scrubbing, and `inv-4`/`inv-8` guards.

use pn_seam::{
    MAX_XR_COORD_Q16, MAX_XR_EDGES, MAX_XR_FRAME_BYTES, MAX_XR_NODES, XR_FRAME_HEADER_BYTES,
    XR_PEER_CAP_TOKEN, XR_TAINT_OVERLAY_TAG, XrError, XrIntentProposalV1, XrProposalMode,
    XrSceneDeltaV1, XrSceneEdgeV1, XrSceneNodeV1,
};

fn sample_node(node_id: u32, label: &str, taint_tag: u16) -> XrSceneNodeV1 {
    XrSceneNodeV1 {
        node_id,
        label: label.to_owned(),
        metric_label: "p99=12ms".to_owned(),
        pos_q16: [65_536, -65_536, 131_072],
        taint_tag,
        sealed_safety: false,
    }
}

#[test]
fn scene_delta_roundtrips_and_scrubs_ansi_bidi_and_c0_labels() -> Result<(), XrError> {
    assert_eq!(XR_PEER_CAP_TOKEN, "xr_peer_v1");
    let delta = XrSceneDeltaV1 {
        epoch: 7,
        fidelity_tier: 3,
        sealed_safety: true,
        nodes: vec![
            sample_node(1, "\x1b[31msrxd\x1b[0m\u{202E}core\x07", 0),
            sample_node(2, "otlp-ingest\u{2066}ext\u{2069}", XR_TAINT_OVERLAY_TAG),
        ],
        edges: vec![XrSceneEdgeV1 {
            from_node: 1,
            to_node: 2,
            weight_bps: 7_500,
        }],
    };

    let wire = delta.sanitize_and_encode()?;
    assert!(wire.len() > XR_FRAME_HEADER_BYTES && wire.len() <= MAX_XR_FRAME_BYTES);
    let decoded = XrSceneDeltaV1::decode(&wire)?;
    assert_eq!(decoded.epoch, 7);
    assert_eq!(decoded.fidelity_tier, 3);
    assert!(decoded.sealed_safety);
    assert_eq!(decoded.nodes[0].label, "srxdcore");
    assert_eq!(decoded.nodes[1].label, "otlp-ingestext");
    assert_eq!(decoded.nodes[1].taint_tag, XR_TAINT_OVERLAY_TAG);
    assert_eq!(decoded.edges.len(), 1);
    assert_eq!(decoded.edges[0].weight_bps, 7_500);
    Ok(())
}

#[test]
fn scene_delta_rejects_node_edge_frame_coord_taint_and_tier_violations() -> Result<(), XrError> {
    let mut bad = XrSceneDeltaV1 {
        epoch: 0,
        fidelity_tier: 0,
        sealed_safety: false,
        nodes: vec![sample_node(1, "api", 0)],
        edges: Vec::new(),
    };
    assert_eq!(bad.sanitize_and_encode(), Err(XrError::InvalidEpoch));

    bad.epoch = 1;
    bad.fidelity_tier = 5;
    assert_eq!(bad.sanitize_and_encode(), Err(XrError::InvalidFidelityTier));

    bad.fidelity_tier = 2;
    bad.nodes[0].pos_q16[0] = MAX_XR_COORD_Q16 + 1;
    assert_eq!(
        bad.sanitize_and_encode(),
        Err(XrError::CoordinateOutOfRange)
    );

    bad.nodes[0].pos_q16[0] = 0;
    bad.nodes[0].taint_tag = 0x0042;
    assert_eq!(bad.sanitize_and_encode(), Err(XrError::InvalidTaintTag));

    bad.nodes[0].taint_tag = 0;
    bad.nodes.push(sample_node(1, "dup", 0));
    assert_eq!(bad.sanitize_and_encode(), Err(XrError::DuplicateNodeId));

    bad.nodes.clear();
    for id in 1..=(MAX_XR_NODES as u32 + 1) {
        bad.nodes.push(sample_node(id, "n", 0));
    }
    assert_eq!(bad.sanitize_and_encode(), Err(XrError::TooManyNodes));

    bad.nodes.truncate(2);
    for _ in 0..=MAX_XR_EDGES {
        bad.edges.push(XrSceneEdgeV1 {
            from_node: 1,
            to_node: 2,
            weight_bps: 100,
        });
    }
    assert_eq!(bad.sanitize_and_encode(), Err(XrError::TooManyEdges));

    bad.edges.truncate(1);
    bad.edges[0].weight_bps = 10_001;
    assert_eq!(bad.sanitize_and_encode(), Err(XrError::InvalidEdgeWeight));

    bad.edges[0].weight_bps = 500;
    let mut wire = bad.sanitize_and_encode()?;
    wire.push(0xAA);
    assert_eq!(XrSceneDeltaV1::decode(&wire), Err(XrError::TrailingBytes));

    let oversized = vec![0u8; MAX_XR_FRAME_BYTES + 1];
    assert_eq!(
        XrSceneDeltaV1::decode(&oversized),
        Err(XrError::FrameTooLarge)
    );
    Ok(())
}

#[test]
fn intent_proposal_enforces_stage_only_inv4_and_biometric_inv8() -> Result<(), XrError> {
    let valid = XrIntentProposalV1 {
        proposal_id: 42,
        target_node_id: 7,
        mode: XrProposalMode::Stage,
        biometric_step_up_required: true,
        prompt: "\x1b[33mSurvive\x1b[0m 10x traffic\u{202E}".to_owned(),
    };
    let wire = valid.sanitize_and_encode()?;
    let decoded = XrIntentProposalV1::decode(&wire)?;
    assert_eq!(decoded.mode, XrProposalMode::Stage);
    assert!(decoded.biometric_step_up_required);
    assert_eq!(decoded.prompt, "Survive 10x traffic");

    let mut confirm = valid.clone();
    confirm.mode = XrProposalMode::Confirm;
    assert_eq!(
        confirm.sanitize_and_encode(),
        Err(XrError::VoiceMutationForbidden)
    );

    let mut apply = valid.clone();
    apply.mode = XrProposalMode::Apply;
    assert_eq!(
        apply.sanitize_and_encode(),
        Err(XrError::VoiceMutationForbidden)
    );

    let mut no_bio = valid;
    no_bio.biometric_step_up_required = false;
    assert_eq!(
        no_bio.sanitize_and_encode(),
        Err(XrError::BiometricStepUpRequired)
    );

    // Forged wire bytes: header(8) + proposal_id(8) + target_node_id(4) = mode at index 20, bio at 21.
    let mut forged_mode = wire.clone();
    forged_mode[20] = 1;
    assert_eq!(
        XrIntentProposalV1::decode(&forged_mode),
        Err(XrError::VoiceMutationForbidden)
    );
    forged_mode[20] = 2;
    assert_eq!(
        XrIntentProposalV1::decode(&forged_mode),
        Err(XrError::VoiceMutationForbidden)
    );
    forged_mode[20] = 9;
    assert_eq!(
        XrIntentProposalV1::decode(&forged_mode),
        Err(XrError::UnknownProposalMode)
    );

    let mut forged_bio = wire;
    forged_bio[21] = 0;
    assert_eq!(
        XrIntentProposalV1::decode(&forged_bio),
        Err(XrError::BiometricStepUpRequired)
    );
    Ok(())
}

#[test]
fn scene_edges_require_both_endpoints_in_the_current_snapshot() -> Result<(), XrError> {
    let scene = XrSceneDeltaV1 {
        epoch: 1,
        fidelity_tier: 0,
        sealed_safety: false,
        nodes: vec![
            sample_node(u32::MAX, "worker", 0),
            sample_node(17, "api", 0),
        ],
        edges: vec![XrSceneEdgeV1 {
            from_node: 17,
            to_node: u32::MAX,
            weight_bps: 500,
        }],
    };
    let wire = scene.sanitize_and_encode()?;
    assert_eq!(XrSceneDeltaV1::decode(&wire)?, scene);

    for nodes in [
        vec![scene.nodes[0].clone()],
        vec![scene.nodes[1].clone()],
        vec![],
    ] {
        let mut partial = XrSceneDeltaV1 {
            nodes,
            edges: vec![],
            ..scene.clone()
        };
        let mut frame = partial.sanitize_and_encode()?;
        partial.edges.clone_from(&scene.edges);
        assert_eq!(partial.sanitize_and_encode(), Err(XrError::InvalidNodeId));

        // Set the edge count after the epoch, tier, safety flag and node count.
        frame[XR_FRAME_HEADER_BYTES + 8 + 1 + 1 + 2] = 1;
        frame.extend_from_slice(&wire[wire.len() - 10..]);
        assert_eq!(XrSceneDeltaV1::decode(&frame), Err(XrError::InvalidNodeId));
    }
    Ok(())
}
