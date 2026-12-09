mod kit;

pub(crate) use kit::{assert_contains, assert_not_contains};
use mafia_server::game::prelude::*;
pub use mafia_server::game::{
    abilities::blowpipe::Blowpipe,
    phase::PhaseType::{self, *},
};

fn shoot_blowpipe(shooter: kit::player::TestPlayer, target: kit::player::TestPlayer) {
    shooter.send_ability_input(ControllerInput::new(
        ControllerID::BlowpipeShoot,
        PlayerListSelection(vec![target.player_ref()])
    ));
}

#[test]
fn troublemaker_swaps_roles_and_win_conditions() {
    kit::scenario!(game in Night 1 where
        troublemaker: Troublemaker,
        detective: Detective,
        mafioso: Mafioso
    );

    assert!(troublemaker.send_ability_input_two_player_typical(detective, mafioso));
    game.next_phase();

    assert_eq!(detective.role(), Role::Mafioso);
    assert_eq!(mafioso.role(), Role::Detective);
    assert!(detective.win_condition().is_loyalist_for(GameConclusion::Mafia));
    assert!(mafioso.win_condition().is_loyalist_for(GameConclusion::Town));
}

#[test]
fn protected_players_role_cant_change() {
    kit::scenario!(game in Night 1 where
        troublemaker: Troublemaker,
        detective: Detective,
        villager: Villager,
        doctor: Doctor
    );

    assert!(doctor.send_ability_input_player_list_typical(detective));
    assert!(troublemaker.send_ability_input_two_player_typical(detective, villager));
    game.next_phase();

    assert_eq!(detective.role(), Role::Detective);
    assert_eq!(villager.role(), Role::Villager);
    assert_contains!(troublemaker.get_messages_after_night(1), ChatMessageVariant::YourConvertFailed);
}

#[test]
fn protected_players_role_cant_change_from_outfitter() {
    kit::scenario!(game in Night 1 where
        outfitter: Outfitter,
        detective: Detective,
        doctor: Doctor
    );

    assert!(doctor.send_ability_input_player_list_typical(detective));
    assert!(outfitter.send_ability_input_player_list_typical(detective));
    outfitter.send_ability_input(ControllerInput::new(
        ControllerID::role(outfitter.player_ref(), Role::Outfitter, 1),
        RoleListSelection(vec![Role::Lookout])
    ));
    game.next_phase();

    assert_eq!(detective.role(), Role::Detective);
}

#[test]
fn protected_players_role_cant_change_from_tailor() {
    kit::scenario!(game in Night 1 where
        tailor: Tailor,
        detective: Detective,
        doctor: Doctor,
        _gf: Godfather
    );

    assert!(doctor.send_ability_input_player_list_typical(detective));
    assert!(tailor.send_ability_input_player_list_typical(detective));
    tailor.send_ability_input(ControllerInput::new(
        ControllerID::role(tailor.player_ref(), Role::Tailor, 1),
        RoleListSelection(vec![Role::Lookout])
    ));
    game.next_phase();

    assert_eq!(detective.role(), Role::Detective);
}

#[test]
fn protected_players_role_cant_change_from_employer() {
    kit::scenario!(game in Night 1 where
        employer: Employer,
        detective: Detective,
        doctor: Doctor,
        _gf: Godfather
    );

    assert!(doctor.send_ability_input_player_list_typical(detective));
    assert!(employer.send_ability_input_player_list_typical(detective));
    employer.send_ability_input(ControllerInput::new(
        ControllerID::role(employer.player_ref(), Role::Employer, 1),
        RoleListSelection(vec![Role::Lookout])
    ));
    game.next_phase();

    assert_eq!(detective.role(), Role::Detective);
}

#[test]
fn apostle_converts_visitor() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        detective: Detective,
        villager: Villager
    );

    assert!(apostle.send_ability_input_player_list_typical(detective));
    assert!(detective.send_ability_input_player_list_typical(apostle));
    game.next_phase();

    assert!(RoleSet::Cult.get_roles().contains(&detective.role()));
    // There is already an apostle, so a less common cult role is chosen.
    assert_ne!(detective.role(), Role::Apostle);
    assert!(detective.win_condition().is_loyalist_for(GameConclusion::Cult));
    assert_eq!(villager.role(), Role::Villager);
}

#[test]
fn apostle_charge_used_when_not_visited() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        detective: Detective,
        _villager: Villager
    );

    assert!(apostle.send_ability_input_player_list_typical(detective));
    game.next_phase();
    assert_contains!(apostle.get_messages_after_night(2), ChatMessageVariant::YourConvertFailed);

    game.skip_to(Night, 3);
    apostle.send_ability_input_player_list_typical(detective);
    detective.send_ability_input_player_list_typical(apostle);
    game.next_phase();

    assert_eq!(detective.role(), Role::Detective);
}

