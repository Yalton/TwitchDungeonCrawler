mod dungeon;
mod floor;
mod room;

pub  use dungeon::*;
pub  use floor::*;
pub  use room::*;

pub trait Generator {
    fn generate(seed: i64) -> Dungeon;
}
