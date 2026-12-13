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
fn troublemaker_swap_skips_a_protected_player() {
    kit::scenario!(game in Night 1 where
        troublemaker: Troublemaker,
        detective: Detective,
        villager: Villager,
        doctor: Doctor
    );

    assert!(doctor.send_ability_input_player_list_typical(detective));
    assert!(troublemaker.send_ability_input_two_player_typical(detective, villager));
    game.next_phase();

    // The protected player keeps their role; the other still takes it.
    assert_eq!(detective.role(), Role::Detective);
    assert_eq!(villager.role(), Role::Detective);
}

#[test]
fn protected_players_role_can_change_from_outfitter() {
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

    assert_eq!(detective.role(), Role::Lookout);
}

#[test]
fn protected_players_role_can_change_from_tailor() {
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

    assert_eq!(detective.role(), Role::Lookout);
    // The tailor still learns the target's role.
    assert_contains!(tailor.player_ref().revealed_players(&game), &detective.player_ref());
}

#[test]
fn protected_players_role_can_change_from_employer() {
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

    assert_eq!(detective.role(), Role::Lookout);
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
fn protected_robber_keeps_role_but_victim_still_converts() {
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
    let converted = [a, b, c].into_iter()
        .filter(|p| RoleSet::Cult.get_roles().contains(&p.role()))
        .count();
    assert_eq!(converted, 1);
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
fn blowpipe_has_no_holder_when_the_last_cult_role_leaves() {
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

// Potion Master

fn choose_potion(potion_master: kit::player::TestPlayer, potion: i8) {
    potion_master.send_ability_input(ControllerInput::new(
        ControllerID::role(potion_master.player_ref(), Role::PotionMaster, 0),
        IntegerSelection(potion)
    ));
}
const POTION_LEDGER: i8 = 1;
const POTION_GUARD: i8 = 2;
const POTION_ROLEBLOCK: i8 = 3;

fn has_potion_master_loyalists(messages: &[ChatMessageVariant]) -> bool {
    messages.iter().any(|m| matches!(m, ChatMessageVariant::PotionMasterLoyalists { .. }))
}

#[test]
fn potion_master_ledger_counts_living_loyalists() {
    kit::scenario!(game in Night 1 where
        potion_master: PotionMaster,
        _detective: Detective,
        _villager: Villager,
        _godfather: Godfather
    );

    choose_potion(potion_master, POTION_LEDGER);
    game.next_phase();

    assert_contains!(
        potion_master.get_messages_after_night(1),
        ChatMessageVariant::PotionMasterLoyalists { counts: vec![
            (GameConclusion::Town, 2),
            (GameConclusion::Mafia, 1),
            (GameConclusion::Cult, 1),
        ]}
    );
}

#[test]
fn potion_master_ledger_doesnt_count_the_dead() {
    kit::scenario!(game in Night 1 where
        potion_master: PotionMaster,
        detective: Detective,
        _villager: Villager,
        _godfather: Godfather
    );

    detective.player_ref().die(&mut game);
    choose_potion(potion_master, POTION_LEDGER);
    game.next_phase();

    assert_contains!(
        potion_master.get_messages_after_night(1),
        ChatMessageVariant::PotionMasterLoyalists { counts: vec![
            (GameConclusion::Town, 1),
            (GameConclusion::Mafia, 1),
            (GameConclusion::Cult, 1),
        ]}
    );
}

#[test]
fn roleblocked_potion_master_reads_no_ledger() {
    kit::scenario!(game in Night 1 where
        potion_master: PotionMaster,
        escort: Escort,
        _villager: Villager
    );

    choose_potion(potion_master, POTION_LEDGER);
    assert!(escort.send_ability_input_player_list_typical(potion_master));
    game.next_phase();

    assert!(!has_potion_master_loyalists(&potion_master.get_messages_after_night(1)));
}

#[test]
fn potion_master_guard_works_like_a_doctor() {
    kit::scenario!(game in Night 2 where
        potion_master: PotionMaster,
        mafioso: Mafioso,
        detective: Detective,
        _villager: Villager
    );

    choose_potion(potion_master, POTION_GUARD);
    assert!(potion_master.send_ability_input_player_list(detective, 1));
    assert!(mafioso.send_ability_input_player_list_typical(detective));
    game.skip_to(Discussion, 3);

    assert!(detective.alive());
    assert_contains!(detective.get_messages(), ChatMessageVariant::YouWereGuarded);
    assert_contains!(potion_master.get_messages(), ChatMessageVariant::YouGuardedSomeone);
}

#[test]
fn potion_master_guard_blocks_role_change() {
    kit::scenario!(game in Night 1 where
        potion_master: PotionMaster,
        priest: Priest,
        robber: Robber,
        _villager: Villager
    );

    choose_potion(potion_master, POTION_GUARD);
    assert!(potion_master.send_ability_input_player_list(robber, 1));
    assert!(priest.send_ability_input_player_list_typical(robber));
    game.next_phase();

    assert_eq!(robber.role(), Role::Robber);
}

#[test]
fn potion_master_roleblocks() {
    kit::scenario!(game in Night 1 where
        potion_master: PotionMaster,
        detective: Detective,
        villager: Villager
    );

    choose_potion(potion_master, POTION_ROLEBLOCK);
    assert!(potion_master.send_ability_input_player_list(detective, 1));
    assert!(detective.send_ability_input_player_list_typical(villager));
    game.next_phase();

    assert!(detective.received_blocked_message());
}

#[test]
fn potion_master_without_a_potion_does_nothing() {
    kit::scenario!(game in Night 1 where
        potion_master: PotionMaster,
        detective: Detective,
        villager: Villager
    );

    assert!(detective.send_ability_input_player_list_typical(villager));
    game.next_phase();

    assert!(!detective.received_blocked_message());
    assert!(!has_potion_master_loyalists(&potion_master.get_messages_after_night(1)));
}

// Transwarper

#[test]
fn transwarper_swaps_visits() {
    kit::scenario!(game in Night 2 where
        transwarper: Transwarper,
        vigilante: Vigilante,
        town1: Detective,
        town2: Detective,
        _villager: Villager
    );

    assert!(transwarper.send_ability_input_two_player_typical(town1, town2));
    assert!(vigilante.send_ability_input_player_list_typical(town1));
    game.skip_to(Obituary, 3);

    assert!(town1.alive());
    assert!(!town2.alive());
    assert_contains!(town1.get_messages_after_night(2), ChatMessageVariant::Transported);
}

#[test]
fn transwarper_is_roleblock_immune() {
    kit::scenario!(game in Night 2 where
        transwarper: Transwarper,
        escort: Escort,
        vigilante: Vigilante,
        town1: Detective,
        town2: Detective
    );

    assert!(escort.send_ability_input_player_list_typical(transwarper));
    assert!(transwarper.send_ability_input_two_player_typical(town1, town2));
    assert!(vigilante.send_ability_input_player_list_typical(town1));
    game.skip_to(Obituary, 3);

    assert!(town1.alive());
    assert!(!town2.alive());
}

// Blowpipe

#[test]
fn blowpipe_cant_be_used_night_one() {
    kit::scenario!(game in Night 1 where
        apostle: Apostle,
        detective: Detective,
        _villager: Villager
    );

    shoot_blowpipe(apostle, detective);
    game.next_phase();

    assert_not_contains!(detective.get_messages_after_night(1), ChatMessageVariant::YouArePoisoned);
}

#[test]
fn roleblocked_blowpipe_holder_doesnt_poison() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        escort: Escort,
        detective: Detective
    );

    shoot_blowpipe(apostle, detective);
    assert!(escort.send_ability_input_player_list_typical(apostle));
    game.next_phase();

    assert_not_contains!(detective.get_messages_after_night(2), ChatMessageVariant::YouArePoisoned);
}

#[test]
fn guarded_blowpipe_target_survives_the_poison() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        doctor: Doctor,
        detective: Detective,
        _villager: Villager
    );

    shoot_blowpipe(apostle, detective);
    game.skip_to(Night, 3);
    assert!(doctor.send_ability_input_player_list_typical(detective));
    game.skip_to(Obituary, 4);

    assert!(detective.alive());
}

