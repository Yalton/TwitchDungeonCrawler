use crate::layout::{Generate, MapBuffer, Room, Tile};
use rand::{rngs::StdRng, Rng, SeedableRng};

// Define a structure to represent a BSP tree node
#[derive(Debug, Clone)]
struct BspNode {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    left: Option<Box<BspNode>>,
    right: Option<Box<BspNode>>,
    room: Option<Room>, // Room is the struct you defined earlier
}

impl BspNode {
    // Recursively split this node into two children
    fn split(&mut self, depth: usize, rng: &mut StdRng) {
        if depth > 0 {
            if rng.gen::<bool>() {
                // Randomly decide to split horizontally or vertically
                let split_y = rng.gen_range(self.y + 1..self.y + self.height - 1);
                self.left = Some(Box::new(BspNode {
                    x: self.x,
                    y: self.y,
                    width: self.width,
                    height: split_y - self.y,
                    left: None,
                    right: None,
                    room: None,
                }));
                self.right = Some(Box::new(BspNode {
                    x: self.x,
                    y: split_y,
                    width: self.width,
                    height: self.y + self.height - split_y,
                    left: None,
                    right: None,
                    room: None,
                }));
            } else {
                let split_x = rng.gen_range(self.x + 1..self.x + self.width - 1);
                self.left = Some(Box::new(BspNode {
                    x: self.x,
                    y: self.y,
                    width: split_x - self.x,
                    height: self.height,
                    left: None,
                    right: None,
                    room: None,
                }));
                self.right = Some(Box::new(BspNode {
                    x: split_x,
                    y: self.y,
                    width: self.x + self.width - split_x,
                    height: self.height,
                    left: None,
                    right: None,
                    room: None,
                }));
            }
            self.left.as_mut().unwrap().split(depth - 1, rng);
            self.right.as_mut().unwrap().split(depth - 1, rng);
        } else {
            // Create a room within the partition
            // Here, we can introduce some padding for the room to not fill the entire partition
            let padding = 3;
            let room_width = self.width - padding * 2;
            let room_height = self.height - padding * 2;

            // Make sure the room is not too small
            if room_width > padding && room_height > padding {
                self.room = Some(Room::new(
                    self.x + padding,
                    self.y + padding,
                    room_width,
                    room_height,
                ));
            }
        }
    }

    fn create_rooms_and_corridors(&self, buffer: &mut MapBuffer) {
        if let Some(ref room) = self.room {
            // Create room in the map buffer
            for y in room.y..room.y + room.height {
                for x in room.x..room.x + room.width {
                    buffer.tile_mut(y, x).map(|tile| *tile = Tile::Floor);
                }
            }
        } else {
            if let Some(ref left) = self.left {
                left.create_rooms_and_corridors(buffer);
            }
            if let Some(ref right) = self.right {
                right.create_rooms_and_corridors(buffer);
            }

            // Create corridors between rooms
            // This assumes that create_corridors already creates the corridors
            // between the left and right children of this node.
            self.create_corridors(buffer);
        }
    }

    // Connect rooms with corridors
    fn create_corridors(&self, buffer: &mut MapBuffer) {
        if let Some(ref left) = self.left {
            left.create_corridors(buffer);
        }
        if let Some(ref right) = self.right {
            right.create_corridors(buffer);
        }
        if self.left.is_some() && self.right.is_some() {
            // We have two child nodes, connect their rooms
            if let (Some(ref left_room), Some(ref right_room)) = (
                self.left.as_ref().unwrap().room,
                self.right.as_ref().unwrap().room,
            ) {
                // Connect the center points of the two rooms with a corridor
                let start_x = left_room.x + left_room.width / 2;
                let start_y = left_room.y + left_room.height / 2;
                let end_x = right_room.x + right_room.width / 2;
                let end_y = right_room.y + right_room.height / 2;

                // Create a horizontal corridor
                for x in std::cmp::min(start_x, end_x)..=std::cmp::max(start_x, end_x) {
                    buffer.tile_mut(start_y, x).map(|tile| *tile = Tile::Floor);
                }
                // Create a vertical corridor
                for y in std::cmp::min(start_y, end_y)..=std::cmp::max(start_y, end_y) {
                    buffer.tile_mut(y, end_x).map(|tile| *tile = Tile::Floor);
                }
            }
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct BSPGenerator {
    width: usize,
    height: usize,
}

impl BSPGenerator {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }
}

impl Generate<MapBuffer> for BSPGenerator {
    fn generate(&mut self, seed: u64) -> MapBuffer {
        let mut buffer = MapBuffer::new(self.width, self.height);
        let mut rng = StdRng::seed_from_u64(seed);

        // Create the root of the BSP tree with the size of the entire map
        let mut root = BspNode {
            x: 0,
            y: 0,
            width: self.width,
            height: self.height,
            left: None,
            right: None,
            room: None,
        };

        // Perform the splitting
        let depth = 4; // Depth can be adjusted based on desired complexity
        root.split(depth, &mut rng);

        // Use the BSP tree to create rooms and corridors
        root.create_rooms_and_corridors(&mut buffer);

        buffer
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn gen_60_60_bsp() {
        println!("gen_60_60_bsp test");
        // Create a buffer with a reasonable size to see the dungeon layout.
        let mut gen = BSPGenerator::new(60, 60);
        // Generate the dungeon with your method.
        println!("{}", gen.generate(384713489).ascii());
    }
}
