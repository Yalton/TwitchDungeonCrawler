use std::time::{SystemTime, UNIX_EPOCH};
use std::any::Any;

use crate::entities::base::*;
use crate::items::*;
use crate::math::*;

#[derive(Debug, Clone)]
pub struct Player {
    name: String,
    join_time: SystemTime,
    permadeath_count: u32,
    team: i32,
    tags: Vec<String>,

    // Stats
    health: i32,
    damage: i32,
    speed: i32,
    defense: f32, // Percentage
    block: f32,   // Value or Percentage

    // Resists
    bleed_resist: f32,
    blight_resist: f32,
    diarrhea_resist: f32,

    // Inventory
    weapons: Vec<Weapon>,
    armor: Vec<Armor>,
    passive_equipables: Vec<PassiveEquipable>,
    consumables: Vec<Consumable>,

    // Entity properties
    location: Location,
    rotation: Rotation,
}

impl Entity for Player {
    fn entity_type(&self) -> EntityType {
        EntityType::Player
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

// Example instantiation of a Player
impl Player {
    pub fn new(name: String, team: i32) -> Self {
        Player {
            name,
            join_time: SystemTime::now(),
            permadeath_count: 0,
            team,
            tags: Vec::new(),
            health: 100,
            damage: 10,
            speed: 5,
            defense: 0.1, // 10%
            block: 0.05,  // 5% or 5 value

            // Set default resistances
            bleed_resist: 0.0,
            blight_resist: 0.0,
            diarrhea_resist: 0.0,

            // Inventory starts empty
            weapons: Vec::new(),
            armor: Vec::new(),
            passive_equipables: Vec::new(),
            consumables: Vec::new(),

            // Set default location and rotation
            location: Location { x: 0.0, y: 0.0 },
            rotation: Rotation::new(0.0),
        }
    }

    pub fn add_item(&mut self, item: Box<dyn Item>) {
        if let Some(weapon) = item.as_any().downcast_ref::<Weapon>() {
            self.weapons.push(weapon.clone());
        } else if let Some(armor) = item.as_any().downcast_ref::<Armor>() {
            self.armor.push(armor.clone());
        } else if let Some(passive_equipable) = item.as_any().downcast_ref::<PassiveEquipable>() {
            self.passive_equipables.push(passive_equipable.clone());
        } else if let Some(consumable) = item.as_any().downcast_ref::<Consumable>() {
            self.consumables.push(consumable.clone());
        }
    }
}