#[test]
fn only_the_holder_sees_who_holds_the_blowpipe() {
    kit::scenario!(game in Night 1 where
        apostle: Apostle,
        robber: Robber,
        _detective: Detective,
        _villager: Villager
    );

    let holder = Blowpipe::holder(&game).expect("a cult role holds the blowpipe");
    let (holder, other) = if holder == apostle.player_ref() {(apostle, robber)} else {(robber, apostle)};

    let tag_added = ChatMessageVariant::TagAdded { player: holder.player_ref(), tag: Tag::Blowpipe };
    assert_contains!(holder.get_messages(), tag_added.clone());
    assert_not_contains!(other.get_messages(), tag_added);
}

#[test]
fn new_holder_sees_the_blowpipe_after_a_pass() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        robber: Robber,
        _detective: Detective,
        _villager: Villager
    );

    let holder = Blowpipe::holder(&game).expect("a cult role holds the blowpipe");
    let (from, to) = if holder == apostle.player_ref() {(apostle, robber)} else {(robber, apostle)};

    from.send_ability_input(ControllerInput::new(ControllerID::BlowpipePass, UnitSelection));

    let tag_added = ChatMessageVariant::TagAdded { player: to.player_ref(), tag: Tag::Blowpipe };
    assert_contains!(to.get_messages(), tag_added.clone());
    assert_not_contains!(from.get_messages(), tag_added);
    // The new holder isn't told who had it before.
    assert_not_contains!(to.get_messages(), ChatMessageVariant::TagAdded { player: from.player_ref(), tag: Tag::Blowpipe });
}

