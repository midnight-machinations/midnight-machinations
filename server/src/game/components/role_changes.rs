use rand::seq::IndexedRandom;

use crate::{game::prelude::*, vec_map::VecMap};

/// Rules shared by every ability that changes a player's role at night, and a count of each player's role changes.
#[derive(Default, Debug, Clone)]
pub struct RoleChanges {
    /// How many times each player's role has changed this game.
    counts: VecMap<PlayerReference, u8>,
}
impl RoleChanges {
    pub fn on_role_switch(game: &mut Game, event: &OnRoleSwitch, _fold: &mut (), _priority: ()) {
        // Drunk and pawn silently become another role, which the player isn't told about as a change.
        if !event.old.role().should_inform_player_of_assignment() {return}
        let count = Self::count(game, event.player).saturating_add(1);
        game.role_changes.counts.insert(event.player, count);
    }

    /// How many times this player's role has changed this game, not counting tonight's pending change.
    pub fn count(game: &Game, player: PlayerReference) -> u8 {
        game.role_changes.counts.get(&player).copied().unwrap_or(0)
    }

    /// How many players' roles will change at the end of tonight.
    pub fn count_tonight(game: &Game, midnight_variables: &OnMidnightFold) -> u8 {
        let count = PlayerReference::all_players(game)
            .filter(|p| p.night_convert_role_to(midnight_variables).is_some())
            .count();
        u8::try_from(count).unwrap_or(u8::MAX)
    }

    /// Players with protected defense or higher can't have their role changed.
    pub fn protected(game: &Game, midnight_variables: &OnMidnightFold, player: PlayerReference) -> bool {
        !AttackPower::ArmorPiercing.can_pierce(player.night_defense(game, midnight_variables))
    }

    pub(crate) fn players_with_role(game: &Game, role: Role) -> usize {
        PlayerReference::all_players(game).filter(|p| p.role(game) == role).count()
    }

    /// A random enabled town common role, other than `exclude`, that isn't at its role limit.
    pub fn random_town_common_role(game: &mut Game, exclude: Role) -> Role {
        let candidates: Vec<Role> = RoleSet::TownCommon.get_roles().into_iter()
            .filter(|r| *r != exclude)
            .filter(|r| game.settings.enabled_roles.contains(r))
            .filter(|r| r.maximum_count(&game.settings).is_none_or(|max|
                Self::players_with_role(game, *r) < usize::from(max)
            ))
            .collect();

        candidates.choose(&mut game.rng).copied().unwrap_or(Role::Villager)
    }

    /// Changes the target's role, win condition and insider groups at the end of the night.
    /// - Fails, returning false, if the target has protected defense.
    /// - An insomniac who would get a cult role gets a random town role instead.
    pub fn change_role(game: &mut Game, midnight_variables: &mut OnMidnightFold, target: PlayerReference, new_role: Role) -> bool {
        if Self::protected(game, midnight_variables, target) {
            return false;
        }

        let new_role = if target.role(game) == Role::Insomniac && RoleSet::Cult.get_roles().contains(&new_role) {
            Self::random_town_common_role(game, Role::Insomniac)
        } else {
            new_role
        };

        let new_state = new_role.new_state(game);
        target.set_role_win_con_insider_group_midnight(game, midnight_variables, new_state);
        true
    }

    /// The tailor's rule: a target with a town common role gets `new_role` at the end of the night,
    /// keeping their win condition and insider groups.
    /// Returns false, changing nothing, if the target is protected or doesn't have a town common role.
    pub fn tailor(game: &mut Game, midnight_variables: &mut OnMidnightFold, target: PlayerReference, new_role: Role) -> bool {
        if Self::protected(game, midnight_variables, target) {return false}
        if !RoleSet::TownCommon.get_roles().contains(&target.role(game)) {return false}
        target.set_night_convert_role_to(midnight_variables, Some(new_role.new_state(game)));
        true
    }
}
