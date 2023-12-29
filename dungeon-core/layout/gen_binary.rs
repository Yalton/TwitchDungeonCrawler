use crate::layout::MapBuffer;
use crate::utility::Generator;

#[derive(Debug, Clone)]
pub struct BinaryGenerator {}

impl BinaryGenerator {
    pub fn new() -> Self {
        todo!()
    }
}

impl Generator<MapBuffer> for BinaryGenerator {
    fn generate(&mut self, seed: u64) -> MapBuffer {
        todo!()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    #[ignore]
    fn gen_size_1() {
        let mut gen = BinaryGenerator::new();
        println!("{}", gen.generate(0).to_string());
    }
}
