#[derive(Debug, Clone)]
pub struct Stats {
    pub health: f32,
    pub damage: f32,
    pub speed: i32,
    pub defense: f32, // Percentage
}

#[derive(Debug, Clone)]
pub struct Resistances {
    pub bleed_resist: f32,
    pub blight_resist: f32,
    pub diarrhea_resist: f32,
}
