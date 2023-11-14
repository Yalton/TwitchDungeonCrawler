use crate::math::{Location, Rotation};
use std::sync::{Arc, Mutex};


#[derive(Debug, PartialEq, Eq)]
pub enum EntityType {
    Player,
    Enemy,
    NPC,
    Item,
}

pub struct Door {
    pub is_open: bool,
    pub linked_door: Option<Arc<Mutex<Door>>>,
    pub position: (usize, usize),
}

impl Door {
    pub fn new(position: (usize, usize)) -> Self { // Modify this line
        Self { is_open: false, linked_door: None, position } // Modify this line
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

pub trait Entity {
    fn entity_type(&self) -> EntityType;
    fn location(&self) -> Location;
    fn rotation(&self) -> Rotation;
    fn set_location(&mut self, location: Location);
    fn set_rotation(&mut self, rotation: Rotation);
}

// pub trait Door: Entity {
//     fn unlock(&self, entity: &mut Box<dyn Entity>);
//     fn lock(&self, entity: &mut Box<dyn Entity>);
// }
