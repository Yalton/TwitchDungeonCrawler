use crate::entities::Door;
use std::sync::{Arc, Mutex};

pub enum RoomType {
    Entrance,
    Normal,
    Boss,
    Treasure,
    Exit,
}

#[derive(Debug, Clone, Copy)]
pub struct Room {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

impl Room {
    pub fn new(x: usize, y: usize, width: usize, height: usize) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    // Check if this room overlaps with another room
    pub fn overlaps(&self, other: &Room) -> bool {
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }
    // Add this method to calculate the center of a room
    pub fn center(&self) -> (usize, usize) {
        (self.x + self.width / 2, self.y + self.height / 2)
    }
}

pub struct Corridor {
    pub room1: Arc<Room>,
    pub room2: Arc<Room>,
    pub door1: Arc<Mutex<Door>>,
    pub door2: Arc<Mutex<Door>>,
}

impl Corridor {
    pub fn new(room1: Arc<Room>, room2: Arc<Room>) -> Self {
        let door1 = Arc::new(Mutex::new(Door::new()));
        let door2 = Arc::new(Mutex::new(Door::new()));
        Arc::get_mut(&mut door1.clone()).unwrap().lock().unwrap().link(door2.clone());
        Arc::get_mut(&mut door2.clone()).unwrap().lock().unwrap().link(door1.clone());
        Self { room1, room2, door1, door2 }
    }
}