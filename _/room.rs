use crate::math::Location;

#[derive(Debug, Clone)]
pub struct Room {
    pub p0: Location,
    pub p1: Location,
}

impl Room {
    pub fn new(p0: Location, p1: Location) -> Self {
        Self { p0, p1 }
    }
}
