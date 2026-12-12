use serde::Serialize;
use crate::game::components::hide_votes_message::HideVotesMessage;
use crate::game::prelude::*;
use crate::game::Game;


#[derive(Clone, Debug, Serialize, Default)]
pub struct Blackmailer{
    previous: Option<PlayerReference>
}


pub(super) const MAXIMUM_COUNT: Option<u8> = Some(1);
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for Blackmailer {
    type ClientAbilityState = Blackmailer;
    fn on_midnight(mut self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::Deception {return}
        if let Some(visit) = Visits::default_visit(midnight_variables, actor_ref, Role::Blackmailer) {
            let target_ref = visit.target;
    
            Silenced::silence_night(game, midnight_variables, target_ref);
            self.previous = Some(target_ref);
        }else{
            self.previous = None;
        }
        actor_ref.edit_role_ability_helper(game, self);
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::combine([
            ControllerParametersMap::builder(game)
                .id(ControllerID::role(actor_ref, Role::Blackmailer, 0))
                .available_selection(AvailablePlayerListSelection {
                    available_players: PlayerReference::all_players(game)
                        .filter(|player|
                            !(!player.alive(game) || 
                            *player == actor_ref ||
                            InsiderGroupID::in_same_group(game, actor_ref, *player) ||
                            Some(*player) == self.previous)
                        )
                        .collect(),
                    can_choose_duplicates: false,
                    max_players: Some(1),
                    min_players: None
                })
                .night_typical(actor_ref)
                .build_map(),
            
            ControllerParametersMap::builder(game)
                .id(ControllerID::role(actor_ref, Role::Blackmailer, 1))
                .available_selection(AvailableBooleanSelection)
                .allow_players(vec![actor_ref])
                .build_map()
        ])
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        crate::game::role::common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Blackmailer, 0),
            false
        )
    }
    fn on_validated_ability_input_received(self, game: &mut Game, actor_ref: PlayerReference, _input_player: PlayerReference, ability_input: ControllerInput) {
        if ability_input.id() == ControllerID::role(actor_ref, Role::Blackmailer, 1) {
            HideVotesMessage::update_hidden_votes(game)
        }
    }
    fn default_revealed_groups(self) -> crate::vec_set::VecSet<crate::game::components::insider_group::InsiderGroupID> {
        vec![
            crate::game::components::insider_group::InsiderGroupID::Mafia
        ].into_iter().collect()
    }
}