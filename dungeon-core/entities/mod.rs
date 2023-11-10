use crate::math::{Location, Rotation};

#[derive(Debug, PartialEq, Eq)]
pub enum EntityType {
    Player,
    Enemy,
    NPC,
    Item,
}

pub trait Entity {
    fn entity_type(&self) -> EntityType;
    fn location(&self) -> Location;
    fn rotation(&self) -> Rotation;
    fn set_location(&mut self, location: Location);
    fn set_rotation(&mut self, rotation: Rotation);
}
