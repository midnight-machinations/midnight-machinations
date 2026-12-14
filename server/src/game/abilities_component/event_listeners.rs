use crate::game::{
    Game, abilities_component::{Abilities, ability::Ability, ability_id::AbilityID, ability_trait::AbilityTrait}, chat::PlayerChatGroupMap, controllers::ControllerParametersMap, event::{
        AsInvokable as _, before_phase_end::BeforePhaseEnd, on_ability_creation::{OnAbilityCreation, OnAbilityCreationFold, OnAbilityCreationPriority}, on_ability_deletion::{OnAbilityDeletion, OnAbilityDeletionPriority}, on_ability_edit::OnAbilityEdit, on_add_insider::OnAddInsider, on_any_death::OnAnyDeath, on_conceal_role::OnConcealRole, on_controller_selection_changed::OnControllerSelectionChanged, on_grave_added::OnGraveAdded, on_midnight::{OnMidnight, OnMidnightFold, OnMidnightPriority}, on_night_attack_resolve::OnNightAttackResolve, on_phase_start::OnPhaseStart, on_player_possessed::OnPlayerPossessed, on_player_roleblocked::OnPlayerRoleblocked, on_remove_insider::OnRemoveInsider, on_role_switch::OnRoleSwitch, on_validated_ability_input_received::OnValidatedControllerInputReceived, on_visit_wardblocked::OnVisitWardblocked, on_whisper::{OnWhisper, WhisperFold, WhisperPriority},
    },
    event::prelude::*,
};

