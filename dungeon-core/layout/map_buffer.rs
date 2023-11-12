use std::fmt;

use array2d::Array2D;

use crate::layout::Tile;

// TODO: Use as a minimap.
pub struct MapBuffer(Array2D<Tile>);

impl MapBuffer {
    pub fn new(height: usize, width: usize) -> Self {
        Self(Array2D::filled_with(Tile::default(), height, width))
    }

    #[inline]
    pub fn rows(&self) -> usize {
        self.0.row_len()
    }

    #[inline]
    pub fn columns(&self) -> usize {
        self.0.column_len()
    }

    #[inline]
    pub fn tile(&self, row: usize, column: usize) -> Option<&Tile> {
        self.0.get(row, column)
    }

    #[inline]
    pub fn tile_mut(&mut self, row: usize, column: usize) -> Option<&mut Tile> {
        self.0.get_mut(row, column)
    }

    pub(crate) fn ascii(&self) -> String {
        let capacity = self.0.num_elements() + self.0.column_len();
        let mut buffer = String::with_capacity(capacity);

        for h in 0..self.0.column_len() {
            for w in 0..self.0.row_len() {
                let tile = self.tile(h, w).expect("should be in range");
                buffer.push(match tile {
                    Tile::Chasm => '~',
                    Tile::Floor => '.',
                    Tile::Wall => '#',
                });
            }

            buffer.push('\n');
        }

        buffer
    }
}

impl fmt::Debug for MapBuffer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MapBuffer")
            .field("width", &self.0.row_len())
            .field("height", &self.0.column_len())
            .field("buffer", &self.ascii())
            .finish()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn ascii() {
        let buffer = MapBuffer::new(3, 2);
        let _ = buffer.ascii();
    }
}
