use crate::entities::entity::*;
use crate::layout::Tile;

pub trait Actor: Entity {
    fn move_to(&mut self, location: Tile);
    fn deal_damage(&self, target: &mut dyn Actor, damage: f32);
    fn receive_damage(&mut self, damage: f32);
    fn interact(&self, target: &mut dyn Actor);
}
