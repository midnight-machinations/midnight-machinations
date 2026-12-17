#[allow(dead_code)]
mod kit;

use mafia_server::{
    game::{
        prelude::*,
        role::auditor::AuditorResult,
        role_list::{RoleList, RoleOutline},
        role_outline_reference::RoleOutlineReference,
        settings::{LobbySettings, Setup},
    },
    lobby::{on_client_message::LobbyClientMessageResult, Lobby},
    packet::{ToClientPacket, ToServerPacket},
    room::{JoinRoomClientResult, RoomState},
    vec_set::VecSet,
    websocket_connections::connection::{ClientSender, Connection},
};
use rand::{rngs::SmallRng, SeedableRng};
use serde_json::json;
use tokio::sync::mpsc::UnboundedReceiver;
pub use mafia_server::game::phase::PhaseType::{self, *};

fn outline(json: serde_json::Value) -> RoleOutline {
    serde_json::from_value(json).unwrap()
}

fn role_list(roles: &[&str]) -> RoleList {
    RoleList(roles.iter().map(|role| outline(json!([{ "role": role }]))).collect())
}

fn setup(weight: u32, roles: &[&str]) -> Setup {
    Setup {
        weight,
        role_list: role_list(roles),
        enabled_roles: Role::values().into_iter().collect(),
        ..Default::default()
    }
}

#[test]
fn choose_setup_never_picks_a_zero_weight_setup() {
    let settings = LobbySettings {
        setups: vec![setup(0, &[]), setup(3, &[]), setup(0, &[])],
        ..Default::default()
    };
    let mut rng = SmallRng::seed_from_u64(0);
    for _ in 0..100 {
        assert_eq!(settings.choose_setup_by_weight(&mut rng), 1);
    }
}

#[test]
fn choose_setup_picks_by_weight() {
    let settings = LobbySettings {
        setups: vec![setup(1, &[]), setup(3, &[])],
        ..Default::default()
    };
    let mut rng = SmallRng::seed_from_u64(0);
    let picks = 4000;
    let picked_second = (0..picks).filter(|_| settings.choose_setup_by_weight(&mut rng) == 1).count();
    let expected_second_with_weight_3_of_4 = picks * 3 / 4;
    let tolerance = picks / 10;
    assert!(
        (expected_second_with_weight_3_of_4 - tolerance..expected_second_with_weight_3_of_4 + tolerance).contains(&picked_second),
        "picked the second setup {picked_second} times"
    );
}

#[test]
fn choose_setup_with_all_zero_weights_picks_any() {
    let settings = LobbySettings {
        setups: vec![setup(0, &[]), setup(0, &[])],
        ..Default::default()
    };
    let mut rng = SmallRng::seed_from_u64(0);
    let picks: VecSet<u8> = (0..100).map(|_| settings.choose_setup_by_weight(&mut rng)).collect();
    assert_eq!(picks.count(), 2);
}

fn connection() -> (ClientSender, UnboundedReceiver<ToClientPacket>) {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<ToClientPacket>();
    (Connection::new(tx, "127.0.0.1:0".parse().unwrap()).sender(), rx)
}

struct TestLobby {
    lobby: Lobby,
    clients: Vec<(ClientSender, JoinRoomClientResult, UnboundedReceiver<ToClientPacket>)>,
}
impl TestLobby {
    fn new(players: usize) -> Self {
        let mut lobby = Lobby::new();
        let mut clients = Vec::new();
        for _ in 0..players {
            let (sender, rx) = connection();
            let joined = lobby.join_client(&sender).unwrap();
            clients.push((sender, joined, rx));
        }
        Self { lobby, clients }
    }
    fn send(&mut self, client: usize, packet: ToServerPacket) -> LobbyClientMessageResult {
        let (sender, joined, _) = &self.clients[client];
        self.lobby.on_client_message(sender, joined.id, packet)
    }
    fn host(&self) -> usize {
        self.clients.iter().position(|(_, joined, _)| self.lobby.is_host(joined.id)).unwrap()
    }
    fn non_host(&self) -> usize {
        self.clients.iter().position(|(_, joined, _)| !self.lobby.is_host(joined.id)).unwrap()
    }
}

