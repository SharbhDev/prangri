#![forbid(unsafe_code)]

use pn_flagship::PrangriWorld;
use pn_flagship::core::blitz::BlitzGame;
use pn_flagship::core::burst::BurstGame;
use pn_flagship::core::climb::ClimbGame;
use pn_flagship::core::dash::DashGame;
use pn_flagship::core::defend::DefendGame;
use pn_flagship::core::dig::DigGame;
use pn_flagship::core::joust::JoustGame;
use pn_flagship::core::protocol::{
    HDR_FLAG_REDUCED_MOTION, IN_BOARD, IN_LEFT, IN_SWAP, InputState, MeshId, OPT_CVD_SAFE,
    OPT_REDUCED_MOTION,
};
use pn_flagship::core::scene::SceneFrame;
use pn_flagship::core::sim::FlagshipGame;
use pn_flagship::core::slice::SliceGame;
use pn_flagship::core::slide::SlideGame;
use pn_flagship::core::viper::ViperGame;
use pn_flagship::core::vortex::VortexGame;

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

fn assert_runtime_options_sync(game: &mut dyn FlagshipGame, name: &str) {
    let mut audio = Vec::new();
    let mut frame_default = SceneFrame::default();
    let mut frame_cvd = SceneFrame::default();

    game.tick(0.0, InputState::default(), &mut audio);
    assert_eq!(
        game.header_flags() & HDR_FLAG_REDUCED_MOTION,
        0,
        "{name}: reduced motion should start off"
    );
    game.build_scene(&mut frame_default);

    game.tick(
        0.0,
        InputState {
            options: OPT_CVD_SAFE | OPT_REDUCED_MOTION,
            ..InputState::default()
        },
        &mut audio,
    );
    assert_ne!(
        game.header_flags() & HDR_FLAG_REDUCED_MOTION,
        0,
        "{name}: reduced motion must toggle on at runtime"
    );
    game.build_scene(&mut frame_cvd);
    let colors_default: Vec<[f32; 4]> = frame_default.instances.iter().map(|i| i.color).collect();
    let colors_cvd: Vec<[f32; 4]> = frame_cvd.instances.iter().map(|i| i.color).collect();
    assert_ne!(
        colors_default, colors_cvd,
        "{name}: CVD-safe toggle must update rendered palette colors at runtime"
    );

    game.tick(0.0, InputState::default(), &mut audio);
    assert_eq!(
        game.header_flags() & HDR_FLAG_REDUCED_MOTION,
        0,
        "{name}: reduced motion must toggle back off at runtime"
    );
}

#[test]
fn runtime_cvd_and_reduced_motion_options_sync_in_all_eight_games() {
    let mut games: Vec<(&str, Box<dyn FlagshipGame>)> = vec![
        (
            "blitz",
            Box::new(BlitzGame::new(PrangriWorld, 20_814, 0, 0)),
        ),
        (
            "climb",
            Box::new(ClimbGame::new(PrangriWorld, 20_813, 0, 0)),
        ),
        (
            "defend",
            Box::new(DefendGame::new(PrangriWorld, 20_812, 0, 0)),
        ),
        ("dig", Box::new(DigGame::new(PrangriWorld, 20_812, 0, 0))),
        (
            "joust",
            Box::new(JoustGame::new(PrangriWorld, 20_812, 0, 0)),
        ),
        (
            "slice",
            Box::new(SliceGame::new(PrangriWorld, 20_814, 0, 0)),
        ),
        (
            "viper",
            Box::new(ViperGame::new(PrangriWorld, 20_812, 0, 0)),
        ),
        (
            "vortex",
            Box::new(VortexGame::new(PrangriWorld, 20_812, 0, 0)),
        ),
    ];
    for (name, game) in &mut games {
        assert_runtime_options_sync(game.as_mut(), name);
    }
}
