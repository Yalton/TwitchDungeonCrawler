use crate::layout::Room;

#[derive(Debug)]
pub struct FloorBuilder {
    pub rooms: Vec<Room>,
}

impl FloorBuilder {
    pub fn room(&mut self, room: Room) -> &mut Self {
        self.rooms.push(room);
        self
    }

    pub fn build(self) -> Floor {
        // TODO:
        todo!()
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