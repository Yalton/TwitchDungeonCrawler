#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct Location {
    pub x: f32,
    pub y: f32,
}

impl Location {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}
