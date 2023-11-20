use std::net::SocketAddr;

use axum::extract::{ConnectInfo, State};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;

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
async fn handle_socket(mut socket: WebSocket, who: SocketAddr, game: Dungeon) {
    let room = game.instance().room(0).map(|x| serde_json::to_string(x).ok()).flatten();
    println!("err1{}", room.is_none());

    let mssg = socket.send(Message::Text(room.unwrap())).await;
    println!("err2{}", mssg.is_err());
    // todo!()
}

// movement [1, -2]
// iteraction [-1, 0]
// combat []
// check_position [x, y]