use std::collections::HashMap;

use euclid::Vector2D;
use hecs::World;
use serde::Serialize;

use crate::layout::{Tile, TileData, TileUnit};

#[derive(Debug, Default)]
pub struct RoomBuilder {
    tiles: HashMap<Vector2D<i32, TileUnit>, TileData>,
    // world: World,
}

// TODO: Add entity by tags methods.
impl RoomBuilder {
    /// Creates an empty room.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` if the room contains a tile with a position `pos`.
    pub fn contains(&self, pos: Vector2D<i32, TileUnit>) -> bool {
        self.tiles.contains_key(&pos)
    }

    /// Attaches a `tile` at a position `pos` and data `dat`.
    pub fn add_tile(&mut self, pos: Vector2D<i32, TileUnit>, dat: TileData) {
        let _ = self.tiles.insert(pos, dat);
    }

    /// Detaches a `tile` from a position `pos`.
    pub fn remove_tile(&mut self, pos: Vector2D<i32, TileUnit>) {
        let _ = self.tiles.remove(&pos);
    }

    // sort
    pub fn build(self) -> Room {
        Room::new(self.tiles.into_iter().map(|(k, v)| v.with_pos(k)))
    }
}

// serde
#[derive(Debug, Serialize)]
pub struct Room {
    tiles: Vec<Tile>,
    // TODO: Custom serde serialize?
    // #[serde(skip_serializing)]
    // world: World,
}

impl Room {
    fn new<T: Iterator<Item = Tile>>(tile: T) -> Self {
        let mut tiles: Vec<_> = tile.collect();
        tiles.sort_by(|lhs, rhs| {
            let by_x = || lhs.pos.x.cmp(&rhs.pos.x);
            let by_y = || lhs.pos.y.cmp(&rhs.pos.y);
            by_x().then_with(by_y)
        });

        let world = World::new();
        Self { tiles }
    }

    pub fn builder() -> RoomBuilder {
        RoomBuilder::new()
    }
}