impl Abilities{
    // Each event loop skips abilities that an earlier listener deleted,
    // such as the role an intern drops at the start of obituary.
    pub fn on_midnight(game: &mut Game, _event: &OnMidnight, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority){
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_midnight(game, _event, midnight_variables, priority)
        }
    }
    pub fn on_whisper(game: &mut Game, event: &OnWhisper, fold: &mut WhisperFold, priority: WhisperPriority) {
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_whisper(game, event, fold, priority)
        }
    }
    pub fn on_grave_added(game: &mut Game, event: &OnGraveAdded, fold: &mut (), priority: ()){
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_grave_added(game, event, fold, priority)
        }
    }
    pub fn on_validated_ability_input_received(game: &mut Game, event: &OnValidatedControllerInputReceived, fold: &mut (), priority: ()) {
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_validated_ability_input_received(game, event, fold, priority)
        }
    }
    pub fn on_controller_selection_changed(game: &mut Game, event: &OnControllerSelectionChanged, fold: &mut (), priority: ()) {
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_controller_selection_changed(game, event, fold, priority)
        }
    }
    pub fn on_phase_start(game: &mut Game, event: &OnPhaseStart, _fold: &mut (), _priority: ()){
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_phase_start(game, event, _fold, _priority);
        }
    }
    pub fn before_phase_end(game: &mut Game, event: &BeforePhaseEnd, _fold: &mut (), _priority: ()){
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.before_phase_end(game, event, _fold, _priority);
        }
    }
    pub fn on_conceal_role(game: &mut Game, event: &OnConcealRole, fold: &mut (), priority: ()) {
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_conceal_role(game, event, fold, priority);
        }
    }
    pub fn on_add_insider(game: &mut Game, event: &OnAddInsider, fold: &mut (), priority: ()) {
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_add_insider(game, event, fold, priority);
        }
    }
    pub fn on_remove_insider(game: &mut Game, event: &OnRemoveInsider, fold: &mut (), priority: ()) {
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_remove_insider(game, event, fold, priority);
        }
    }
    pub fn on_any_death(game: &mut Game, event: &OnAnyDeath, fold: &mut (), priority: ()) {
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_any_death(game, event, fold, priority);
        }
    }
    pub fn on_night_attack_resolve(game: &mut Game, event: &OnNightAttackResolve, fold: &mut (), priority: ()) {
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_night_attack_resolve(game, event, fold, priority);
        }
    }
    pub fn on_night_attack_declare(game: &mut Game, event: &OnNightAttackDeclare, fold: &mut OnMidnightFold, priority: ()) {
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_night_attack_declare(game, event, fold, priority);
        }
    }
    pub fn on_ability_creation(game: &mut Game, event: &OnAbilityCreation, fold: &mut OnAbilityCreationFold, priority: OnAbilityCreationPriority) {
        match priority {
            OnAbilityCreationPriority::Edit => {
                game.abilities.abilities.insert(event.id, fold.ability.clone());
            },
            OnAbilityCreationPriority::SetAbility => {
                game.abilities.abilities.insert(event.id, fold.ability.clone());
                OnAbilityEdit::new(event.id, Some(fold.ability.clone())).as_invokable().invoke(game);
            },
            _ => {}
        }

        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_ability_creation(game, event, fold, priority);
        }
    }
    pub fn on_ability_deletion(game: &mut Game, event: &OnAbilityDeletion, fold: &mut (), priority: OnAbilityDeletionPriority) {
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_ability_deletion(game, event, fold, priority);
        }

        if priority == OnAbilityDeletionPriority::DeleteAbility {
            game.abilities.abilities.remove(&event.id);
            OnAbilityEdit::new(event.id, None).as_invokable().invoke(game);
        }   
    }
    pub fn on_role_switch(game: &mut Game, event: &OnRoleSwitch, fold: &mut (), priority: ()){
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_role_switch(game, event, fold, priority);
        }
    }

    pub fn on_player_possessed(game: &mut Game, event: &OnPlayerPossessed, fold: &mut OnMidnightFold, priority: ()){
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_player_possessed(game, event, fold, priority);
        }
    }

    
    pub fn on_player_roleblocked(game: &mut Game, event: &OnPlayerRoleblocked, fold: &mut OnMidnightFold, priority: ()) {
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_player_roleblocked(game, event, fold, priority)
        }
    }
    pub fn on_visit_wardblocked(game: &mut Game, event: &OnVisitWardblocked, fold: &mut OnMidnightFold, priority: ()) {
        for id in Self::ids(game) {
            if id.get_ability(game).is_none() {continue}
            id.on_visit_wardblocked(game, event, fold, priority)
        }
    }


    pub fn controller_parameters_map(game: &Game) -> ControllerParametersMap {
        ControllerParametersMap::combine(
            game.abilities.abilities
                .clone()
                .into_iter()
                .map(|a|a.0.controller_parameters_map(game))
        )
    }
    pub fn send_player_chat_group_map(game: &Game) -> PlayerChatGroupMap {
        PlayerChatGroupMap::combine(
            game.abilities.abilities
                .clone()
                .into_iter()
                .map(|a|a.0.send_player_chat_group_map(game))
        )
    }
    pub fn receive_player_chat_group_map(game: &Game) -> PlayerChatGroupMap {
        PlayerChatGroupMap::combine(
            game.abilities.abilities
                .clone()
                .into_iter()
                .map(|a|a.0.receive_player_chat_group_map(game))
        )
    }
}
impl AbilityID{
    fn on_midnight(&self, game: &mut Game, _event: &OnMidnight, midnight_variables: &mut OnMidnightFold, priority: OnMidnightPriority){
        self.get_dyn_cloned_ability_expect(game).on_midnight(game, self, _event, midnight_variables, priority);
    }
    fn on_whisper(&self, game: &mut Game, event: &OnWhisper, fold: &mut WhisperFold, priority: WhisperPriority){
        self.get_dyn_cloned_ability_expect(game).on_whisper(game, self, event, fold, priority);
    }
    fn on_grave_added(&self, game: &mut Game, event: &OnGraveAdded, fold: &mut (), priority: ()){
        self.get_dyn_cloned_ability_expect(game).on_grave_added(game, self, event, fold, priority);
    }
    fn on_validated_ability_input_received(&self, game: &mut Game, event: &OnValidatedControllerInputReceived, fold: &mut (), priority: ()) {
        self.get_dyn_cloned_ability_expect(game).on_validated_ability_input_received(game, self, event, fold, priority);
    }
    fn on_controller_selection_changed(&self, game: &mut Game, event: &OnControllerSelectionChanged, fold: &mut (), priority: ()){
        self.get_dyn_cloned_ability_expect(game).on_controller_selection_changed(game, self, event, fold, priority);
    }
    fn on_phase_start(&self, game: &mut Game, event: &OnPhaseStart, fold: &mut (), priority: ()) {
        self.get_dyn_cloned_ability_expect(game).on_phase_start(game, self, event, fold, priority);
    }
    fn before_phase_end(&self, game: &mut Game, event: &BeforePhaseEnd, fold: &mut (), priority: ()) {
        self.get_dyn_cloned_ability_expect(game).before_phase_end(game, self, event, fold, priority);
    }
    fn on_conceal_role(&self, game: &mut Game, event: &OnConcealRole, fold: &mut (), priority: ()) {
        self.get_dyn_cloned_ability_expect(game).on_conceal_role(game, self, event, fold, priority);
    }
    fn on_add_insider(&self, game: &mut Game, event: &OnAddInsider, fold: &mut (), priority: ()) {
        self.get_dyn_cloned_ability_expect(game).on_add_insider(game, self, event, fold, priority);
    }
    fn on_remove_insider(&self, game: &mut Game, event: &OnRemoveInsider, fold: &mut (), priority: ()) {
        self.get_dyn_cloned_ability_expect(game).on_remove_insider(game, self, event, fold, priority);
    }
    fn on_any_death(&self, game: &mut Game, event: &OnAnyDeath, fold: &mut (), priority: ()) {
        self.get_dyn_cloned_ability_expect(game).on_any_death(game, self, event, fold, priority);
    }
    fn on_night_attack_resolve(&self, game: &mut Game, event: &OnNightAttackResolve, fold: &mut (), priority: ()) {
        self.get_dyn_cloned_ability_expect(game).on_night_attack_resolve(game, self, event, fold, priority);
    }
    fn on_night_attack_declare(&self, game: &mut Game, event: &OnNightAttackDeclare, fold: &mut OnMidnightFold, priority: ()) {
        self.get_dyn_cloned_ability_expect(game).on_night_attack_declare(game, self, event, fold, priority);
    }
    fn on_ability_creation(&self, game: &mut Game, event: &OnAbilityCreation, fold: &mut OnAbilityCreationFold, priority: OnAbilityCreationPriority) {
        self.get_dyn_cloned_ability_expect(game).on_ability_creation(game, self, event, fold, priority);
    }
    fn on_ability_deletion(&self, game: &mut Game, event: &OnAbilityDeletion, fold: &mut (), priority: OnAbilityDeletionPriority) {
        self.get_dyn_cloned_ability_expect(game).on_ability_deletion(game, self, event, fold, priority);
    }
    fn on_role_switch(&self, game: &mut Game, event: &OnRoleSwitch, fold: &mut (), priority: ()){
        self.get_dyn_cloned_ability_expect(game).on_role_switch(game, self, event, fold, priority);
    }

