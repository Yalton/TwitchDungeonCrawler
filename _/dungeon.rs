use std::sync::Arc;

use crate::layout::Floor;

#[derive(Debug, Default)]
pub struct DungeonBuilder {
    floors: Vec<Floor>,
}

impl DungeonBuilder {
    pub fn build(self) -> Dungeon {
        // TODO: Check if connect.
        Dungeon::new(self.floors)
    }
}

#[derive(Debug)]
struct DungeonInner {
    floors: Vec<Floor>,
}

#[derive(Debug, Clone)]
pub struct Dungeon {
    inner: Arc<DungeonInner>,
}

impl Dungeon {
    pub(crate) fn new(floors: Vec<Floor>) -> Self {
        let inner = Arc::new(DungeonInner { floors });
        Self { inner }
    }

    pub fn builder() -> DungeonBuilder {
        DungeonBuilder::default()
    }
}