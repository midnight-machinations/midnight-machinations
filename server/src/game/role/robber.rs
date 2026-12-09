use rand::seq::IndexedRandom;
use serde::Serialize;
use crate::game::prelude::*;

#[derive(Clone, Debug, Serialize, Default)]
pub struct Robber;


pub(super) const MAXIMUM_COUNT: Option<u8> = None;
pub(super) const DEFENSE: DefensePower = DefensePower::None;

/// How many players a robber has to select for their ability to work.
pub const TARGETS: u8 = 3;

impl RoleStateTrait for Robber {
    type ClientAbilityState = Robber;
    fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::Convert {return;}

        let mut targets: Vec<PlayerReference> = Visits::into_iter(midnight_variables)
            .default_targets(actor_ref, Role::Robber)
            .collect();
        targets.sort();
        targets.dedup();
        if targets.len() != usize::from(TARGETS) {return}
        if Cult::role_change_blocked(game, midnight_variables, actor_ref) {
            actor_ref.push_night_message(midnight_variables, ChatMessageVariant::YourConvertFailed);
            return;
        }

        // Prefer players without a cult role. If they all have one, any of them can be chosen.
        let living_targets: Vec<PlayerReference> = targets.into_iter()
            .filter(|p| *p != actor_ref && p.alive(game))
            .collect();
        let non_cult: Vec<PlayerReference> = living_targets.iter().copied()
            .filter(|p| !Cult::has_cult_role(game, *p))
            .collect();
        let candidates = if non_cult.is_empty() {living_targets} else {non_cult};
        let Some(&victim) = candidates.choose(&mut game.rng) else {
            actor_ref.push_night_message(midnight_variables, ChatMessageVariant::YourConvertFailed);
            return;
        };

        let stolen_role = victim.role(game);
        let cult_role = Cult::random_cult_role(game);
        if !Cult::night_change_role(game, midnight_variables, victim, cult_role) {
            actor_ref.push_night_message(midnight_variables, ChatMessageVariant::YourConvertFailed);
            return;
        }
        Cult::night_change_role(game, midnight_variables, actor_ref, stolen_role);
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Robber, 0))
            .player_list_selection_typical(actor_ref, false, true, false, false, true, Some(TARGETS))
            .night_typical(actor_ref)
            .build_map()
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        let selected = ControllerID::role(actor_ref, Role::Robber, 0)
            .get_player_list_selection(game)
            .map_or(0, |PlayerListSelection(players)| players.len());
        if selected != usize::from(TARGETS) {return Vec::new()}

        common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Robber, 0),
            false
        )
    }
}
