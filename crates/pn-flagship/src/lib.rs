//! Pure-Rust zero-dependency Tier-2 WebGL2 PBR engine for Prangri (`pn-flagship`).

pub mod core;
pub mod world;

pub use crate::core::webgl2::boot::emit_boot_js;
pub use crate::core::webgl2::encoder::FlagshipEngine;
pub use crate::core::webgl2::shaders::total_glsl_bytes;
pub use crate::world::PrangriWorld;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::match3::Match3Game;
    use crate::core::math::{delta_e_ok, simulate_machado_deutan};
    use crate::core::protocol::{GAME_ID_METRO, GAME_ID_VAULT, RC_INVALID_GAME, RC_OK};
    use crate::core::sim::WorldPack;

    #[test]
    fn prangri_world_cvd_budget_nine_by_nine_and_engine_init_hold() {
        let pal = PrangriWorld.match3_gem_palette(true);
        for i in 0..pal.len() {
            for j in (i + 1)..pal.len() {
                let d = delta_e_ok(
                    simulate_machado_deutan(pal[i]),
                    simulate_machado_deutan(pal[j]),
                );
                assert!(d >= 0.12, "CVD pair ({i},{j}) delta_e_ok={d:.3} < 0.12");
            }
        }
        assert!(total_glsl_bytes() <= 49_152);
        let boot = emit_boot_js();
        assert!(!boot.contains(".style.") && !boot.contains("innerHTML"));
        assert!(boot.contains("dataset.grid"));
        assert!(boot.contains("querySelector('script[data-game-id][data-wasm]')"));
        assert!(matches!(
            FlagshipEngine::new(PrangriWorld, 99, 20_812, 960, 540, 0),
            Err(RC_INVALID_GAME)
        ));
        for gid in [GAME_ID_METRO, GAME_ID_VAULT] {
            let mut e = match FlagshipEngine::new(PrangriWorld, gid, 20_812, 960, 540, 0) {
                Ok(x) => x,
                Err(_) => panic!("init failed"),
            };
            assert_eq!(e.tick(16_667), RC_OK);
            assert!(e.render().is_ok_and(|n| n > 1_000));
            assert!(e.last_draw_calls() <= 40);
        }
        let m = Match3Game::new(PrangriWorld, 20_812, 0, 0);
        assert_eq!(m.size, 9);
        assert_eq!(m.grid.len(), 81);
    }

    #[test]
    fn skyrail_glass_panel_shatters_and_prism_mirror_fires_beam() {
        use crate::core::match3::SpecialKind;
        use crate::core::protocol::InputState;
        use crate::core::runner::{Obstacle, ObstacleKind, RunnerGame};
        use crate::core::sim::FlagshipGame;

        let mut r = RunnerGame::new(PrangriWorld, 20_812, 0);
        r.obstacles.clear();
        r.obstacles.push(Obstacle {
            kind: ObstacleKind::GlassPanel,
            lane: 1,
            z: 0.0,
            len: 6.4,
            phase: 0.38,
            triggered: false,
        });
        r.player_y = 2.40;
        r.grounded = true;
        r.tick(0.016, InputState::default(), &mut Vec::new());
        assert!(r.obstacles[0].triggered, "panel must start cracking");
        for _ in 0..30 {
            if let Some(p) = r.obstacles.first_mut() {
                p.z = 0.0;
            }
            r.tick(0.016, InputState::default(), &mut Vec::new());
        }
        assert!(r.obstacles.iter().all(|o| o.phase <= 0.0));
        assert!(r.score >= 60);

        // 9x9 chromatic mirror triggers cross-beam on PrismBomb supernova.
        let mut m = Match3Game::new(PrangriWorld, 20_812, 0, 0);
        let mirror_pos = m.idx(4, 4);
        m.grid[mirror_pos] = Some(crate::core::match3::Cell {
            color: 2,
            special: SpecialKind::None,
            sealed: false,
            tainted: false,
            ingot: false,
            mirror: true,
        });
        let p0 = m.idx(0, 0);
        let p1 = m.idx(0, 1);
        m.grid[p0] = Some(crate::core::match3::Cell {
            color: 0,
            special: SpecialKind::PrismBomb,
            sealed: false,
            tainted: false,
            ingot: false,
            mirror: false,
        });
        m.grid[p1] = Some(crate::core::match3::Cell {
            color: 1,
            special: SpecialKind::PrismBomb,
            sealed: false,
            tainted: false,
            ingot: false,
            mirror: false,
        });
        assert!(m.try_swap(0, 0, 0, 1, &mut Vec::new()));
        assert!(m.mirror_beams_fired >= 1);
    }

    #[test]
    fn prism_bowl_initializes_rolls_and_knocks_pins() {
        use crate::core::bowl::BowlGame;
        use crate::core::protocol::{GAME_ID_BOWL, IN_SWAP, InputState, OPT_REDUCED_MOTION};
        use crate::core::sim::FlagshipGame;

        let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_BOWL, 20_812, 960, 540, 0) {
            Ok(x) => x,
            Err(_) => panic!("bowl init failed"),
        };
        assert_eq!(e.tick(16_667), RC_OK);
        assert!(e.render().is_ok_and(|n| n > 1_000));
        assert!(e.last_draw_calls() <= 40);

        let mut g = BowlGame::new(PrangriWorld, 20_812, 0, 0);
        let mut aud = Vec::new();
        g.tick(
            1.0 / 60.0,
            InputState {
                options: OPT_REDUCED_MOTION,
                actions: IN_SWAP,
                ..InputState::default()
            },
            &mut aud,
        );
        for _ in 0..70 {
            g.tick(1.0 / 60.0, InputState::default(), &mut aud);
        }
        assert!(g.standing_pins() < 10);
    }

    #[test]
    fn prism_rink_initializes_hits_and_scores() {
        use crate::core::hockey::HockeyGame;
        use crate::core::protocol::{GAME_ID_HOCKEY, IN_SWAP, InputState};
        use crate::core::sim::FlagshipGame;

        let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_HOCKEY, 20_812, 960, 540, 0) {
            Ok(x) => x,
            Err(_) => panic!("hockey init failed"),
        };
        assert_eq!(e.tick(16_667), RC_OK);
        assert!(e.render().is_ok_and(|n| n > 1_000));
        assert!(e.last_draw_calls() <= 40);

        let mut g = HockeyGame::new(PrangriWorld, 20_812, 0, 0);
        let mut aud = Vec::new();
        g.tick(
            1.0 / 60.0,
            InputState {
                actions: IN_SWAP,
                ..InputState::default()
            },
            &mut aud,
        );
        g.set_puck_for_test(0.0, -5.2, 0.0, -14.0);
        for _ in 0..6 {
            g.tick(1.0 / 60.0, InputState::default(), &mut aud);
        }
        assert_eq!(g.player_goals(), 1);
    }

    #[test]
    fn prism_stack_initializes_clears_and_renders() {
        use crate::core::protocol::{GAME_ID_STACK, IN_SWAP, InputState};
        use crate::core::sim::FlagshipGame;
        use crate::core::stack::StackGame;

        let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_STACK, 20_812, 960, 540, 0) {
            Ok(x) => x,
            Err(_) => panic!("stack init failed"),
        };
        assert_eq!(e.tick(16_667), RC_OK);
        assert!(e.render().is_ok_and(|n| n > 1_000));
        assert!(e.last_draw_calls() <= 40);

        let mut g = StackGame::new(PrangriWorld, 20_812, 0, 0);
        let mut aud = Vec::new();
        g.fill_row_for_test(17);
        g.tick(
            1.0 / 60.0,
            InputState {
                actions: IN_SWAP,
                ..InputState::default()
            },
            &mut aud,
        );
        assert!(g.lines() >= 1);
    }

    #[test]
    fn prism_maze_initializes_moves_and_renders() {
        use crate::core::maze::MazeGame;
        use crate::core::protocol::{GAME_ID_MAZE, IN_BOARD, IN_LEFT, InputState};
        use crate::core::sim::FlagshipGame;

        let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_MAZE, 20_812, 960, 540, 0) {
            Ok(x) => x,
            Err(_) => panic!("maze init failed"),
        };
        assert_eq!(e.tick(16_667), RC_OK);
        assert!(e.render().is_ok_and(|n| n > 1_000));

        let mut g = MazeGame::new(PrangriWorld, 20_812, 0, 0);
        let mut aud = Vec::new();
        g.set_player_for_test(1.0, 1.0);
        g.tick(
            1.0 / 60.0,
            InputState {
                actions: IN_LEFT | IN_BOARD,
                ..InputState::default()
            },
            &mut aud,
        );
        assert!(g.fright_active());
    }

    #[test]
    fn prism_cycle_initializes_steers_and_renders() {
        use crate::core::cycle::CycleGame;
        use crate::core::protocol::{GAME_ID_CYCLE, IN_BOARD, IN_JUMP, IN_RIGHT, InputState};
        use crate::core::sim::FlagshipGame;
        let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_CYCLE, 20_812, 960, 540, 0) {
            Ok(x) => x,
            Err(_) => panic!("cycle init failed"),
        };
        assert_eq!(e.tick(16_667), RC_OK);
        assert!(e.render().is_ok_and(|n| n > 1_000));

        let mut g = CycleGame::new(PrangriWorld, 20_812, 0, 0);
        let mut aud = Vec::new();
        g.tick(
            1.0 / 60.0,
            InputState {
                actions: IN_RIGHT | IN_JUMP | IN_BOARD,
                ..InputState::default()
            },
            &mut aud,
        );
        for _ in 0..10 {
            g.tick(
                1.0 / 60.0,
                InputState {
                    actions: IN_JUMP,
                    ..InputState::default()
                },
                &mut aud,
            );
        }
        assert_eq!(g.player_dir(), 1);
        assert!(g.score() >= 20);
    }

    #[test]
    fn prism_roll_initializes_rolls_and_renders() {
        use crate::core::protocol::{GAME_ID_ROLL, IN_JUMP, IN_RIGHT, IN_SWAP, InputState};
        use crate::core::roll::RollGame;
        use crate::core::sim::FlagshipGame;
        let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_ROLL, 20_812, 960, 540, 0) {
            Ok(x) => x,
            Err(_) => panic!("roll init failed"),
        };
        assert_eq!(e.tick(16_667), RC_OK);
        assert!(e.render().is_ok_and(|n| n > 1_000));

        let mut g = RollGame::new(PrangriWorld, 20_812, 0, 0);
        let mut aud = Vec::new();
        g.tick(
            1.0 / 60.0,
            InputState {
                actions: IN_JUMP | IN_RIGHT | IN_SWAP,
                ..InputState::default()
            },
            &mut aud,
        );
        for _ in 0..25 {
            g.tick(
                1.0 / 60.0,
                InputState {
                    actions: IN_JUMP,
                    ..InputState::default()
                },
                &mut aud,
            );
        }
        assert!(g.marble_pos()[2] < -0.2);
    }

    #[test]
    fn prism_cross_initializes_hops_and_renders() {
        use crate::core::cross::CrossGame;
        use crate::core::protocol::{GAME_ID_CROSS, IN_JUMP, IN_SWAP, InputState};
        use crate::core::sim::FlagshipGame;
        let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_CROSS, 20_812, 960, 540, 0) {
            Ok(x) => x,
            Err(_) => panic!("cross init failed"),
        };
        assert_eq!(e.tick(16_667), RC_OK);
        assert!(e.render().is_ok_and(|n| n > 1_000));

        let mut g = CrossGame::new(PrangriWorld, 20_812, 0, 0);
        let mut aud = Vec::new();
        g.tick(
            1.0 / 60.0,
            InputState {
                actions: IN_JUMP | IN_SWAP,
                ..InputState::default()
            },
            &mut aud,
        );
        assert_eq!(g.row(), 3);
        assert!(g.score() >= 85);
    }

    #[test]
    fn prism_tank_initializes_fires_and_renders() {
        use crate::core::protocol::{GAME_ID_TANK, IN_BOARD, IN_SWAP, InputState};
        use crate::core::sim::FlagshipGame;
        use crate::core::tank::TankGame;
        let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_TANK, 20_812, 960, 540, 0) {
            Ok(x) => x,
            Err(_) => panic!("tank init failed"),
        };
        assert_eq!(e.tick(16_667), RC_OK);
        assert!(e.render().is_ok_and(|n| n > 1_000));

        let mut g = TankGame::new(PrangriWorld, 20_812, 0, 0);
        let mut aud = Vec::new();
        g.tick(
            1.0 / 60.0,
            InputState {
                actions: IN_SWAP | IN_BOARD,
                ..InputState::default()
            },
            &mut aud,
        );
        assert!(g.shells_active() >= 1);
    }

    #[test]
    fn prism_hop_initializes_hops_and_renders() {
        use crate::core::hop::HopGame;
        use crate::core::protocol::{GAME_ID_HOP, IN_LEFT, IN_SWAP, InputState};
        use crate::core::sim::FlagshipGame;
        let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_HOP, 20_812, 960, 540, 0) {
            Ok(x) => x,
            Err(_) => panic!("hop init failed"),
        };
        assert_eq!(e.tick(16_667), RC_OK);
        assert!(e.render().is_ok_and(|n| n > 1_000));

        let mut g = HopGame::new(PrangriWorld, 20_812, 0, 0);
        let mut aud = Vec::new();
        g.tick(
            1.0 / 60.0,
            InputState {
                actions: IN_LEFT | IN_SWAP,
                ..InputState::default()
            },
            &mut aud,
        );
        assert_eq!(g.pos(), (0, 0));
        assert!(g.score() >= 60);
    }

    #[test]
    fn prism_invade_initializes_fires_and_renders() {
        use crate::core::invade::InvadeGame;
        use crate::core::protocol::{GAME_ID_INVADE, IN_BOARD, IN_SWAP, InputState};
        use crate::core::sim::FlagshipGame;
        let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_INVADE, 20_812, 960, 540, 0) {
            Ok(x) => x,
            Err(_) => panic!("invade init failed"),
        };
        assert_eq!(e.tick(16_667), RC_OK);
        assert!(e.render().is_ok_and(|n| n > 1_000));

        let mut g = InvadeGame::new(PrangriWorld, 20_812, 0, 0);
        let mut aud = Vec::new();
        g.tick(
            1.0 / 60.0,
            InputState {
                actions: IN_SWAP | IN_BOARD,
                ..InputState::default()
            },
            &mut aud,
        );
        assert!(g.active_bolts() >= 1);
        assert!(g.mutator_active());
    }

    #[test]
    fn prism_bomber_initializes_drops_detonates_and_renders() {
        use crate::core::bomber::BomberGame;
        use crate::core::protocol::{GAME_ID_BOMBER, IN_BOARD, IN_SWAP, InputState};
        use crate::core::sim::FlagshipGame;
        let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_BOMBER, 20_812, 960, 540, 0) {
            Ok(x) => x,
            Err(_) => panic!("bomber init failed"),
        };
        assert_eq!(e.tick(16_667), RC_OK);
        assert!(e.render().is_ok_and(|n| n > 1_000));

        let mut g = BomberGame::new(PrangriWorld, 20_812, 0, 0);
        let mut aud = Vec::new();
        g.tick(
            1.0 / 60.0,
            InputState {
                actions: IN_SWAP | IN_BOARD,
                ..InputState::default()
            },
            &mut aud,
        );
        assert_eq!(g.active_bombs(), 1);
        assert!(g.mutator_active());
        for _ in 0..150 {
            g.tick(1.0 / 60.0, InputState::default(), &mut aud);
        }
        assert_eq!(g.active_bombs(), 0);
    }

    #[test]
    fn prism_meteor_initializes_fires_mutates_and_renders() {
        use crate::core::meteor::MeteorGame;
        use crate::core::protocol::{GAME_ID_METEOR, IN_BOARD, IN_SWAP, InputState};
        use crate::core::sim::FlagshipGame;
        let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_METEOR, 20_812, 960, 540, 0) {
            Ok(x) => x,
            Err(_) => panic!("meteor init failed"),
        };
        assert_eq!(e.tick(16_667), RC_OK);
        assert!(e.render().is_ok_and(|n| n > 1_000));

        let mut g = MeteorGame::new(PrangriWorld, 20_812, 0, 0);
        let mut aud = Vec::new();
        g.tick(
            1.0 / 60.0,
            InputState {
                actions: IN_SWAP | IN_BOARD,
                ..InputState::default()
            },
            &mut aud,
        );
        assert!(g.active_bolts() >= 1);
        assert!(g.mutator_active());
    }

    #[test]
    fn prism_missile_initializes_fires_mutates_and_renders() {
        use crate::core::missile::MissileGame;
        use crate::core::protocol::{GAME_ID_MISSILE, IN_BOARD, IN_SWAP, InputState};
        use crate::core::sim::FlagshipGame;
        let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_MISSILE, 20_812, 960, 540, 0) {
            Ok(x) => x,
            Err(_) => panic!("missile init failed"),
        };
        assert_eq!(e.tick(16_667), RC_OK);
        assert!(e.render().is_ok_and(|n| n > 1_000));

        let mut g = MissileGame::new(PrangriWorld, 20_812, 0, 0);
        let mut aud = Vec::new();
        g.tick(
            1.0 / 60.0,
            InputState {
                actions: IN_SWAP | IN_BOARD,
                ..InputState::default()
            },
            &mut aud,
        );
        assert!(g.active_bolts() >= 1);
        assert!(g.mutator_active());
    }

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
}