#[test]
fn lobby_starts_with_one_setup_of_the_right_length() {
    let lobby = TestLobby::new(3);
    assert_eq!(lobby.lobby.settings.setups.len(), 1);
    assert_eq!(lobby.lobby.settings.setups[0].role_list.0.len(), 3);
}

#[test]
fn every_setup_keeps_one_outline_per_player() {
    let mut lobby = TestLobby::new(3);
    let host = lobby.host();
    lobby.send(host, ToServerPacket::SetSetups { setups: vec![
        setup(1, &["detective"]),
        setup(1, &["doctor", "villager", "mafioso", "godfather", "jester"]),
    ] });
    for setup in &lobby.lobby.settings.setups {
        assert_eq!(setup.role_list.0.len(), 3);
    }

    lobby.send(host, ToServerPacket::AddSetup);
    assert_eq!(lobby.lobby.settings.setups.len(), 3);
    assert_eq!(lobby.lobby.settings.setups[2].role_list, lobby.lobby.settings.setups[1].role_list);

    let (sender, _rx) = connection();
    let _joined = lobby.lobby.join_client(&sender).unwrap();
    for setup in &lobby.lobby.settings.setups {
        assert_eq!(setup.role_list.0.len(), 4);
    }
}

#[test]
fn setup_packets_edit_only_their_setup() {
    let mut lobby = TestLobby::new(2);
    let host = lobby.host();
    lobby.send(host, ToServerPacket::AddSetup);
    lobby.send(host, ToServerPacket::SetRoleOutline { setup: 1, index: 0, role_outline: outline(json!([{ "role": "jester" }])) });
    lobby.send(host, ToServerPacket::SetSetupWeight { setup: 1, weight: 7 });

    assert_ne!(lobby.lobby.settings.setups[0].role_list, lobby.lobby.settings.setups[1].role_list);
    assert_eq!(lobby.lobby.settings.setups[1].role_list.0[0], outline(json!([{ "role": "jester" }])));
    assert_eq!(lobby.lobby.settings.setups[0].weight, 1);
    assert_eq!(lobby.lobby.settings.setups[1].weight, 7);

    let out_of_range_setup = 5;
    lobby.send(host, ToServerPacket::SetSetupWeight { setup: out_of_range_setup, weight: 9 });
    assert_eq!(lobby.lobby.settings.setups.len(), 2);
}

#[test]
fn the_last_setup_cant_be_removed() {
    let mut lobby = TestLobby::new(2);
    let host = lobby.host();
    lobby.send(host, ToServerPacket::AddSetup);
    lobby.send(host, ToServerPacket::RemoveSetup { setup: 0 });
    assert_eq!(lobby.lobby.settings.setups.len(), 1);
    lobby.send(host, ToServerPacket::RemoveSetup { setup: 0 });
    assert_eq!(lobby.lobby.settings.setups.len(), 1);
    lobby.send(host, ToServerPacket::SetSetups { setups: vec![] });
    assert_eq!(lobby.lobby.settings.setups.len(), 1);
}

#[test]
fn only_the_host_can_change_setups() {
    let mut lobby = TestLobby::new(2);
    let non_host = lobby.non_host();
    lobby.send(non_host, ToServerPacket::AddSetup);
    lobby.send(non_host, ToServerPacket::SetEnabledRoles { setup: 0, roles: vec![Role::Jester] });
    lobby.send(non_host, ToServerPacket::SetModifierSettings { setup: 0, modifier_settings: ModifierSettings::default() });
    assert_eq!(lobby.lobby.settings.setups.len(), 1);
    assert!(lobby.lobby.settings.setups[0].enabled_roles.is_empty());
}

