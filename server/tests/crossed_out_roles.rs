#[allow(dead_code)]
mod kit;

use mafia_server::{
    game::role::Role,
    packet::{ToClientPacket, ToServerPacket},
    vec_map::VecMap,
};

#[test]
fn crossing_out_and_restoring_a_role() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso]);
    let game = &mut scenario.game;
    let player = scenario.players[0];

    player.set_crossed_out_role(game, Role::Mafioso, Some("Died".to_owned()));
    player.set_crossed_out_role(game, Role::Detective, Some(String::new()));
    assert_eq!(player.crossed_out_roles(game).get(&Role::Mafioso), Some(&"Died".to_owned()));
    assert_eq!(player.crossed_out_roles(game).get(&Role::Detective), Some(&String::new()));

    // Setting a new reason replaces the old one.
    player.set_crossed_out_role(game, Role::Mafioso, Some("hunch".to_owned()));
    assert_eq!(player.crossed_out_roles(game).get(&Role::Mafioso), Some(&"hunch".to_owned()));

    // A null reason restores just that role.
    player.set_crossed_out_role(game, Role::Mafioso, None);
    assert!(!player.crossed_out_roles(game).contains(&Role::Mafioso));
    assert!(player.crossed_out_roles(game).contains(&Role::Detective));

    player.restore_crossed_out_roles(game);
    assert_eq!(player.crossed_out_roles(game).len(), 0);
}

#[test]
fn crossed_out_roles_are_per_player() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso]);
    let game = &mut scenario.game;
    let (a, b) = (scenario.players[0], scenario.players[1]);

    a.set_crossed_out_role(game, Role::Mafioso, Some("x".to_owned()));
    assert_eq!(b.crossed_out_roles(game).len(), 0);
    b.restore_crossed_out_roles(game);
    assert!(a.crossed_out_roles(game).contains(&Role::Mafioso));
}

#[test]
fn roles_that_arent_enabled_cant_be_crossed_out() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso]);
    let game = &mut scenario.game;
    let player = scenario.players[0];
    game.settings.setups.first_mut().enabled_roles.remove(&Role::Jester);

    player.set_crossed_out_role(game, Role::Jester, Some("x".to_owned()));
    assert!(!player.crossed_out_roles(game).contains(&Role::Jester));
}

#[test]
fn crossed_out_role_reasons_are_capped_at_100_characters() {
    let mut scenario = kit::_init::create_basic_scenario(vec![Role::Detective, Role::Mafioso]);
    let game = &mut scenario.game;
    let player = scenario.players[0];

    // Multi-byte characters: the cap counts characters, not bytes, and never splits one.
    player.set_crossed_out_role(game, Role::Mafioso, Some("é".repeat(150)));
    assert_eq!(player.crossed_out_roles(game).get(&Role::Mafioso), Some(&"é".repeat(100)));
}

#[test]
fn crossed_out_role_packets_match_the_client() {
    // The shapes client/src/game/packet.tsx sends and expects.
    let set = serde_json::from_str::<ToServerPacket>(r#"{"type":"setCrossedOutRole","role":"mafioso","reason":"Died"}"#).unwrap();
    assert!(matches!(set, ToServerPacket::SetCrossedOutRole { role: Role::Mafioso, reason: Some(ref r) } if r == "Died"));
    let restore_one = serde_json::from_str::<ToServerPacket>(r#"{"type":"setCrossedOutRole","role":"mafioso","reason":null}"#).unwrap();
    assert!(matches!(restore_one, ToServerPacket::SetCrossedOutRole { role: Role::Mafioso, reason: None }));
    let restore_all = serde_json::from_str::<ToServerPacket>(r#"{"type":"restoreCrossedOutRoles"}"#).unwrap();
    assert!(matches!(restore_all, ToServerPacket::RestoreCrossedOutRoles));

    let mut crossed_out_roles = VecMap::new();
    crossed_out_roles.insert(Role::Mafioso, "Died".to_owned());
    let packet = serde_json::to_value(ToClientPacket::YourCrossedOutRoles { crossed_out_roles }).unwrap();
    assert_eq!(packet, serde_json::json!({"type": "yourCrossedOutRoles", "crossedOutRoles": [["mafioso", "Died"]]}));
}
