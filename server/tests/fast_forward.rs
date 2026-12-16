#[allow(dead_code)]
mod kit;

use std::time::Duration;

use mafia_server::{room::RoomState, game::{
    components::fast_forward::FastForwardSetting,
    phase::PhaseType,
    role::Role,
}};

/// A skip agreed on as the lowest common target must not leave later targets behind,
/// or the leftover votes skip the next phase as soon as the last player agrees.
#[test]
fn skip_resets_every_players_vote() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Detective, Role::Mafioso]);
    kit::game::TestGame::new(&mut scenario.game).skip_to(PhaseType::Discussion, 2);
    let game = &mut scenario.game;
    let [a, b, c] = [scenario.players[0], scenario.players[1], scenario.players[2]];

    a.set_fast_forward_vote(game, FastForwardSetting::Phase { phase: PhaseType::Night, day: 2 });
    b.set_fast_forward_vote(game, FastForwardSetting::Phase { phase: PhaseType::Night, day: 2 });
    c.set_fast_forward_vote(game, FastForwardSetting::Phase { phase: PhaseType::Nomination, day: 2 });

    for player in [a, b, c] {
        assert_eq!(player.fast_forward_vote(game), FastForwardSetting::None);
    }

    let _ = game.tick(Duration::ZERO);
    assert_eq!(game.current_phase().phase(), PhaseType::Nomination);

    // One more vote must not be enough to skip Nomination.
    c.set_fast_forward_vote(game, FastForwardSetting::Skip);
    let _ = game.tick(Duration::ZERO);
    assert_eq!(game.current_phase().phase(), PhaseType::Nomination);
}

/// Votes the game hasn't reached yet survive a phase that ends on its own.
#[test]
fn unreached_votes_survive_natural_phase_end() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Detective, Role::Mafioso]);
    kit::game::TestGame::new(&mut scenario.game).skip_to(PhaseType::Discussion, 2);
    let game = &mut scenario.game;
    let a = scenario.players[0];
    let target = FastForwardSetting::Phase { phase: PhaseType::Night, day: 2 };

    a.set_fast_forward_vote(game, target.clone());
    kit::game::TestGame::new(game).next_phase();
    assert_eq!(game.current_phase().phase(), PhaseType::Nomination);
    assert_eq!(a.fast_forward_vote(game), target);
}
