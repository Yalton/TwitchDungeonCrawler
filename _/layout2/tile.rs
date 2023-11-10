#[derive(Default)]
pub enum Tile {
    Floor,
    Wall,
    #[default]
    Chasm,
}