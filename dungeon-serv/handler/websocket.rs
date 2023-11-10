use std::net::SocketAddr;

use axum::extract::ws::{WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, State};
use axum::response::IntoResponse;

use crate::service::Dungeon;

// use crate::handler::Result;

pub async fn websocket(
    ws: WebSocketUpgrade,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(serv): State<Dungeon>,
) -> impl IntoResponse {
    // TODO: Check if logged in.
    // register().await.map_err(IntoResponse::into_response)?;
    ws.on_upgrade(move |socket| handle_socket(socket, addr, serv))
}

// async fn register() -> Result<()> {
//     Ok(())
// }

/// Websocket state-machine (one will be spawned per connection).
async fn handle_socket(socket: WebSocket, who: SocketAddr, serv: Dungeon) {
    todo!()
}
