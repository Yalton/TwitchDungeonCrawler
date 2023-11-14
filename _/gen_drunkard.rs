use rand::{Rng, SeedableRng, rngs::StdRng};

use crate::layout::{Generate, MapBuffer, Tile};

#[derive(Debug, Clone, Default)]
pub struct DrunkardGenerator {
    width: usize,
    height: usize,
}

impl DrunkardGenerator {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }
}

impl Generate<MapBuffer> for DrunkardGenerator {
    fn generate(&mut self, seed: u64) -> MapBuffer {
        let mut buffer = MapBuffer::new(self.width, self.height);
        let mut rng = StdRng::seed_from_u64(seed);

        let mut current_pos = (
            rng.gen_range(0..buffer.rows()),
            rng.gen_range(0..buffer.columns()),
        );

        // Define how many steps the drunkard should take.
        let steps = (self.width * self.height) / 2;

        for _ in 0..steps {
            buffer.tile_mut(current_pos.1, current_pos.0).map(|tile| tile.floor());

            current_pos = match rng.gen_range(0..4) {
                0 if current_pos.0 > 0 => (current_pos.0 - 1, current_pos.1), // Move up
                1 if current_pos.1 > 0 => (current_pos.0, current_pos.1 - 1), // Move left
                2 if current_pos.0 < buffer.rows() - 1 => (current_pos.0 + 1, current_pos.1), // Move down
                3 if current_pos.1 < buffer.columns() - 1 => (current_pos.0, current_pos.1 + 1), // Move right
                _ => current_pos, // If at the edge, stay in place
            };
        }

        // After walk is done, place walls
        for y in 0..buffer.columns() {
            for x in 0..buffer.rows() {
                if matches!(buffer.tile(x, y), Some(Tile::Chasm)) {
                    // Check if any adjacent tile is a floor
                    let is_next_to_floor = [
                        (x.wrapping_sub(1), y),
                        (x + 1, y),
                        (x, y.wrapping_sub(1)),
                        (x, y + 1),
                    ]
                    .iter()
                    .any(|&(x_adj, y_adj)| matches!(buffer.tile(x_adj, y_adj), Some(Tile::Floor)));

                    if is_next_to_floor {
                        buffer.tile_mut(x, y).map(|tile| tile.wall());
                    }
                }
            }
        }

        buffer
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn gen_60_60_drunk() {
        println!("gen_60_60_drunk test");
        // Create a buffer with a reasonable size to see the dungeon layout.
        let mut gen = DrunkardGenerator::new(60, 60);
        // Generate the dungeon with your method.
        println!("{}", gen.generate(384713489).ascii());
    }
}
