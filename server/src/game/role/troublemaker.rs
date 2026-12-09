use serde::Serialize;
use crate::game::prelude::*;
use crate::vec_set::VecSet;

#[derive(Clone, Debug, Serialize, Default)]
pub struct Troublemaker;


pub(super) const MAXIMUM_COUNT: Option<u8> = None;
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for Troublemaker {
    type ClientAbilityState = Troublemaker;
    fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::Convert {return;}

        let mut targets = Visits::into_iter(midnight_variables).default_targets(actor_ref, Role::Troublemaker);
        let Some(a) = targets.next() else {return};
        let Some(b) = targets.next() else {return};
        if a == b {return}

        if
            Cult::role_change_blocked(game, midnight_variables, a) ||
            Cult::role_change_blocked(game, midnight_variables, b)
        {
            actor_ref.push_night_message(midnight_variables, ChatMessageVariant::YourConvertFailed);
            return;
        }

        let a_role = a.role(game);
        let b_role = b.role(game);
        Cult::night_change_role(game, midnight_variables, a, b_role);
        Cult::night_change_role(game, midnight_variables, b, a_role);
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        let available_players: VecSet<PlayerReference> = PlayerReference::all_players(game)
            .filter(|p| p.alive(game))
            .collect();

        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Troublemaker, 0))
            .available_selection(AvailableTwoPlayerOptionSelection {
                available_first_players: available_players.clone(),
                available_second_players: available_players,
                can_choose_duplicates: false,
                can_choose_none: true
            })
            .night_typical(actor_ref)
            .build_map()
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Troublemaker, 0),
            false
        )
    }
}
