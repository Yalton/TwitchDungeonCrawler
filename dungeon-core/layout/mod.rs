pub use buffer::*;
pub use tiles::*;

mod buffer;
mod tiles;
mod rooms;

pub trait Generate<T> {
    fn generate(seed: u64) -> T;
}
