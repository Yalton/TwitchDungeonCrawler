pub use buffer::*;
pub use tile::*;

mod buffer;
mod tile;

pub trait Generate<T> {
    fn generate(seed: u64) -> T;
}
