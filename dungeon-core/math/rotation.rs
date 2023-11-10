#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct Rotation {
    angle: f32,
}

impl Rotation {
    pub fn new(angle: f32) -> Self {
        Self { angle }
    }
}
