use rand::seq::IndexedRandom;

use crate::{game::prelude::*, vec_map::VecMap};

/// Shared rules for the cult and the abilities that change players' roles at night.
#[derive(Default, Debug, Clone)]
pub struct Cult {
    /// How many times each player's role has changed this game.
    /// Matches the number of role change messages they have been sent.
    role_changes: VecMap<PlayerReference, u8>,
}
impl Cult{
    pub fn on_role_switch(game: &mut Game, event: &OnRoleSwitch, _fold: &mut (), _priority: ()) {
        // Drunk and pawn silently become another role, which the player isn't told about as a change.
        if !event.old.role().should_inform_player_of_assignment() {return}
        let count = Self::role_changes(game, event.player).saturating_add(1);
        game.cult.role_changes.insert(event.player, count);
    }

    /// How many times this player's role has changed this game, not counting tonight's pending change.
    pub fn role_changes(game: &Game, player: PlayerReference) -> u8 {
        game.cult.role_changes.get(&player).copied().unwrap_or(0)
    }

    /// Players with protected defense or higher can't have their role changed.
    pub fn role_change_blocked(game: &Game, midnight_variables: &OnMidnightFold, player: PlayerReference) -> bool {
        !AttackPower::ArmorPiercing.can_pierce(player.night_defense(game, midnight_variables))
    }

    pub fn has_cult_role(game: &Game, player: PlayerReference) -> bool {
        RoleSet::Cult.get_roles().contains(&player.role(game))
    }

    fn players_with_role(game: &Game, role: Role) -> usize {
        PlayerReference::all_players(game).filter(|p| p.role(game) == role).count()
    }

    /// A random cult role, chosen from the cult roles that the fewest players (living or dead) have.
    pub fn random_cult_role(game: &mut Game) -> Role {
        let enabled: Vec<Role> = RoleSet::Cult.get_roles().into_iter()
            .filter(|r| game.settings.enabled_roles.contains(r))
            .collect();
        let candidates: Vec<Role> = if enabled.is_empty() {
            RoleSet::Cult.get_roles().into_iter().collect()
        } else {
            enabled
        };

        let min = candidates.iter().map(|r| Self::players_with_role(game, *r)).min().unwrap_or(0);
        let least: Vec<Role> = candidates.into_iter()
            .filter(|r| Self::players_with_role(game, *r) == min)
            .collect();

        least.choose(&mut game.rng).copied().unwrap_or(Role::Apostle)
    }

    /// A random enabled town common role, other than `exclude`, that isn't at its role limit.
    pub fn random_town_role(game: &mut Game, exclude: Role) -> Role {
        let candidates: Vec<Role> = RoleSet::TownCommon.get_roles().into_iter()
            .filter(|r| *r != exclude)
            .filter(|r| game.settings.enabled_roles.contains(r))
            .filter(|r| r.maximum_count(&game.settings).is_none_or(|max|
                Self::players_with_role(game, *r) < usize::from(max)
            ))
            .collect();

        candidates.choose(&mut game.rng).copied().unwrap_or(Role::Villager)
    }

    /// Changes the target's role and win condition at the end of the night.
    /// - Fails, returning false, if the target has protected defense.
    /// - An insomniac who would get a cult role gets a random town role instead.
    pub fn night_change_role(game: &mut Game, midnight_variables: &mut OnMidnightFold, target: PlayerReference, new_role: Role) -> bool {
        if Self::role_change_blocked(game, midnight_variables, target) {
            return false;
        }

        let new_role = if target.role(game) == Role::Insomniac && RoleSet::Cult.get_roles().contains(&new_role) {
            Self::random_town_role(game, Role::Insomniac)
        } else {
            new_role
        };

        let new_state = new_role.new_state(game);
        target.set_role_win_con_insider_group_midnight(game, midnight_variables, new_state);
        true
    }

    /// How many players' roles will change at the end of tonight.
    pub fn role_changes_tonight(game: &Game, midnight_variables: &OnMidnightFold) -> u8 {
        let count = PlayerReference::all_players(game)
            .filter(|p| p.night_convert_role_to(midnight_variables).is_some())
            .count();
        u8::try_from(count).unwrap_or(u8::MAX)
    }
}
