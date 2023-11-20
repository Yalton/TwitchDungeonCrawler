use std::net::SocketAddr;
use std::ops::ControlFlow;

use axum::extract::{ConnectInfo, State};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use futures_util::{StreamExt, SinkExt};

use dungeon_core::server::Username;

use crate::service::Dungeon;

// use crate::handler::Result;

pub async fn websocket(
    ws: WebSocketUpgrade,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(game): State<Dungeon>,
) -> Response {
    // TODO: Check if logged in.
    // register().await.map_err(IntoResponse::into_response)?;
    ws.on_upgrade(move |socket| handle_socket(socket, addr, game))
}

/// Websocket state-machine (one will be spawned per connection).
async fn handle_socket(socket: WebSocket, who: SocketAddr, game: Dungeon) {
    let username = Username::from("foo");
    let (mut writer, mut reader) = socket.split();
    let mut events = game.instance().connect(username.clone());
    game.instance().send_tiles(username);
    loop {
        tokio::select! {
             v = reader.next() => {
                // TODO: Handler error.
                let message = v.transpose().ok().flatten();
                let control = handle_user_command(message, game.clone());
                if matches!(control, ControlFlow::Break(_)) {
                    break;
                }
            },
             v = events.recv() => {
                let event = v.unwrap();
                let json = serde_json::to_string(&event).expect("should not panic");
                writer.send(Message::Text(json)).await.unwrap();
                // TODO: Send the event back.
            },
        }
    }

    // TODO: Is websocket cancellation safe?
}

fn handle_user_command(message: Option<Message>, game: Dungeon) -> ControlFlow<(), ()> {
    match message {
        // Some(Message::Text(x)) if x.starts_with("u") => {}
        Some(Message::Close(_)) => return ControlFlow::Break(()),
        _ => {},
    }

    ControlFlow::Continue(())
}
