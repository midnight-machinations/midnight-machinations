use rand::seq::SliceRandom;
use serde::Serialize;
use crate::game::{components::attack::night_attack::NightAttack, prelude::*, role::informant::Informant};
use super::common_role;


#[derive(Debug, Clone, Serialize, Default)]
pub struct Ojo;


pub(super) const MAXIMUM_COUNT: Option<u8> = None;
pub(super) const DEFENSE: DefensePower = DefensePower::Armored;

impl RoleStateTrait for Ojo {
    type ClientAbilityState = Ojo;
    fn on_midnight(self, game: &mut Game, _id: &AbilityID, actor_ref: PlayerReference, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority) {
        match priority {
            OnMidnightPriority::Deception => {
                QueuedAttacks::queue_role(midnight_variables, actor_ref, Role::Ojo,
                    if game.day_number() == 1 {
                        AttackEffect::Ability
                    } else {
                        AttackEffect::Attack(NightAttack::new()
                            .attackers([actor_ref])
                            .grave_killer(Role::Ojo)
                            .leave_calling_card())
                    }
                );
            },
            OnMidnightPriority::Investigative => {
                PlayerReference::all_players(game)
                    .for_each(|player_ref|{

                    let mut players: Vec<PlayerReference> = Visits::into_iter(midnight_variables)
                        .with_visitor(player_ref)
                        .with_investigatable()
                        .map_target()
                        .collect();
                    players.shuffle(&mut game.rng);

                    actor_ref.push_night_message(midnight_variables, 
                        ChatMessageVariant::WerewolfTrackingResult{
                            tracked_player: player_ref, 
                            players
                        }
                    );
                });
            }
            _ => ()
        }
    }
    fn controller_parameters_map(self, game: &Game, actor_ref: PlayerReference) -> super::ControllerParametersMap {
        ControllerParametersMap::builder(game)
            .id(ControllerID::role(actor_ref, Role::Ojo, 0))
            .single_player_selection_typical(actor_ref, false, false)
            .night_typical(actor_ref)
            .add_grayed_out_condition(game.day_number() <= 1)
            .build_map()  
    }
    fn create_visits_initialize_night(self, game: &Game, _id: &AbilityID, actor_ref: PlayerReference) -> Vec<Visit> {
        common_role::convert_controller_selection_to_visits(
            game,
            actor_ref,
            ControllerID::role(actor_ref, Role::Ojo, 0)
        )
    }
    fn on_ability_creation(self, game: &mut Game, actor_ref: PlayerReference, event: &OnAbilityCreation, _fold: &mut OnAbilityCreationFold, priority: OnAbilityCreationPriority) {
        if priority != OnAbilityCreationPriority::SideEffect || !event.id.is_players_role(actor_ref, Role::Ojo) {return}
        PlayerReference::all_players(game).for_each(|p|actor_ref.reveal_players_role(game, p));
    }
    fn on_conceal_role(self, game: &mut Game, actor_ref: PlayerReference, player: PlayerReference, concealed_player: PlayerReference){
        if player != actor_ref {return};

        actor_ref.reveal_players_role(game, concealed_player);
    }
    fn on_whisper(self, game: &mut Game, actor_ref: PlayerReference, event: &OnWhisper, fold: &mut WhisperFold, priority: WhisperPriority) {
        Informant::read_whispers(game, actor_ref, event, fold, priority);
    }
}