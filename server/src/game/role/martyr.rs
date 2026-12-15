use serde::Serialize;
use crate::game::{components::attack::night_attack::NightAttack, prelude::*};

#[derive(PartialEq, Eq, Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Martyr {
    pub state: MartyrState
}


#[derive(PartialEq, Eq, Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "type")]
pub enum MartyrState {
    Won,
    StillPlaying {
        bullets: u8
    },
    Ascension
}

impl Default for Martyr {
    fn default() -> Self {
        Self{
            state: MartyrState::StillPlaying { bullets: 3 }
        }
    }
}


pub(super) const MAXIMUM_COUNT: Option<u8> = Some(1);
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for Martyr {
    // More information is being sent than needed by the client.
    // This should be fixed later
    type ClientAbilityState = Martyr;
    fn new_state(game: &mut Game) -> Self {
        Self{
            state: MartyrState::StillPlaying { bullets: crate::game::role::common_role::standard_charges(game) }
        }
    }
    fn on_midnight(mut self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::DeclareAttacks {return}
        let MartyrState::StillPlaying { bullets } = self.state else {return};
        if bullets == 0 {return}
        if let Some(target_ref) = Visits::default_target(midnight_variables, actor_ref, Role::Martyr) {

            self.state = MartyrState::StillPlaying { bullets: bullets.saturating_sub(1) };

            if target_ref == actor_ref {
                NightAttack::new()
                    .set_attackers([actor_ref])
                    .set_grave_killer(GraveDeathCause::Suicide)
                    .leave_calling_card()
                    .set_defender(target_ref)
                    .declare_attack(game, midnight_variables)
            } else {
                NightAttack::new()
                    .set_attackers([actor_ref])
                    .set_grave_killer(Role::Martyr)
                    .leave_calling_card()
                    .set_defender(target_ref)
                    .declare_attack(game, midnight_variables);
            }
        };

        actor_ref.edit_role_ability_helper(game, self);
    }
    fn on_night_attack_resolve(mut self, game: &mut Game, actor_ref: PlayerReference, _id: &AbilityID, event: &OnNightAttackResolve, _fold: &mut (), _priority: ()) {
        if event.attack.attackers().contains(&actor_ref) && event.attack.defender() == actor_ref && event.pierced {
            self.state = MartyrState::Won;
        }
        actor_ref.edit_role_ability_helper(game, self);
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> super::ControllerParametersMap {
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Martyr, 0))
            .available_selection(AvailableBooleanSelection)
            .night_typical(actor_ref)
            .add_grayed_out_condition(
                game.day_number() <= 1 || match self.state {
                    MartyrState::StillPlaying { bullets } => bullets == 0,
                    _ => true
                }
            )
            .build_map()
    }
    fn create_visits_initialize_night(self, game: &Game, id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        let Some(BooleanSelection(true)) = ControllerID::role(actor_ref, Role::Martyr, 0).get_boolean_selection(game) else {return Vec::new()};
        vec![Visit {
            visitor: actor_ref,
            target: actor_ref,
            tag: VisitTag::Ability{ability: *id, id: 0},
            wardblock_immune: false,
            transport_immune: false,
            investigate_immune: false,
            indirect: false
        }]
    }
    fn on_phase_start(self,  game: &mut Game, actor_ref: PlayerReference, phase: PhaseType) {
        if phase == PhaseType::Obituary && matches!(self.state, MartyrState::StillPlaying {..}) {
            game.add_message_to_chat_group(ChatGroup::All, ChatMessageVariant::MartyrFailed);
        }

        if phase == PhaseType::Obituary && actor_ref.alive(game) && matches!(self.state, MartyrState::StillPlaying { bullets: 0 }) {
            actor_ref.die_and_add_grave(game, Grave::from_player_suicide(game, actor_ref));
        }
    }
    fn on_ability_creation(self, game: &mut Game, actor_ref: PlayerReference, event: &OnAbilityCreation, _fold: &mut OnAbilityCreationFold, priority: OnAbilityCreationPriority) {
        if priority != OnAbilityCreationPriority::SideEffect || !event.id.is_players_role(actor_ref, Role::Martyr) {return}
        game.add_message_to_chat_group(ChatGroup::All, ChatMessageVariant::MartyrRevealed { martyr: actor_ref });
        for player in PlayerReference::all_players(game){
            player.reveal_players_role(game, actor_ref);
        }
        
    }
    fn on_any_death(self, game: &mut Game, actor_ref: PlayerReference, dead_player_ref: PlayerReference) {
        let left_town = GraveReference::all_graves(game).any(|grave| 
            grave.deref(game).player == dead_player_ref &&
            if let GraveInformation::Normal { death_causes, .. } = &grave.deref(game).information {
                death_causes.contains(&GraveDeathCause::Ascension)
            } else {false}
        );

        if dead_player_ref == actor_ref && !left_town {
            game.add_message_to_chat_group(ChatGroup::All, ChatMessageVariant::MartyrWon);
            
            for player in PlayerReference::all_players(game) {
                if player == actor_ref {continue}
                if !player.alive(game) {continue}
                if player.normal_defense(game).can_block(AttackPower::ProtectionPiercing) {continue}
                player.die_and_add_grave(game, Grave::from_player_suicide(game, player));
            }
    
            actor_ref.edit_role_ability_helper(game, RoleState::Martyr(Martyr {
                state: MartyrState::Won
            }));
        }
    }
}

impl Martyr{
    pub fn won(&self)->bool{
        self.state == MartyrState::Won
    }
}
