#[allow(dead_code)]
mod kit;

use mafia_server::{
    game::{
        components::{insider_group::InsiderGroupID, synopsis::SynopsisTracker},
        game_conclusion::GameConclusion,
        player::PlayerReference,
        role::Role,
    },
    vec_set::{vec_set, VecSet},
};
use serde_json::{json, Value};

fn crumbs_of(game: &mafia_server::game::Game, player: PlayerReference) -> Vec<Value> {
    let synopsis = serde_json::to_value(SynopsisTracker::get(game, vec_set![GameConclusion::Draw])).expect("synopsis serializes");
    synopsis["playerSynopses"][player.index() as usize]["crumbs"]
        .as_array()
        .expect("crumbs is an array")
        .clone()
}

/// Insider group changes reach the synopsis, and the no-op add/remove events that
/// `set_player_insider_groups` and game setup fire don't add duplicate crumbs.
#[test]
fn synopsis_records_insider_group_changes_once() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso, Role::Detective]);
    let game = &mut scenario.game;
    let detective = scenario.players[0];

    // Game setup adds each player to their starting groups: no crumbs for that.
    assert_eq!(crumbs_of(game, detective), Vec::<Value>::new());
    assert_eq!(crumbs_of(game, scenario.players[1]), Vec::<Value>::new());

    InsiderGroupID::Mafia.add_player_to_revealed_group(game, detective);
    // Repeating the same membership fires add/remove events without changing anything.
    InsiderGroupID::Mafia.add_player_to_revealed_group(game, detective);
    InsiderGroupID::Puppeteer.remove_player_from_insider_group(game, detective);
    InsiderGroupID::set_player_insider_groups(VecSet::from_iter([InsiderGroupID::Mafia]), game, detective);

    let mafia = serde_json::to_value(InsiderGroupID::Mafia).expect("group serializes");
    assert_eq!(crumbs_of(game, detective), vec![json!({ "night": null, "insiderGroupChange": [mafia] })]);

    InsiderGroupID::Mafia.remove_player_from_insider_group(game, detective);
    assert_eq!(crumbs_of(game, detective).last(), Some(&json!({ "night": null, "insiderGroupChange": [] })));
    assert_eq!(crumbs_of(game, detective).len(), 2);
}

/// The wire shape the client's `SynopsisCrumb` and `PlayerSynopsis` types expect.
#[test]
fn synopsis_serializes_in_client_shape() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso, Role::Detective]);
    let game = &mut scenario.game;
    let detective = scenario.players[0];

    detective.set_win_condition(game, mafia_server::game::components::win_condition::WinCondition::new_loyalist(
        mafia_server::game::game_conclusion::GameConclusion::Politician,
    ));

    let synopsis = serde_json::to_value(SynopsisTracker::get(game, vec_set![GameConclusion::Draw])).expect("synopsis serializes");
    let player = &synopsis["playerSynopses"][detective.index() as usize];
    assert_eq!(player["index"], json!(detective.index()));
    assert_eq!(player["latestAlibi"], json!(""));
    assert!(player["outlineAssignment"]["roleOutlineIndex"].is_u64());
    assert!(player["outlineAssignment"]["winCondition"].is_object() || player["outlineAssignment"]["winCondition"].is_string());
    let crumb = &player["crumbs"][0];
    assert_eq!(crumb["night"], json!(null));
    assert!(crumb.get("winConditionChange").is_some(), "expected a flattened winConditionChange crumb, got {crumb}");
}

/// Re-setting a player's current role (resetting its state) isn't a role change.
#[test]
fn synopsis_ignores_switch_to_same_role() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso, Role::Detective]);
    let game = &mut scenario.game;
    let detective = scenario.players[0];

    let same_role = Role::Detective.new_state(game);
    detective.set_new_role(game, same_role, true);
    assert_eq!(crumbs_of(game, detective), Vec::<Value>::new());

    let doctor_state = Role::Doctor.new_state(game);
    detective.set_new_role(game, doctor_state, true);
    let doctor = serde_json::to_value(Role::Doctor).expect("role serializes");
    assert_eq!(crumbs_of(game, detective), vec![json!({ "night": null, "roleChange": doctor })]);
}
