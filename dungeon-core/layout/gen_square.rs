use euclid::Vector2D;

use crate::layout::{MapBuffer, TileUnit};
use crate::utility::Generator;

#[derive(Debug, Clone)]
pub struct SquareGenerator {
    size: Vector2D<i32, TileUnit>,
    side: i32,
}

impl SquareGenerator {
    pub fn new(size: Vector2D<i32, TileUnit>, side: i32) -> Self {
        if side <= 2 {
            panic!("side should be at least of size 2");
        }

        if side > size.x || side > size.y {
            panic!("width & height should be at least as long as side");
        };

        Self { size, side }
    }
}

impl Generator<MapBuffer> for SquareGenerator {
    fn generate(&mut self, _: u64) -> MapBuffer {
        // Width or height should be at least of this size to fit another square.
        let get_next = |wh, sq| -> i32 { (wh / sq + 1) * sq + 1 };
        let mut buffer = MapBuffer::new(self.size.y, self.size.x);

        // TODO: Make sure there are no typos in the loop.
        for r in 0..buffer.as_ref().column_len() as i32 {
            for c in 0..buffer.as_ref().row_len() as i32 {
                let tile = buffer
                    .tile_mut((r as i32, c as i32).into())
                    .expect("should be in range");
                match (c, r, self.side.wrapping_sub(1)) {
                    // Keep the unoccupiable chasm.
                    (w, _, s) if self.size.y < get_next(w, s) && w % s != 0 => continue,
                    (_, h, s) if self.size.x < get_next(h, s) && h % s != 0 => continue,

                    // Apply tile changes.
                    (w, _, s) if w == 0 || w % s == 0 => tile.wall(),
                    (_, h, s) if h == 0 || h % s == 0 => tile.wall(),
                    _ => tile.floor(),
                };
            }
        }

        buffer
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    #[should_panic]
    fn gen_side_1() {
        println!("gen_side_1 test");
        let mut gen = SquareGenerator::new((5, 5).into(), 1);
        println!("{}", gen.generate(0).to_string());
    }

    #[test]
    fn gen_side_3() {
        println!("gen_side_3 test");
        let mut gen = SquareGenerator::new((5, 5).into(), 3);
        println!("{}", gen.generate(0).to_string());
    }

    #[test]
    fn gen_side_4() {
        println!("gen_side_4 test");
        let mut gen = SquareGenerator::new((5, 5).into(), 4);
        println!("{}", gen.generate(0).to_string());
    }

    #[test]
    fn gen_side_5() {
        println!("gen_side_5 test");
        let mut gen = SquareGenerator::new((5, 5).into(), 5);
        println!("{}", gen.generate(0).to_string());
    }

    #[test]
    #[should_panic]
    fn gen_side_7() {
        println!("gen_side_5 test");
        let mut gen = SquareGenerator::new((5, 5).into(), 7);
        println!("{}", gen.generate(0).to_string());
    }

    #[test]
    fn gen_side_20() {
        println!("gen_side_5 test");
        let mut gen = SquareGenerator::new((20, 20).into(), 5);
        println!("{}", gen.generate(0).to_string());
    }

    #[test]
    #[ignore]
    fn gen_side_k() {
        println!("gen_side_k test");
        let mut gen = SquareGenerator::new((1000, 1000).into(), 5);
        println!("{}", gen.generate(0).to_string());
    }
}
