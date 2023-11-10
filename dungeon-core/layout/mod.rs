pub use buffer::*;
pub use tiles::*;

mod buffer;
mod rooms;
mod tiles;

pub trait Generate<T> {
    fn generate(seed: u64) -> T;
}
