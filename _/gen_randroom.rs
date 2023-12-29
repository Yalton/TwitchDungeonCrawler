use crate::layout::{Generate, MapBuffer, Room, Tile};
use rand::{rngs::StdRng, Rng, SeedableRng};

#[derive(Debug, Clone, Default)]
pub struct RandomRoomGenerator {
    width: usize,
    height: usize,
}

impl RandomRoomGenerator {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }
}

impl Generate<MapBuffer> for RandomRoomGenerator {
    fn generate(&mut self, seed: u64) -> MapBuffer {
        let mut buffer = MapBuffer::new(self.width, self.height);
        let mut rng = StdRng::seed_from_u64(seed);

        let mut rooms = Vec::new();

        // Define room generation constraints
        let min_size = 3;
        let max_size = 10;
        let max_attempts = 100;
        let num_rooms = self.width * self.height / (max_size * max_size * 4);

        for _ in 0..num_rooms {
            let mut room_added = false;
            for _ in 0..max_attempts {
                let width = rng.gen_range(min_size..=max_size);
                let height = rng.gen_range(min_size..=max_size);
                let x = rng.gen_range(0..self.width - width);
                let y = rng.gen_range(0..self.height - height);
                let new_room = Room::new(x, y, width, height);

                // Check for overlap with existing rooms
                if !rooms.iter().any(|other_room| new_room.overlaps(other_room)) {
                    // Add room to buffer and rooms vector
                    for room_y in y..y + height {
                        for room_x in x..x + width {
                            buffer.tile_mut(room_y, room_x).map(|tile| tile.floor());
                        }
                    }
                    rooms.push(new_room);
                    room_added = true;
                    break;
                }
            }
            if !room_added {
                break; // Failed to add a new room after max_attempts
            }
        }

        // Corridor generation
        for i in 0..rooms.len() {
            let room_a = &rooms[i];
            let mut closest_room = None;
            let mut closest_distance = std::usize::MAX;

            for j in 0..rooms.len() {
                if i != j {
                    let room_b = &rooms[j];
                    let distance = (room_a.x as isize - room_b.x as isize).abs() as usize
                        + (room_a.y as isize - room_b.y as isize).abs() as usize;

                    if distance < closest_distance {
                        closest_distance = distance;
                        closest_room = Some(room_b);
                    }
                }
            }

            if let Some(room_b) = closest_room {
                // Create a corridor between room_a and room_b
                // For simplicity, this corridor will only go horizontally then vertically (or vice versa)
                let start_x = room_a.x + room_a.width / 2;
                let start_y = room_a.y + room_a.height / 2;
                let end_x = room_b.x + room_b.width / 2;
                let end_y = room_b.y + room_b.height / 2;

                // Horizontal corridor
                for x in std::cmp::min(start_x, end_x)..=std::cmp::max(start_x, end_x) {
                    buffer.tile_mut(start_y, x).map(|tile| tile.floor());
                }
                // Vertical corridor
                for y in std::cmp::min(start_y, end_y)..=std::cmp::max(start_y, end_y) {
                    buffer.tile_mut(y, end_x).map(|tile| tile.floor());
                }
            }
        }
        // let temp_buffer = buffer.clone();

        for y in 0..buffer.columns() {
            for x in 0..buffer.rows() {
                // Only place walls around chasms that are adjacent to floors
                if matches!(buffer.tile(y, x), Some(Tile::Chasm)) {
                    let adjacent_positions = [
                        (x.wrapping_sub(1), y),
                        (x + 1, y),
                        (x, y.wrapping_sub(1)),
                        (x, y + 1),
                    ];

                    for &(adj_x, adj_y) in adjacent_positions.iter() {
                        if matches!(buffer.tile(adj_y, adj_x), Some(Tile::Floor)) {
                            buffer.tile_mut(y, x).map(|tile| *tile = Tile::Wall);
                            break;
                        }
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
    fn gen_60_60_randroom() {
        println!("gen_60_60_drunk test");
        // Create a buffer with a reasonable size to see the dungeon layout.
        let mut gen = RandomRoomGenerator::new(60, 60);
        // Generate the dungeon with your method.
        println!("{}", gen.generate(384713489).ascii());
    }
}
