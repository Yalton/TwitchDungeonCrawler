#[derive(Default, Copy, Clone, Eq, PartialEq)]
pub enum Tile {
    #[default]
    Chasm,
    Floor,
    Wall,
    // Door,
}

impl Tile {
    pub fn floor(&mut self) {
        *self = Tile::Floor
    }

    pub fn wall(&mut self) {
        *self = Tile::Wall
    }
}
