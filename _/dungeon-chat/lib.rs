use std::collections::HashMap;

use crate::lobby::{CreateSettings, Lobby, LobbyId, SearchSettings};
use crate::player::Username;

mod player;
mod lobby;

#[derive(Debug)]
pub struct Server {
    lobbies: HashMap<LobbyId, Lobby>,
}

impl Server {
    pub fn create_lobby(username: Username, settings: &CreateSettings) -> LobbyId {
        let lobby = Lobby::new(settings);
        todo!()
    }

    pub fn join_lobby(username: Username, lobby_id: LobbyId) {
        todo!()
    }

    pub fn find_lobby(username: Username, settings: SearchSettings) -> Vec<LobbyId> {
        todo!()
    }

    // pub fn kick_from_lobby(owner: Username, whom: Username)
}

#[cfg(test)]
mod test {
    #[test]
    fn creat() {}
}