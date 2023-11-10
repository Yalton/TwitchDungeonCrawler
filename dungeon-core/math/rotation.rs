#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Copy, Clone)]
pub struct Rotation {
    angle: f32,
}

impl Rotation {
    pub fn new(angle: f32) -> Self {
        Self { angle }
    }
}
