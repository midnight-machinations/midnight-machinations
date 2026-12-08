use std::net::SocketAddr;

use mafia_server::{websocket_connections::connection::Connection, websocket_listener::WebsocketListener, VERSION};
use serde_json::json;

/// The client reloads when this packet's version differs from its own, so its
/// wire shape must match `client/src/game/packet.tsx` and it must arrive on connect.
#[test]
fn connecting_client_is_sent_server_version() {
    let mut listener = WebsocketListener::new();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let address: SocketAddr = "127.0.0.1:50000".parse().unwrap();
    listener.on_connect(&Connection::new(tx, address));

    let mut sent = Vec::new();
    while let Ok(packet) = rx.try_recv() {
        sent.push(serde_json::to_value(&packet).unwrap());
    }

    let expected = json!({ "type": "serverVersion", "version": VERSION });
    assert!(sent.contains(&expected), "expected {expected} among packets sent on connect, got {sent:?}");
}
