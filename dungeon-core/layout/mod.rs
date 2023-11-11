pub use gen_simple::*;
pub use gen_square::*;
pub use map_buffer::*;
pub use tiles::*;

mod map_buffer;
mod tiles;

mod gen_simple;
mod gen_square;

pub trait Generate<T> {
    fn generate(&mut self, seed: u64) -> T;
}
