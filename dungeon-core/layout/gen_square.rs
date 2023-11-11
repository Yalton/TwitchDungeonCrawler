use crate::layout::{Generate, MapBuffer};

#[derive(Debug, Clone)]
pub struct SquareGenerator {
    width: usize,
    height: usize,
    side: usize,
}

impl SquareGenerator {
    pub fn new(width: usize, height: usize, side: usize) -> Self {
        Self {
            width,
            height,
            side,
        }
    }
}

impl Generate<MapBuffer> for SquareGenerator {
    fn generate(&mut self, _: u64) -> MapBuffer {
        // x x x x x x x
        // x o o x o o x
        // x o o x o o x
        // x x x x x x x

        let width = (self.side - 1) * self.width + 1;
        let height = (self.side - 1) * self.height + 1;
        let mut buffer = MapBuffer::new(width, height);

        for h in 0..buffer.height() {
            for w in 0..buffer.width() {
                let tile = unsafe { buffer.tile_ref_unchecked(w, h) };
                // TODO.
            }
        }

        buffer
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn ascii() {
        let _ = SquareGenerator::new(10, 10, 10);
    }
}
