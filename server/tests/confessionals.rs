#[allow(dead_code)]
mod kit;

use mafia_server::{
    game::{
        chat::{ChatMessageVariant, MessageSender},
        components::confessionals::Confessionals,
        controllers::{ControllerID, ControllerInput, StringSelection, UnitSelection},
        player::PlayerReference,
        event::{AsInvokable as _, Invokable as _},
        prelude::OnGameEnding,
        game_conclusion::GameConclusion,
        modifiers::ModifierID,
        phase::{PhaseState, PhaseStateMachine, PhaseType},
        role::Role,
        Game, GameOverReason,
    },
    packet::ToServerPacket,
    vec_set::vec_set,
};
use kit::game::TestGame;

fn enable_confessionals(game: &mut Game) {
    game.settings.setups.first_mut().modifiers.set_modifier(ModifierID::Confessionals.default_state());
}

fn send_input(game: &mut Game, player: PlayerReference, input: ControllerInput) {
    game.on_player_message(0, player, ToServerPacket::ControllerInput { controller_input: input });
}

/// Saves a confessional on the server without submitting it
fn save(game: &mut Game, player: PlayerReference, text: &str) {
    send_input(game, player, ControllerInput::new(ControllerID::Confessional { player }, StringSelection(text.to_string())));
}

/// Submits a confessional the way the client does: save the text, then press submit
fn submit(game: &mut Game, player: PlayerReference, text: &str) {
    save(game, player, text);
    send_input(game, player, ControllerInput::new(ControllerID::SubmitConfessional { player }, UnitSelection));
}

fn saved(game: &Game, player: PlayerReference) -> Option<String> {
    ControllerID::Confessional { player }.get_string_selection(game).map(|StringSelection(text)| text.clone())
}

fn end_game(game: &mut Game) {
    OnGameEnding::new(vec_set![GameConclusion::Draw], GameOverReason::Concluded).as_invokable().invoke(game);
}

/// Everything sent after the game over message, as (phase type, day) headers and (sender index, text) entries
#[derive(Debug, PartialEq)]
enum Revealed {
    Header(PhaseType, u8),
    Entry(u8, String),
}

fn revealed_after_game_over(game: &Game, viewer: PlayerReference) -> Vec<Revealed> {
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
    submit(game, a, "first");
    submit(game, a, "second, rejected");
    submit(game, b, "   ");
    assert_eq!(Confessionals::current_confessional(game, a), Some(&"first".to_string()));
    assert_eq!(Confessionals::current_confessional(game, b), None);

    // A phase with no confessionals is left out
    PhaseStateMachine::next_phase(game, Some(PhaseState::Discussion));
    assert_eq!(Confessionals::current_confessional(game, a), None);

    // Repeated nominations each allow one confessional
    PhaseStateMachine::next_phase(game, Some(PhaseState::Nomination { trials_left: 3 }));
    submit(game, c, "nom one");
    submit(game, c, "nom one again");
    PhaseStateMachine::next_phase(game, Some(PhaseState::Nomination { trials_left: 2 }));
    submit(game, c, "nom two");
    submit(game, b, "b nom two");

    end_game(game);
    // No confessionals after the game ends
    submit(game, a, "too late");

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

    submit(game, a, "hello");
    assert_eq!(Confessionals::current_confessional(game, a), None);

    end_game(game);
    assert_eq!(revealed_after_game_over(game, a), vec![]);
}

#[test]
fn obituary_confessionals_use_the_phase_change_day_and_dead_players_cannot_submit() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso, Role::Detective]);
    let [a, b, c] = [scenario.players[0], scenario.players[1], scenario.players[2]];
    let game = &mut scenario.game;
    enable_confessionals(game);

    TestGame::new(game).skip_to(PhaseType::Obituary, 2);
    let phase_change_day = a.chat_messages(game).iter().rev().find_map(|m| match m.variant() {
        ChatMessageVariant::PhaseChange { phase, day_number } if phase.phase() == PhaseType::Obituary => Some(*day_number),
        _ => None,
    }).expect("obituary phase change message was sent");

    submit(game, a, "obituary");

    // Dead players can't submit
    b.die(game);
    submit(game, b, "from beyond");
    assert_eq!(Confessionals::current_confessional(game, b), None);

    // Nobody can submit during Recess
    PhaseStateMachine::next_phase(game, Some(PhaseState::Recess));
    submit(game, c, "recess");
    assert_eq!(Confessionals::current_confessional(game, c), None);

    end_game(game);
    assert_eq!(revealed_after_game_over(game, a), vec![
        Revealed::Header(PhaseType::Obituary, phase_change_day),
        Revealed::Entry(a.index(), "obituary".to_string()),
    ]);
}

#[test]
fn submitting_a_confessional_tells_nobody() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso, Role::Detective]);
    let players = scenario.players.clone();
    let game = &mut scenario.game;
    enable_confessionals(game);

    let before: Vec<usize> = players.iter().map(|p| p.chat_messages(game).len()).collect();
    submit(game, players[1], "secret");
    assert_eq!(Confessionals::current_confessional(game, players[1]), Some(&"secret".to_string()));

    let after: Vec<usize> = players.iter().map(|p| p.chat_messages(game).len()).collect();
    assert_eq!(before, after, "submitting a confessional should not send any chat message");
}

#[test]
fn confessionals_are_revealed_when_the_game_reaches_the_max_day() {
    use mafia_server::room::RoomState as _;

    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso, Role::Detective]);
    let a = scenario.players[0];
    let game = &mut scenario.game;
    enable_confessionals(game);

    submit(game, a, "first");
    TestGame::new(game).skip_to(PhaseType::Night, u8::MAX - 1);
    PhaseStateMachine::next_phase(game, None);
    assert_eq!(game.day_number(), u8::MAX);

    let _ = game.tick(std::time::Duration::ZERO);
    assert_eq!(game.current_phase().phase(), PhaseType::Recess);
    assert_eq!(game.day_number(), u8::MAX);
    assert!(!game.ticking, "the game should stop ticking once it reaches the max day");
    assert_eq!(revealed_after_game_over(game, a), vec![
        Revealed::Header(PhaseType::Briefing, 1),
        Revealed::Entry(a.index(), "first".to_string()),
    ]);
}

#[test]
fn saved_confessional_is_kept_until_it_is_submitted() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso, Role::Detective]);
    let a = scenario.players[0];
    let game = &mut scenario.game;
    enable_confessionals(game);

    // A saved draft stays on the server across phases
    save(game, a, "draft");
    PhaseStateMachine::next_phase(game, None);
    assert_eq!(saved(game, a), Some("draft".to_string()));

    // Submitting uses the saved text, and the draft is cleared for the next phase
    send_input(game, a, ControllerInput::new(ControllerID::SubmitConfessional { player: a }, UnitSelection));
    assert_eq!(Confessionals::current_confessional(game, a), Some(&"draft".to_string()));
    PhaseStateMachine::next_phase(game, None);
    assert_eq!(saved(game, a), Some(String::new()));
}
