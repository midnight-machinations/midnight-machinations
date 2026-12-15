use serde::Serialize;
use crate::game::{components::attack::night_attack::NightAttack, prelude::*};

#[derive(Debug, Clone, Serialize, Default)]
pub struct SerialKiller;

pub(super) const MAXIMUM_COUNT: Option<u8> = None;
pub(super) const DEFENSE: DefensePower = DefensePower::Armored;

impl RoleStateTrait for SerialKiller {
    type ClientAbilityState = SerialKiller;
    fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::DeclareAttacks {return}
        if game.day_number() == 1 {return}


        if let Some(visit) = Visits::default_visit(midnight_variables, actor_ref, Role::SerialKiller) {

            let target_ref = visit.target;
            
            NightAttack::new()
                .set_attackers([actor_ref])
                .set_grave_killer(Role::SerialKiller)
                .power(AttackPower::ArmorPiercing)
                .leave_calling_card()
                .set_defender(target_ref)
                .declare_attack(game, midnight_variables);
        }
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::SerialKiller, 0))
            .single_player_selection_typical(actor_ref, false, true)
            .night_typical(actor_ref)
            .add_grayed_out_condition(game.day_number() <= 1)
            .build_map()
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        crate::game::role::common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::SerialKiller, 0)
        )
    }
}