#[test]
fn blowpipe_cant_be_passed_without_another_cult_role() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        _detective: Detective,
        _villager: Villager
    );

    apostle.send_ability_input(ControllerInput::new(ControllerID::BlowpipePass, UnitSelection));
    assert_eq!(Blowpipe::holder(&game), Some(apostle.player_ref()));
}

#[test]
fn only_the_holder_can_pass_the_blowpipe() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        robber: Robber,
        _detective: Detective,
        _villager: Villager
    );

    let holder = Blowpipe::holder(&game).expect("a cult role holds the blowpipe");
    let other = if holder == apostle.player_ref() {robber} else {apostle};

    other.send_ability_input(ControllerInput::new(ControllerID::BlowpipePass, UnitSelection));
    assert_eq!(Blowpipe::holder(&game), Some(holder));
}

#[test]
fn robbers_victim_gets_the_blowpipe() {
    kit::scenario!(game in Night 1 where
        robber: Robber,
        a: Detective,
        b: Detective,
        c: Detective
    );

    assert_eq!(Blowpipe::holder(&game), Some(robber.player_ref()));
    assert!(robber.send_ability_input_player_list_typical(vec![a, b, c]));
    game.next_phase();

    let victim = [a, b, c].into_iter()
        .find(|p| RoleSet::Cult.get_roles().contains(&p.role()))
        .expect("one target became a cult role");
    assert_eq!(Blowpipe::holder(&game), Some(victim.player_ref()));
}

#[test]
fn blowpipe_is_gone_when_the_last_cultist_dies() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        _detective: Detective,
        _villager: Villager
    );

    apostle.player_ref().die(&mut game);
    assert_eq!(Blowpipe::holder(&game), None);
}

// Apostle

