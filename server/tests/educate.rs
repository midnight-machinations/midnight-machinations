//! Educate: an ability changes a player's role to a new role state, and resets their win condition and
//! insider groups to that role's defaults. Reeducator and the cult's role changes educate; Tailor, Employer,
//! Puppeteer, Recruiter and Yer don't. The Insomniac only reacts to being educated.
mod kit;

use mafia_server::game::prelude::*;
pub use mafia_server::game::phase::PhaseType::{self, *};

fn reeducator_convert(reeducator: kit::player::TestPlayer, target: kit::player::TestPlayer, role: Role) {
    reeducator.send_ability_input(ControllerInput::new(
        ControllerID::role(reeducator.player_ref(), Role::Reeducator, 1),
        RoleListSelection(vec![role])
    ));
    assert!(reeducator.send_ability_input_player_list_typical(target));
}

#[test]
fn reeducator_educates_into_syndicate_insider_and_loyalist() {
    kit::scenario!(game in Night 2 where
        reeducator: Reeducator,
        detective: Detective,
        _a: Villager,
        _b: Villager
    );
    assert!(!InsiderGroupID::Mafia.contains_player(&game, detective.player_ref()));

    reeducator_convert(reeducator, detective, Role::Framer);
    game.skip_to(Obituary, 3);

    assert_eq!(detective.role(), Role::Framer);
    assert!(detective.win_condition().is_loyalist_for(GameConclusion::Mafia));
    assert!(!detective.win_condition().is_loyalist_for(GameConclusion::Town));
    assert!(InsiderGroupID::Mafia.contains_player(&game, detective.player_ref()));
}

#[test]
fn reeducator_instant_convert_resets_win_condition() {
    kit::scenario!(game in Night 2 where
        reeducator: Reeducator,
        _a: Villager,
        _b: Villager,
        _c: Villager
    );
    // Give the reeducator a non-default win condition, which educating resets.
    reeducator.player_ref().set_win_condition(&mut game, WinCondition::new_loyalist(GameConclusion::Fiends));

    reeducator.send_ability_input(ControllerInput::new(
        ControllerID::role(reeducator.player_ref(), Role::Reeducator, 1),
        RoleListSelection(vec![Role::Framer])
    ));
    reeducator.send_ability_input(ControllerInput::new(
        ControllerID::role(reeducator.player_ref(), Role::Reeducator, 2),
        PlayerListSelection(vec![reeducator.player_ref()])
    ));

    assert_eq!(reeducator.role(), Role::Framer);
    assert!(reeducator.win_condition().is_loyalist_for(GameConclusion::Mafia));
    assert!(!reeducator.win_condition().is_loyalist_for(GameConclusion::Fiends));
    assert!(InsiderGroupID::Mafia.contains_player(&game, reeducator.player_ref()));
}

#[test]
fn priest_educates_syndicate_out_of_their_insider_group() {
    kit::scenario!(game in Night 1 where
        priest: Priest,
        informant: Informant,
        _gf: Godfather,
        _a: Villager
    );
    assert!(InsiderGroupID::Mafia.contains_player(&game, informant.player_ref()));

    assert!(priest.send_ability_input_player_list_typical(informant));
    game.next_phase();

    assert!(RoleSet::TownCommon.get_roles().contains(&informant.role()));
    assert!(informant.win_condition().is_loyalist_for(GameConclusion::Town));
    assert!(!InsiderGroupID::Mafia.contains_player(&game, informant.player_ref()));
}

#[test]
fn insomniac_reacts_to_being_educated_into_the_cult() {
    kit::scenario!(game in Night 1 where
        troublemaker: Troublemaker,
        insomniac: Insomniac,
        apostle: Apostle,
        _a: Villager
    );
    assert!(troublemaker.send_ability_input_two_player_typical(insomniac, apostle));
    game.next_phase();

    // Instead of the apostle role, a random town common role other than insomniac.
    assert!(RoleSet::TownCommon.get_roles().contains(&insomniac.role()));
    assert_ne!(insomniac.role(), Role::Insomniac);
    assert!(insomniac.win_condition().is_loyalist_for(GameConclusion::Town));
    assert_eq!(apostle.role(), Role::Insomniac);
}

#[test]
fn insomniac_doesnt_react_to_tailor() {
    kit::scenario!(game in Night 1 where
        tailor: Tailor,
        insomniac: Insomniac,
        _gf: Godfather,
        _a: Villager
    );
    assert!(tailor.send_ability_input_player_list_typical(insomniac));
    tailor.send_ability_input(ControllerInput::new(
        ControllerID::role(tailor.player_ref(), Role::Tailor, 1),
        RoleListSelection(vec![Role::Lookout])
    ));
    game.next_phase();

    // The tailor's choice, not a random town common role.
    assert_eq!(insomniac.role(), Role::Lookout);
}

#[test]
fn insomniac_doesnt_react_to_yer() {
    kit::scenario!(game in Night 2 where
        yer: Yer,
        insomniac: Insomniac,
        _a: Villager,
        _b: Villager,
        _c: Villager
    );
    yer.send_ability_input_boolean_typical(true);
    yer.send_ability_input_player_list(insomniac, 1);
    yer.send_ability_input(ControllerInput::new(
        ControllerID::Role { player: yer.player_ref(), role: Role::Yer, id: 2 },
        RoleListSelection(vec![Role::Villager])
    ));
    game.next_phase();

    // Yer isn't an educate (for now), so the insomniac becomes a yer.
    assert_eq!(insomniac.role(), Role::Yer);
    assert!(insomniac.win_condition().is_loyalist_for(GameConclusion::Fiends));
}