#[test]
fn insomniac_becomes_town_instead_of_cult() {
    kit::scenario!(game in Night 1 where
        troublemaker: Troublemaker,
        insomniac: Insomniac,
        robber: Robber,
        _villager: Villager
    );

    assert!(troublemaker.send_ability_input_two_player_typical(insomniac, robber));
    game.next_phase();

    assert!(!RoleSet::Cult.get_roles().contains(&insomniac.role()));
    assert!(RoleSet::TownCommon.get_roles().contains(&insomniac.role()));
    assert!(insomniac.win_condition().is_loyalist_for(GameConclusion::Town));
    assert_eq!(robber.role(), Role::Insomniac);
}

#[test]
fn robber_steals_a_town_role() {
    kit::scenario!(game in Night 1 where
        robber: Robber,
        a: Detective,
        b: Detective,
        c: Detective
    );

    assert!(robber.send_ability_input_player_list_typical(vec![a, b, c]));
    game.next_phase();

    assert_eq!(robber.role(), Role::Detective);
    assert!(robber.win_condition().is_loyalist_for(GameConclusion::Town));
    let converted = [a, b, c].into_iter()
        .filter(|p| RoleSet::Cult.get_roles().contains(&p.role()))
        .count();
    assert_eq!(converted, 1);
}

#[test]
fn protected_robber_converts_nobody() {
    kit::scenario!(game in Night 1 where
        robber: Robber,
        doctor: Doctor,
        a: Detective,
        b: Detective,
        c: Detective
    );

    assert!(doctor.send_ability_input_player_list_typical(robber));
    assert!(robber.send_ability_input_player_list_typical(vec![a, b, c]));
    game.next_phase();

    assert_eq!(robber.role(), Role::Robber);
    for p in [a, b, c] {
        assert_eq!(p.role(), Role::Detective);
    }
    assert_contains!(robber.get_messages_after_night(1), ChatMessageVariant::YourConvertFailed);
}

#[test]
fn robber_needs_three_players() {
    kit::scenario!(game in Night 1 where
        robber: Robber,
        a: Detective,
        b: Detective,
        _c: Detective
    );

    assert!(robber.send_ability_input_player_list_typical(vec![a, b]));
    game.next_phase();

    assert_eq!(robber.role(), Role::Robber);
    assert_eq!(a.role(), Role::Detective);
    assert_eq!(b.role(), Role::Detective);
}

#[test]
fn seer_counts_role_changes() {
    kit::scenario!(game in Night 1 where
        seer: Seer,
        troublemaker: Troublemaker,
        detective: Detective,
        villager: Villager
    );

    assert!(troublemaker.send_ability_input_two_player_typical(detective, villager));
    assert!(seer.send_ability_input_player_list_typical(detective));
    game.next_phase();
    assert_contains!(
        seer.get_messages_after_night(1),
        ChatMessageVariant::SeerRoleChanges { role_changes: 1, role_changes_tonight: 2 }
    );

    game.skip_to(Night, 2);
    assert!(seer.send_ability_input_player_list_typical(detective));
    game.next_phase();
    assert_contains!(
        seer.get_messages_after_night(2),
        ChatMessageVariant::SeerRoleChanges { role_changes: 1, role_changes_tonight: 0 }
    );
}

#[test]
fn priest_turns_player_into_town_once() {
    kit::scenario!(game in Night 1 where
        priest: Priest,
        robber: Robber,
        transwarper: Transwarper,
        _villager: Villager
    );

    assert!(priest.send_ability_input_player_list_typical(robber));
    game.next_phase();
    assert!(RoleSet::TownCommon.get_roles().contains(&robber.role()));
    assert!(robber.win_condition().is_loyalist_for(GameConclusion::Town));

    game.skip_to(Night, 2);
    priest.send_ability_input_player_list_typical(transwarper);
    game.next_phase();
    assert_eq!(transwarper.role(), Role::Transwarper);
}

#[test]
fn blowpipe_poisons() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        detective: Detective,
        _villager: Villager,
        _lookout: Lookout
    );

    assert_eq!(Blowpipe::holder(&game), Some(apostle.player_ref()));
    shoot_blowpipe(apostle, detective);
    game.next_phase();

    assert!(detective.alive());
    assert_contains!(detective.get_messages_after_night(2), ChatMessageVariant::YouArePoisoned);

    game.skip_to(Obituary, 4);
    assert!(!detective.alive());
}

#[test]
fn blowpipe_passes_to_another_cult_role() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        robber: Robber,
        _detective: Detective,
        _villager: Villager
    );

    let holder = Blowpipe::holder(&game).expect("a cult role holds the blowpipe");
    let (from, to) = if holder == apostle.player_ref() {(apostle, robber)} else {(robber, apostle)};

    from.send_ability_input(ControllerInput::new(ControllerID::BlowpipePass, UnitSelection));
    assert_eq!(Blowpipe::holder(&game), Some(to.player_ref()));
}

