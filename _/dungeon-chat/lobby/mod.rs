use std::collections::HashMap;
use std::sync::Arc;

use dungeon_core::Character;

use crate::player::Username;

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct LobbyId(Arc<String>);

impl<T: AsRef<str>> From<T> for LobbyId {
    fn from(value: T) -> Self {
        LobbyId(Arc::new(value.as_ref().to_string()))
    }
}

#[derive(Debug)]
enum LobbyCond {
    TimeLimit(time::Duration),
    JoinLimit(usize),
}

#[derive(Debug, Clone)]
pub struct CreateSettings {
    start_condition: LobbyCond,
    is_open_for_all: bool,
}

#[derive(Debug, Clone)]
pub struct SearchSettings {}

#[derive(Debug)]
struct LobbyInner {
    // owner: Username,
    settings: CreateSettings,
    players: HashMap<Username, Character>,
}

#[derive(Debug, Clone)]
pub struct Lobby {
    inner: Arc<LobbyInner>,
}

impl Lobby {
    pub fn new(settings: &CreateSettings) -> Self {
        todo!()
    }

    pub fn is_match(&self, settings: &SearchSettings) -> bool {
        todo!()
    }

    pub fn is_ready(&self, now: time::OffsetDateTime) -> bool { todo!() }

    pub fn connect(&mut self, username: Username) -> Result<bool, ()> { todo!() }

    pub fn disconnect(&mut self, username: Username) { todo!() }
}