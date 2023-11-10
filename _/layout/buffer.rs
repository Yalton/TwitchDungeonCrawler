use crate::layout::Tile;

pub struct MapBuffer {
    inner: Vec<Tile>,
    width: usize,
    height: usize,
}

impl MapBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        let inner = vec![Tile::new(); width * height];
        Self { width, height, inner }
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
    pub unsafe fn as_ref_tile(&self, row: usize, column: usize) -> &Tile {
        let position = self.position(row, column);
        &self.inner[position]
    }

    #[inline]
    pub unsafe fn as_mut_tile(&mut self, row: usize, column: usize) -> &mut Tile {
        let position = self.position(row, column);
        &mut self.inner[position]
    }

    #[inline]
    fn position(&self, row: usize, column: usize) -> usize {
        row * self.width() + column
    }
}

impl AsRef<[Tile]> for MapBuffer {
    fn as_ref(&self) -> &[Tile] {
        self.inner.as_ref()
    }
}

impl AsMut<[Tile]> for MapBuffer {
    fn as_mut(&mut self) -> &mut [Tile] {
        self.inner.as_mut()
    }
}