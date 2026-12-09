use serde::Serialize;
use crate::game::prelude::*;

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Priest {
    used: bool
}


pub(super) const MAXIMUM_COUNT: Option<u8> = None;
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for Priest {
    type ClientAbilityState = Priest;
    fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::Convert {return}
        if self.used {return}
        let Some(target) = Visits::default_target(midnight_variables, actor_ref, Role::Priest) else {return};

        actor_ref.edit_role_ability_helper(game, Priest{used: true});

        let role = RoleChanges::random_town_role(game, target.role(game));
        if !RoleChanges::change_role(game, midnight_variables, target, role) {
            actor_ref.push_night_message(midnight_variables, ChatMessageVariant::YourConvertFailed);
        }
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Priest, 0))
            .single_player_selection_typical(actor_ref, false, true)
            .night_typical(actor_ref)
            .add_grayed_out_condition(self.used)
            .build_map()
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        if self.used {return Vec::new()}
        common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Priest, 0),
            false
        )
    }
}
