pub use dungeon::*;
pub use floor::*;
pub use room::*;

use crate::math::Location;

mod dungeon;
mod floor;
mod room;

pub trait Generator<T> {
    fn generate(&mut self, seed: i64) -> Dungeon;
}

// pub type DungeonGenerator = Generator<Dungeon>;

// TODO: Rooms.
#[derive(Debug)]
pub struct SquareGenerator<const N: usize> {
    length: f32,
}

impl<const N: usize> SquareGenerator<N> {
    pub fn new(length: f32) -> Self {
        Self { length }
    }
}

impl<const N: usize> Generator for SquareGenerator<N> {
    fn generate(&mut self, seed: i64) -> Dungeon {
        let mut floor = Floor::builder();

        for x in N {
            for y in N {
                let p0 = Location::new(x * self.length, y * self.length);
                let p1 = Location::new(x * self.length + 1, y * self.length + 1);
                floor.room(Room::new(p0, p1))
            }
        }

        Dungeon::builder().build()
    }
}

#[derive(Debug)]
pub struct ManualGenerator {}

impl Generator for ManualGenerator {
    fn generate(&mut self, seed: i64) -> Dungeon {
        // TODO.
        Dungeon::builder().build()
    }
}

