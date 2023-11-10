// use std::ops::Index;
//
// use crate::layout::Tile;
//
// pub struct Map {
//     width: usize,
//     height: usize,
//     inner: Vec<Tile>,
// }
//
// impl Map {
//     pub fn new(width: usize, height: usize) -> Self {
//         let inner = vec![Tile::default(), width * height];
//         Self { width, height, inner }
//     }
// }
//
// // as_ref, as_mut
//
// impl Index<usize> for Map {
//     type Output = MapIdx<'_>;
//
//     fn index(&self, width: usize) -> &Self::Output {
//         &MapIdx::new(self.inner.as_slice())
//     }
// }
//
// //3*2 [2][1]
// // [0, 1,2,3,4,5]
// //
//
// pub struct MapIdx<'a> {
//     inner: &'a [Tile],
// }
//
// impl MapIdx<'_> {
//     fn new(inner: &[Tile]) -> Self {
//         Self { inner }
//     }
// }
//
// impl<'a> Index<usize> for MapIdx<'a> {
//     type Output = &'a Tile;
//     fn index(&self, width: usize) -> Self::Output {
//         &&self.inner[width]
//     }
// }


use std::ops::Index;
use std::sync::Arc;

use crate::layout::Tile;

struct MapInner<'a> {
    buffer: Vec<Tile>,
    width: usize,
    height: usize,
}

#[derive(Clone)]
pub struct Map {
    inner: Arc<MapInner<'static>>,
}

impl<'a> Index<usize> for Map {
    type Output = MapIndex<'a>;

    fn index(&'a self, index: usize) -> &Self::Output {
        &MapIndex::new(self.inner.buffer.as_slice())
    }
}

impl AsRef<[Tile]> for Map {
    fn as_ref(&self) -> &[Tile] {
        self.inner.buffer.as_ref()
    }
}

impl AsMut<[Tile]> for Map {
    fn as_mut(&mut self) -> &mut [Tile] {
        self.inner.buffer.as_mut()
    }
}

pub struct MapIndex<'a> {
    inner: &'a [Tile],
}

impl<'a> MapIndex<'a> {
    fn new(inner: &'a [Tile]) -> Self {
        Self { inner }
    }
}

impl<'a> Index<usize> for MapIndex<'a> {
    type Output = Tile;

    fn index(&self, index: usize) -> &Self::Output {
        &self.inner[index]
    }
}

#[cfg(test)]
mod test {
    #[test]
    pub fn index() {}
}