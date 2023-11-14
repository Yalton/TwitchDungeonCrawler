use crate::layout::gen_bsp::*;
use crate::layout::map_buffer::*;
use std::sync::Arc;

pub trait Generate<T> {
    fn generate(&mut self, seed: u64) -> T;
}

pub struct Dungeon {
    floors: Vec<MapBuffer>,
}

impl Dungeon {
    pub fn new(num_floors: usize, width: usize, height: usize, seed: u64) -> Self {
        let mut floors = Vec::with_capacity(num_floors);
        for i in 0..num_floors {
            let mut generator = BSPGenerator::new(width, height);
            let floor = generator.generate(seed + i as u64);
            floors.push(floor);
        }
        Self { floors }
    }

    pub fn add_floor(&mut self, width: usize, height: usize, seed: u64) {
        let mut generator = BSPGenerator::new(width, height);
        let floor = generator.generate(seed + self.floors.len() as u64);
        self.floors.push(floor);
    }

    pub fn get_floor(&self, floor: usize) -> Option<&MapBuffer> {
        self.floors.get(floor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::Rng;

    #[test]
    fn gen_3_floor_dungeon() {
        let mut rng = rand::thread_rng();
        let random_seed = rng.gen::<u64>();
        println!("gen_60_60_bsp test");
        let dungeon = Dungeon::new(3, 80, 80, random_seed); // Generate a dungeon with 3 floors
        match dungeon.get_floor(0) {
            Some(floor) => println!("{}", floor.ascii()), // Print the first floor
            None => println!("No floor found"), // Handle the error case
        }
    }
}
