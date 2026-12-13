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

    /// Educates the target at the end of the night (see the Educate wiki article): their role changes to `new_role` with
    /// a new role state, and their win condition and insider groups are reset to that role's defaults.
    /// - Fails, returning false, if `attack_power` can't pierce the target's night defense. Educating is usually
    ///   armor-piercing; pass a stronger attack power only for abilities whose wiki page says so.
    /// - An insomniac who would get a cult role gets a random town role instead.
    ///
    /// Abilities that change a role but not the win condition and insider groups (Tailor, Employer, Outfitter, Yer...)
    /// don't educate, and the Insomniac doesn't react to them.
    pub fn educate(
        game: &mut Game,
        midnight_variables: &mut OnMidnightFold,
        target: PlayerReference,
        new_role: Role,
        attack_power: AttackPower
    ) -> bool {
        if !attack_power.can_pierce(target.night_defense(game, midnight_variables)) {
            return false;
        }

        let new_state = Self::educated_role_state(game, target, new_role);
        target.set_role_win_con_insider_group_midnight(game, midnight_variables, new_state);
        true
    }

    /// Educates the target right away, for abilities that happen outside of the end of the night.
    /// Defense doesn't apply. Otherwise the same as [`RoleChanges::educate`].
    pub fn educate_instantly(game: &mut Game, target: PlayerReference, new_role: Role) {
        let new_state = Self::educated_role_state(game, target, new_role);
        target.set_role_win_con_insider_group(game, new_state);
    }

    /// The role state an educated player gets: a new state of `new_role`, or of a random town common role
    /// for an insomniac who would get a cult role.
    fn educated_role_state(game: &mut Game, target: PlayerReference, new_role: Role) -> RoleState {
        let new_role = if target.role(game) == Role::Insomniac && RoleSet::Cult.get_roles().contains(&new_role) {
            Self::random_town_common_role(game, Role::Insomniac)
        } else {
            new_role
        };
        new_role.new_state(game)
    }
}
