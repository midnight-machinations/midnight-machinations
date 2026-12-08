use crate::{
    game::{
        chat::{ChatGroup, ChatMessageVariant, MessageSender},
        controllers::{AvailableStringSelection, AvailableUnitSelection, ControllerID, ControllerParametersMap, StringSelection},
        event::{on_phase_start::OnPhaseStart, on_validated_ability_input_received::OnValidatedControllerInputReceived},
        modifiers::ModifierID,
        phase::{PhaseState, PhaseType},
        player::PlayerReference,
        Game
    },
    packet::ToClientPacket,
    strings::TidyableString
};

/// Confessionals written during one phase. Repeated phases (like nomination) each get their own entry.
#[derive(Clone)]
struct ConfessionalPhase {
    phase_count: usize,
    phase: PhaseState,
    day_number: u8,
    confessionals: Vec<(PlayerReference, String)>,
}

/// Private thoughts players submit during the game (at most one per phase each),
/// revealed to everyone after the game ends. Only active with the Confessionals modifier.
#[derive(Default, Clone)]
pub struct Confessionals {
    /// Counts phase starts, so repeated phases of the same type can be told apart.
    phase_count: usize,
    phases: Vec<ConfessionalPhase>,
}

impl Confessionals {
    fn enabled(game: &Game) -> bool {
        game.modifier_settings().is_enabled(ModifierID::Confessionals)
    }

    /// The confessional this player submitted during the current phase, if any
    pub fn current_confessional(game: &Game, player: PlayerReference) -> Option<&String> {
        let current = game.confessionals.phases.last()
            .filter(|p| p.phase_count == game.confessionals.phase_count)?;
        current.confessionals.iter().find(|(p, _)| *p == player).map(|(_, text)| text)
    }

    pub fn send_to_client(game: &Game, player: PlayerReference) {
        if !Self::enabled(game) { return }
        player.send_packet(game, ToClientPacket::YourConfessional {
            confessional: Self::current_confessional(game, player).cloned()
        });
    }

    /// Whether this player can write a confessional at all right now (ignoring whether they already have this phase)
    fn can_write(game: &Game, player: PlayerReference) -> bool {
        Self::enabled(game) &&
        game.ticking &&
        game.current_phase().phase() != PhaseType::Recess &&
        player.alive(game)
    }

    /// The `Confessional` controller holds the text to submit, and `SubmitConfessional` submits it.
    /// Both only exist while the player can write one, and are grayed out once they have this phase.
    pub fn controller_parameters_map(game: &Game) -> ControllerParametersMap {
        ControllerParametersMap::combine(
            PlayerReference::all_players(game)
                .filter(|player| Self::can_write(game, *player))
                .map(|player| {
                    let submitted = Self::current_confessional(game, player).is_some();
                    ControllerParametersMap::combine([
                        ControllerParametersMap::builder(game)
                            .id(ControllerID::Confessional { player })
                            .available_selection(AvailableStringSelection)
                            .add_grayed_out_condition(submitted)
                            .allow_players([player])
                            .build_map(),
                        ControllerParametersMap::builder(game)
                            .id(ControllerID::SubmitConfessional { player })
                            .available_selection(AvailableUnitSelection)
                            .add_grayed_out_condition(submitted)
                            .allow_players([player])
                            .build_map(),
                    ])
                })
        )
    }

    pub fn on_validated_ability_input_received(game: &mut Game, event: &OnValidatedControllerInputReceived, _fold: &mut (), _priority: ()) {
        if let ControllerID::SubmitConfessional { player } = event.input.id() {
            Self::submit(game, player);
        }
    }

    fn submit(game: &mut Game, player: PlayerReference) {
        if !Self::can_write(game, player) || Self::current_confessional(game, player).is_some() {
            return;
        }
        let Some(StringSelection(text)) = ControllerID::Confessional { player }.get_string_selection(game) else { return };
        let text = text.trim_newline().trim_whitespace().truncate(600).truncate_lines(35);
        if text.replace(['\n', '\r'], "").trim().is_empty() {
            return;
        }

        let phase_count = game.confessionals.phase_count;
        let is_current = game.confessionals.phases.last().is_some_and(|p| p.phase_count == phase_count);
        if !is_current {
            let phase = game.current_phase().clone();
            // The day number already advanced when Obituary started, so this matches the phase change message
            let day_number = game.day_number();
            game.confessionals.phases.push(ConfessionalPhase { phase_count, phase, day_number, confessionals: Vec::new() });
        }
        if let Some(current) = game.confessionals.phases.last_mut() {
            current.confessionals.push((player, text));
        }

        Self::send_to_client(game, player);
    }

    pub fn on_phase_start(game: &mut Game, _event: &OnPhaseStart, _fold: &mut (), _priority: ()) {
        game.confessionals.phase_count = game.confessionals.phase_count.saturating_add(1);
        for player in PlayerReference::all_players(game) {
            Self::send_to_client(game, player);
        }
    }

    /// Shares every confessional in chat. Call once, after the game over message.
    pub fn reveal(game: &mut Game) {
        let phases = std::mem::take(&mut game.confessionals.phases);
        for ConfessionalPhase { phase, day_number, confessionals, .. } in phases {
            game.add_message_to_chat_group(ChatGroup::All, ChatMessageVariant::ConfessionalsPhase { phase, day_number });
            for (player, text) in confessionals {
                game.add_message_to_chat_group(ChatGroup::All, ChatMessageVariant::Normal {
                    message_sender: MessageSender::Player { player },
                    text,
                    block: false
                });
            }
        }
    }
}
