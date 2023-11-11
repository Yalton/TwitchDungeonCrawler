use dungeon_core::LobbyServer;

// #[derive(Debug)]
// struct DungeonInner {}

#[derive(Debug, Clone)]
pub struct Dungeon {
    lobby: LobbyServer,
    // inner: Arc<DungeonInner>,
}

impl Dungeon {
    pub fn new() -> Self {
        let lobby = LobbyServer::default();
        Self { lobby }
    }
}
