use std::sync::Arc;

use crate::layout::Room;

#[derive(Debug, Default)]
pub struct FloorBuilder {
    pub rooms: Vec<Room>,
}

impl FloorBuilder {
    pub fn room(&mut self, room: Room) -> &mut Self {
        self.rooms.push(room);
        self
    }

    pub fn build(self) -> Floor {
        // TODO: Check if don't intersect.
        Floor::new(self.rooms)
    }
}

#[derive(Debug, Clone)]
struct FloorInner {
    rooms: Vec<Room>,
}

#[derive(Debug, Clone)]
pub struct Floor {
    inner: Arc<FloorInner>,
}

impl Floor {
    pub(crate) fn new(rooms: Vec<Room>) -> Self {
        let inner = Arc::new(FloorInner { rooms });
        Self { inner }
    }

    pub fn builder() -> FloorBuilder {
        FloorBuilder::default()
    }
}