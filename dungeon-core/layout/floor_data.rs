use std::collections::HashMap;

use crate::layout::Room;

pub type RoomId = u32;

pub struct Floor {
    rooms: HashMap<RoomId, Room>,
}

impl Floor {}