#[test]
fn apostle_cant_convert_night_one() {
    kit::scenario!(game in Night 1 where
        apostle: Apostle,
        detective: Detective,
        _villager: Villager
    );

    apostle.send_ability_input_player_list_typical(detective);
    detective.send_ability_input_player_list_typical(apostle);
    game.next_phase();
    assert_eq!(detective.role(), Role::Detective);

    // The charge wasn't used.
    game.skip_to(Night, 2);
    assert!(apostle.send_ability_input_player_list_typical(detective));
    assert!(detective.send_ability_input_player_list_typical(apostle));
    game.next_phase();
    assert!(RoleSet::Cult.get_roles().contains(&detective.role()));
}

#[test]
fn roleblocked_apostle_keeps_charge() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        escort: Escort,
        detective: Detective
    );

    assert!(apostle.send_ability_input_player_list_typical(detective));
    assert!(detective.send_ability_input_player_list_typical(apostle));
    assert!(escort.send_ability_input_player_list_typical(apostle));
    game.next_phase();

    assert_eq!(detective.role(), Role::Detective);

    // The charge wasn't used, so the apostle can convert the next night.
    game.skip_to(Night, 3);
    assert!(apostle.send_ability_input_player_list_typical(detective));
    assert!(detective.send_ability_input_player_list_typical(apostle));
    game.next_phase();
    assert!(RoleSet::Cult.get_roles().contains(&detective.role()));
}

#[test]
fn apostle_visits_their_choice() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        lookout: Lookout,
        detective: Detective
    );

    assert!(apostle.send_ability_input_player_list_typical(detective));
    assert!(lookout.send_ability_input_player_list_typical(detective));
    game.next_phase();

    assert_contains!(
        lookout.get_messages_after_night(2),
        ChatMessageVariant::LookoutResult { players: vec![apostle.player_ref()] }
    );
}

#[test]
fn apostle_can_convert_a_cult_role() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        potion_master: PotionMaster,
        _villager: Villager
    );

    choose_potion(potion_master, POTION_GUARD);
    assert!(apostle.send_ability_input_player_list_typical(potion_master));
    assert!(potion_master.send_ability_input_player_list(apostle, 1));
    game.next_phase();

    // They get a cult role nobody has yet.
    assert!(RoleSet::Cult.get_roles().contains(&potion_master.role()));
    assert!(![Role::Apostle, Role::PotionMaster].contains(&potion_master.role()));
}

#[test]
fn apostle_only_converts_their_choice() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        detective: Detective,
        lookout: Lookout
    );

    assert!(apostle.send_ability_input_player_list_typical(detective));
    assert!(lookout.send_ability_input_player_list_typical(apostle));
    game.next_phase();

    assert_eq!(lookout.role(), Role::Lookout);
    assert_eq!(detective.role(), Role::Detective);
}

#[test]
fn apostle_cant_convert_a_protected_visitor() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        doctor: Doctor,
        detective: Detective
    );

    assert!(apostle.send_ability_input_player_list_typical(detective));
    assert!(detective.send_ability_input_player_list_typical(apostle));
    assert!(doctor.send_ability_input_player_list_typical(detective));
    game.next_phase();

    assert_eq!(detective.role(), Role::Detective);
}

#[test]
fn apostle_converts_an_insomniac_to_town() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        insomniac: Insomniac,
        _villager: Villager
    );

    assert!(apostle.send_ability_input_player_list_typical(insomniac));
    assert!(insomniac.send_ability_input_player_list_typical(apostle));
    game.next_phase();

    assert!(RoleSet::TownCommon.get_roles().contains(&insomniac.role()));
    assert!(insomniac.win_condition().is_loyalist_for(GameConclusion::Town));
}

// Robber

