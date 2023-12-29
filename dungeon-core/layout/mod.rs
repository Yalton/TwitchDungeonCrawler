pub use gen_binary::*;
pub use gen_square::*;
pub use map_buffer::*;
pub use room_data::*;
pub use tile_data::*;

mod floor_data;
mod gen_binary;
mod gen_square;
mod map_buffer;
mod room_data;
mod tile_data;

pub const DIRECTIONS: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

// pub struct MapSettings {
//     pub size_in_tiles: Vector2D<NonZeroU32, TileUnit>,
//     pub total_num_teams: NonZeroU32,
//     pub player_per_team: NonZeroU32,
// }
//
// pub struct MapGenerator<T> {
//     generator: T,
// }

// pub fn new()
