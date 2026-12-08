#[allow(dead_code)]
mod kit;

use mafia_server::{
    game::{
        chat::{ChatMessageVariant, MessageSender},
        components::confessionals::Confessionals,
        event::{AsInvokable as _, Invokable as _},
        prelude::OnGameEnding,
        game_conclusion::GameConclusion,
        modifiers::ModifierID,
        phase::{PhaseState, PhaseStateMachine, PhaseType},
        role::Role,
        Game,
    },
    vec_set::vec_set,
};
use kit::game::TestGame;

fn enable_confessionals(game: &mut Game) {
    game.settings.modifiers.set_modifier(ModifierID::Confessionals.default_state());
}

fn end_game(game: &mut Game) {
    OnGameEnding::new(vec_set![GameConclusion::Draw]).as_invokable().invoke(game);
}

/// Everything sent after the game over message, as (phase type, day) headers and (sender index, text) entries
#[derive(Debug, PartialEq)]
enum Revealed {
    Header(PhaseType, u8),
    Entry(u8, String),
}

fn revealed_after_game_over(game: &Game, viewer: mafia_server::game::player::PlayerReference) -> Vec<Revealed> {
    let messages = viewer.chat_messages(game);
    let game_over = messages.iter()
        .position(|m| matches!(m.variant(), ChatMessageVariant::GameOver { .. }))
        .expect("game over message was sent");
    messages[game_over + 1..].iter().filter_map(|m| match m.variant() {
        ChatMessageVariant::ConfessionalsPhase { phase, day_number } => Some(Revealed::Header(phase.phase(), *day_number)),
        ChatMessageVariant::Normal { message_sender: MessageSender::Player { player }, text, .. } =>
            Some(Revealed::Entry(player.index(), text.clone())),
        _ => None,
    }).collect()
}

#[test]
fn confessionals_are_revealed_grouped_by_phase_after_game_over() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso, Role::Detective]);
    let [a, b, c] = [scenario.players[0], scenario.players[1], scenario.players[2]];
    let game = &mut scenario.game;
    enable_confessionals(game);

    // Briefing 1
    Confessionals::submit(game, a, "first".to_string());
    Confessionals::submit(game, a, "second, rejected".to_string());
    Confessionals::submit(game, b, "   ".to_string());
    assert_eq!(Confessionals::current_confessional(game, a), Some(&"first".to_string()));
    assert_eq!(Confessionals::current_confessional(game, b), None);

    // A phase with no confessionals is left out
    PhaseStateMachine::next_phase(game, Some(PhaseState::Discussion));
    assert_eq!(Confessionals::current_confessional(game, a), None);

    // Repeated nominations each allow one confessional
    PhaseStateMachine::next_phase(game, Some(PhaseState::Nomination { trials_left: 3 }));
    Confessionals::submit(game, c, "nom one".to_string());
    Confessionals::submit(game, c, "nom one again".to_string());
    PhaseStateMachine::next_phase(game, Some(PhaseState::Nomination { trials_left: 2 }));
    Confessionals::submit(game, c, "nom two".to_string());
    Confessionals::submit(game, b, "b nom two".to_string());

    end_game(game);
    // No confessionals after the game ends
    Confessionals::submit(game, a, "too late".to_string());

    let day = game.day_number();
    assert_eq!(revealed_after_game_over(game, a), vec![
        Revealed::Header(PhaseType::Briefing, 1),
        Revealed::Entry(a.index(), "first".to_string()),
        Revealed::Header(PhaseType::Nomination, day),
        Revealed::Entry(c.index(), "nom one".to_string()),
        Revealed::Header(PhaseType::Nomination, day),
        Revealed::Entry(c.index(), "nom two".to_string()),
        Revealed::Entry(b.index(), "b nom two".to_string()),
    ]);
}

#[test]
fn confessionals_do_nothing_without_the_modifier() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso, Role::Detective]);
    let a = scenario.players[0];
    let game = &mut scenario.game;

    Confessionals::submit(game, a, "hello".to_string());
    assert_eq!(Confessionals::current_confessional(game, a), None);

    end_game(game);
    assert_eq!(revealed_after_game_over(game, a), vec![]);
}

#[test]
fn obituary_confessional_header_matches_the_phase_change_day() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso, Role::Detective]);
    let [a, b] = [scenario.players[0], scenario.players[1]];
    let game = &mut scenario.game;
    enable_confessionals(game);

    TestGame::new(game).skip_to(PhaseType::Obituary, 2);
    let phase_change_day = a.chat_messages(game).iter().rev().find_map(|m| match m.variant() {
        ChatMessageVariant::PhaseChange { phase, day_number } if phase.phase() == PhaseType::Obituary => Some(*day_number),
        _ => None,
    }).expect("obituary phase change message was sent");

    // Dead players can still submit
    b.die(game);
    Confessionals::submit(game, b, "from beyond".to_string());

    // Nobody can submit during Recess
    PhaseStateMachine::next_phase(game, Some(PhaseState::Recess));
    Confessionals::submit(game, a, "recess".to_string());
    assert_eq!(Confessionals::current_confessional(game, a), None);

    end_game(game);
    assert_eq!(revealed_after_game_over(game, a), vec![
        Revealed::Header(PhaseType::Obituary, phase_change_day),
        Revealed::Entry(b.index(), "from beyond".to_string()),
    ]);
}
