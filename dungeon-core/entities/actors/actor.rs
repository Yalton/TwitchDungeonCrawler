use crate::entities::entity::*;
use crate::math::{Location, Rotation};


pub trait Actor: Entity {
    fn move_to(&mut self, location: Location);
    fn deal_damage(&self, target: &mut dyn Actor, damage: f32);
    fn receive_damage(&mut self, damage: f32);
    fn interact(&self, target: &mut dyn Actor);
}