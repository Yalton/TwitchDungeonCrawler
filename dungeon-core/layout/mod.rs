use std::sync::Arc;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct Location {
    pub x: f32,
    pub y: f32,
}

impl Location {
    pub fn new(x: f32, y: f32) -> Self {
        Self {x, y}
    }
}

#[derive(Debug, Clone)]
pub struct Room {
    pub p0: Location,
    pub p1: Location,
}

impl Room {
    pub fn new(p0: Location, p1: Location,) -> Self {
        Self { p0, p1}
    }
}

#[derive(Debug)]
pub struct FloorBuilder {
    pub rooms: Vec<Room>
}

#[derive(Debug, Clone)]
 struct FloorInner {
    rooms: Vec<Room>
}

#[derive(Debug, Clone)]
pub struct Floor {
    inner: Arc<FloorInner>
}

pub struct Dungeon {
    floors: Floor
}

pub trait Generator {
    fn generate(seed: i64) -> Dungeon;
}