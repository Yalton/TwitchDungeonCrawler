pub use buffer::*;
pub use tiles::*;

mod buffer;
mod rooms;
mod tiles;

mod gen_simple;
mod gen_square;

pub trait Generate<T> {
    fn generate(&mut self, seed: u64) -> T;
}
