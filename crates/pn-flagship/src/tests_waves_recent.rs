use super::*;
use crate::core::protocol::RC_OK;

#[test]
fn prism_lander_initializes_thrusts_mutates_and_renders() {
    use crate::core::lander::LanderGame;
    use crate::core::protocol::{GAME_ID_LANDER, IN_BOARD, IN_JUMP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_LANDER, 20_812, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("lander init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = LanderGame::new(PrangriWorld, 20_812, 0, 0);
    let mut aud = Vec::new();
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_JUMP | IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.thrusting());
    assert!(g.mutator_active());
}

#[test]
fn prism_viper_initializes_fires_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_VIPER, IN_BOARD, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    use crate::core::viper::ViperGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_VIPER, 20_812, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("viper init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = ViperGame::new(PrangriWorld, 20_812, 0, 0);
    let mut aud = Vec::new();
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP | IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.bolt_count() >= 1);
    assert!(g.segment_count() >= 10);
    assert!(g.mutator_active());
}

#[test]
fn prism_vortex_initializes_fires_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_VORTEX, IN_BOARD, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    use crate::core::vortex::VortexGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_VORTEX, 20_812, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("vortex init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = VortexGame::new(PrangriWorld, 20_812, 0, 0);
    let mut aud = Vec::new();
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP | IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.bolt_count() >= 1);
    assert!(g.mutator_active());
}

