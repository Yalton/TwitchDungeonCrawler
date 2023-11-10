#[derive(Debug, Copy, Clone)]
pub struct Location {
    pub floor: usize,
    pub x: f32,
    pub y: f32,
}

impl Location {
    pub fn new(x: f32, y: f32) -> Self {
        let floor = 0;
        Self { x, y, floor }
    }

    // pub fn magnitude(&self)
    // pub fn distance(&self, other; &Self)
}