#[test]
fn a_game_is_played_with_the_setup_it_picks_and_knows_every_setup() {
    let mut lobby = TestLobby::new(3);
    let host = lobby.host();
    let setups = vec![
        setup(0, &["doctor", "villager", "mafioso"]),
        setup(1, &["detective", "villager", "godfather"]),
    ];
    lobby.send(host, ToServerPacket::SetSetups { setups: setups.clone() });

    let LobbyClientMessageResult::StartGame(game) = lobby.send(host, ToServerPacket::StartGame) else {
        panic!("the game didn't start");
    };

    assert_eq!(game.hidden_chosen_setup, 1);
    assert_eq!(game.setups.len(), 2);
    assert_eq!(game.settings.role_list, setups[1].role_list);
    let mut roles: Vec<Role> = PlayerReference::all_players(&game).map(|p| p.role(&game)).collect();
    roles.sort();
    let mut expected = vec![Role::Detective, Role::Villager, Role::Godfather];
    expected.sort();
    assert_eq!(roles, expected);
}

fn set_setups_after_the_games_own(game: &mut Game, other_setups: Vec<Setup>) {
    let mut setups = vec![Setup::from(&game.settings)];
    setups.extend(other_setups);
    game.setups = setups;
    game.hidden_chosen_setup = 0;
}

fn audit(game: &kit::game::TestGame, auditor: kit::player::TestPlayer, slot: u8) {
    let outline = RoleOutlineReference::new(game, slot).unwrap();
    auditor.send_ability_input(ControllerInput::new(
        ControllerID::role(auditor.player_ref(), Role::Auditor, 0),
        TwoRoleOutlineOptionSelection(Some(outline), None)
    ));
}

fn auditor_results(auditor: kit::player::TestPlayer) -> Vec<AuditorResult> {
    auditor.get_messages().into_iter().filter_map(|message| match message {
        ChatMessageVariant::AuditorResult { result, .. } => Some(result),
        _ => None
    }).collect()
}

#[test]
fn auditor_learns_about_every_setup_and_nothing_about_single_role_outlines() {
    kit::scenario!(game in Night 1 where
        auditor: Auditor,
        _detective: Detective,
        _villager: Villager,
        _godfather: Godfather
    );
    let base = Setup::from(&game.settings);
    set_setups_after_the_games_own(&mut game, vec![Setup {
        role_list: RoleList(vec![
            outline(json!([{ "role": "auditor" }])),
            outline(json!([{ "roleSet": "townInvestigative" }])),
            outline(json!([{ "role": "villager" }])),
            outline(json!([{ "role": "godfather" }])),
        ]),
        ..base
    }]);

    let detective_slot = 1;
    audit(&game, auditor, detective_slot);
    game.skip_to(Obituary, 2);

    let results = auditor_results(auditor);
    assert_eq!(results.len(), 1);
    let AuditorResult(per_setup) = &results[0];
    assert_eq!(per_setup.len(), 2);
    let games_own_setup_where_slot_is_only_detective = &per_setup[0];
    assert_eq!(*games_own_setup_where_slot_is_only_detective, None);
    let other_setup_where_slot_is_town_investigative = per_setup[1].as_ref().expect("the other setup's outline has many roles");
    assert!(!other_setup_where_slot_is_town_investigative.is_empty());
    for role in other_setup_where_slot_is_town_investigative.iter() {
        assert!(RoleSet::TownInvestigative.get_roles().contains(role));
    }
}

#[test]
fn auditor_cant_audit_a_slot_that_is_one_role_in_every_setup() {
    kit::scenario!(game in Night 1 where
        auditor: Auditor,
        _detective: Detective,
        _villager: Villager,
        _godfather: Godfather
    );
    let base = Setup::from(&game.settings);
    set_setups_after_the_games_own(&mut game, vec![Setup {
        role_list: RoleList(vec![
            outline(json!([{ "role": "auditor" }])),
            outline(json!([{ "roleSet": "townInvestigative" }])),
            outline(json!([{ "role": "villager" }])),
            outline(json!([{ "role": "godfather" }])),
        ]),
        ..base
    }]);

    let villager_slot_in_both_setups = 2;
    audit(&game, auditor, villager_slot_in_both_setups);
    game.skip_to(Obituary, 2);

    assert!(auditor_results(auditor).is_empty());
}
