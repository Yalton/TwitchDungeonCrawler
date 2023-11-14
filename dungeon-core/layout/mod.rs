pub use gen_simple::*;
pub use gen_square::*;
// pub use gen_drunkard::*;
// pub use gen_randroom::*;
pub use gen_bsp::*;

pub use map_buffer::*;
pub use tile_data::*;
pub use room::*;

mod map_buffer;
mod room_split;
mod tile_data;
// mod gen_drunkard; 
mod gen_bsp;
// mod gen_randroom;
mod gen_simple;
mod gen_square;
mod room;

pub trait Generate<T> {
    fn generate(&mut self, seed: u64) -> T;
}
