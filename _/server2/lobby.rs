use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct LobbyId(Arc<String>);

#[derive(Debug, Clone)]
pub struct Lobby {
    players: HashMap<Username, PlayerData>,
}

impl Lobby {}
