use std::collections::HashMap;

use euclid::Vector2D;
use serde::Serialize;

use crate::layout::{Tile, TileData, TileUnit};

#[derive(Debug, Default)]
pub struct RoomBuilder {
    tiles: HashMap<Vector2D<i32, TileUnit>, TileData>,
}

impl RoomBuilder {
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
        Room {
            tiles: self.tiles.into_iter().map(|(k, v)| v.with_pos(k)).collect(),
        }
    }
}

// serde
#[derive(Debug, Serialize)]
pub struct Room {
    tiles: Vec<Tile>,
}

impl Room {
    pub fn builder() -> RoomBuilder {
        RoomBuilder::new()
    }

    /// Returns `true` if the room contains a tile with a position `pos`.
    pub fn contains(&self, pos: Vector2D<i32, TileUnit>) -> bool {
        self.tiles.iter().any(|tile| tile.pos == pos)
    }
}
