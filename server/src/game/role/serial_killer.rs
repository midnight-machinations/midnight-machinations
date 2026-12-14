use serde::Serialize;
use crate::game::{components::attack::night_attack::NightAttack, prelude::*};

#[derive(Debug, Clone, Serialize, Default)]
pub struct SerialKiller;

#[partial_enum::variant]
impl SerialKiller {
    pub fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::Kill {return}
        if game.day_number() == 1 {return}

        if let Some(visit) = Visits::default_visit(midnight_variables, actor_ref, Role::SerialKiller) {

            let target_ref = visit.target;
            
            NightAttack::new()
                .attackers([actor_ref])
                .grave_killer(Role::SerialKiller)
                .power(AttackPower::ArmorPiercing)
                .leave_calling_card()
                .attack(game, midnight_variables, target_ref);
        }
    }
    pub fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::SerialKiller, 0))
            .single_player_selection_typical(actor_ref, false, true)
            .night_typical(actor_ref)
            .add_grayed_out_condition(game.day_number() <= 1)
            .build_map()
    }
    pub fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        crate::game::role::common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::SerialKiller, 0),
            true
        )
    }
    pub fn defense() -> DefensePower {
        DefensePower::Armored
    }
}
