use serde::Serialize;

use crate::layout::Tile;




pub type EntityId = u32;

#[derive(Debug, Clone, Serialize)]
pub enum Event {
    Tiles(Vec<Tile>),
    Create(EntityId),
    Destroy(EntityId),
}
