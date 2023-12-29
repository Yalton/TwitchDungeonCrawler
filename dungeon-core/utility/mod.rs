mod tuple;

pub trait Generator<T> {
    fn generate(&mut self, seed: u64) -> T;
}
