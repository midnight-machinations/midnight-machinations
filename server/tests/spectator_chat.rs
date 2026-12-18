use mafia_server::{
    game::{
        Game,
        chat::{ChatGroup, ChatMessage, ChatMessageVariant, MessageSender},
        role::Role,
        role_list::{RoleList, RoleOutline},
        spectator::spectator_pointer::SpectatorPointer,
    },
    lobby::{Lobby, on_client_message::LobbyClientMessageResult},
    packet::{ToClientPacket, ToServerPacket},
    room::{RoomClientID, RoomState},
    websocket_connections::connection::{ClientSender, Connection},
};
use tokio::sync::mpsc::UnboundedReceiver;

fn connection() -> (ClientSender, UnboundedReceiver<ToClientPacket>) {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    (Connection::new(tx, "127.0.0.1:0".parse().unwrap()).sender(), rx)
}

fn chat_messages(rx: &mut UnboundedReceiver<ToClientPacket>) -> Vec<ChatMessage> {
    let mut out = Vec::new();
    while let Ok(packet) = rx.try_recv() {
        if let ToClientPacket::AddChatMessages { chat_messages } = packet {
            out.extend(chat_messages.into_iter().map(|(_, message)| message));
        }
    }
    out
}

fn spectator_text(message: &ChatMessage) -> Option<(&str, &str)> {
    match &message.variant {
        ChatMessageVariant::Normal { message_sender: MessageSender::Spectator { name }, text, .. } =>
            Some((name.as_str(), text.as_str())),
        _ => None,
    }
}

struct Room {
    game: Box<Game>,
    host: (RoomClientID, ClientSender, UnboundedReceiver<ToClientPacket>),
    spectator: (RoomClientID, ClientSender, UnboundedReceiver<ToClientPacket>),
}

/// Three players (the first is host) and one spectator named "Watcher", in game.
fn start_game_with_spectator() -> Room {
    let mut lobby = Lobby::new();
    let host = connection();
    let host_id = lobby.join_client(&host.0).unwrap().id;
    let others: Vec<_> = (0..2).map(|_| {
        let (sender, rx) = connection();
        (lobby.join_client(&sender).unwrap().id, sender, rx)
    }).collect();
    let spectator = connection();
    let spectator_id = lobby.join_client(&spectator.0).unwrap().id;
    lobby.on_client_message(&spectator.0, spectator_id, ToServerPacket::SetSpectator { spectator: true });
    lobby.set_player_name(spectator_id, "Watcher".into());
    lobby.settings.setups[0].role_list = RoleList(vec![
        RoleOutline::new_exact(Role::Detective),
        RoleOutline::new_exact(Role::Detective),
        RoleOutline::new_exact(Role::Mafioso),
    ]);
    lobby.settings.setups[0].enabled_roles = Role::values().into_iter().collect();
    let LobbyClientMessageResult::StartGame(game) = lobby.on_client_message(&host.0, host_id, ToServerPacket::StartGame)
        else { panic!("Expected game to start") };
    drop(others);
    Room { game, host: (host_id, host.0, host.1), spectator: (spectator_id, spectator.0, spectator.1) }
}

#[test]
fn spectator_messages_reach_spectators_in_the_spectator_chat_group() {
    let mut room = start_game_with_spectator();
    let pointer = SpectatorPointer::new(0);
    pointer.send_chat_messages(&mut room.game);
    chat_messages(&mut room.spectator.2);
    chat_messages(&mut room.host.2);

    let (id, sender, _) = &room.spectator;
    room.game.on_client_message(sender, *id, ToServerPacket::SendSpectatorMessage { text: "  hello  ".into() });
    pointer.send_chat_messages(&mut room.game);

    let received = chat_messages(&mut room.spectator.2);
    let message = received.iter().find(|m| spectator_text(m).is_some())
        .expect("spectator should receive their own message");
    assert_eq!(spectator_text(message), Some(("Watcher", "hello")));
    assert_eq!(message.chat_group, Some(ChatGroup::Spectator));

    // Players never see spectator chat.
    assert!(chat_messages(&mut room.host.2).iter().all(|m| spectator_text(m).is_none()));
}

#[test]
fn players_cannot_send_to_spectator_chat() {
    let mut room = start_game_with_spectator();
    let pointer = SpectatorPointer::new(0);
    let (id, sender, _) = &room.host;
    room.game.on_client_message(sender, *id, ToServerPacket::SendSpectatorMessage { text: "spoiler".into() });
    pointer.send_chat_messages(&mut room.game);

    assert!(chat_messages(&mut room.spectator.2).iter().all(|m| spectator_text(m).is_none()));
}

#[test]
fn spectators_can_chat_in_the_lobby() {
    let mut lobby = Lobby::new();
    let (player, mut player_rx) = connection();
    let (spectator, _spectator_rx) = connection();
    let _ = lobby.join_client(&player).unwrap();
    let spectator_id = lobby.join_client(&spectator).unwrap().id;
    lobby.on_client_message(&spectator, spectator_id, ToServerPacket::SetSpectator { spectator: true });
    lobby.set_player_name(spectator_id, "Watcher".into());
    chat_messages(&mut player_rx);

    lobby.on_client_message(&spectator, spectator_id, ToServerPacket::SendLobbyMessage { text: "hi".into() });

    assert!(chat_messages(&mut player_rx).iter().any(|m| matches!(&m.variant,
        ChatMessageVariant::LobbyMessage { sender, text } if sender == "Watcher" && text == "hi")));
}
