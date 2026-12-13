#[allow(dead_code)]
mod kit;

use std::time::Duration;

use kit::player::TestPlayer;
use mafia_server::{
    game::{
        chat::ChatMessageVariant,
        controllers::{ControllerID, ControllerInput, PlayerListSelection, StringSelection, UnitSelection},
        phase::PhaseType,
        role::{Role, RoleState},
        Game,
    },
    packet::{ToClientPacket, ToServerPacket},
    room::{JoinRoomClientResult, RoomState},
    websocket_connections::connection::{ClientSender, Connection},
};
use tokio::sync::mpsc::UnboundedReceiver;

fn connection() -> (ClientSender, UnboundedReceiver<ToClientPacket>) {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<ToClientPacket>();
    (Connection::new(tx, "127.0.0.1:0".parse().unwrap()).sender(), rx)
}

fn join_host(game: &mut Game) -> (ClientSender, JoinRoomClientResult) {
    let (sender, _rx) = connection();
    let host = game.join_client(&sender).unwrap();
    assert!(game.is_host(host.id));
    (sender, host)
}

fn set_paused(game: &mut Game, sender: &ClientSender, host: &JoinRoomClientResult, paused: bool) {
    let _ = game.on_client_message(sender, host.id, ToServerPacket::HostSetPaused { paused });
}

fn count_normal_messages(player: TestPlayer, text: &str) -> usize {
    player.get_messages().iter()
        .filter(|m| matches!(m, ChatMessageVariant::Normal { text: t, .. } if t == text))
        .count()
}

#[test]
fn timer_does_not_advance_while_paused_and_resumes() {
    kit::scenario!(game where
        _det: Detective,
        _maf: Mafioso,
        _town: Detective
    );
    let (sender, host) = join_host(&mut game);

    let before = game.phase_time_remaining();
    assert!(before.is_some());

    set_paused(&mut game, &sender, &host, true);
    assert!(game.is_paused());
    for _ in 0..10 {
        let _ = game.tick(Duration::from_secs(3600));
    }
    assert_eq!(game.current_phase().phase(), PhaseType::Briefing);
    assert_eq!(game.phase_time_remaining(), before);

    // A skip during the pause is held until resume.
    let _ = game.on_client_message(&sender, host.id, ToServerPacket::HostForceSkipPhase {
        fast_forward: mafia_server::game::components::fast_forward::FastForwardSetting::Skip,
    });
    let _ = game.tick(Duration::ZERO);
    assert_eq!(game.current_phase().phase(), PhaseType::Briefing);

    set_paused(&mut game, &sender, &host, false);
    assert!(!game.is_paused());
    let _ = game.tick(Duration::ZERO);
    assert_eq!(game.current_phase().phase(), PhaseType::Dusk);

    let before = game.phase_time_remaining().unwrap();
    let _ = game.tick(Duration::from_secs(1));
    assert_eq!(game.phase_time_remaining().unwrap(), before - Duration::from_secs(1));
}

#[test]
fn non_host_cannot_pause() {
    kit::scenario!(game where
        _det: Detective,
        _maf: Mafioso,
        _town: Detective
    );
    let _host = join_host(&mut game);
    let (sender, _rx) = connection();
    let guest = game.join_client(&sender).unwrap();
    assert!(!game.is_host(guest.id));
    let _ = game.on_client_message(&sender, guest.id, ToServerPacket::HostSetPaused { paused: true });
    assert!(!game.is_paused());
    let _ = game.on_client_message(&sender, guest.id, ToServerPacket::HostSetPauseAllowsSpeech { allowed: true });
    assert!(!game.pause_allows_speech());
}

#[test]
fn controller_input_rejected_while_paused() {
    kit::scenario!(game in Night 1 where
        det: Detective,
        maf: Mafioso,
        _town: Detective
    );
    let (sender, host) = join_host(&mut game);
    let id = ControllerID::role(det.player_ref(), Role::Detective, 0);

    set_paused(&mut game, &sender, &host, true);
    det.send_ability_input_player_list_typical(maf);
    let selection = id.get_player_list_selection(&game).map(|s| s.0.clone()).unwrap_or_default();
    assert!(selection.is_empty(), "input should be ignored while paused, got {selection:?}");

    set_paused(&mut game, &sender, &host, false);
    det.send_ability_input_player_list_typical(maf);
    let selection = id.get_player_list_selection(&game).map(|s| s.0.clone()).unwrap_or_default();
    assert_eq!(selection, vec![maf.player_ref()]);
}

#[test]
fn players_are_muted_while_paused_by_default() {
    kit::scenario!(game in Discussion 2 where
        det: Detective,
        _maf: Mafioso,
        town: Detective
    );
    let (sender, host) = join_host(&mut game);

    set_paused(&mut game, &sender, &host, true);
    assert!(game.speech_muted_due_to_pause());
    det.send_message("muted");
    assert_eq!(count_normal_messages(town, "muted"), 0);

    set_paused(&mut game, &sender, &host, false);
    let _ = game.tick(Duration::ZERO);
    det.send_message("resumed");
    assert_eq!(count_normal_messages(town, "resumed"), 1);
}

