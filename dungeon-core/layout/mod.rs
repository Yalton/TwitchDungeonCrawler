pub use gen_simple::*;
pub use gen_square::*;
pub use map_buffer::*;
pub use tile_data::*;

mod map_buffer;
mod room_split;
mod tile_data;

mod gen_simple;
mod gen_square;

pub trait Generate<T> {
    fn generate(&mut self, seed: u64) -> T;
}
