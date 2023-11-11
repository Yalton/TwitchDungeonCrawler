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

    #[inline]
    pub fn position(&self, row: usize, column: usize) -> usize {
        // println!("r{row}c{column}w{}h{}", self.width, self.height);
        column * self.width + row
    }

    pub(crate) fn ascii(&self) -> String {
        let capacity = self.buffer.len() + self.height();
        let mut buffer = String::with_capacity(capacity);

        for h in 0..self.height() {
            for w in 0..self.width() {
                let tile = unsafe { self.tile_ref_unchecked(w, h) };
                buffer.push(match tile {
                    Tile::Chasm => '.',
                    Tile::Floor => '#',
                    Tile::Wall => 'x',
                });
            }

            buffer.push('\n');
        }

        buffer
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
    #[test]
    fn ascii() {
        // let mut buffer = MapBuffer::new(3, 2);
        // buffer.tile_mut(1, 1).map(|tile| tile.wall());
        // let _ = buffer.ascii();
        // let mut buffer = MapBuffer::new(80, 80); // Create a buffer with a reasonable size to see the dungeon layout
        // buffer.generate_simple_dungeon(); // Generate the dungeon with your method
        // println!("{}", buffer.ascii());
    }
}