#[test]
fn host_can_allow_speech_during_pause() {
    kit::scenario!(game in Discussion 2 where
        det: Detective,
        _maf: Mafioso,
        town: Detective
    );
    let (sender, host) = join_host(&mut game);

    let _ = game.on_client_message(&sender, host.id, ToServerPacket::HostSetPauseAllowsSpeech { allowed: true });
    set_paused(&mut game, &sender, &host, true);
    assert!(game.is_paused());
    assert!(!game.speech_muted_due_to_pause());
    det.send_message("allowed");
    assert_eq!(count_normal_messages(town, "allowed"), 1);

    // Turning the toggle off mid-pause mutes again.
    let _ = game.on_client_message(&sender, host.id, ToServerPacket::HostSetPauseAllowsSpeech { allowed: false });
    det.send_message("muted again");
    assert_eq!(count_normal_messages(town, "muted again"), 0);
}

#[test]
fn late_joining_client_receives_pause_state() {
    kit::scenario!(game where
        _det: Detective,
        _maf: Mafioso,
        _town: Detective
    );
    let (sender, host) = join_host(&mut game);
    let _ = game.on_client_message(&sender, host.id, ToServerPacket::HostSetPauseAllowsSpeech { allowed: true });
    set_paused(&mut game, &sender, &host, true);

    let (late_sender, mut rx) = connection();
    let late = game.join_client(&late_sender).unwrap();
    game.initialize_client(late.id, &late_sender);

    let mut pause_packets = Vec::new();
    while let Ok(packet) = rx.try_recv() {
        if let ToClientPacket::GamePaused { paused, allow_speech } = packet {
            pause_packets.push((paused, allow_speech));
        }
    }
    assert_eq!(pause_packets.last(), Some(&(true, true)));
}

#[test]
fn ending_the_game_clears_the_pause() {
    kit::scenario!(game where
        _det: Detective,
        _maf: Mafioso,
        _town: Detective
    );
    let (sender, host) = join_host(&mut game);
    set_paused(&mut game, &sender, &host, true);
    let _ = game.on_client_message(&sender, host.id, ToServerPacket::HostForceEndGame);
    assert!(!game.is_paused());
    // Pausing a finished game does nothing.
    set_paused(&mut game, &sender, &host, true);
    assert!(!game.is_paused());
}

fn whisper(from: TestPlayer, to: TestPlayer, text: &str) {
    from.send_ability_input(ControllerInput::new(
        ControllerID::Whisper { player: from.player_ref() },
        StringSelection(text.to_owned())
    ));
    from.send_ability_input(ControllerInput::new(
        ControllerID::WhisperToPlayer { player: from.player_ref() },
        PlayerListSelection::one(Some(to.player_ref()))
    ));
    from.send_ability_input(ControllerInput::new(
        ControllerID::SendWhisper { player: from.player_ref() },
        UnitSelection
    ));
}

fn whispers_received(player: TestPlayer, text: &str) -> usize {
    player.get_messages().iter()
        .filter(|m| matches!(m, ChatMessageVariant::Whisper { text: t, .. } if t == text))
        .count()
}

#[test]
fn whispers_muted_while_paused_unless_speech_allowed() {
    kit::scenario!(game in Discussion 2 where
        det: Detective,
        _maf: Mafioso,
        town: Detective
    );
    let (sender, host) = join_host(&mut game);

    set_paused(&mut game, &sender, &host, true);
    whisper(det, town, "muted whisper");
    assert_eq!(whispers_received(town, "muted whisper"), 0);

    let _ = game.on_client_message(&sender, host.id, ToServerPacket::HostSetPauseAllowsSpeech { allowed: true });
    whisper(det, town, "allowed whisper");
    assert_eq!(whispers_received(town, "allowed whisper"), 1);
}

#[test]
fn hypnotist_options_ignored_while_paused() {
    kit::scenario!(game in Night 1 where
        hyp: Hypnotist,
        _det: Detective,
        _town: Detective
    );
    let (sender, host) = join_host(&mut game);
    let set_roleblock = |game: &mut Game, roleblock: bool| {
        let _ = game.on_player_message(0, hyp.player_ref(), ToServerPacket::SetConsortOptions {
            roleblock,
            you_were_roleblocked_message: true,
            you_survived_attack_message: false,
            you_were_guarded_message: false,
            you_were_transported_message: false,
            you_were_possessed_message: false,
            you_were_wardblocked_message: false,
        });
    };
    let roleblock = |hyp: TestPlayer| match hyp.role_state() {
        RoleState::Hypnotist(h) => h.roleblock,
        other => panic!("expected Hypnotist, got {other:?}"),
    };

    set_paused(&mut game, &sender, &host, true);
    set_roleblock(&mut game, false);
    assert!(roleblock(hyp), "options should be ignored while paused");

    set_paused(&mut game, &sender, &host, false);
    set_roleblock(&mut game, false);
    assert!(!roleblock(hyp));
}
