use std::sync::Arc;

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct Username(Arc<String>);

impl<T: AsRef<str>> From<T> for Username {
    fn from(value: T) -> Self {
        Username(Arc::new(value.as_ref().to_string()))
    }
}

#[derive(Debug)]
struct LobbyInner {
    // owner: Username,
    // settings: CreateSettings,
    // players: HashMap<Username, Character>,
}

#[derive(Debug, Clone)]
pub struct Lobby {
    inner: Arc<LobbyInner>,
}

#[derive(Debug)]
pub struct LobbyServer {}
