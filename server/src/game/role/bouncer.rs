use serde::Serialize;
use crate::game::prelude::*;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Bouncer;

#[partial_enum::variant]
impl Bouncer {
    pub fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if let Some(target) = Visits::default_target(midnight_variables, actor_ref, Role::Bouncer) {
            target.ward_night_action(game, midnight_variables, priority);
        }
    }
    pub fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Bouncer, 0))
            .single_player_selection_typical(actor_ref, false, true)
            .night_typical(actor_ref)
            
            .build_map()
    }
    pub fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        crate::game::role::common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Bouncer, 0),
            false
        ).into_iter().map(|mut v|{v.wardblock_immune = true; v}).collect()
    }
    pub fn on_visit_wardblocked(self, _game: &mut Game, _id: &AbilityID, _event: &OnVisitWardblocked, _fold: &mut OnMidnightFold, _priority: ()) {}
    pub fn on_player_roleblocked(self, _game: &mut Game, _id: &AbilityID, _event: &OnPlayerRoleblocked, _fold: &mut OnMidnightFold, _priority: ()) {}
    pub fn default_maximum_count() -> Option<u8> {
        Some(1)
    }
}
