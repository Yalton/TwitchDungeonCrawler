use std::collections::HashMap;
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub use instance::*;
pub use lobby::*;
use serde::Serialize;

mod instance;
mod lobby;

#[derive(Debug, Clone)]
pub struct Username(Arc<String>);

#[derive(Debug, Clone)]
pub struct PlayerData {}

#[derive(Debug)]
pub struct ServerSettings {
    pub max_players: NonZeroUsize,
    pub waiting_for: Duration,
    pub team_size: NonZeroUsize,
    pub invite_only: bool,
}

#[derive(Debug)]
pub enum ServerState {
    Waiting(Instance),
    Playing(Instance),
}

#[derive(Debug)]
struct ServerInner {
    created_by: Username,
    settings: ServerSettings,
    players: HashMap<Username, PlayerData>,
    state: ServerState,

    block_list: Vec<Username>,
    created_at: Instant,
    updated_at: Instant,
}

#[derive(Debug, Clone)]
pub struct Server {
    inner: Arc<ServerInner>,
}

#[derive(Debug)]
pub enum ServerError {
    /// Can't create: Max players limit can't be zero.
    ZeroMaxPlayer,
    /// Can't create: Team size can't be zero.
    ZeroTeamSize,
    /// Can't block: blocking players is allowed only in the lobby.
    AfterLobbyBlock,
    /// Can't join: Lobby is full.
    LobbyAlreadyFull,
    /// Can't join: Lobby already playing.
    LobbyInProgress,
}

impl Server {
    pub fn new(creator: Username, settings: ServerSettings) -> Result<Self, ServerError> {
        todo!()
    }

    pub fn block(&self, who: Username, whom: Username) -> Result<Self, ServerError> {
        // if matches!(self.st)

        todo!()
    }

    pub fn connect(&self, player: Username) -> Result<Self, ServerError> {
        todo!()
    }

    pub fn disconnect(&self, player: Username) -> Result<Self, ServerError> {
        todo!()
    }
}

#[derive(Debug, Clone)]
pub struct ServerId(Arc<String>);

#[derive(Debug, Serialize)]
pub struct ServerSearchFilter {
    pub created_by: Option<Username>,
    pub max_players: Option<NonZeroUsize>,
    pub team_size: Option<NonZeroUsize>,
}

#[derive(Debug, Clone)]
pub struct ServerList {
    servers: HashMap<ServerId, Server>,
}

impl ServerList {
    pub fn new() -> Self {
        todo!()
    }

    pub fn quick_play(&self, player: Username, settings: ()) -> Option<ServerId> {
        todo!()
    }

    pub fn find_server(&self, settings: ()) -> Vec<ServerId> {
        todo!()
    }
}


#[derive(Debug, Clone)]
pub struct HeroData {}

#[derive(Debug, Clone)]
pub struct Instance {
    players: HashMap<Username, (bool, Arc<Room>)>,
}
