pub struct Vec2d {}

#[derive(Debug, Copy, Clone)]
pub struct Location {
    pub x: f32,
    pub y: f32,
}

impl Location {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    // pub fn magnitude(&self)
    // pub fn distance(&self, other; &Self)
}
