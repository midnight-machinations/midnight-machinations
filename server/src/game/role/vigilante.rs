use serde::Serialize;
use crate::game::{components::attack::night_attack::NightAttack, prelude::*};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Vigilante {
    state: VigilanteState
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "type")]
pub enum VigilanteState{
    Loaded{bullets: u8},
    KilledTownie,
}

impl Default for Vigilante {
    fn default() -> Self {
        Self { state: VigilanteState::Loaded { bullets: 0 } }
    }
}


pub(super) const MAXIMUM_COUNT: Option<u8> = None;
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for Vigilante {
    type ClientAbilityState = Vigilante;
    fn new_state(game: &mut Game) -> Self {
        Self { state: VigilanteState::Loaded { bullets: crate::game::role::common_role::standard_charges(game) } }
    }
    fn on_midnight(mut self, game: &mut Game, id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::DeclareAttacks {return}
        if game.day_number() <= 1 {return}

        if 
            let VigilanteState::Loaded { bullets } = self.state &&
            bullets > 0 &&
            let Some(target_ref) = Visits::default_target(midnight_variables, actor_ref, Role::Vigilante)
        {
            NightAttack::new()
                .set_attackers([actor_ref])
                .set_grave_killer(Role::Vigilante)
                .set_defender(target_ref)
                .set_ability_tag(*id)
                .declare_attack(game, midnight_variables);
            self.state = VigilanteState::Loaded { bullets: bullets.saturating_sub(1) };
        }
        
        actor_ref.edit_role_ability_helper(game, self);
    }
    fn on_night_attack_resolve(mut self, game: &mut Game, actor_ref: PlayerReference, id: &AbilityID, event: &OnNightAttackResolve, _fold: &mut (), _priority: ()) {
        if
            event.attack.ability_tag() == Some(*id) &&
            event.pierced &&
            event.attack.defender().win_condition(game).is_loyalist_for(GameConclusion::Town)
        {
            self.state = VigilanteState::KilledTownie;
        }
        actor_ref.edit_role_ability_helper(game, self);
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        let can_shoot = if let VigilanteState::Loaded { bullets } = &self.state {
            *bullets >=1 && game.day_number() > 1
        } else {
            false
        };
        
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Vigilante, 0))
            .single_player_selection_typical(actor_ref, false, true)
            .night_typical(actor_ref)
            .add_grayed_out_condition(!can_shoot)
            .build_map()
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        crate::game::role::common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Vigilante, 0)
        )
    }
}