#[test]
fn blowpipe_moves_when_holder_leaves_cult() {
    kit::scenario!(game in Night 1 where
        priest: Priest,
        robber: Robber,
        _detective: Detective,
        _villager: Villager
    );

    assert_eq!(Blowpipe::holder(&game), Some(robber.player_ref()));
    assert!(priest.send_ability_input_player_list_typical(robber));
    game.next_phase();

    assert_eq!(Blowpipe::holder(&game), None);
    assert_not_contains!(robber.get_messages_after_night(1), ChatMessageVariant::YourConvertFailed);
}

#[test]
fn blowpipe_moves_to_another_cult_role_when_holder_dies() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        robber: Robber,
        _detective: Detective,
        _villager: Villager
    );

    let holder = Blowpipe::holder(&game).expect("a cult role holds the blowpipe");
    let (dying, other) = if holder == apostle.player_ref() {(apostle, robber)} else {(robber, apostle)};

    dying.player_ref().die(&mut game);
    assert_eq!(Blowpipe::holder(&game), Some(other.player_ref()));
}

#[test]
fn holder_converted_out_of_cult_doesnt_learn_new_holder() {
    kit::scenario!(game in Night 1 where
        priest: Priest,
        apostle: Apostle,
        robber: Robber,
        _detective: Detective,
        _villager: Villager
    );

    let holder = Blowpipe::holder(&game).expect("a cult role holds the blowpipe");
    let (old, new) = if holder == apostle.player_ref() {(apostle, robber)} else {(robber, apostle)};

    assert!(priest.send_ability_input_player_list_typical(old));
    game.next_phase();

    assert!(!RoleSet::Cult.get_roles().contains(&old.role()));
    assert_eq!(Blowpipe::holder(&game), Some(new.player_ref()));
    assert_not_contains!(
        old.get_messages(),
        ChatMessageVariant::TagAdded { player: new.player_ref(), tag: Tag::Blowpipe }
    );
}

#[test]
fn seer_doesnt_count_drunk_assignment() {
    kit::scenario!(game in Night 1 where
        seer: Seer,
        drunk: Drunk,
        _villager: Villager,
        _robber: Robber
    );

    assert!(seer.send_ability_input_player_list_typical(drunk));
    game.next_phase();
    assert_contains!(
        seer.get_messages_after_night(1),
        ChatMessageVariant::SeerRoleChanges { role_changes: 0, role_changes_tonight: 0 }
    );
}

#[test]
fn robber_cant_choose_more_than_three() {
    kit::scenario!(game in Night 1 where
        robber: Robber,
        a: Detective,
        b: Detective,
        c: Detective,
        d: Detective
    );

    robber.send_ability_input_player_list_typical(vec![a, b, c, d]);
    assert_eq!(
        ControllerID::role(robber.player_ref(), Role::Robber, 0).get_player_list_selection(&game),
        Some(&PlayerListSelection(vec![]))
    );
    game.next_phase();

    assert_eq!(robber.role(), Role::Robber);
    for p in [a, b, c, d] {
        assert_eq!(p.role(), Role::Detective);
    }
}

#[test]
fn robber_chooses_a_cult_role_if_all_three_have_one() {
    kit::scenario!(game in Night 1 where
        robber: Robber,
        apostle: Apostle,
        troublemaker: Troublemaker,
        transwarper: Transwarper,
        _villager: Villager
    );

    assert!(robber.send_ability_input_player_list_typical(vec![apostle, troublemaker, transwarper]));
    game.next_phase();

    assert_not_contains!(robber.get_messages_after_night(1), ChatMessageVariant::YourConvertFailed);
    assert!([Role::Apostle, Role::Troublemaker, Role::Transwarper].contains(&robber.role()));
    // The victim gets one of the cult roles nobody has yet.
    let victims = [apostle, troublemaker, transwarper].into_iter()
        .filter(|p| [Role::Outfitter, Role::PotionMaster].contains(&p.role()))
        .count();
    assert_eq!(victims, 1);
}

#[test]
fn outfitter_doesnt_learn_targets_role() {
    kit::scenario!(game in Night 1 where
        outfitter: Outfitter,
        detective: Detective,
        _villager: Villager
    );

    assert!(outfitter.send_ability_input_player_list_typical(detective));
    outfitter.send_ability_input(ControllerInput::new(
        ControllerID::role(outfitter.player_ref(), Role::Outfitter, 1),
        RoleListSelection(vec![Role::Lookout])
    ));
    game.skip_to(Obituary, 2);

    assert_eq!(detective.role(), Role::Lookout);
    assert_not_contains!(outfitter.player_ref().revealed_players(&game), &detective.player_ref());
}
