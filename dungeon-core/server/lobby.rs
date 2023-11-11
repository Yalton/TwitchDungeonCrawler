use std::sync::Arc;

use crate::server::Username;

#[derive(Debug, Clone)]
enum LobbyCond {
    TimeLimit(time::Duration),
    JoinLimit(usize),
}

#[derive(Debug, Clone)]
pub struct Settings {
    start_condition: LobbyCond,
    is_open_for_all: bool,
}

#[derive(Debug)]
struct LobbyInner {
    // owner: Username,
    // settings: Settings,
    // players: HashMap<Username, Character>,
}

#[derive(Debug, Clone)]
pub struct Lobby {
    inner: Arc<LobbyInner>,
}

impl Lobby {
    pub fn new() -> Self {
        todo!()
    }

    pub fn is_ready(&self, now: time::OffsetDateTime) -> bool {
        todo!()
    }

    pub fn connect(&mut self, username: Username) -> Result<bool, ()> {
        todo!()
    }

    pub fn disconnect(&mut self, username: Username) {
        todo!()
    }
}
