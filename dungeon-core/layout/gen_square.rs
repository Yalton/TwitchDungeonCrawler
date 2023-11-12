use crate::layout::{Generate, MapBuffer};

#[derive(Debug, Clone)]
pub struct SquareGenerator {
    width: usize,
    height: usize,
    side: usize,
}

impl SquareGenerator {
    pub fn new(width: usize, height: usize, side: usize) -> Self {
        if side <= 2 {
            panic!("side should be at least of size 2");
        }

        if side > width || side > height {
            panic!("width & height should be at least as long as side");
        };

        Self {
            width,
            height,
            side,
        }
    }
}

impl Generate<MapBuffer> for SquareGenerator {
    fn generate(&mut self, _: u64) -> MapBuffer {
        // Width or height should be at least of this size to fit another square.
        let get_next = |wh, sq| -> usize { (wh / sq + 1) * sq + 1 };
        let mut buffer = MapBuffer::new(self.width, self.height);

        for h in 0..buffer.columns() {
            for w in 0..buffer.rows() {
                let tile = buffer.tile_mut(w, h).expect("should be in range");
                match (w, h, self.side.wrapping_sub(1)) {
                    // Keep the unoccupiable chasm.
                    (w, _, s) if self.width < get_next(w, s) && w % s != 0 => continue,
                    (_, h, s) if self.height < get_next(h, s) && h % s != 0 => continue,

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
        let mut gen = SquareGenerator::new(5, 5, 1);
        println!("{}", gen.generate(0).ascii());
    }

    #[test]
    fn gen_side_3() {
        println!("gen_side_3 test");
        let mut gen = SquareGenerator::new(5, 5, 3);
        println!("{}", gen.generate(0).ascii());
    }

    #[test]
    fn gen_side_4() {
        println!("gen_side_4 test");
        let mut gen = SquareGenerator::new(5, 5, 4);
        println!("{}", gen.generate(0).ascii());
    }

    #[test]
    fn gen_side_5() {
        println!("gen_side_5 test");
        let mut gen = SquareGenerator::new(5, 5, 5);
        println!("{}", gen.generate(0).ascii());
    }

    #[test]
    #[should_panic]
    fn gen_side_7() {
        println!("gen_side_5 test");
        let mut gen = SquareGenerator::new(5, 5, 7);
        println!("{}", gen.generate(0).ascii());
    }

    #[test]
    #[ignore]
    fn gen_side_k() {
        println!("gen_side_k test");
        let mut gen = SquareGenerator::new(1000, 1000, 5);
        println!("{}", gen.generate(0).ascii());
    }
}
