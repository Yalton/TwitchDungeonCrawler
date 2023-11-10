use std::fmt;

use crate::layout::Tile;

// TODO: Use as a minimap.
pub struct MapBuffer {
    buffer: Vec<Tile>,
    width: usize,
    height: usize,
}

impl MapBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        let buffer = vec![Tile::default(); width * height];
        Self {
            buffer,
            width,
            height,
        }
    }

    #[inline]
    pub const fn width(&self) -> usize {
        self.width
    }

    #[inline]
    pub const fn height(&self) -> usize {
        self.height
    }

    #[inline]
    pub fn tile_ref(&self, row: usize, column: usize) -> Option<&Tile> {
        match () {
            _ if row >= self.width => None,
            _ if column >= self.height => None,
            _ => Some(unsafe { self.tile_ref_unchecked(row, column) }),
        }
    }

    #[inline]
    pub fn tile_mut(&mut self, row: usize, column: usize) -> Option<&mut Tile> {
        match () {
            _ if row >= self.width => None,
            _ if column >= self.height => None,
            _ => Some(unsafe { self.tile_mut_unchecked(row, column) }),
        }
    }

    #[inline]
    pub unsafe fn tile_ref_unchecked(&self, row: usize, column: usize) -> &Tile {
        let position = self.position(row, column);
        &self.buffer[position]
    }

    #[inline]
    pub unsafe fn tile_mut_unchecked(&mut self, row: usize, column: usize) -> &mut Tile {
        let position = self.position(row, column);
        &mut self.buffer[position]
    }

    // Helper method to safely set a tile
    fn set_tile(&mut self, x: usize, y: usize, tile: Tile) {
        if x < self.width && y < self.height {
            let idx = self.position(y, x); // Fixed position calculation
            self.buffer[idx] = tile;
        }
    }

    #[inline]
    fn position(&self, row: usize, column: usize) -> usize {
        column * self.width + row
    }

    fn ascii(&self) -> String {
        let capacity = self.buffer.len() + self.height();
        let mut buffer = String::with_capacity(capacity);

        for h in 0..self.height() {
            for w in 0..self.width() {
                let tile = unsafe { self.tile_ref_unchecked(w, h) };
                let char = match tile {
                    Tile::Chasm => '.',
                    Tile::Floor => '#',
                    Tile::Wall => 'x',
                };

                buffer.push(char);
            }

            buffer.push('\n');
        }

        buffer
    }
    // Method to generate a simple map
    pub fn generate_simple_dungeon(&mut self) {
        // For simplicity, define a single room in the middle of the map
        let room_start_x = self.width / 4;
        let room_end_x = room_start_x * 3;
        let room_start_y = self.height / 4;
        let room_end_y = room_start_y * 3;

        // Clear the map as chasm first
        self.buffer.fill(Tile::Chasm);

        // Create a room
        for y in room_start_y..room_end_y {
            for x in room_start_x..room_end_x {
                self.set_tile(x, y, Tile::Floor);
            }
        }

        // Create corridors from the room to the edges of the map
        // Horizontal corridor
        for x in 0..self.width {
            self.set_tile(x, room_start_y, Tile::Floor);
            self.set_tile(x, room_end_y - 1, Tile::Floor);
        }

        // Vertical corridor
        for y in 0..self.height {
            self.set_tile(room_start_x, y, Tile::Floor);
            self.set_tile(room_end_x - 1, y, Tile::Floor);
        }

        // Place walls around the room
        for y in (room_start_y - 1)..=(room_end_y) {
            for x in (room_start_x - 1)..=(room_end_x) {
                if self.tile_ref(x, y) == Some(&Tile::Chasm) {
                    self.set_tile(x, y, Tile::Wall);
                }
            }
        }
    }
}

impl AsRef<[Tile]> for MapBuffer {
    fn as_ref(&self) -> &[Tile] {
        self.buffer.as_ref()
    }
}

impl AsMut<[Tile]> for MapBuffer {
    fn as_mut(&mut self) -> &mut [Tile] {
        self.buffer.as_mut()
    }
}

impl fmt::Debug for MapBuffer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MapBuffer")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("buffer", &self.ascii())
            .finish()
    }
}

#[cfg(test)]
mod test {
    use crate::layout::MapBuffer;

    #[test]
    fn ascii() {
        // let mut buffer = MapBuffer::new(3, 2);
        // buffer.tile_mut(1, 1).map(|tile| tile.wall());
        // let _ = buffer.ascii();
        let mut buffer = MapBuffer::new(80, 80); // Create a buffer with a reasonable size to see the dungeon layout
        buffer.generate_simple_dungeon(); // Generate the dungeon with your method
        println!("{}", buffer.ascii());
    }
}
