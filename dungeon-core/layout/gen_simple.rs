use crate::layout::{Generate, MapBuffer, Tile};

#[derive(Debug, Clone, Default)]
pub struct SimpleGenerator {
    width: usize,
    height: usize,
}

impl SimpleGenerator {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }
}

// impl SimpleGenerator {
//     // Helper method to safely set a tile
//     fn set_tile(buffer: &mut MapBuffer, x: usize, y: usize, tile: Tile) {
//         if x < buffer.width() && y < buffer.height() {
//             let idx = buffer.position(y, x); // Fixed position calculation
//             buffer.as_mut()[idx] = tile;
//         }
//     }
// }

impl Generate<MapBuffer> for SimpleGenerator {
    fn generate(&mut self, _: u64) -> MapBuffer {
        let mut buffer = MapBuffer::new(self.width, self.height);

        // For simplicity, define a single room in the middle of the map
        let room_start_x = buffer.width() / 4;
        let room_end_x = room_start_x * 3;
        let room_start_y = buffer.height() / 4;
        let room_end_y = room_start_y * 3;

        // Clear the map as chasm first
        // buffer.as_mut().fill(Tile::Chasm);

        // Create a room
        for y in room_start_y..room_end_y {
            for x in room_start_x..room_end_x {
                // Self::set_tile(&mut buffer, x, y, Tile::Floor);
                buffer.tile_mut(y, x).map(|x| x.floor());
            }
        }

        // Create corridors from the room to the edges of the map
        // Horizontal corridor
        for x in 0..buffer.width() {
            // Self::set_tile(&mut buffer, x, room_start_y, Tile::Floor);
            // Self::set_tile(&mut buffer, x, room_end_y - 1, Tile::Floor);
            // TODO: room_end_y - 1 wraps: 0 - 1 = usize::max
            let room_end_y = room_end_y.wrapping_sub(1);

            buffer.tile_mut(room_start_y, x).map(|x| x.floor());
            buffer.tile_mut(room_end_y, x).map(|x| x.floor());
        }

        // Vertical corridor
        for y in 0..buffer.height() {
            // Self::set_tile(&mut buffer, room_start_x, y, Tile::Floor);
            // Self::set_tile(&mut buffer, room_end_x - 1, y, Tile::Floor);
            let room_end_x = room_end_x.wrapping_sub(1);
            let y = y.wrapping_sub(1);

            buffer.tile_mut(y, room_start_x).map(|x| x.floor());
            buffer.tile_mut(y, room_end_x).map(|x| x.floor());
        }

        // Place walls around the room
        for y in (room_start_y - 1)..=(room_end_y) {
            for x in (room_start_x - 1)..=(room_end_x) {
                // if buffer.tile_ref(x, y) == Some(&Tile::Chasm) {
                //     Self::set_tile(&mut buffer, x, y, Tile::Wall);
                // }

                if matches!(buffer.tile_ref(x, y), Some(Tile::Chasm)) {
                    buffer.tile_mut(x, y).map(|x| x.wall());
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
    fn gen_20_20() {
        // Create a buffer with a reasonable size to see the dungeon layout.
        let mut gen = SimpleGenerator::new(80, 80);
        // Generate the dungeon with your method.
        println!("{}", gen.generate(0).ascii());
    }
}
