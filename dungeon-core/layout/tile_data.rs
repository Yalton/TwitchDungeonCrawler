use euclid::Vector2D;
use serde::Serialize;

pub struct TileUnit;

#[derive(Debug, Copy, Clone, Default, Eq, PartialEq, Serialize)]
pub enum TileData {
    #[default]
    Chasm,
    Floor,
    Wall,
}

impl TileData {
    pub fn as_char(&self) -> char {
        match self {
            TileData::Chasm => 'x',
            TileData::Floor => '_',
            TileData::Wall => '#',
        }
    }

    pub fn with_pos(self, pos: Vector2D<i32, TileUnit>) -> Tile {
        Tile::new(pos, self)
    }

    /// Returns `true` if the tile is considered to be the part of the room.
    pub fn is_room(&self) -> bool {
        matches!(self, TileData::Floor)
    }

    pub fn wall(&mut self) {
        *self = Self::Wall;
    }

    pub fn floor(&mut self) {
        *self = Self::Floor;
    }
}

impl std::fmt::Display for TileData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_char())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Tile {
    pub pos: Vector2D<i32, TileUnit>,
    pub data: TileData, // TODO: Transform into TileId.
}

impl Tile {
    pub fn new(pos: Vector2D<i32, TileUnit>, data: TileData) -> Self {
        Self { pos, data }
    }
}
