#![forbid(unsafe_code)]

use pn_flagship::PrangriWorld;
use pn_flagship::core::burst::BurstGame;
use pn_flagship::core::dash::DashGame;
use pn_flagship::core::protocol::{IN_BOARD, IN_LEFT, IN_SWAP, InputState, MeshId};
use pn_flagship::core::scene::SceneFrame;
use pn_flagship::core::sim::FlagshipGame;
use pn_flagship::core::slide::SlideGame;

#[test]
fn dash_sparks_use_world_position_valid_rgb_burst_cap_and_downward_gravity() {
    let mut game = DashGame::new(PrangriWorld, 20_816, 0, 0);
    let mut audio = Vec::new();
    // Move left into the guaranteed gem at (1, 2) (wx = -6.60, wy = 3.08) and trigger mutator.
    game.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_LEFT | IN_BOARD,
            ..InputState::default()
        },
        &mut audio,
    );

    let mut frame = SceneFrame::default();
    game.build_scene(&mut frame);
    let sparks: Vec<_> = frame
        .particles
        .iter()
        .filter(|p| p.mesh == MeshId::CapsuleLimb)
        .copied()
        .collect();
    assert_eq!(sparks.len(), 26);

    for p in &sparks {
        assert!(
            p.pos.x < -4.0 && p.pos.y > 2.0,
            "spark spawned at non-world coordinates: {:?}",
            p.pos
        );
        for ch in p.rgb {
            assert!(
                (0.0..=1.0).contains(&ch),
                "spark rgb out of [0, 1] gamut: {:?}",
                p.rgb
            );
        }
    }

    let first_vy_before = sparks[0].vel.y;
    game.tick(1.0 / 60.0, InputState::default(), &mut audio);
    let mut next_frame = SceneFrame::default();
    game.build_scene(&mut next_frame);
    let next_sparks: Vec<_> = next_frame
        .particles
        .iter()
        .filter(|p| p.mesh == MeshId::CapsuleLimb)
        .copied()
        .collect();
    assert_eq!(next_sparks.len(), 26);
    assert!(
        next_sparks[0].vel.y < first_vy_before,
        "spark vertical velocity must decrease under positive gravity: before={first_vy_before}, after={}",
        next_sparks[0].vel.y
    );
}

#[test]
fn burst_match_sparks_use_world_position_valid_rgb_and_downward_gravity() {
    let mut game = BurstGame::new(PrangriWorld, 20_816, 0, 0);
    let mut audio = Vec::new();
    let mut sparks = Vec::new();

    // Fire orbs straight up until a 3-orb color cluster pops and emits 14 sparks.
    for _ in 0..20 {
        game.tick(
            1.0 / 60.0,
            InputState {
                actions: IN_SWAP,
                ..InputState::default()
            },
            &mut audio,
        );
        for _ in 0..90 {
            game.tick(1.0 / 60.0, InputState::default(), &mut audio);
            if !game.shot_active() {
                break;
            }
        }
        let mut frame = SceneFrame::default();
        game.build_scene(&mut frame);
        sparks = frame
            .particles
            .iter()
            .filter(|p| p.mesh == MeshId::CapsuleLimb)
            .copied()
            .collect();
        if !sparks.is_empty() {
            break;
        }
    }
    assert!(
        sparks.len() >= 14,
        "expected a 3-orb burst match to emit >=14 sparks, got {}",
        sparks.len()
    );
    for p in &sparks {
        assert!(
            p.pos.y > 0.0,
            "burst spark should spawn in upper orb rack, got {:?}",
            p.pos
        );
        for ch in p.rgb {
            assert!(
                (0.0..=1.0).contains(&ch),
                "burst spark rgb out of [0, 1] gamut: {:?}",
                p.rgb
            );
        }
    }

    let first_vy_before = sparks[0].vel.y;
    game.tick(1.0 / 60.0, InputState::default(), &mut audio);
    let mut next_frame = SceneFrame::default();
    game.build_scene(&mut next_frame);
    let next_sparks: Vec<_> = next_frame
        .particles
        .iter()
        .filter(|p| p.mesh == MeshId::CapsuleLimb)
        .copied()
        .collect();
    assert!(!next_sparks.is_empty());
    assert!(
        next_sparks[0].vel.y < first_vy_before,
        "burst spark vertical velocity must decrease under positive gravity: before={first_vy_before}, after={}",
        next_sparks[0].vel.y
    );
}

#[test]
fn slide_sparks_use_world_position_valid_rgb_and_downward_gravity() {
    let mut game = SlideGame::new(PrangriWorld, 20_816, 0, 0);
    let mut audio = Vec::new();
    // Step left off center to x = -1.05, then trigger mutator to emit 16 sparks at [-1.05, 0.0, 0.45].
    game.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_LEFT,
            ..InputState::default()
        },
        &mut audio,
    );
    game.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut audio,
    );

    let mut frame = SceneFrame::default();
    game.build_scene(&mut frame);
    let sparks: Vec<_> = frame
        .particles
        .iter()
        .filter(|p| p.mesh == MeshId::CapsuleLimb)
        .copied()
        .collect();
    assert_eq!(sparks.len(), 16);
    for p in &sparks {
        assert!(
            p.pos.x < -0.5,
            "slide spark should spawn at player world x=-1.05, got {:?}",
            p.pos
        );
        for ch in p.rgb {
            assert!(
                (0.0..=1.0).contains(&ch),
                "slide spark rgb out of [0, 1] gamut: {:?}",
                p.rgb
            );
        }
    }

    let first_vy_before = sparks[0].vel.y;
    game.tick(1.0 / 60.0, InputState::default(), &mut audio);
    let mut next_frame = SceneFrame::default();
    game.build_scene(&mut next_frame);
    let next_sparks: Vec<_> = next_frame
        .particles
        .iter()
        .filter(|p| p.mesh == MeshId::CapsuleLimb)
        .copied()
        .collect();
    assert_eq!(next_sparks.len(), 16);
    assert!(
        next_sparks[0].vel.y < first_vy_before,
        "slide spark vertical velocity must decrease under positive gravity: before={first_vy_before}, after={}",
        next_sparks[0].vel.y
    );
}
