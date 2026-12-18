use rand::seq::IndexedRandom;

use crate::game::prelude::*;

/// Rules about cult roles. The cult has no insider group, so a player is in the cult if they have a cult role.
pub struct Cult;
impl Cult {
    pub fn has_cult_role(game: &Game, player: PlayerReference) -> bool {
        RoleSet::Cult.get_roles().contains(&player.role(game))
    }

    /// A random cult role, chosen from the enabled cult roles that the fewest players (living or dead) have.
    pub fn random_cult_role(game: &mut Game) -> Role {
        let enabled: Vec<Role> = RoleSet::Cult.get_roles().into_iter()
            .filter(|r| game.settings.role_enabled_in_any_setup(r))
            .collect();
        let candidates: Vec<Role> = if enabled.is_empty() {
            RoleSet::Cult.get_roles().into_iter().collect()
        } else {
            enabled
        };

        let min = candidates.iter().map(|r| RoleChanges::players_with_role(game, *r)).min().unwrap_or(0);
        let least: Vec<Role> = candidates.into_iter()
            .filter(|r| RoleChanges::players_with_role(game, *r) == min)
            .collect();

        least.choose(&mut game.rng).copied().unwrap_or(Role::Apostle)
    }
}
