use serde::Serialize;
use crate::game::{components::hide_votes_message::HideVotesMessage, prelude::*, role::informant::Informant};


#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Cerenovous{
    pub currently_brained: Option<PlayerReference>,
    previous: Option<PlayerReference>,
    charges: u8
}


pub(super) const MAXIMUM_COUNT: Option<u8> = Some(1);
pub(super) const DEFENSE: DefensePower = DefensePower::None;

impl RoleStateTrait for Cerenovous {
    type ClientAbilityState = Cerenovous;
    fn new_state(_game: &mut Game) -> Self {
        Self{
            // charges: crate::game::role::common_role::standard_charges(game),
            charges: 1,
            ..Self::default()
        }
    }
    fn on_midnight(mut self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        if priority != OnMidnightPriority::Deception {return}

        if let Some(target_ref) = Visits::default_target(midnight_variables, actor_ref, Role::Cerenovous) {
            if self.charges != 0 {
                target_ref.push_night_message(midnight_variables, ChatMessageVariant::Brained);
                self.currently_brained = Some(target_ref);
                self.previous = Some(target_ref);
                self.charges = self.charges.saturating_sub(1);
            }else{
                self.previous = None;
            }
        }else{
            self.previous = None;
        }
        actor_ref.edit_role_ability_helper(game, self);
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> ControllerParametersMap {
        ControllerParametersMap::combine([
            ControllerParametersMap::builder(game)
                .id(ControllerID::role(actor_ref, Role::Cerenovous, 0))
                .available_selection(AvailablePlayerListSelection {
                    available_players: PlayerReference::all_players(game)
                        .filter(|player|
                            player.alive(game) && 
                            *player != actor_ref &&
                            // !InsiderGroupID::in_same_group(game, actor_ref, *player) &&
                            Some(*player) != self.previous
                        )
                        .collect(),
                    can_choose_duplicates: false,
                    max_players: Some(1),
                    min_players: None
                })
                .night_typical(actor_ref)
                .add_grayed_out_condition(self.charges == 0)
                .build_map(),
            
            ControllerParametersMap::builder(game)
                .id(ControllerID::role(actor_ref, Role::Cerenovous, 1))
                .available_selection(AvailableBooleanSelection)
                .allow_players(vec![actor_ref])
                .build_map()
        ])
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        crate::game::role::common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Cerenovous, 0),
            false
        )
    }
     fn default_revealed_groups(self) -> crate::vec_set::VecSet<crate::game::components::insider_group::InsiderGroupID> {
        vec![
            crate::game::components::insider_group::InsiderGroupID::Mafia
        ].into_iter().collect()
    }
    fn on_phase_start(mut self, game: &mut Game, actor_ref: PlayerReference, phase: crate::game::phase::PhaseType) {
        if matches!(phase, PhaseType::Night) {
            self.currently_brained = None;
            actor_ref.edit_role_ability_helper(game, self);
        }
    }
    fn on_validated_ability_input_received(self, game: &mut Game, actor_ref: PlayerReference, _input_player: PlayerReference, ability_input: ControllerInput) {
        if ability_input.id() == ControllerID::role(actor_ref, Role::Cerenovous, 1) {
            HideVotesMessage::update_hidden_votes(game)
        }
    }
    fn on_whisper(self, game: &mut Game, actor_ref: PlayerReference, event: &OnWhisper, fold: &mut WhisperFold, priority: WhisperPriority) {
        Informant::read_whispers(game, actor_ref, event, fold, priority);
    }
}
