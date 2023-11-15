use std::time::{SystemTime, UNIX_EPOCH};
use std::any::Any;

use crate::entities::base::*;
use crate::items::*;
use crate::math::*;

#[derive(Debug, Clone)]
pub struct Enemy {
    name: String,
    spawn_time: SystemTime,

    // Stats
    health: i32,
    damage: i32,
    speed: i32,
    defense: f32, // Percentage

    // Resists
    bleed_resist: f32,
    blight_resist: f32,
    diarrhea_resist: f32,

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
}

// Example instantiation of an Enemy
impl Enemy {
    pub fn new(name: String) -> Self {
        Enemy {
            name,
            spawn_time: SystemTime::now(),
            health: 100,
            damage: 10,
            speed: 5,
            defense: 0.1, // 10%

            // Set default resistances
            bleed_resist: 0.0,
            blight_resist: 0.0,
            diarrhea_resist: 0.0,

            // Set default location and rotation
            location: Location { x: 0.0, y: 0.0 },
            rotation: Rotation::new(0.0),
        }
    }
}