    fn on_player_possessed(&self, game: &mut Game, event: &OnPlayerPossessed, fold: &mut OnMidnightFold, priority: ()){
        self.get_dyn_cloned_ability_expect(game).on_player_possessed(game, self, event, fold, priority);
    }
    pub fn on_player_roleblocked(&self, game: &mut Game, event: &OnPlayerRoleblocked, fold: &mut OnMidnightFold, priority: ()) {
        self.get_dyn_cloned_ability_expect(game).on_player_roleblocked(game, self, event, fold, priority);
    }
    pub fn on_visit_wardblocked(&self, game: &mut Game, event: &OnVisitWardblocked, fold: &mut OnMidnightFold, priority: ()) {
        self.get_dyn_cloned_ability_expect(game).on_visit_wardblocked(game, self, event, fold, priority);
    }

    fn controller_parameters_map(&self, game: &Game) -> ControllerParametersMap {
        self.get_dyn_cloned_ability_expect(game).controller_parameters_map(game, self)
    }
    fn send_player_chat_group_map(&self, game: &Game) -> PlayerChatGroupMap {
        self.get_dyn_cloned_ability_expect(game).send_player_chat_group_map(game, self)
    }
    fn receive_player_chat_group_map(&self, game: &Game) -> PlayerChatGroupMap {
        self.get_dyn_cloned_ability_expect(game).receive_player_chat_group_map(game, self)
    }

    
    fn get_dyn_cloned_ability_expect(&self, game: &Game)->Box<dyn AbilityTrait>{
        match self.get_ability(game).expect("Event called on abilityId not in event map should be impossible").clone() {
            Ability::Role(role_ability) => Box::new(role_ability),
            Ability::Pitchfork(pitchfork_ability) => Box::new(pitchfork_ability),
            Ability::SyndicateGun(syndicate_gun) => Box::new(syndicate_gun),
            Ability::Blowpipe(blowpipe) => Box::new(blowpipe),
            Ability::PawnConvert(pawn_convert) => Box::new(pawn_convert),
        }
    }
}