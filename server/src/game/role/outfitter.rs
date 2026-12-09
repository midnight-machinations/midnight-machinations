use serde::Serialize;
use crate::game::prelude::*;

/// A tailor on the cult team. Unlike the tailor, it doesn't learn its target's role.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Outfitter;


pub(super) const MAXIMUM_COUNT: Option<u8> = None;
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for Outfitter {
    type ClientAbilityState = Outfitter;
    fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::Convert {return;}
        let Some(target) = Visits::default_target(midnight_variables, actor_ref, Role::Outfitter) else {return};
        let Some(&role) = ControllerID::role(actor_ref, Role::Outfitter, 1).get_role_list_selection_first(game) else {return};
        if Cult::role_change_blocked(game, midnight_variables, target) {return}

        if RoleSet::TownCommon.get_roles().contains(&target.role(game)) {
            target.set_night_convert_role_to(midnight_variables, Some(role.new_state(game)));
        }
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::combine([
            //player to convert
            ControllerParametersMap::builder(game)
                .id(ControllerID::role(actor_ref, Role::Outfitter, 0))
                .single_player_selection_typical(actor_ref, false, true)
                .night_typical(actor_ref)
                .build_map(),
            //role
            ControllerParametersMap::builder(game)
                .id(ControllerID::role(actor_ref, Role::Outfitter, 1))
                .single_role_selection_typical(game, |r|RoleSet::TownCommon.get_roles().contains(r))
                .night_typical(actor_ref)
                .build_map()
        ])
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        if ControllerID::role(actor_ref, Role::Outfitter, 1).get_role_list_selection_first(game).is_none() {return Vec::new()}
        common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Outfitter, 0),
            false,
        )
    }
}
