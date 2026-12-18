
use crate::{
    game::{
        chat::{ChatMessage, ChatMessageVariant, ChatPlayerComponent},
        components::player_component::PlayerComponent, controllers::{ControllerID, IntegerSelection},
        modifiers::ModifierID, role::Role, verdict::Verdict, Game
    },
    packet::ToClientPacket,
    vec_map::VecMap,
};

use super::PlayerReference;

/// The longest reason, in characters, a player can give for crossing out a role.
const MAX_CROSSED_OUT_ROLE_REASON_LENGTH: usize = 100;


impl PlayerReference{
    pub fn name<'a>(&self, game: &'a Game) -> &'a String {
        &self.deref(game).name
    }
    pub fn set_name(&self, game: &mut Game, new_name: String) {
        self.deref_mut(game).name = new_name;

        game.send_packet_to_all(ToClientPacket::GamePlayers { 
            players: PlayerReference::all_players(game).map(|p| p.name(game)).cloned().collect()
        });
    }

    pub fn alive(&self, game: &Game) -> bool{
        self.deref(game).alive
    }
    pub fn set_alive(&self, game: &mut Game, alive: bool){
        self.deref_mut(game).alive = alive;

        let mut alive_players = vec![];
        for player in PlayerReference::all_players(game){
            alive_players.push(player.deref(game).alive);
        }
        game.send_packet_to_all(ToClientPacket::PlayerAlive { alive: alive_players });
        game.count_nomination_and_start_trial(
            game.modifier_settings().is_enabled(ModifierID::UnscheduledNominations)
        );
    }
    
    pub fn notes<'a>(&self, game: &'a Game) -> &'a Vec<String> {
        &self.deref(game).notes
    }
    pub fn set_notes(&self, game: &mut Game, notes: Vec<String>){
        self.deref_mut(game).notes = notes;
        self.send_packet(game, ToClientPacket::YourNotes { notes: self.deref(game).notes.clone() })
    }

    pub fn crossed_out_outlines<'a>(&self, game: &'a Game) -> &'a Vec<u8> {
        &self.deref(game).crossed_out_outlines
    }
    pub fn set_crossed_out_outlines(&self, game: &mut Game, crossed_out_outlines: Vec<u8>){
        self.deref_mut(game).crossed_out_outlines = crossed_out_outlines;
        self.send_packet(game, ToClientPacket::YourCrossedOutOutlines { crossed_out_outlines: self.deref(game).crossed_out_outlines.clone() });
    }
    
    pub fn crossed_out_roles<'a>(&self, game: &'a Game) -> &'a VecMap<Role, String> {
        &self.deref(game).crossed_out_roles
    }
    /// Crosses out `role` with `reason`, or restores it if `reason` is `None`.
    /// Roles that aren't enabled can't be crossed out.
    pub fn set_crossed_out_role(&self, game: &mut Game, role: Role, reason: Option<String>){
        match reason {
            Some(reason) if game.settings.role_enabled_in_any_setup(&role) => {
                let reason: String = reason.chars().take(MAX_CROSSED_OUT_ROLE_REASON_LENGTH).collect();
                self.deref_mut(game).crossed_out_roles.insert(role, reason);
            }
            Some(_) => {}
            None => {
                self.deref_mut(game).crossed_out_roles.remove(&role);
            }
        }
        self.send_crossed_out_roles(game);
    }
    pub fn restore_crossed_out_roles(&self, game: &mut Game){
        self.deref_mut(game).crossed_out_roles.clear();
        self.send_crossed_out_roles(game);
    }
    fn send_crossed_out_roles(&self, game: &Game){
        self.send_packet(game, ToClientPacket::YourCrossedOutRoles { crossed_out_roles: self.deref(game).crossed_out_roles.clone() });
    }

    pub fn calling_card<'a>(&self, game: &'a Game) -> &'a Option<String> {
        &self.deref(game).calling_card
    }
    pub fn set_calling_card(&self, game: &mut Game, calling_card: Option<String>){
        self.deref_mut(game).calling_card = calling_card;
        self.send_packet(game, ToClientPacket::YourCallingCard { calling_card: self.deref(game).calling_card.clone() })
    }

    pub fn add_private_chat_message(&self, game: &mut Game, message: ChatMessageVariant) {
        let message = ChatMessage::new_private(message);

        self.add_chat_message(game, message.clone());
    }
    pub fn add_private_chat_messages(&self, game: &mut Game, messages: Vec<ChatMessageVariant>){
        for message in messages {
            self.add_private_chat_message(game, message);
        }
    }
    pub fn add_chat_message(&self, game: &mut Game, message: ChatMessage) {
        PlayerComponent::<ChatPlayerComponent>::add_chat_message(game, *self, message);
    }
    pub fn chat_messages<'a>(&self, game: &'a Game) -> &'a Vec<ChatMessage> {
        PlayerComponent::<ChatPlayerComponent>::chat_messages(game, *self)
    }

    /* 
    Voting
    */
    pub fn verdict(&self, game: &Game) -> Verdict{
        match (ControllerID::Judge{player: *self}.get_integer_selection(game)) {
            Some(IntegerSelection(0)) => Verdict::Innocent,
            Some(IntegerSelection(1)) => Verdict::Guilty,
            _ => Verdict::Abstain
        }
    }
}



