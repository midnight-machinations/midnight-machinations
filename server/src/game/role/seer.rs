use serde::Serialize;
use crate::game::prelude::*;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Seer;


pub(super) const MAXIMUM_COUNT: Option<u8> = None;
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for Seer {
    type ClientAbilityState = Seer;
    fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::Investigative {return}
        let Some(target) = Visits::default_target(midnight_variables, actor_ref, Role::Seer) else {return};

        // Count tonight's change too, so the number matches the role change messages the target will have seen.
        let changes_tonight = u8::from(target.night_convert_role_to(midnight_variables).is_some());
        let role_changes = Cult::role_changes(game, target).saturating_add(changes_tonight);

        actor_ref.push_night_message(midnight_variables, ChatMessageVariant::SeerRoleChanges {
            role_changes,
            role_changes_tonight: Cult::role_changes_tonight(game, midnight_variables)
        });
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Seer, 0))
            .single_player_selection_typical(actor_ref, false, true)
            .night_typical(actor_ref)
            .build_map()
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Seer, 0),
            false
        )
    }
}
