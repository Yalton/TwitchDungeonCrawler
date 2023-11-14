use std::sync::Arc;

struct MetaInner {}

#[derive(Default, Clone)]
pub struct Meta {
    inner: Option<Arc<MetaInner>>,
}

#[derive(Default, Copy, Clone, Eq, PartialEq)]
pub enum Tile {
    #[default]
    Chasm,
    // (Option<Meta>)
    Floor,
    Wall,
    Rocks, 
    Door,
}

impl Tile {
    pub fn floor(&mut self) -> &mut Self {
        *self = Tile::Floor;
        self
    }

    pub fn wall(&mut self) -> &mut Self {
        *self = Tile::Wall;
        self
    }

    pub fn meta(&mut self, meta: Meta) -> &mut Self {
        self
    }
}
