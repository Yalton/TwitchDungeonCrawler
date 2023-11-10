// #![forbid(unsafe_code)]

mod entity;
mod layout;
mod math;

// #[derive(Debug)]
// pub struct DungeonInner {}
//
// #[derive(Debug, Default)]
// pub struct DungeonBuilder {}
//
// impl DungeonBuilder {
//     pub fn build(self) -> Dungeon {
//         todo!()
//     }
// }
//
// #[derive(Debug, Clone)]
// pub struct Dungeon {
//     inner: Arc<DungeonInner>,
// }
//
// impl Dungeon {
//     pub fn builder() -> DungeonBuilder {
//         todo!()
//     }
// }
//
// pub struct Seed {
//     seed: i64,
// }
//
// pub trait Generator {
//     fn generate(seed: i64) -> Dungeon;
// }
//
// pub struct ManualGenerator {}
//
// impl Generator for ManualGenerator {
//     fn generate(seed: i64) -> Dungeon {
//         Dungeon::builder().room(1).build()
//     }
// }
//
// #[derive(Debug, Clone, Eq, PartialEq, Hash)]
// pub struct Username {
//     inner: Arc<String>,
// }
//
// impl Username {
//     pub fn new(username: impl AsRef<str>) -> Self {
//         let inner = Arc::new(username.as_ref().to_owned());
//         Self { inner }
//     }
// }
//
// impl AsRef<str> for Username {
//     fn as_ref(&self) -> &str {
//         self.inner.as_str()
//     }
// }
//
// #[derive(Debug)]
// struct CharacterInner {}
//
// #[derive(Debug, Clone)]
// pub struct Character {
//     inner: Arc<CharacterInner>,
// }
//
// #[derive(Debug, Default)]
// struct WorldInner {
//     players: Mutex<HashMap<Username, Character>>,
// }
//
// #[derive(Debug, Clone, Default)]
// pub struct World {
//     inner: Arc<WorldInner>,
// }
//
// impl World {
//     // pub fn new() -> Self {
//     //     todo!()
//     // }
//
//     pub fn connect(&self, username: impl AsRef<str>, player: i32) {
//         let username = Username::new(username);
//         let mut guard = self.inner.players.lock().expect("should not be locked");
//         guard.remove(&username);
//     }
//
//     pub fn disconnect(&self, username: impl AsRef<str>) {
//         let username = Username::new(username);
//         let mut guard = self.inner.players.lock().expect("should not be locked");
//         guard.remove(&username);
//     }
//
//     pub fn run(&self) {}
// }
//
// #[cfg(test)]
// mod test {
//     use super::*;
//
//     fn usage() {
//         let world = World::new();
//     }
// }

// pub struct Dungeon {
//     floors: Floor,
// }
