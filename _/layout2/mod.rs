pub use map::*;
pub use tile::*;

mod tile;
mod map;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct Size {
    floor: usize,
    width: usize,
    height: usize,
}

impl Size {
    const COMPACT: Size = Self::new(100, 200).floors(1);
    const NORMAL: Size = Self::new(100, 200).floors(3);
    const GRAND: Size = Self::new(300, 900).floors(9);

    /// Creates a new [`Size`] instance with the given parameters.
    pub const fn new(width: usize, height: usize) -> Self {
        Self {
            floor: 1,
            width,
            height,
        }
    }

    pub const fn floors(mut self, floor: usize) -> Self {
        self.floor = floor;
        self
    }
}

impl Default for Size {
    fn default() -> Self {
        Self::NORMAL
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub struct Difficulty {}

impl Difficulty {
    pub const fn new() -> Self {
        Self {}
    }
}


// pub trait Map {
//     fn tile(x: usize, y: usize) -> Tile;
// }

// pub struct ArrMap<const W: usize, const H: usize> {
//     inner: [[Tile; W]; H],
// }

