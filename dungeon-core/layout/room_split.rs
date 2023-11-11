use std::collections::HashMap;

use crate::layout::MapBuffer;

#[derive(Debug)]
pub struct Room {}

#[derive(Debug)]
pub struct Dungeon {
    rooms: HashMap<u64, Room>,
}

impl From<MapBuffer> for Dungeon {
    fn from(value: MapBuffer) -> Self {
        // let explore = |x, y| {
        //     let mut room = vec![(x, y)];
        // };

        todo!()
    }
}
