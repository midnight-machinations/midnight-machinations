#[allow(dead_code)]
mod kit;

use mafia_server::{
    game::{
        chat::ChatMessageVariant,
        game_conclusion::GameConclusion,
        phase::{PhaseStateMachine, PhaseType},
        player::PlayerReference,
        role::Role,
        Game, GameOverReason,
    },
    room::RoomState as _,
    vec_set::vec_set,
};
use kit::game::TestGame;

/// The conclusions of every game over message the player received
fn game_over_conclusions(game: &Game, viewer: PlayerReference) -> Vec<serde_json::Value> {
    viewer.chat_messages(game).iter().filter_map(|m| match m.variant() {
        ChatMessageVariant::GameOver { synopsis } =>
            Some(serde_json::to_value(synopsis).expect("synopsis serializes")["conclusions"].clone()),
        _ => None,
    }).collect()
}

/// Reaches the start of day 255 without ticking
fn reach_max_day(game: &mut Game) {
    TestGame::new(game).skip_to(PhaseType::Night, u8::MAX - 1);
    PhaseStateMachine::next_phase(game, None);
    assert_eq!(game.day_number(), u8::MAX);
}

#[test]
fn reaching_the_max_day_ends_the_game_in_a_draw() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso, Role::Detective]);
    let a = scenario.players[0];
    let game = &mut scenario.game;
    reach_max_day(game);

    let _ = game.tick(std::time::Duration::ZERO);
    assert_eq!(game.current_phase().phase(), PhaseType::Recess);
    assert!(!game.ticking);
    assert_eq!(game.game_over_reason, Some(GameOverReason::ReachedMaxDay));
    assert_eq!(game_over_conclusions(game, a), vec![serde_json::to_value(vec_set![GameConclusion::Draw]).unwrap()]);
}

/// A game won on the max day ends once, with the winner, not a second time as a draw
#[test]
fn a_game_won_on_the_max_day_ends_once_with_the_winner() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso, Role::Detective]);
    let [a, mafioso] = [scenario.players[0], scenario.players[1]];
    let game = &mut scenario.game;
    reach_max_day(game);
    mafioso.die(game);

    let _ = game.tick(std::time::Duration::ZERO);
    assert_eq!(game.current_phase().phase(), PhaseType::Recess);
    assert!(!game.ticking);
    assert_eq!(game.game_over_reason, Some(GameOverReason::Concluded));
    assert_eq!(game_over_conclusions(game, a), vec![serde_json::to_value(vec_set![GameConclusion::Town]).unwrap()]);
}
