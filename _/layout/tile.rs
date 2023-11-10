#[derive(Debug, Clone, Copy, Default, Eq, PartialEq)]
pub enum Tile {
    #[default]
    Chasm,
    Floor,
    Wall,
}

impl Tile {
    pub const fn new() -> Self {
        Self::Chasm
    }

    pub fn floor(&mut self) {
        *self = Tile::Floor
    }

    pub fn wall(&mut self) {
        *self = Tile::Wall
    }
}
