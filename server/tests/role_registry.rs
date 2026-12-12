//! Invariants of the generated `Role` and `RoleState` enums that the compiler
//! doesn't check, since roles are discovered from their files.
mod kit;

use mafia_server::game::{phase::PhaseType, role::Role};

#[test]
fn every_role_round_trips_through_its_state() {
    assert_eq!(Role::values().into_iter().count(), Role::ALL.len(), "Role::ALL has a duplicate");
    for role in Role::values() {
        assert_eq!(role.default_state().role(), role);
    }
}

/// Roles that build their client state by hand name their own `Role`; a
/// copy-pasted name would send the client another role's state.
#[test]
fn client_ability_state_is_tagged_with_its_own_role() {
    kit::scenario!(game in Night 1 where
        player: Villager,
        _other: Mafioso
    );
    for role in Role::values() {
        let state = role.default_state().get_client_ability_state(&game, player.player_ref());
        let json = serde_json::to_value(state).expect("client ability state serializes");
        let Some(fields) = json.as_object() else {
            panic!("{role:?}'s client ability state is not a JSON object: {json}");
        };
        assert_eq!(
            fields.get("type"),
            Some(&serde_json::to_value(role).expect("role serializes")),
            "{role:?}'s client ability state has the wrong \"type\""
        );
    }
}
