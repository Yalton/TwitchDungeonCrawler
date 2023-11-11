use std::collections::HashMap;
use std::sync::Arc;

use lobby::Lobby;

mod lobby;

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct Username(Arc<String>);

impl<T: AsRef<str>> From<T> for Username {
    fn from(value: T) -> Self {
        Username(Arc::new(value.as_ref().to_string()))
    }
}

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct LobbyId(Arc<String>);

impl<T: AsRef<str>> From<T> for LobbyId {
    fn from(value: T) -> Self {
        LobbyId(Arc::new(value.as_ref().to_string()))
    }
}

#[derive(Debug, Default, Clone)]
pub struct LobbyServer {
    lobbies: HashMap<LobbyId, Lobby>, // inner
}

impl LobbyServer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn connect(&mut self, id: LobbyId, username: Username) -> Result<bool, ()> {
        todo!()
    }

    pub fn disconnect(&mut self, id: LobbyId, username: Username) {
        todo!()
    }
}
