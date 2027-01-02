use super::*;
use crate::core::protocol::RC_OK;

#[test]
fn prism_pipe_initializes_places_mutates_and_renders() {
    use crate::core::pipe::PipeGame;
    use crate::core::protocol::{GAME_ID_PIPE, IN_BOARD, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_PIPE, 20_818, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("pipe init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = PipeGame::new(PrangriWorld, 20_818, 0, 0);
    let mut aud = Vec::new();
    assert_eq!(g.grid_size(), 7);
    assert_eq!(g.flow_len(), 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.placed_count() >= 2);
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
fn prism_sweep_initializes_reveals_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_SWEEP, IN_BOARD, IN_JUMP, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    use crate::core::sweep::SweepGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_SWEEP, 20_818, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("sweep init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = SweepGame::new(PrangriWorld, 20_818, 0, 0);
    let mut aud = Vec::new();
    assert_eq!(g.grid_size(), 7);
    assert_eq!(g.mine_count(), 8);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_JUMP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.revealed_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP,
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
