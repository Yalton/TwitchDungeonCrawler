use std::collections::{HashSet, VecDeque};

use crate::layout::{MapBuffer, Tile};

#[derive(Debug)]
pub struct Room {}

#[derive(Debug)]
pub struct Dungeon {
    // rooms: HashMap<u64, Room>,
    rooms: Vec<HashSet<(usize, usize)>>,
}

impl From<MapBuffer> for Dungeon {
    fn from(value: MapBuffer) -> Self {
        const DIRECTIONS: [(i8, i8); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
        let explore = |x: usize, y: usize| -> HashSet<(usize, usize)> {
            let mut room = HashSet::default();
            let mut stack = VecDeque::default();
            stack.push_back((x, y));

            while let Some((x, y)) = stack.pop_front() {
                if !room.contains(&(x, y)) {
                    room.insert((x, y));

                    for (dr, dc) in DIRECTIONS {
                        let nr = x.saturating_add(dr as usize);
                        let nc = x.saturating_add(dc as usize);
                        if matches!(value.tile(nr, nc), Some(Tile::Floor)) {
                            stack.push_back((nr, nc));
                        }
                    }
                }
            }

            room
        };

        let mut rooms = Vec::default();
        for h in 0..value.columns() {
            for w in 0..value.rows() {
                if matches!(value.tile(h, w), Some(Tile::Floor))
                    && !rooms
                        .iter()
                        .any(|room: &HashSet<(usize, usize)>| room.contains(&(h, w)))
                {
                    rooms.push(explore(h, w));
                }
            }
        }

        Self { rooms }
    }
}

#[cfg(test)]
mod test {
    use crate::layout::room_split::Dungeon;
    use crate::layout::{Generate, SquareGenerator};

    #[test]
    fn x1() {
        println!("Roomsplit test 1");
        // let map = SquareGenerator::new(20, 20, 5).generate(0);
        // println!("{}", map.ascii());
        // let dungeon: Dungeon = map.into();
        // dbg!(dungeon);
    }
}