#[test]
fn robber_selection_needs_exactly_three_players() {
    kit::scenario!(game in Night 1 where
        robber: Robber,
        a: Detective,
        b: Detective,
        c: Detective,
        d: Detective
    );
    let robber_ref = robber.player_ref();
    let selection = |game: &Game| ControllerID::role(robber_ref, Role::Robber, 0)
        .get_player_list_selection(game).cloned();

    robber.send_ability_input_player_list_typical(vec![a, b]);
    assert_eq!(selection(&game), Some(PlayerListSelection(vec![])));

    robber.send_ability_input_player_list_typical(vec![a, b, c, d]);
    assert_eq!(selection(&game), Some(PlayerListSelection(vec![])));

    robber.send_ability_input_player_list_typical(vec![a, b, c]);
    assert_eq!(selection(&game), Some(PlayerListSelection(vec![a.player_ref(), b.player_ref(), c.player_ref()])));

    // Clearing the selection is still allowed.
    robber.send_ability_input_player_list_typical(Vec::<kit::player::TestPlayer>::new());
    assert_eq!(selection(&game), Some(PlayerListSelection(vec![])));
}

#[test]
fn robber_can_choose_not_to_rob() {
    kit::scenario!(game in Night 1 where
        robber: Robber,
        a: Detective,
        b: Detective,
        c: Detective
    );

    // Pick 3 players, then clear the selection.
    robber.send_ability_input_player_list_typical(vec![a, b, c]);
    robber.send_ability_input_player_list_typical(Vec::<kit::player::TestPlayer>::new());
    game.next_phase();

    assert_eq!(robber.role(), Role::Robber);
    for p in [a, b, c] {
        assert_eq!(p.role(), Role::Detective);
    }
}

#[test]
fn robber_prefers_unprotected_players_without_a_cult_role() {
    kit::scenario!(game in Night 1 where
        robber: Robber,
        doctor: Doctor,
        protected: Detective,
        unprotected: Lookout,
        cultist: Apostle
    );

    assert!(doctor.send_ability_input_player_list_typical(protected));
    assert!(robber.send_ability_input_player_list_typical(vec![protected, unprotected, cultist]));
    game.next_phase();

    assert_eq!(robber.role(), Role::Lookout);
    assert!(RoleSet::Cult.get_roles().contains(&unprotected.role()));
    assert_eq!(protected.role(), Role::Detective);
    assert_eq!(cultist.role(), Role::Apostle);
}

#[test]
fn robber_takes_a_protected_victims_role_anyway() {
    kit::scenario!(game in Night 1 where
        robber: Robber,
        doctor1: Doctor,
        doctor2: Doctor,
        doctor3: Doctor,
        a: Detective,
        b: Detective,
        c: Detective
    );

    // Every target is protected, so any of them can be chosen. The victim keeps their role.
    assert!(doctor1.send_ability_input_player_list_typical(a));
    assert!(doctor2.send_ability_input_player_list_typical(b));
    assert!(doctor3.send_ability_input_player_list_typical(c));
    assert!(robber.send_ability_input_player_list_typical(vec![a, b, c]));
    game.next_phase();

    assert_eq!(robber.role(), Role::Detective);
    for p in [a, b, c] {
        assert_eq!(p.role(), Role::Detective);
    }
}

#[test]
fn robber_takes_a_mafia_role_and_team() {
    kit::scenario!(game in Night 1 where
        robber: Robber,
        godfather: Godfather,
        potion_master: PotionMaster,
        apostle: Apostle,
        _villager: Villager
    );

    assert!(robber.send_ability_input_player_list_typical(vec![godfather, potion_master, apostle]));
    game.next_phase();

    assert_eq!(robber.role(), Role::Godfather);
    assert!(robber.win_condition().is_loyalist_for(GameConclusion::Mafia));
    assert!(InsiderGroupID::Mafia.contains_player(&game, robber.player_ref()));
    assert!(RoleSet::Cult.get_roles().contains(&godfather.role()));
    assert!(!InsiderGroupID::Mafia.contains_player(&game, godfather.player_ref()));
}

