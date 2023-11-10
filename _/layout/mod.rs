use std::ops::Deref;
use std::sync::{Arc, Mutex};

use buffer::MapBuffer;
pub use tile::Tile;

mod tile;
mod buffer;

pub struct Map {
    buffer: Arc<Mutex<MapBuffer>>,
}

impl Map {
    pub fn new(width: usize, height: usize) -> Self {
        let buffer = Arc::new(MapBuffer::new(width, height));
        Self { buffer }
    }

    #[inline]
    pub fn as_ref_tile(&self, row: usize, column: usize) -> Option<&Tile> {
        match () {
            _ if row >= self.buffer.width() => None,
            _ if column >= self.buffer.height() => None,
            _ => Some(unsafe { self.buffer.as_ref_tile(row, column) }),
        }
    }

    #[inline]
    pub fn as_mut_tile(&mut self, row: usize, column: usize) -> Option<&mut Tile> {
        match () {
            _ if row >= self.buffer.width() => None,
            _ if column >= self.buffer.height() => None,
            _ => Some(unsafe { self.buffer.as_mut_tile(row, column) }),
        }
    }
}

impl AsRef<[Tile]> for Map {
    fn as_ref(&self) -> &[Tile] {
        self.buffer.deref().as_ref()
    }
}

impl AsMut<[Tile]> for Map {
    fn as_mut(&mut self) -> &mut [Tile] {
        self.buffer.deref().as_mut()
    }
}

trait Generator {
    fn generate(seed: u64) -> Map;
}

#[cfg(test)]
mod test {
    use crate::layout::Map;

    #[test]
    fn indexing() {
        // 1 2 3 4 5 6

        // 1 2 3
        // 4 5 6

        let map = Map::new(3, 2);
        let row0 = &map[0];
        let row1 = &map[1];

        let tile = &map[0][0];
    }
}