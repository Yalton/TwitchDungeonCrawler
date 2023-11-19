use crate::layout::Tile;
use std::any::Any;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::entities::actors::components::*;
use crate::entities::entity::*;
use crate::items::*;

#[derive(Debug, Clone)]
pub struct Enemy {
    name: String,
    spawn_time: SystemTime,

    // Use Stats and Resistances components
    stats: Stats,
    resistances: Resistances,

    // Entity properties
    location: Tile,
    rotation: Rotation,
}

impl Entity for Enemy {
    fn entity_type(&self) -> EntityType {
        EntityType::Enemy
    }

    fn location(&self) -> Tile {
        self.location.clone()
    }

    fn rotation(&self) -> Rotation {
        self.rotation.clone()
    }

    fn set_location(&mut self, location: Tile) {
        self.location = location;
    }

    fn set_rotation(&mut self, rotation: Rotation) {
        self.rotation = rotation;
    }
    fn receive_interaction(&mut self, interactor: &mut dyn Entity) {}
}

// Example instantiation of an Enemy
impl Enemy {
    pub fn new(name: String, tile: Tile) -> Self {
        Enemy {
            name,
            spawn_time: SystemTime::now(),
            stats: Stats {
                health: 100.0,
                damage: 10.0,
                speed: 5,
                defense: 0.1, // 10%
            },

            resistances: Resistances {
                bleed_resist: 0.0,
                blight_resist: 0.0,
                diarrhea_resist: 0.0,
            },

            // Set default location and rotation
            location: tile,
            rotation: Rotation::new(Direction::Right),
        }
    }
}
