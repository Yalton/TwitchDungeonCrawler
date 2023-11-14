use std::fmt;

use array2d::Array2D;

use crate::layout::room::*;
use crate::layout::Tile;

// TODO: Use as a minimap.
pub struct Floor {
    tiles: Array2D<Tile>,
    rooms: Vec<Room>,
    corridors: Vec<Corridor>,
}

impl Floor {
    pub fn new(height: usize, width: usize) -> Self {
        Self {
            tiles: Array2D::filled_with(Tile::default(), height, width),
            rooms: Vec::new(),
            corridors: Vec::new(),
        }
    }

    #[inline]
    pub fn rows(&self) -> usize {
        self.tiles.row_len()
    }

    #[inline]
    pub fn columns(&self) -> usize {
        self.tiles.column_len()
    }

    #[inline]
    pub fn tile(&self, row: usize, column: usize) -> Option<&Tile> {
        self.tiles.get(row, column)
    }

    #[inline]
    pub fn tile_mut(&mut self, row: usize, column: usize) -> Option<&mut Tile> {
        self.tiles.get_mut(row, column)
    }

    pub fn add_room(&mut self, room: Room) {
        self.rooms.push(room);
    }

    pub fn add_corridor(&mut self, corridor: Corridor) {
        self.corridors.push(corridor);
    }

    pub(crate) fn ascii(&self) -> String {
        let capacity = self.tiles.num_elements() + self.tiles.column_len();
        let mut buffer = String::with_capacity(capacity);

for h in 0..self.tiles.column_len() {
    for w in 0..self.tiles.row_len() {
        let tile = self.tile(h, w).expect("should be in range");
                buffer.push(match tile {
                    Tile::Chasm => '~',
                    Tile::Floor => '.',
                    Tile::Wall => '#',
                    Tile::Rocks => '@',
                    Tile::Door => '+',
                });
            }

            buffer.push('\n');
        }

        buffer
    }
}

impl fmt::Debug for Floor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Floor")
            .field("width", &self.tiles.row_len())
            .field("height", &self.tiles.column_len())
            .field("buffer", &self.ascii())
            .finish()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn ascii() {
        let buffer = Floor::new(3, 2);
        let _ = buffer.ascii();
    }
}
