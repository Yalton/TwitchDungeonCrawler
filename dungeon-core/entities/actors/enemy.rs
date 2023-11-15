use std::time::{SystemTime, UNIX_EPOCH};
use std::any::Any;

use crate::entities::entity::*;
use crate::entities::actors::components::*;
use crate::items::*;
use crate::math::*;

#[derive(Debug, Clone)]
pub struct Enemy {
    name: String,
    spawn_time: SystemTime,

    // Use Stats and Resistances components
    stats: Stats,
    resistances: Resistances,

    // Entity properties
    location: Location,
    rotation: Rotation,
}

impl Entity for Enemy {
    fn entity_type(&self) -> EntityType {
        EntityType::Enemy
    }

    fn location(&self) -> Location {
        self.location
    }

    fn rotation(&self) -> Rotation {
        self.rotation
    }

    fn set_location(&mut self, location: Location) {
        self.location = location;
    }

    fn set_rotation(&mut self, rotation: Rotation) {
        self.rotation = rotation;
    }
    fn receive_interaction(&mut self, interactor: &mut dyn Entity)
    {
        
    }
}

// Example instantiation of an Enemy
impl Enemy {
    pub fn new(name: String) -> Self {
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
            location: Location { x: 0.0, y: 0.0 },
            rotation: Rotation::new(0.0),
        }
    }
}