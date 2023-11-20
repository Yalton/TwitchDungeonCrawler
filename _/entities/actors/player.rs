use crate::layout::Tile;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::entities::actors::components::*;
use crate::entities::actors::Actor;
use crate::entities::entity::*;
use crate::items::*;

#[derive(Debug, Clone)]
pub struct Player {
    name: String,
    join_time: SystemTime,
    permadeath_count: u32,
    team: i32,
    tags: Vec<String>,

    // Use Stats and Resistances components
    stats: Stats,
    resistances: Resistances,

    // Inventory
    weapons: Vec<Weapon>,
    armor: Vec<Armor>,
    passive_equipables: Vec<PassiveEquipable>,
    consumables: Vec<Consumable>,

    // Entity properties
    location: Tile,
    rotation: Rotation,
}

// let player = Entity::.with_player(username).build()

impl Entity for Player {
    fn entity_type(&self) -> EntityType {
        EntityType::Player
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

impl Actor for Player {
    fn move_to(&mut self, location: Tile) {
        self.set_location(location)
    }
    fn deal_damage(&self, target: &mut dyn Actor, damage: f32) {
        target.receive_damage(damage);
    }
    fn receive_damage(&mut self, damage: f32) {
        self.stats.health = self.stats.health - damage * (1.0 - self.stats.defense);
    }
    fn interact(&self, target: &mut dyn Actor) {}
}
// Example instantiation of a Player
impl Player {
    pub fn new(name: String, team: i32, tile: Tile) -> Self {
        Player {
            name,
            join_time: SystemTime::now(),
            permadeath_count: 0,
            team,
            tags: Vec::new(),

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

            // Inventory starts empty
            weapons: Vec::new(),
            armor: Vec::new(),
            passive_equipables: Vec::new(),
            consumables: Vec::new(),

            // Set default location and rotation
            location: tile,
            rotation: Rotation::new(Direction::Right),
        }
    }

    pub fn add_item(&mut self, item: Item) {
        match item {
            Item::Weapon(x) => self.weapons.push(x),
            Item::Armor(x) => self.armor.push(x),
            Item::PassiveEquipable(x) => self.passive_equipables.push(x),
            Item::Consumable(x) => self.consumables.push(x),
        }
    }
}
