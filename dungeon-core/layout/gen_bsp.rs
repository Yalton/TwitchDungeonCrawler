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
    fn split(&mut self, depth: usize, rng: &mut StdRng) {
        if depth > 0 {
            // Check that there is enough space to split
            let can_split_horizontally = self.height > 3;
            let can_split_vertically = self.width > 3;

            if can_split_horizontally || can_split_vertically {
                // Decide whether to split horizontally or vertically
                let split_horizontally = if can_split_horizontally && can_split_vertically {
                    rng.gen() // Randomly choose if both are possible
                } else {
                    can_split_horizontally // Only split horizontally if vertical split is not possible
                };

                if split_horizontally {
                    // Ensure there's enough space for a horizontal split
                    if self.height > 3 {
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
                    }
                } else {
                    // Ensure there's enough space for a vertical split
                    if self.width > 3 {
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
                }
            }

            // Only continue splitting if both children were successfully created
            if let Some(left) = &mut self.left {
                left.split(depth - 1, rng);
            }
            if let Some(right) = &mut self.right {
                right.split(depth - 1, rng);
            }
        } else {
            // Create a room within the partition if possible
            let padding = 3;
            let room_width = self.width.saturating_sub(padding * 2);
            let room_height = self.height.saturating_sub(padding * 2);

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

    // Helper method to get the room of the node or any of its descendants
    fn get_room(&self) -> Option<Room> {
        if let Some(ref room) = self.room {
            Some(*room)
        } else {
            // If the current node doesn't have a room, check its children
            self.left
                .as_ref()
                .and_then(|node| node.get_room())
                .or_else(|| self.right.as_ref().and_then(|node| node.get_room()))
        }
    }

    // Create corridors and rooms
    fn create_rooms_and_corridors(&self, buffer: &mut MapBuffer) {
        if let Some(ref room) = self.room {
            // Create walls around the room
            for y in (room.y.saturating_sub(1))..=(room.y + room.height) {
                for x in (room.x.saturating_sub(1))..=(room.x + room.width) {
                    if y == room.y.saturating_sub(1)
                        || y == room.y + room.height
                        || x == room.x.saturating_sub(1)
                        || x == room.x + room.width
                    {
                        buffer.tile_mut(y, x).map(|tile| *tile = Tile::Wall);
                    }
                }
            }
            // Fill the room with floors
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

            // Now that the children have created their rooms and corridors,
            // we can connect them with a corridor.
            // This logic assumes that the rooms exist and are centered within their nodes.
            self.connect_child_nodes(buffer);
        }
    }

    fn connect_child_nodes(&self, buffer: &mut MapBuffer) {
        if let (Some(ref left), Some(ref right)) = (&self.left, &self.right) {
            // Check if both child nodes have rooms before connecting them
            if let (Some(left_room), Some(right_room)) = (left.get_room(), right.get_room()) {
                // Determine the points to connect
                let left_center = left_room.center();
                let right_center = right_room.center();

                // Connect those points with an L-shaped corridor
                // Horizontal part
                for x in std::cmp::min(left_center.0, right_center.0)
                    ..=std::cmp::max(left_center.0, right_center.0)
                {
                    buffer
                        .tile_mut(left_center.1, x)
                        .map(|tile| *tile = Tile::Floor);
                }
                // Vertical part
                for y in std::cmp::min(left_center.1, right_center.1)
                    ..=std::cmp::max(left_center.1, right_center.1)
                {
                    buffer
                        .tile_mut(y, right_center.0)
                        .map(|tile| *tile = Tile::Floor);
                }

                // Create walls around the corridor
                // Horizontal part
                for x in (std::cmp::min(left_center.0, right_center.0).saturating_sub(1))
                    ..=(std::cmp::max(left_center.0, right_center.0) + 1)
                {
                    for y in (left_center.1.saturating_sub(1))..=(left_center.1 + 1) {
                        if buffer.tile(y, x).map_or(false, |tile| *tile != Tile::Floor) {
                            buffer.tile_mut(y, x).map(|tile| *tile = Tile::Wall);
                        }
                    }
                }
                // Vertical part
                for y in (std::cmp::min(left_center.1, right_center.1).saturating_sub(1))
                    ..=(std::cmp::max(left_center.1, right_center.1) + 1)
                {
                    for x in (right_center.0.saturating_sub(1))..=(right_center.0 + 1) {
                        if buffer.tile(y, x).map_or(false, |tile| *tile != Tile::Floor) {
                            buffer.tile_mut(y, x).map(|tile| *tile = Tile::Wall);
                        }
                    }
                }
            }
        }
    }

    // // Connect rooms with corridors
    // fn create_corridors(&self, buffer: &mut MapBuffer) {
    //     if let Some(ref left) = self.left {
    //         left.create_corridors(buffer);
    //     }
    //     if let Some(ref right) = self.right {
    //         right.create_corridors(buffer);
    //     }
    //     if self.left.is_some() && self.right.is_some() {
    //         // We have two child nodes, connect their rooms
    //         if let (Some(ref left_room), Some(ref right_room)) = (
    //             self.left.as_ref().unwrap().room,
    //             self.right.as_ref().unwrap().room,
    //         ) {
    //             // Connect the center points of the two rooms with a corridor
    //             let start_x = left_room.x + left_room.width / 2;
    //             let start_y = left_room.y + left_room.height / 2;
    //             let end_x = right_room.x + right_room.width / 2;
    //             let end_y = right_room.y + right_room.height / 2;

    //             // Create a horizontal corridor
    //             for x in std::cmp::min(start_x, end_x)..=std::cmp::max(start_x, end_x) {
    //                 buffer.tile_mut(start_y, x).map(|tile| *tile = Tile::Floor);
    //             }
    //             // Create a vertical corridor
    //             for y in std::cmp::min(start_y, end_y)..=std::cmp::max(start_y, end_y) {
    //                 buffer.tile_mut(y, end_x).map(|tile| *tile = Tile::Floor);
    //             }
    //         }
    //     }
    // }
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
        let depth = 6; // Depth can be adjusted based on desired complexity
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
        let mut gen = BSPGenerator::new(80, 80);
        // Generate the dungeon with your method.
        println!("{}", gen.generate(349832).ascii());
    }
}
