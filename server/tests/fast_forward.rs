#[allow(dead_code)]
mod kit;

use std::time::Duration;

use mafia_server::{room::RoomState, game::{
    chat::ChatMessageVariant,
    components::fast_forward::FastForwardSetting,
    phase::PhaseType,
    role::Role,
}};

/// A skip agreed on as the lowest common target must not leave later targets behind,
/// or the leftover votes skip the next phase as soon as the last player agrees.
#[test]
fn disputed_skip_target_resets_every_vote() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Detective, Role::Mafioso]);
    kit::game::TestGame::new(&mut scenario.game).skip_to(PhaseType::Discussion, 2);
    let game = &mut scenario.game;
    let [a, b, c] = [scenario.players[0], scenario.players[1], scenario.players[2]];

    a.set_fast_forward_vote(game, FastForwardSetting::Phase { phase: PhaseType::Night, day: 2 });
    b.set_fast_forward_vote(game, FastForwardSetting::Phase { phase: PhaseType::Night, day: 2 });
    c.set_fast_forward_vote(game, FastForwardSetting::Phase { phase: PhaseType::Nomination, day: 2 });

    let _ = game.tick(Duration::ZERO);
    assert_eq!(game.current_phase().phase(), PhaseType::Nomination);
    for player in [a, b, c] {
        assert_eq!(player.fast_forward_vote(game), FastForwardSetting::None);
    }

    // One more vote must not be enough to skip Nomination.
    c.set_fast_forward_vote(game, FastForwardSetting::Skip);
    let _ = game.tick(Duration::ZERO);
    assert_eq!(game.current_phase().phase(), PhaseType::Nomination);
}

/// When everyone agrees on a later phase, the game keeps skipping until it gets there.
#[test]
fn agreed_target_skips_several_phases() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Detective, Role::Mafioso]);
    kit::game::TestGame::new(&mut scenario.game).skip_to(PhaseType::Discussion, 2);
    let game = &mut scenario.game;
    let target = FastForwardSetting::Phase { phase: PhaseType::Discussion, day: 3 };

    for player in scenario.players.clone() {
        player.set_fast_forward_vote(game, target.clone());
    }
    for _ in 0..10 {
        let _ = game.tick(Duration::ZERO);
    }
    assert_eq!(game.current_phase().phase(), PhaseType::Discussion);
    assert_eq!(game.day_number(), 3);
    for player in scenario.players.clone() {
        assert_eq!(player.fast_forward_vote(game), FastForwardSetting::None);
    }
}

/// Players who agree on a later phase keep skipping even if one player only wanted
/// the next phase, as long as that player then votes to keep going.
#[test]
fn late_agreement_after_skip_keeps_skipping() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Detective, Role::Mafioso]);
    kit::game::TestGame::new(&mut scenario.game).skip_to(PhaseType::Discussion, 2);
    let game = &mut scenario.game;
    let [a, b, c] = [scenario.players[0], scenario.players[1], scenario.players[2]];
    let night = FastForwardSetting::Phase { phase: PhaseType::Night, day: 2 };

    a.set_fast_forward_vote(game, night.clone());
    b.set_fast_forward_vote(game, night.clone());
    // Between the skip and the next phase, the last player joins the others' target.
    c.set_fast_forward_vote(game, FastForwardSetting::Skip);
    c.set_fast_forward_vote(game, night);
    for _ in 0..10 {
        let _ = game.tick(Duration::ZERO);
    }
    assert_eq!(game.current_phase().phase(), PhaseType::Night);
    assert_eq!(game.day_number(), 2);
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

/// A vote changed after a skip, while the phase is still ending, must not skip it again.
#[test]
fn vote_after_skip_does_not_skip_twice() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Detective, Role::Mafioso]);
    kit::game::TestGame::new(&mut scenario.game).skip_to(PhaseType::Discussion, 2);
    let game = &mut scenario.game;
    let [a, b, c] = [scenario.players[0], scenario.players[1], scenario.players[2]];
    let night = FastForwardSetting::Phase { phase: PhaseType::Night, day: 2 };

    a.set_fast_forward_vote(game, night.clone());
    b.set_fast_forward_vote(game, night.clone());
    c.set_fast_forward_vote(game, FastForwardSetting::Skip);
    // The phase hasn't ended yet; changing the vote must not post a second skip message.
    c.set_fast_forward_vote(game, night);

    let skips = a.chat_messages(game).iter()
        .filter(|m| *m.variant() == ChatMessageVariant::PhaseFastForwarded)
        .count();
    assert_eq!(skips, 1);
}
