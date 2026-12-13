
use serde::Serialize;
use crate::game::components::attack::night_attack::NightAttack;
use crate::game::components::transport::{Transport, TransportPriority};
use crate::game::prelude::*;
use crate::vec_map::vec_map;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bodyguard {
    self_shields_remaining: u8,
    redirected_player_refs: Vec<PlayerReference>
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientRoleState {
    self_shields_remaining: u8
}

impl Default for Bodyguard {
    fn default() -> Self {
        Self { 
            self_shields_remaining: 1, 
            redirected_player_refs: Vec::new()
        }
    }
}


pub(super) const MAXIMUM_COUNT: Option<u8> = None;
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for Bodyguard {
    type ClientAbilityState = ClientRoleState;
    fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if game.day_number() <= 1 {return};
        
        match priority {
            OnMidnightPriority::Bodyguard => {
                let Some(target_ref) = Visits::default_target(midnight_variables, actor_ref, Role::Bodyguard) else {return};
                if actor_ref == target_ref {return}

                let players_previously_visiting_me = Visits::into_iter(midnight_variables)
                    .with_target(actor_ref)
                    .with_direct()
                    .map_visitor()
                    .collect::<Vec<_>>();
                
                let attacking_visit = QueuedAttacks::attacking_visit_filter(midnight_variables);
                Transport::transport(
                    midnight_variables, TransportPriority::Bodyguard,
                    vec_map![(target_ref, actor_ref)],
                    attacking_visit,
                    false, 
                );

                let redirected_player_refs = Visits::into_iter(midnight_variables)
                    .with_target(actor_ref)
                    .with_direct()
                    .map_visitor()
                    .filter(|new|!players_previously_visiting_me.contains(new))
                    .collect();

                actor_ref.edit_role_ability_helper(game, Bodyguard {
                    redirected_player_refs,
                    ..self
                });
                
            },
            OnMidnightPriority::Heal => {
                let Some(target_ref) = Visits::default_target(midnight_variables, actor_ref, Role::Bodyguard) else {return};
    
                if actor_ref == target_ref {
                    let self_shields_remaining = self.self_shields_remaining.saturating_sub(1);
                    actor_ref.edit_role_ability_helper(game, Bodyguard{
                        self_shields_remaining, 
                        ..self
                    });
                    
                    actor_ref.guard_player(game, midnight_variables, target_ref);
                }
            },
            OnMidnightPriority::Kill => {
                for redirected_player_ref in self.redirected_player_refs {
                    NightAttack::new()
                        .attackers([actor_ref])
                        .grave_killer(Role::Bodyguard)
                        .power(AttackPower::ArmorPiercing)
                        .attack(game, midnight_variables, redirected_player_ref);
                }
            }
            _ => {}
        }
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Bodyguard, 0))
            .single_player_selection_typical(actor_ref, self.self_shields_remaining > 0, true)
            .night_typical(actor_ref)
            .add_grayed_out_condition(game.day_number() <= 1)
            .build_map()
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        crate::game::role::common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Bodyguard, 0)
        )
    }
    fn on_phase_start(self, game: &mut Game, actor_ref: PlayerReference, _phase: PhaseType){
        actor_ref.edit_role_ability_helper(game, Bodyguard {
            self_shields_remaining: self.self_shields_remaining,
            redirected_player_refs: Vec::new(),
        });
    }
}
impl GetClientAbilityState<ClientRoleState> for Bodyguard {
    fn get_client_ability_state(self, _game: &Game, _actor_ref: PlayerReference) -> ClientRoleState {
        ClientRoleState {
            self_shields_remaining: self.self_shields_remaining
        }
    }
}