#[test]
fn prism_dig_initializes_pumps_mutates_and_renders() {
    use crate::core::dig::DigGame;
    use crate::core::protocol::{GAME_ID_DIG, IN_BOARD, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_DIG, 20_812, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("dig init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = DigGame::new(PrangriWorld, 20_812, 0, 0);
    let mut aud = Vec::new();
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP | IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.pumping());
    assert!(g.foe_count() >= 3);
    assert!(g.mutator_active());
}

#[test]
fn prism_defend_initializes_fires_mutates_and_renders() {
    use crate::core::defend::DefendGame;
    use crate::core::protocol::{GAME_ID_DEFEND, IN_BOARD, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_DEFEND, 20_812, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("defend init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = DefendGame::new(PrangriWorld, 20_812, 0, 0);
    let mut aud = Vec::new();
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP | IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.bolt_count() >= 1);
    assert!(g.foe_count() >= 1);
    assert!(g.mutator_active());
}

#[test]
fn prism_joust_initializes_flaps_mutates_and_renders() {
    use crate::core::joust::JoustGame;
    use crate::core::protocol::{GAME_ID_JOUST, IN_BOARD, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_JOUST, 20_812, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("joust init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = JoustGame::new(PrangriWorld, 20_812, 0, 0);
    let mut aud = Vec::new();
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP | IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.vy() > 0.0);
    assert!(g.knight_count() >= 4);
    assert!(g.mutator_active());
}

#[test]
fn prism_climb_initializes_jumps_mutates_and_renders() {
    use crate::core::climb::ClimbGame;
    use crate::core::protocol::{GAME_ID_CLIMB, IN_BOARD, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_CLIMB, 20_813, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("climb init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = ClimbGame::new(PrangriWorld, 20_813, 0, 0);
    let mut aud = Vec::new();
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP | IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.vy() > 0.0);
    assert!(g.barrel_count() >= 2);
    assert!(g.mutator_active());
}

#[test]
fn prism_blitz_initializes_fires_mutates_and_renders() {
    use crate::core::blitz::BlitzGame;
    use crate::core::protocol::{GAME_ID_BLITZ, IN_BOARD, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_BLITZ, 20_814, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("blitz init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = BlitzGame::new(PrangriWorld, 20_814, 0, 0);
    let mut aud = Vec::new();
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP | IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.bolt_count() >= 1);
    assert!(g.foe_count() >= 4);
    assert!(g.mutator_active());
}

#[test]
fn prism_slice_initializes_carves_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_SLICE, IN_BOARD, IN_RIGHT, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    use crate::core::slice::SliceGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_SLICE, 20_814, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("slice init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = SliceGame::new(PrangriWorld, 20_814, 0, 0);
    let mut aud = Vec::new();
    for _ in 0..8 {
        g.tick(
            1.0 / 60.0,
            InputState {
                actions: IN_RIGHT | IN_SWAP | IN_BOARD,
                ..InputState::default()
            },
            &mut aud,
        );
    }
    assert!(g.claimed_pct() <= 100);
    assert!(g.sparx_count() >= 2);
    assert!(g.mutator_active());
}

#[test]
fn prism_burst_initializes_fires_mutates_and_renders() {
    use crate::core::burst::BurstGame;
    use crate::core::protocol::{GAME_ID_BURST, IN_BOARD, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_BURST, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("burst init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = BurstGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert!(g.orb_count() >= 15);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.shot_active());
    assert!(g.mutator_active());
}

#[test]
fn prism_dash_initializes_digs_mutates_and_renders() {
    use crate::core::dash::DashGame;
    use crate::core::protocol::{GAME_ID_DASH, IN_BOARD, IN_LEFT, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_DASH, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("dash init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = DashGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert!(g.boulder_count() >= 6);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD | IN_LEFT,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.gem_count() >= 1);
    assert!(g.mutator_active());
}

#[test]
fn prism_slide_initializes_kicks_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_SLIDE, IN_BOARD, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    use crate::core::slide::SlideGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_SLIDE, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("slide init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = SlideGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert!(g.block_count() >= 5);
    assert!(g.drone_count() >= 3);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.sliding_active());
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_vial_initializes_rotates_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_VIAL, IN_BOARD, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    use crate::core::vial::VialGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_VIAL, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("vial init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = VialGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert!(g.virus_count() >= 6);
    assert_eq!(g.pill_orient(), 0);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert_eq!(g.pill_orient(), 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_raid_initializes_fires_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_RAID, IN_BOARD, IN_SWAP, InputState};
    use crate::core::raid::RaidGame;
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_RAID, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("raid init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = RaidGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert!(g.target_count() >= 5);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.bolt_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_lode_initializes_digs_mutates_and_renders() {
    use crate::core::lode::LodeGame;
    use crate::core::protocol::{GAME_ID_LODE, IN_BOARD, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_LODE, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("lode init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = LodeGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    let start_gold = g.gold_remaining();
    assert!(start_gold >= 6);
    assert!(g.guard_count() >= 2);
    assert_eq!(g.pit_count(), 0);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.pit_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
    assert_eq!(g.gold_remaining(), start_gold - 1);
}

#[test]
fn prism_rover_initializes_jumps_fires_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_ROVER, IN_BOARD, IN_JUMP, IN_SWAP, InputState};
    use crate::core::rover::RoverGame;
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_ROVER, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("rover init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = RoverGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert!(g.hazard_count() >= 5);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_JUMP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.jumping());
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.bolt_count() >= 2);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_heli_initializes_flies_fires_mutates_and_renders() {
    use crate::core::heli::HeliGame;
    use crate::core::protocol::{GAME_ID_HELI, IN_BOARD, IN_JUMP, IN_RIGHT, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_HELI, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("heli init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = HeliGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert!(g.bunker_count() >= 3);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_JUMP | IN_RIGHT | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.bolt_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_lift_initializes_rides_fires_mutates_and_renders() {
    use crate::core::lift::LiftGame;
    use crate::core::protocol::{GAME_ID_LIFT, IN_BOARD, IN_ROLL, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_LIFT, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("lift init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = LiftGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert!(g.intel_remaining() >= 4);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_ROLL | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.bolt_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_dive_initializes_swims_fires_mutates_and_renders() {
    use crate::core::dive::DiveGame;
    use crate::core::protocol::{GAME_ID_DIVE, IN_BOARD, IN_ROLL, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_DIVE, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("dive init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = DiveGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert!(g.hazard_count() >= 3);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_ROLL | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.bolt_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_dome_initializes_orbits_fires_mutates_and_renders() {
    use crate::core::dome::DomeGame;
    use crate::core::protocol::{GAME_ID_DOME, IN_BOARD, IN_ROLL, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_DOME, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("dome init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = DomeGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert_eq!(g.ring_segments_alive(), 36);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_ROLL | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.bolt_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_fort_initializes_flies_fires_mutates_and_renders() {
    use crate::core::fort::FortGame;
    use crate::core::protocol::{GAME_ID_FORT, IN_BOARD, IN_ROLL, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_FORT, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("fort init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = FortGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert!(g.target_count() >= 4);
    assert!(g.gate_count() >= 2);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_ROLL | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.bolt_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_disc_initializes_throws_parries_mutates_and_renders() {
    use crate::core::disc::DiscGame;
    use crate::core::protocol::{GAME_ID_DISC, IN_BOARD, IN_JUMP, IN_ROLL, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_DISC, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("disc init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = DiscGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert_eq!(g.ai_shields_left(), 3);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_JUMP | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.disc_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_ROLL,
            ..InputState::default()
        },
        &mut aud,
    );
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_chef_initializes_moves_peppers_mutates_and_renders() {
    use crate::core::chef::ChefGame;
    use crate::core::protocol::{GAME_ID_CHEF, IN_BOARD, IN_RIGHT, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_CHEF, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("chef init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = ChefGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert_eq!(g.slab_count(), 12);
    assert_eq!(g.pepper_charges(), 4);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_RIGHT | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert_eq!(g.pepper_charges(), 3);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_serve_initializes_pours_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_SERVE, IN_BOARD, IN_JUMP, IN_SWAP, InputState};
    use crate::core::serve::ServeGame;
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_SERVE, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("serve init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = ServeGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert_eq!(g.lane_count(), 4);
    assert!(g.patron_count() >= 3);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_JUMP | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mug_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_rally_initializes_smokes_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_RALLY, IN_BOARD, IN_RIGHT, IN_SWAP, InputState};
    use crate::core::rally::RallyGame;
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_RALLY, 20_817, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("rally init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = RallyGame::new(PrangriWorld, 20_817, 0, 0);
    let mut aud = Vec::new();
    assert!(g.flag_count() >= 8);
    assert!(g.chaser_count() >= 2);
    let f0 = g.fuel_level();
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_RIGHT | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.smoke_count() >= 1);
    assert!(g.fuel_level() < f0);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}
