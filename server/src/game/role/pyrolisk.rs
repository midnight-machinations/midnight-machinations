use serde::Serialize;
use crate::{game::{components::attack::night_attack::NightAttack, prelude::*}, vec_set::VecSet};


#[derive(Debug, Clone, Default)]
pub struct Pyrolisk{
    pub tagged_for_obscure: VecSet<PlayerReference>
}

#[derive(Debug, Clone, Serialize)]
pub struct ClientRoleState;


pub(super) const MAXIMUM_COUNT: Option<u8> = None;
pub(super) const DEFENSE: DefensePower = DefensePower::Armored;

impl RoleStateTrait for Pyrolisk {
    type ClientAbilityState = ClientRoleState;
    fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if game.day_number() <= 1 {return;}
        if priority != OnMidnightPriority::DeclareAttacks {return}

        let mut pierced_at_least_once = false;

        for other_player_ref in actor_ref.all_direct_night_visitors_cloned(midnight_variables).filter(|other_player_ref|
                other_player_ref.alive(game) &&
                *other_player_ref != actor_ref
            ).collect::<Vec<PlayerReference>>()
        {
            NightAttack::new()
                .set_attackers([actor_ref])
                .set_grave_killer(Role::Pyrolisk)
                .power(AttackPower::ArmorPiercing)
                .leave_calling_card()
                .set_indirect(true)
                .set_defender(other_player_ref)
                .declare_attack(game, midnight_variables);


            if AttackPower::ArmorPiercing.can_pierce(other_player_ref.night_defense(game, midnight_variables)) {
                pierced_at_least_once = true;
            }
        }

        if
            !pierced_at_least_once &&
            let Some(target_ref) = Visits::default_target(midnight_variables, actor_ref, Role::Pyrolisk)
        {
            NightAttack::new()
                .set_attackers([actor_ref])
                .set_grave_killer(Role::Pyrolisk)
                .power(AttackPower::ArmorPiercing)
                .leave_calling_card()
                .set_defender(target_ref)
                .declare_attack(game, midnight_variables);
        }
    }
    
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Pyrolisk, 0))
            .single_player_selection_typical(actor_ref, false, true)
            .night_typical(actor_ref)
            .add_grayed_out_condition(game.day_number() <= 1)
            .build_map()
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        crate::game::role::common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Pyrolisk, 0)
        )
    }
    fn on_night_attack_resolve(mut self, game: &mut Game, actor_ref: PlayerReference, _id: &AbilityID, event: &OnNightAttackResolve, _fold: &mut (), _priority: ()) {
        if event.attack.attackers().contains(&actor_ref) && event.pierced {
            self.tagged_for_obscure.insert(event.attack.defender());
        }
        actor_ref.edit_role_ability_helper(game, self);
    }
    fn on_grave_added(self, game: &mut Game, actor_ref: PlayerReference, grave_ref: GraveReference){
        if !actor_ref.alive(game) && grave_ref.deref(game).player != actor_ref {return}
        if !self.tagged_for_obscure.contains(&grave_ref.deref(game).player) && grave_ref.deref(game).player != actor_ref {return}
         
        actor_ref.add_private_chat_message(game, ChatMessageVariant::PlayerRoleAndAlibi{
            player: grave_ref.deref(game).player,
            role: grave_ref.deref(game).player.role(game),
            will: grave_ref.deref(game).player.alibi(game).to_string(),
        });

        grave_ref.deref_mut(game).information = GraveInformation::Obscured;
    }
    fn on_phase_start(self, game: &mut Game, actor_ref: PlayerReference, _phase: crate::game::phase::PhaseType) {
        actor_ref.edit_role_ability_helper(game, Pyrolisk{tagged_for_obscure: VecSet::new()});
    }
}
impl GetClientAbilityState<ClientRoleState> for Pyrolisk {
    fn get_client_ability_state(self, _game: &Game, _actor_ref: PlayerReference) -> ClientRoleState {
        ClientRoleState
    }
}