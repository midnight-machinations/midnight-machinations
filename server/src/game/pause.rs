//! Host pausing. A pause is not a phase: it freezes the phase timer and makes the
//! server ignore controller inputs, apart from the ones used to talk and write.
//!
//! Players are muted (text chat, whispers and voice) while paused, unless the host
//! has turned on "allow everyone to speak during pause".

use crate::{
    game::{chat::{ChatGroup, ChatMessageVariant}, controllers::{ControllerID, Controllers}, Game},
    packet::ToClientPacket
};

impl Game {
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn pause_allows_speech(&self) -> bool {
        self.pause_allows_speech
    }

    /// Whether players can't talk (text or voice) due to the game being paused.
    pub fn speech_muted_due_to_pause(&self) -> bool {
        self.paused && !self.pause_allows_speech
    }

    /// Pauses or resumes the game. Does nothing if the game is over or already in that state.
    pub fn set_paused(&mut self, paused: bool) {
        if self.paused == paused || (paused && !self.ticking) {
            return;
        }
        self.paused = paused;

        self.add_message_to_chat_group(ChatGroup::All, if paused {
            ChatMessageVariant::GamePaused
        } else {
            ChatMessageVariant::GameResumed
        });
        self.send_game_paused_packet_to_all_and_update_controllers();
        // Resync clients' local timers with the frozen (or resumed) server timer.
        self.send_packet_to_all(self.phase_time_left_packet());
    }

    /// Sets whether everyone may talk while the game is paused. Can be set before pausing.
    pub fn set_pause_allows_speech(&mut self, allowed: bool) {
        if self.pause_allows_speech == allowed {
            return;
        }
        self.pause_allows_speech = allowed;
        self.send_game_paused_packet_to_all_and_update_controllers();
    }

    /// Clears the pause when the game ends, without announcing a resume in chat.
    pub(super) fn unpause_silently(&mut self) {
        if self.paused {
            self.paused = false;
            self.send_game_paused_packet_to_all_and_update_controllers();
        }
    }

    /// Sends the `GamePaused` packet (pause and speech states) to every client, and
    /// updates controllers so that chat sending grays out or comes back with the pause mute.
    /// Doesn't send a chat message.
    fn send_game_paused_packet_to_all_and_update_controllers(&mut self) {
        self.send_packet_to_all(self.game_paused_packet());
        Controllers::update_controllers_from_parameters(self);
    }

    pub fn game_paused_packet(&self) -> ToClientPacket {
        ToClientPacket::GamePaused { paused: self.paused, allow_speech: self.pause_allows_speech }
    }
}

impl ControllerID {
    /// Whether a player can use this controller right now, given the pause state.
    /// While paused, game actions are rejected. Writing (alibi, confessional, chat drafts)
    /// is always allowed; sending chat or whispers only if the host allows speech.
    pub fn allowed_while_paused(&self, game: &Game) -> bool {
        match self {
            ControllerID::Chat { .. } |
            ControllerID::ChatIsBlock { .. } |
            ControllerID::ChatGroup { .. } |
            ControllerID::Whisper { .. } |
            ControllerID::WhisperToPlayer { .. } |
            ControllerID::Alibi { .. } |
            ControllerID::Confessional { .. } |
            ControllerID::SubmitConfessional { .. } => true,
            ControllerID::SendChat { .. } |
            ControllerID::SendWhisper { .. } => !game.speech_muted_due_to_pause(),
            _ => false,
        }
    }
}
