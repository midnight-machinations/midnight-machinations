//! Educate: an ability changes a player's role to a new role state, and resets their win condition and
//! insider groups to that role's defaults. Reeducator and the cult's role changes educate; Tailor, Employer,
//! Puppeteer, Recruiter and Yer don't. The Insomniac only reacts to being educated into a cult role.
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

// The Tailor and the Yer can't give anyone a cult role, so these check the other half of "not an educate":
// the target's win condition and insider groups aren't reset.

#[test]
fn tailor_doesnt_educate() {
    kit::scenario!(game in Night 1 where
        tailor: Tailor,
        detective: Detective,
        _gf: Godfather,
        _a: Villager
    );
    detective.player_ref().set_win_condition(&mut game, WinCondition::new_loyalist(GameConclusion::Fiends));

    tailor.send_ability_input_player_list_typical(detective);
    tailor.send_ability_input(ControllerInput::new(
        ControllerID::role(tailor.player_ref(), Role::Tailor, 1),
        RoleListSelection(vec![Role::Lookout])
    ));
    game.next_phase();

    assert_eq!(detective.role(), Role::Lookout);
    assert!(detective.win_condition().is_loyalist_for(GameConclusion::Fiends));
    assert!(!detective.win_condition().is_loyalist_for(GameConclusion::Town));
}

#[test]
fn yer_doesnt_educate() {
    kit::scenario!(game in Night 2 where
        yer: Yer,
        informant: Informant,
        _gf: Godfather,
        _a: Villager,
        _b: Villager
    );
    assert!(InsiderGroupID::Mafia.contains_player(&game, informant.player_ref()));

    yer.send_ability_input_boolean_typical(true);
    yer.send_ability_input_player_list(informant, 1);
    yer.send_ability_input(ControllerInput::new(
        ControllerID::Role { player: yer.player_ref(), role: Role::Yer, id: 2 },
        RoleListSelection(vec![Role::Villager])
    ));
    game.next_phase();

    // Yer isn't an educate (for now): the target becomes a yer and a fiends loyalist, but keeps their insider groups.
    assert_eq!(informant.role(), Role::Yer);
    assert!(informant.win_condition().is_loyalist_for(GameConclusion::Fiends));
    assert!(InsiderGroupID::Mafia.contains_player(&game, informant.player_ref()));
}
