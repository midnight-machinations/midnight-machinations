use rand::seq::IndexedRandom;
use serde::Serialize;
use crate::game::{components::attack::night_attack::NightAttack, prelude::*};


#[derive(Clone, Debug, Default, Serialize)]
pub struct Ambusher;


pub(super) const MAXIMUM_COUNT: Option<u8> = Some(1);
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for Ambusher {
    type ClientAbilityState = Ambusher;
    fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if game.day_number() <= 1 {return}
        if !matches!(priority, OnMidnightPriority::DeclareAttacks) {return};
        let Some(ambush_visit) = Visits::default_visit(midnight_variables, actor_ref, Role::Ambusher) else {return};
                
        let Some(player_to_attack) = Visits::into_iter(midnight_variables)
            .without_visit(ambush_visit)
            .with_target(ambush_visit.target)
            .with_alive_visitor(game)
            .with_direct()
            .with_loyalist_visitor(game, GameConclusion::Town)
            .map_visitor()
            .collect::<Box<[PlayerReference]>>()
            .choose(&mut game.rng)
            .copied()
            .or_else(||Visits::into_iter(midnight_variables)
                .without_visit(ambush_visit)
                .with_target(ambush_visit.target)
                .with_alive_visitor(game)
                .with_direct()
                .map_visitor()
                .collect::<Box<[PlayerReference]>>()
                .choose(&mut game.rng)
                .copied()
            ) else {return};

        NightAttack::new()
            .set_attackers([actor_ref])
            .set_grave_killer(Role::Ambusher)
            .set_defender(player_to_attack)
            .declare_attack(game, midnight_variables);

        for visitor in ambush_visit.target.all_direct_night_visitors_cloned(midnight_variables){
            if visitor == player_to_attack || visitor == actor_ref {continue;}
            visitor.push_night_message(midnight_variables, ChatMessageVariant::AmbusherCaught { ambusher: actor_ref });
        }
        
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Ambusher, 0))
            .single_player_selection_typical(actor_ref, false, false)
            .night_typical(actor_ref)
            .add_grayed_out_condition(game.day_number() <= 1)
            .build_map()
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        crate::game::role::common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Ambusher, 0)
        )
    }
    fn default_revealed_groups(self) -> crate::vec_set::VecSet<crate::game::components::insider_group::InsiderGroupID> {
       vec![
           crate::game::components::insider_group::InsiderGroupID::Mafia
       ].into_iter().collect()
   }
}