#[test]
fn robber_robbing_an_insomniac_becomes_insomniac() {
    kit::scenario!(game in Night 1 where
        robber: Robber,
        a: Insomniac,
        b: Insomniac,
        c: Insomniac
    );

    assert!(robber.send_ability_input_player_list_typical(vec![a, b, c]));
    game.next_phase();

    assert_eq!(robber.role(), Role::Insomniac);
    let victims: Vec<_> = [a, b, c].into_iter().filter(|p| p.role() != Role::Insomniac).collect();
    assert_eq!(victims.len(), 1);
    assert!(RoleSet::TownCommon.get_roles().contains(&victims[0].role()));
}

// Troublemaker

#[test]
fn troublemaker_cant_choose_themselves() {
    kit::scenario!(game in Night 1 where
        troublemaker: Troublemaker,
        detective: Detective,
        _villager: Villager
    );

    troublemaker.send_ability_input_two_player_typical(troublemaker, detective);
    game.next_phase();

    assert_eq!(troublemaker.role(), Role::Troublemaker);
    assert_eq!(detective.role(), Role::Detective);
}

#[test]
fn roleblocked_troublemaker_swaps_nobody() {
    kit::scenario!(game in Night 1 where
        troublemaker: Troublemaker,
        escort: Escort,
        detective: Detective,
        villager: Villager
    );

    assert!(escort.send_ability_input_player_list_typical(troublemaker));
    assert!(troublemaker.send_ability_input_two_player_typical(detective, villager));
    game.next_phase();

    assert_eq!(detective.role(), Role::Detective);
    assert_eq!(villager.role(), Role::Villager);
}

// Seer, Priest

#[test]
fn roleblocked_seer_learns_nothing() {
    kit::scenario!(game in Night 1 where
        seer: Seer,
        escort: Escort,
        detective: Detective,
        _robber: Robber
    );

    assert!(escort.send_ability_input_player_list_typical(seer));
    assert!(seer.send_ability_input_player_list_typical(detective));
    game.next_phase();

    assert!(!seer.get_messages_after_night(1).iter()
        .any(|m| matches!(m, ChatMessageVariant::SeerRoleChanges { .. })));
}

#[test]
fn priest_charge_is_used_on_a_protected_target() {
    kit::scenario!(game in Night 1 where
        priest: Priest,
        doctor: Doctor,
        robber: Robber,
        transwarper: Transwarper
    );

    assert!(doctor.send_ability_input_player_list_typical(robber));
    assert!(priest.send_ability_input_player_list_typical(robber));
    game.next_phase();
    assert_eq!(robber.role(), Role::Robber);

    game.skip_to(Night, 2);
    priest.send_ability_input_player_list_typical(transwarper);
    game.next_phase();
    assert_eq!(transwarper.role(), Role::Transwarper);
}

#[test]
fn priest_gives_a_different_role() {
    kit::scenario!(game in Night 1 where
        priest: Priest,
        detective: Detective,
        _robber: Robber
    );

    assert!(priest.send_ability_input_player_list_typical(detective));
    game.next_phase();

    assert_ne!(detective.role(), Role::Detective);
    assert!(RoleSet::TownCommon.get_roles().contains(&detective.role()));
}

// Tailor-style role changes

const LICH_CHOOSE_ABILITY: RoleControllerID = 1;
const LICH_TAILOR_TARGET: RoleControllerID = 4;
const LICH_TAILOR_ROLE: RoleControllerID = 14;

fn lich_tailor(lich: kit::player::TestPlayer, target: kit::player::TestPlayer, role: Role) {
    lich.send_ability_input(ControllerInput::new(
        ControllerID::role(lich.player_ref(), Role::Lich, LICH_CHOOSE_ABILITY),
        IntegerSelection(4)
    ));
    lich.send_ability_input(ControllerInput::new(
        ControllerID::role(lich.player_ref(), Role::Lich, LICH_TAILOR_TARGET),
        PlayerListSelection(vec![target.player_ref()])
    ));
    lich.send_ability_input(ControllerInput::new(
        ControllerID::role(lich.player_ref(), Role::Lich, LICH_TAILOR_ROLE),
        RoleListSelection(vec![role])
    ));
}

