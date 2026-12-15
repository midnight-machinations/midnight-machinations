
use serde::Serialize;
use crate::game::components::attack::night_attack::NightAttack;
use crate::game::prelude::*;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bodyguard {
    self_shields_remaining: u8,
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
        }
    }
}


pub(super) const MAXIMUM_COUNT: Option<u8> = None;
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for Bodyguard {
    type ClientAbilityState = ClientRoleState;
    fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {       
        match priority {
            OnMidnightPriority::Heal => {
                let Some(target_ref) = Visits::default_target(midnight_variables, actor_ref, Role::Bodyguard) else {return};

                if actor_ref == target_ref {
                    let self_shields_remaining = self.self_shields_remaining.saturating_sub(1);
                    actor_ref.edit_role_ability_helper(game, Bodyguard{
                        self_shields_remaining,
                    });
                    actor_ref.guard_player(game, midnight_variables, target_ref);
                }
            },
            OnMidnightPriority::TransportAttacks => {
                let Some(target_ref) = Visits::default_target(midnight_variables, actor_ref, Role::Bodyguard) else {return};
                if actor_ref == target_ref {return}
                midnight_variables
                    .attacks_mut()
                    .iter_mut()
                    .filter(|attack|attack.defender() == target_ref)
                    .filter(|attack|!attack.indirect())
                    .for_each(|attack|{
                        (*attack.defender_mut()) = actor_ref
                    });
            },
            _ => {}
        }
    }
    fn on_night_attack_declare(self, game: &mut Game, actor_ref: PlayerReference, id: &AbilityID, event: &OnNightAttackDeclare, fold: &mut OnMidnightFold, _priority: ()) {
        let Some(target_ref) = Visits::default_target(fold, actor_ref, Role::Bodyguard) else {return};
        if event.attack.defender() != target_ref {return};
        if event.attack.defender() == actor_ref {return};
        if event.attack.indirect() {return};

        for attacker in event.attack.attackers().iter() {
            //if already doing this attack, dont do it again
            if fold.attacks().iter().any(|a| a.ability_tag() == Some(*id) && a.defender() == *attacker) {
                continue
            }

            NightAttack::new()
                .set_attackers([actor_ref])
                .set_grave_killer(Role::Bodyguard)
                .power(AttackPower::ArmorPiercing)
                .set_defender(*attacker)
                .set_indirect(true)
                .set_ability_tag(*id)
                .declare_attack(game, fold);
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
}
impl GetClientAbilityState<ClientRoleState> for Bodyguard {
    fn get_client_ability_state(self, _game: &Game, _actor_ref: PlayerReference) -> ClientRoleState {
        ClientRoleState {
            self_shields_remaining: self.self_shields_remaining
        }
    }
}