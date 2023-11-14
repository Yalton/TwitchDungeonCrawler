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
    // pub fn overlaps(&self, other: &Room) -> bool {
    //     self.x < other.x + other.width
    //         && self.x + self.width > other.x
    //         && self.y < other.y + other.height
    //         && self.y + self.height > other.y
    // }
    // Add this method to calculate the center of a room
    pub fn center(&self) -> (usize, usize) {
        (self.x + self.width / 2, self.y + self.height / 2)
    }
}

pub struct Corridor {
    pub start: (usize, usize),
    pub end: (usize, usize),
    pub room1: Arc<Room>,
    pub room2: Arc<Room>,
    pub door1: Arc<Mutex<Door>>,
    pub door2: Arc<Mutex<Door>>,
}

impl Corridor {
    pub fn new(
        start: (usize, usize),
        end: (usize, usize),
        room1: Arc<Room>,
        room2: Arc<Room>,
    ) -> Self {
        let door1 = Arc::new(Mutex::new(Door::new(start))); // Pass the start position to the Door constructor
        let door2 = Arc::new(Mutex::new(Door::new(end))); // Pass the end position to the Door constructor

        if let (Some(door1_mut), Some(door2_mut)) = (
            Arc::get_mut(&mut door1.clone()),
            Arc::get_mut(&mut door2.clone()),
        ) {
            if let (Ok(mut door1_lock), Ok(mut door2_lock)) = (door1_mut.lock(), door2_mut.lock()) {
                door1_lock.link(door2.clone());
                door2_lock.link(door1.clone());
            }
        }

        Self {
            start,
            end,
            room1,
            room2,
            door1,
            door2,
        }
    }
}
