use crate::layout::Tile;
use euclid::Angle;
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::{Arc, Mutex};

#[derive(Debug, PartialEq, Eq)]
pub enum EntityType {
    Player,
    Enemy,
    NPC,
    Item,
}

pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone)]
pub struct Rotation {
    angle: Angle<f32>,
}

impl Rotation {
    pub fn new(direction: Direction) -> Self {
        let angle = match direction {
            Direction::Up => 0.0,
            Direction::Right => FRAC_PI_2,
            Direction::Down => PI,
            Direction::Left => 3.0 * FRAC_PI_2,
        };

        Self {
            angle: Angle::radians(angle),
        }
    }

    pub fn get_angle(&self) -> Angle<f32> {
        self.angle
    }
}
// impl From<Rotation2D<>> for Direction {
// }

// Create a struct holds components create only one function that will get component by class and you get an option of instance of component and then you call the action of this component
pub trait Entity {
    fn entity_type(&self) -> EntityType;
    fn location(&self) -> Tile;
    fn rotation(&self) -> Rotation;
    fn set_location(&mut self, location: Tile);
    fn set_rotation(&mut self, rotation: Rotation);
    fn receive_interaction(&mut self, interactor: &mut dyn Entity) {}
}

// let zombie = EntityData::builder().with_sprite().with_health().with_movement().with_ai().with_tag("undead").build();
// global_entity_register(zombie, "zombie");
// let zombie = InstantiateEntity::with_tags(["undead", "common", "blight-resistant"])

pub struct Door {
    pub is_open: bool,
    pub linked_door: Option<Arc<Mutex<Door>>>,
    pub position: (usize, usize),
}

impl Door {
    pub fn new(position: (usize, usize)) -> Self {
        // Modify this line
        Self {
            is_open: false,
            linked_door: None,
            position,
        } // Modify this line
    }

    pub fn link(&mut self, door: Arc<Mutex<Door>>) {
        self.linked_door = Some(door);
    }

    pub fn open(&mut self) {
        self.is_open = true;
        if let Some(linked_door) = &self.linked_door {
            let mut linked_door = linked_door.lock().unwrap();
            linked_door.is_open = true;
        }
    }

    pub fn close(&mut self) {
        self.is_open = false;
        if let Some(linked_door) = &self.linked_door {
            let mut linked_door = linked_door.lock().unwrap();
            linked_door.is_open = false;
        }
    }
}