#[test]
fn lich_tailor_changes_a_town_role() {
    kit::scenario!(game in Night 2 where
        lich: Lich,
        detective: Detective,
        _villager: Villager
    );

    lich_tailor(lich, detective, Role::Lookout);
    game.skip_to(Obituary, 3);

    assert_eq!(detective.role(), Role::Lookout);
}

#[test]
fn protected_players_role_can_change_from_lich_tailor() {
    kit::scenario!(game in Night 2 where
        lich: Lich,
        doctor: Doctor,
        detective: Detective,
        _villager: Villager
    );

    lich_tailor(lich, detective, Role::Lookout);
    assert!(doctor.send_ability_input_player_list_typical(detective));
    game.skip_to(Obituary, 3);

    assert_eq!(detective.role(), Role::Lookout);
}

#[test]
fn outfitter_cant_change_a_non_town_role() {
    kit::scenario!(game in Night 1 where
        outfitter: Outfitter,
        godfather: Godfather,
        _villager: Villager
    );

    assert!(outfitter.send_ability_input_player_list_typical(godfather));
    outfitter.send_ability_input(ControllerInput::new(
        ControllerID::role(outfitter.player_ref(), Role::Outfitter, 1),
        RoleListSelection(vec![Role::Lookout])
    ));
    game.next_phase();

    assert_eq!(godfather.role(), Role::Godfather);
}

#[test]
fn possessed_blowpipe_holder_doesnt_shoot_night_1() {
    kit::scenario!(game in Night 1 where
        robber: Robber,
        witch: Witch,
        lookout: Lookout,
        target: Detective
    );

    // Possession can't aim the blowpipe while it is grayed out on night 1.
    assert_eq!(Blowpipe::holder(&game), Some(robber.player_ref()));
    assert!(witch.send_ability_input_two_player_typical(robber, target));
    assert!(lookout.send_ability_input_player_list_typical(target));
    game.next_phase();

    for message in lookout.get_messages_after_night(1) {
        if let ChatMessageVariant::LookoutResult { players } = message {
            assert!(!players.contains(&robber.player_ref()), "the holder visited on night 1: {players:?}");
        }
    }
}

#[test]
fn troublemaker_resets_role_when_both_visits_land_on_one_player() {
    kit::scenario!(game in Night 1 where
        troublemaker: Troublemaker,
        warper: Warper,
        a: Villager,
        b: Villager,
        _mafia: Godfather
    );
    let nice_town = WinCondition::GameConclusionReached {
        win_if_any: [GameConclusion::Town, GameConclusion::NiceList].into_iter().collect()
    };
    b.player_ref().set_win_condition(&mut game, nice_town);

    // The warper moves the visit to `a` onto `b`, so both of the troublemaker's visits land on `b`.
    // `b` swaps with themself: they keep their role, but it is reset, so they lose the nice list.
    assert!(troublemaker.send_ability_input_two_player_typical(a, b));
    assert!(warper.send_ability_input_two_player_typical(a, b));
    game.skip_to(Obituary, 2);

    assert_eq!(b.role(), Role::Villager);
    assert_eq!(*b.win_condition(), Role::Villager.default_state().default_win_condition());
}

#[test]
fn engineer_trap_kills_possessed_blowpipe_holder_without_target() {
    kit::scenario!(game in Night 2 where
        apostle: Apostle,
        eng: Engineer,
        target: Villager,
        witch: Witch
    );

    // The holder picks no blowpipe target; possession gives the blowpipe a visit to the trapped player
    assert_eq!(Blowpipe::holder(&game), Some(apostle.player_ref()));
    assert!(eng.send_ability_input_player_list_typical(target));
    assert!(witch.send_ability_input_two_player_typical(apostle, target));

    game.next_phase();

    assert!(!apostle.alive());
    assert!(eng.alive());
}
