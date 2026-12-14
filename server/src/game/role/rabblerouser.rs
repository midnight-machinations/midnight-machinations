use serde::Serialize;

use crate::game::{
    components::pitchfork_item::PitchforkItemComponent, event::{on_ability_creation::{OnAbilityCreation, OnAbilityCreationFold, OnAbilityCreationPriority}, on_ability_deletion::{OnAbilityDeletion, OnAbilityDeletionPriority}}, player::PlayerReference, role::Role, Game
};

#[derive(Clone, Debug, Serialize, Default)]
pub struct Rabblerouser;

#[partial_enum::variant]
impl Rabblerouser {
    pub fn on_ability_creation(self, game: &mut Game, actor_ref: PlayerReference, event: &OnAbilityCreation, _fold: &mut OnAbilityCreationFold, priority: OnAbilityCreationPriority) {
        if priority != OnAbilityCreationPriority::SideEffect || !event.id.is_players_role(actor_ref, Role::Rabblerouser) {return}
        PitchforkItemComponent::give_pitchfork(game, actor_ref);
    }
    pub fn on_ability_deletion(self, game: &mut Game, actor_ref: PlayerReference, event: &OnAbilityDeletion, _fold: &mut (), priority: OnAbilityDeletionPriority) {
        if !event.id.is_players_role(actor_ref, Role::Rabblerouser) || priority != OnAbilityDeletionPriority::BeforeSideEffect {return;}
        PitchforkItemComponent::remove_pitchfork(game, actor_ref);
    }
}

