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
        let floor = generator.generate(seed + self.inner.floors.len() as u64);
        Arc::get_mut(&mut self.inner).unwrap().floors.push(floor);
    }

    pub fn get_floor(&self, floor: usize) -> Option<&MapBuffer> {
        self.floors.get(floor)
    }
}

#[test]
fn gen_3_floor_dungeon() {
    println!("gen_60_60_bsp test");
    let dungeon = Dungeon::new(3, 80, 80, 349832); // Generate a dungeon with 3 floors
    println!("{}", dungeon.get_floor(0).unwrap().ascii()); // Print the first floor
}
