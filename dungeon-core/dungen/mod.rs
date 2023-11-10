use std::sync::Arc;

pub trait Modifier {}

#[derive(Debug)]
pub struct Location {
    x: f32,
    y: f32,
}


#[derive(Debug)]
pub struct Room {
    modifiers:Vec<Box<dyn Modifier>>,
    entities: Vec<Box<dyn Entity>>,
    p0: Location,
    p1: Location,
}


pub struct FloorBuilder {}

#[derive(Debug)]
pub struct Floor {}

#[derive(Debug)]
pub struct DungeonBuilder {}

impl DungeonBuilder {
    pub fn build(self) -> Dungeon {
        todo!()
    }
}

#[derive(Debug)]
pub struct DungeonInner {
    rooms: Vec<Floor>
}

#[derive(Debug, Clone)]
pub struct Dungeon {
    inner: Arc<DungeonInner>
}

pub trait Entity {

}
