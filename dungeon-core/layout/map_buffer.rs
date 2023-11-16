use std::collections::VecDeque;

use array2d::Array2D;
use euclid::Vector2D;

use crate::layout::*;

pub struct MapBuffer(Array2D<TileData>);

impl MapBuffer {
    /// Creates a new zeroed buffer of size `rows` by `cols`.
    pub fn new(rows: i32, cols: i32) -> Self {
        let rows = usize::try_from(rows).unwrap_or(1);
        let cols = usize::try_from(cols).unwrap_or(1);
        Self(Array2D::filled_with(TileData::default(), rows, cols))
    }

    /// Returns a copy of the tile at the `(pos.x, pos.y)`.
    pub fn tile(&self, pos: Vector2D<i32, TileUnit>) -> Option<TileData> {
        self.tile_ref(pos).copied()
    }

    /// Returns a reference to the tile at the `(pos.x, pos.y)`.
    pub fn tile_ref(&self, pos: Vector2D<i32, TileUnit>) -> Option<&TileData> {
        if !pos.x.is_negative() && !pos.y.is_negative() {
            self.0.get(pos.x as usize, pos.y as usize)
        } else {
            None
        }
    }

    /// Returns a mutable reference to the tile at the `(pos.x, pos.y)`.
    pub fn tile_mut(&mut self, pos: Vector2D<i32, TileUnit>) -> Option<&mut TileData> {
        if !pos.x.is_negative() && !pos.y.is_negative() {
            self.0.get_mut(pos.x as usize, pos.y as usize)
        } else {
            None
        }
    }

    /// Explores the room starting with position `pos`.
    fn explore(&self, pos: Vector2D<i32, TileUnit>) -> RoomBuilder {
        let mut room = Room::builder();
        let mut stack = VecDeque::from([pos]);

        while let Some(pos) = stack.pop_front() {
            let tile = self.tile(pos).expect("should a valid pos");
            if !room.contains(pos) {
                room.add_tile(pos, tile);

                // Discover neighbors.
                for (x, y) in DIRECTIONS {
                    let pos = Vector2D::new(pos.x + x, pos.y + y);
                    if self.tile(pos).is_some_and(|x| x.is_room()) {
                        stack.push_back(pos);
                    }
                }
            }
        }

        room
    }

    pub fn rooms(self) -> Vec<Room> {
        let mut rooms = Vec::new();

        for r in 0..self.as_ref().column_len() {
            for c in 0..self.as_ref().row_len() {
                let pos = Vector2D::new(r as i32, c as i32);
                let tile = self.tile(pos).expect("should be in range");
                let seen = rooms.iter().any(|x: &RoomBuilder| x.contains(pos));
                // TODO: Fix next rooms.
                if tile.is_room() && !seen {
                    rooms.push(self.explore(pos));
                }
            }
        }

        // TODO: Link doors.
        rooms.into_iter().map(|x| x.build()).collect()
    }
}

impl std::fmt::Display for MapBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let tiles_n_newlines = self.0.num_elements() + self.0.column_len();
        let mut buffer = String::with_capacity(tiles_n_newlines);

        self.0.rows_iter().for_each(|x| {
            x.for_each(|x: &TileData| {
                buffer.push(x.as_char());
            });

            buffer.push('\n');
        });

        write!(f, "{}", buffer)
    }
}

impl std::fmt::Debug for MapBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MapBuffer")
            .field("rows", &self.0.row_len())
            .field("cols", &self.0.column_len())
            .field("data", &self.to_string())
            .finish()
    }
}

impl AsRef<Array2D<TileData>> for MapBuffer {
    fn as_ref(&self) -> &Array2D<TileData> {
        &self.0
    }
}

impl AsMut<Array2D<TileData>> for MapBuffer {
    fn as_mut(&mut self) -> &mut Array2D<TileData> {
        &mut self.0
    }
}

impl From<Array2D<TileData>> for MapBuffer {
    fn from(value: Array2D<TileData>) -> Self {
        Self(value)
    }
}

impl From<MapBuffer> for Array2D<TileData> {
    fn from(value: MapBuffer) -> Self {
        value.0
    }
}

#[cfg(test)]
mod test {
    use array2d::Array2D;

    use super::{MapBuffer, TileData};

    #[test]
    fn row_major() {
        let tiles = vec![
            vec![TileData::Wall, TileData::Chasm],
            vec![TileData::Floor, TileData::Chasm],
        ];

        let buf: MapBuffer = Array2D::from_rows(&tiles)
            .expect("should be in bounds")
            .into();

        assert_eq!(buf.tile((0, 0).into()), Some(TileData::Wall));
        assert_eq!(buf.tile((0, 1).into()), Some(TileData::Chasm));
        assert_eq!(buf.tile((1, 0).into()), Some(TileData::Floor));
        assert_eq!(buf.tile((1, 1).into()), Some(TileData::Chasm));
    }

    #[test]
    fn as_ascii() {
        let tiles = vec![
            vec![TileData::Wall, TileData::Chasm],
            vec![TileData::Floor, TileData::Chasm],
        ];

        let buf: MapBuffer = Array2D::from_rows(&tiles)
            .expect("should be in bounds")
            .into();

        println!("{}", buf.to_string());
    }
}
