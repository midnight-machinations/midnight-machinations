use serde::{Deserialize, Serialize};

use crate::{
    game::{
        chat::{ChatGroup, ChatMessageVariant},
        components::player_component::PlayerComponent,
        event::on_phase_start::OnPhaseStart, phase::PhaseType,
        player::PlayerReference, Game
    },
    packet::ToClientPacket
};

pub type FastForwardComponent = PlayerComponent<FastForwardSetting>;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "type")]
#[serde(rename_all = "camelCase")]
pub enum FastForwardSetting{
    None,
    Skip,
    Phase{phase: PhaseType, day: u8}
}

impl FastForwardComponent {
    /// # Safety
    /// player_count <= the games real player count
    pub unsafe fn new(num_players: u8) -> Self {
        unsafe {
            PlayerComponent::<FastForwardSetting>::new_component_box(
                num_players,
                |_player| FastForwardSetting::None
            )
        }
    }
    pub fn on_phase_start(game: &mut Game, _event: &OnPhaseStart, _fold: &mut (), _priority: ()){
        Self::reset_reached_votes(game);
        Self::reset_votes_if_skip_target_disputed(game);
        Self::attempt_skip(game);
    }

    /// After a skip, players who agreed to skip may have voted for different phases.
    /// If anyone has stopped voting to skip, clear every vote, so the votes for later
    /// phases can't skip the next phase as soon as the last player agrees.
    fn reset_votes_if_skip_target_disputed(game: &mut Game){
        let Some(skipped_from) = game.fast_forward_skipped_from else { return };
        // A skip made during this phase start (like SkipToDay2's) ends this phase, not the last one.
        if skipped_from == (game.current_phase().phase(), game.day_number()) { return; }
        game.fast_forward_skipped_from = None;
        if Self::all_players_want_skip(game) { return; }
        for player in PlayerReference::all_players(game){
            player.reset_fast_forward_vote(game);
        }
    }

    fn attempt_skip(game: &mut Game){
        if game.game_is_over() {
            Self::set_host_setting(game, FastForwardSetting::None);
            return;
        }
        // This phase is already ending; another skip would only post the message again.
        if game.fast_forward_skipped_from == Some((game.current_phase().phase(), game.day_number())) { return; }
        let host_wants_skip = match game.host_fast_forward {
            FastForwardSetting::Skip => true,
            FastForwardSetting::Phase { phase, day } =>
                Self::can_skip(game.current_phase().phase(), game.day_number(), phase, day),
            FastForwardSetting::None => false,
        };
        if host_wants_skip || Self::all_players_want_skip(game) {
            Self::skip(game)
        }
    }

    fn set_host_setting(game: &mut Game, setting: FastForwardSetting) {
        if game.host_fast_forward != setting {
            game.host_fast_forward = setting;
            game.resend_host_data_to_all_hosts();
        }
    }

    pub fn host_skip(game: &mut Game, setting: FastForwardSetting) {
        if game.game_is_over() { return; }
        if let FastForwardSetting::Phase { phase, day } = setting {
            // Match the regular skip destinations; trial phases may never occur.
            if !matches!(phase, PhaseType::Discussion | PhaseType::Nomination | PhaseType::Night)
                || day == u8::MAX
                || (day == 1 && phase != PhaseType::Night)
                || !Self::can_skip(game.current_phase().phase(), game.day_number(), phase, day) {
                return;
            }
        }
        let skip = setting != FastForwardSetting::None;
        Self::set_host_setting(game, setting);
        if skip { Self::attempt_skip(game); }
    }
    pub fn skip(game: &mut Game){
        game.add_message_to_chat_group(ChatGroup::All, ChatMessageVariant::PhaseFastForwarded);
        game.phase_machine.time_remaining = Some(std::time::Duration::from_secs(0));
        game.fast_forward_skipped_from = Some((game.current_phase().phase(), game.day_number()));
        Self::reset_reached_votes(game);
    }

    /// Clears the host setting and every player vote whose target the game has reached.
    fn reset_reached_votes(game: &mut Game){
        Self::reset_reached_host_setting(game);
        for player in PlayerReference::all_players(game){
            if Self::is_reached(game, &player.fast_forward_vote(game)) {
                player.reset_fast_forward_vote(game);
            }
        }
    }

    fn reset_reached_host_setting(game: &mut Game){
        if Self::is_reached(game, &game.host_fast_forward) {
            Self::set_host_setting(game, FastForwardSetting::None);
        }
    }

    /// Whether the setting is used up once the game moves past the current phase.
    fn is_reached(game: &Game, setting: &FastForwardSetting)->bool{
        match setting {
            FastForwardSetting::Skip => true,
            FastForwardSetting::Phase { phase, day } =>
                !Self::can_skip(game.current_phase().phase(), game.day_number(), *phase, *day),
            FastForwardSetting::None => false,
        }
    }

    fn can_skip(current_phase: PhaseType, current_day: u8, to_phase: PhaseType, to_day: u8)->bool{
        current_day < to_day || (current_day == to_day && current_phase < to_phase)
    }

    fn all_players_want_skip(game: &Game)->bool{
        PlayerReference::all_players(game)
            .filter(|p|p.alive(game)&&(p.could_reconnect(game)||p.is_connected(game)))
            .all(|p|
                match p.fast_forward_vote(game) {
                    FastForwardSetting::Skip => true,
                    FastForwardSetting::Phase { phase, day } => 
                        Self::can_skip(game.phase_machine.current_state.phase(), game.day_number(), phase, day),
                    FastForwardSetting::None => false,
                }
            )
    }
}

impl PlayerReference {
    pub fn set_fast_forward_vote(&self, game: &mut Game, fast_forward_vote: FastForwardSetting) {
        *game.fast_forward.get_mut(*self) = fast_forward_vote.clone();

        self.send_packet(game, ToClientPacket::YourVoteFastForwardPhase { fast_forward: fast_forward_vote.clone() });

        FastForwardComponent::attempt_skip(game);
    }
    /// Clears the vote without attempting a skip, so resetting votes can't trigger another skip.
    fn reset_fast_forward_vote(&self, game: &mut Game) {
        if self.fast_forward_vote(game) == FastForwardSetting::None { return; }
        *game.fast_forward.get_mut(*self) = FastForwardSetting::None;
        self.send_packet(game, ToClientPacket::YourVoteFastForwardPhase { fast_forward: FastForwardSetting::None });
    }
    pub fn fast_forward_vote(&self, game: &Game) -> FastForwardSetting{
        game.fast_forward.get(*self).clone()
    }
}
